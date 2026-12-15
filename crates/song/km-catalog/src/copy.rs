//! A catalog that is a copy of another one: a machine's copy of its library's.
//!
//! The decision is `Each machine keeps a copy of the library's catalog, and searches the copy` in
//! `docs/decisions/library.md`. **The copy is replaced, never edited.** Rows arrive from the
//! library's export page by page into a second file, [`Library::add_copied_packages`] and
//! [`Library::add_copied_songs`], and [`Library::replace_with_copy`] then swaps the whole of it into
//! the file the machine searches in one transaction. A search sees the old catalog or the new one,
//! never half of each, and the network is never waited on with the catalog's lock held.
//!
//! **Not an incremental merge**, for the reason `km-remote-core`'s mirror gives: the export says what
//! the library *has*, not what it gained, so a package uninstalled there would otherwise stay here.
//!
//! **The bank comes with the row.** Nothing here allocates one: the library assigned it, and the
//! number a singer dials is the library's number on every machine. The copy's `catalog_version` is
//! the library's, so the display's counts and the offline remote's mirror follow a new copy with no
//! extra signal.

use std::path::Path;

use rusqlite::{OptionalExtension, params};

use crate::{CatalogSong, InstalledPackage, Library, LibraryError, store_fixes, store_preview};

/// The `meta` key naming the catalog this file is a copy of.
const KEY_COPY_OF: &str = "copy_of";

/// The columns of `packages` a copy carries, in one order for the insert and the swap.
const PACKAGE_COPY_COLUMNS: &str =
    "id, name, version, path, song_count, installed_at, bank, flags, linked_root";

/// The columns of `songs` a copy carries. `id` included: `song_tags` points at it.
///
/// **Every column `Library::install` writes.** A column added there and not here would arrive
/// empty in every copy; `a_copy_holds_exactly_what_the_original_exports` in `tests/copy.rs` reads
/// the two back through `export_after` and would show it.
const SONG_COPY_COLUMNS: &str = "id, number, package_id, title, artist, language, kind, file, \
     duration_ms, lyric_encoding, default_transpose, melody_channel, suitability, content_hash, \
     lyric_preview, sort_key, sort_artist, initial, tags, loudness_lufs, fixes, lyrics_hidden";

/// Which catalog a copy is of, and at which version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyOf {
    /// The id of the catalog's owner: a library's id.
    pub source: String,
    /// Its `catalog_version` when the copy was taken.
    pub version: u64,
}

impl Library {
    /// Which catalog this file is a copy of, or `None` for one that is not a copy.
    ///
    /// A machine's own `library.sqlite` is never a copy, and neither is a copy file that has not
    /// been filled yet.
    pub fn copy_of(&self) -> Result<Option<CopyOf>, LibraryError> {
        let source: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM meta WHERE key = ?1",
                params![KEY_COPY_OF],
                |row| row.get(0),
            )
            .optional()?;
        match source {
            None => Ok(None),
            Some(source) => Ok(Some(CopyOf {
                source,
                version: self.catalog_version()?,
            })),
        }
    }

    /// Adds packages to a copy being gathered, as the source listed them, bank and all.
    ///
    /// For the file a copy is gathered in, before [`Self::replace_with_copy`]. **No bank is checked
    /// or allocated and no version moves**: the rows are the source's, already decided there.
    pub fn add_copied_packages(
        &mut self,
        packages: &[InstalledPackage],
    ) -> Result<(), LibraryError> {
        let transaction = self.conn.transaction()?;
        {
            let mut insert = transaction.prepare(&format!(
                "INSERT OR REPLACE INTO packages ({PACKAGE_COPY_COLUMNS})
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)"
            ))?;
            for package in packages {
                insert.execute(params![
                    &package.id,
                    &package.name,
                    &package.version,
                    &package.path,
                    i64::try_from(package.song_count).unwrap_or(0),
                    &package.installed_at,
                    package.bank,
                    i64::from(package.flags.bits()),
                    &package.linked_root,
                ])?;
            }
        }
        transaction.commit()?;
        Ok(())
    }

    /// Adds one page of songs to a copy being gathered, under the numbers the source gave them.
    ///
    /// The sort keys and the initial are folded here, as `install` folds them, rather than carried:
    /// the fold is this build's, and a copy searched with one alphabet and sorted with another would
    /// be the drift `km_song::text` exists to prevent. A song whose package was not listed first
    /// fails the page on the foreign key, which is a copy that cannot be trusted.
    pub fn add_copied_songs(&mut self, songs: &[CatalogSong]) -> Result<(), LibraryError> {
        let transaction = self.conn.transaction()?;
        {
            let mut insert = transaction.prepare(
                "INSERT INTO songs (
                    number, package_id, title, artist, language, kind, file, duration_ms,
                    lyric_encoding, default_transpose, melody_channel, suitability, content_hash,
                    lyric_preview, sort_key, sort_artist, initial, tags, loudness_lufs, fixes,
                    lyrics_hidden
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16,
                           ?17, ?18, ?19, ?20, ?21)",
            )?;
            let mut insert_tag = transaction
                .prepare("INSERT OR IGNORE INTO song_tags (song_id, tag) VALUES (?1, ?2)")?;
            for song in songs {
                // Through `Tag`, as `install` reads a manifest: this arrived over the network.
                let tags = km_kmpkg::tag::parse_list(&song.tags.join(","));
                insert.execute(params![
                    song.number.number(),
                    &song.package_id,
                    &song.title,
                    &song.artist,
                    &song.language,
                    song.kind.as_str(),
                    &song.file,
                    song.duration_ms,
                    &song.lyric_encoding,
                    song.default_transpose,
                    song.melody_channel,
                    song.suitability,
                    &song.content_hash,
                    store_preview(&song.lyric_preview),
                    km_song::text::fold(&song.title),
                    km_song::text::fold(song.artist.as_deref().unwrap_or_default()),
                    km_song::text::initial(&song.title).map(|first| first.to_string()),
                    km_kmpkg::tag::join(&tags),
                    song.loudness_lufs,
                    store_fixes(&song.fixes),
                    song.lyrics_hidden,
                ])?;
                if !tags.is_empty() {
                    let song_id = transaction.last_insert_rowid();
                    for tag in &tags {
                        insert_tag.execute(params![song_id, tag.as_str()])?;
                    }
                }
            }
        }
        transaction.commit()?;
        Ok(())
    }

    /// Replaces everything this catalog holds with the copy gathered in `incoming`, and records
    /// which catalog and version it is a copy of.
    ///
    /// **One transaction**: a search on another thread sees the old copy or the new one. The
    /// `catalog_version` becomes the source's, so whatever compares versions sees the change.
    ///
    /// `incoming` is attached for the length of the swap and detached after it, whatever happened;
    /// the caller removes the file.
    pub fn replace_with_copy(
        &mut self,
        incoming: &Path,
        copy: &CopyOf,
    ) -> Result<(), LibraryError> {
        let path = incoming
            .to_str()
            .ok_or_else(|| LibraryError::BadPath(incoming.display().to_string()))?;
        self.conn
            .execute("ATTACH DATABASE ?1 AS incoming", params![path])?;
        let swapped = self.swap_in_attached(copy);
        let detached = self.conn.execute("DETACH DATABASE incoming", []);
        swapped?;
        detached?;
        Ok(())
    }

    fn swap_in_attached(&mut self, copy: &CopyOf) -> Result<(), LibraryError> {
        let transaction = self.conn.transaction()?;
        // Songs first, though deleting the packages would cascade to them: said outright, so the
        // FTS triggers' part in it is not a question about foreign-key actions.
        transaction.execute("DELETE FROM songs", [])?;
        transaction.execute("DELETE FROM packages", [])?;
        transaction.execute(
            &format!(
                "INSERT INTO packages ({PACKAGE_COPY_COLUMNS})
                 SELECT {PACKAGE_COPY_COLUMNS} FROM incoming.packages"
            ),
            [],
        )?;
        transaction.execute(
            &format!(
                "INSERT INTO songs ({SONG_COPY_COLUMNS})
                 SELECT {SONG_COPY_COLUMNS} FROM incoming.songs"
            ),
            [],
        )?;
        transaction.execute(
            "INSERT INTO song_tags (song_id, tag) SELECT song_id, tag FROM incoming.song_tags",
            [],
        )?;
        for (key, value) in [
            ("catalog_version", copy.version.to_string()),
            (KEY_COPY_OF, copy.source.clone()),
        ] {
            transaction.execute(
                "INSERT INTO meta (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }
}
