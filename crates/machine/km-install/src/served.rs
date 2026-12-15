//! The catalog a host serves: every catalog route's answer, for the machine and the library alike.
//!
//! **One implementation behind two hosts.** The machine and `km-library` answer
//! `GET /api/v1/songs`, the package routes and the rest of the catalog surface with the same DTOs.
//! Those routes reach the catalog through [`km_api::Catalog`], and this is the one implementation
//! of that trait: a host that holds an [`Installer`] and can say where it writes packages gets the
//! whole of it. See `The library still answers every search itself` in
//! `docs/decisions/library.md`.
//!
//! What stays the host's is what [`Host`] already asks, plus [`CatalogHost::packages_write_dir`].
//! [`CatalogHost::refuse`] lets a host turn changes away, which a machine on a library does.
//! Nothing here plays a song: [`HostCatalog::load`] reads a song's words, never its sound.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use km_api::machine::{CatalogError, PackageProblem, Refusal, RescanReport};
use km_catalog::search::SearchQuery;
use km_catalog::{CatalogSong, InstallReport, InstalledPackage};
use km_song::{ParseOptions, Song};
use km_songcode::SongCode;

use crate::{Host, Installer, library_failed};

/// A host that serves its catalog over the routes.
pub trait CatalogHost: Host + Send + Sync + 'static {
    /// The installer holding this host's catalog.
    fn installer(&self) -> &Installer;

    /// The folder a package sent to this host is copied into.
    ///
    /// The machine's write folder, which on Android is the external one; the library's own
    /// packages folder.
    fn packages_write_dir(&self) -> PathBuf;

    /// Why this host will not make `change` to its catalog now, or `None` when it will.
    ///
    /// **`None` unless a host says otherwise**, which is what the library and a machine on its own
    /// folders answer. A machine that takes its songs from a library refuses every change, because
    /// the library owns that catalog, its packages and its banks. Asked before anything is copied,
    /// installed, removed or renumbered.
    fn refuse(&self, change: Change) -> Option<Refusal> {
        let _ = change;
        None
    }

    /// A song's row and the package holding it, opened, for a route that reads the song itself.
    ///
    /// **The installer's package on disk unless a host says otherwise.** A machine that takes its
    /// songs from a library has no file for the package, and answers with the library's package
    /// read through its cache.
    ///
    /// # Errors
    ///
    /// As [`Installer::package_for`], and whatever a host's own source refuses with.
    fn song_package(
        &self,
        number: SongCode,
    ) -> Result<Option<(CatalogSong, Arc<km_kmpkg::Package>)>, CatalogError>
    where
        Self: Sized,
    {
        self.installer().package_for(self, number)
    }
}

/// A change to a host's catalog, for [`CatalogHost::refuse`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// Installing a package, from where it is or copied in first.
    Install,
    /// Uninstalling a package, or deleting a refused package's file.
    Remove,
    /// Reading the packages folders again.
    Rescan,
    /// Moving a package to another bank.
    MoveBank,
}

/// [`km_api::Catalog`] over a [`CatalogHost`].
///
/// Cheap to clone: it holds the host by `Arc`.
pub struct HostCatalog<H>(Arc<H>);

impl<H> Clone for HostCatalog<H> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<H> std::fmt::Debug for HostCatalog<H> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HostCatalog")
            .finish_non_exhaustive()
    }
}

impl<H: CatalogHost> HostCatalog<H> {
    /// The catalog of `host`.
    pub fn new(host: Arc<H>) -> Self {
        Self(host)
    }

    /// The host behind it.
    pub fn host(&self) -> &Arc<H> {
        &self.0
    }

    fn installer(&self) -> &Installer {
        self.0.installer()
    }

    /// [`CatalogHost::refuse`], as the catalog's 409.
    fn allowed(&self, change: Change) -> Result<(), CatalogError> {
        self.0
            .refuse(change)
            .map_or(Ok(()), |refusal| Err(CatalogError::Unavailable(refusal)))
    }
}

/// Says so when a MIDI file did not read to the end.
///
/// Shared because both a song played and a song's words read for a page parse the same file, and
/// a damaged one should be reported the same way whichever got there first.
pub fn warn_if_damaged(identity: &str, song: &Song) {
    if song.repaired_text_events > 0 {
        tracing::info!(
            song = %identity,
            repaired = song.repaired_text_events,
            "the file had lyric events with a damaged length; repaired, so its words read to the end"
        );
    }
    if song.truncated_tracks.is_empty() && song.missing_tracks == 0 {
        return;
    }
    tracing::warn!(
        song = %identity,
        truncated = ?song.truncated_tracks,
        missing = song.missing_tracks,
        repaired = song.repaired_notes,
        "the file did not read to the end; everything past the damage is lost"
    );
}

/// The size of a file the catalog names, if it is there to measure.
fn bytes_of(path: &str) -> Option<u64> {
    std::fs::metadata(path).ok().map(|meta| meta.len())
}

impl<H: CatalogHost> km_api::Catalog for HostCatalog<H> {
    fn search(&self, query: &SearchQuery) -> Result<Vec<CatalogSong>, CatalogError> {
        self.installer()
            .lock_library()
            .search(query)
            .map_err(library_failed)
    }

    fn song(&self, number: SongCode) -> Result<Option<CatalogSong>, CatalogError> {
        self.installer()
            .lock_library()
            .song(number)
            .map_err(library_failed)
    }

    fn song_in_package(
        &self,
        package_id: &str,
        content_hash: &str,
    ) -> Result<Option<CatalogSong>, CatalogError> {
        self.installer()
            .lock_library()
            .song_in_package(package_id, content_hash)
            .map_err(library_failed)
    }

    fn song_by_content(&self, content_hash: &str) -> Result<Option<CatalogSong>, CatalogError> {
        self.installer()
            .lock_library()
            .song_by_content(content_hash)
            .map_err(library_failed)
    }

    fn has_package(&self, package_id: &str) -> Result<bool, CatalogError> {
        self.installer()
            .lock_library()
            .has_package(package_id)
            .map_err(library_failed)
    }

    /// A song's words, for the lyrics route.
    ///
    /// **The kind is checked before anything is opened**: opening a video decoder in order to
    /// answer "there are no lyrics" would read a file for nothing. A video and an MP3+G song have
    /// no lyric timeline — their words are pixels in their own picture — and a song whose words are
    /// turned off reports none, because a client that fetched them would draw what the television
    /// is refusing to.
    fn load(&self, number: SongCode) -> Result<Option<Arc<Song>>, CatalogError> {
        let Some(row) = self
            .installer()
            .lock_library()
            .song(number)
            .map_err(library_failed)?
        else {
            return Ok(None);
        };
        if row.lyrics_hidden {
            return Ok(None);
        }
        if !row.kind.carries_timeline() && !row.kind.is_midi() {
            return Ok(None);
        }
        let Some((row, package)) = self.0.song_package(number)? else {
            return Ok(None);
        };
        // **The slot, not the whole number.** A package stores its songs under the numbers *it*
        // gave them; the bank is what the host added on the way into the catalog.
        let slot = u32::from(number.slot());
        if row.kind.carries_timeline() {
            // An UltraStar or LRC song's timeline, read out of its package without its audio.
            let timeline = package
                .lyric_timeline(slot)
                .map_err(|error| CatalogError::Failed(format!("song {number}: {error}")))?;
            return Ok(Some(Arc::new(km_song::recording::song_from_timeline(
                timeline,
            ))));
        }
        let bytes = package
            .read_song(slot)
            .map_err(|error| CatalogError::Failed(error.to_string()))?;
        // The encoding stored with the song overrides detection: a curator who fixed one should not
        // have it re-guessed on every read.
        let options = match &row.lyric_encoding {
            Some(encoding) => ParseOptions::with_encoding(encoding.clone()),
            None => ParseOptions::default(),
        };
        let song = Song::parse(&bytes, &options)
            .map_err(|error| CatalogError::Failed(format!("song {number}: {error}")))?;
        warn_if_damaged(&number.to_string(), &song);
        Ok(Some(Arc::new(song)))
    }

    fn packages(&self) -> Result<Vec<InstalledPackage>, CatalogError> {
        self.installer()
            .lock_library()
            .packages()
            .map_err(library_failed)
    }

    fn package_problems(&self) -> Vec<PackageProblem> {
        self.installer().problems()
    }

    fn why_problem_not_removable(&self, problem: &PackageProblem) -> Option<String> {
        // The same predicate `why_not_removable` asks, and deliberately not a second rule that
        // happens to agree: a refused package sits in the very folders an installed one does.
        self.0.why_not_removable(Path::new(&problem.path))
    }

    fn problem_bytes(&self, problem: &PackageProblem) -> Option<u64> {
        bytes_of(&problem.path)
    }

    fn delete_problem_file(&self, id: &str) -> Result<(), CatalogError> {
        self.allowed(Change::Remove)?;
        self.installer().delete_problem_file(self.0.as_ref(), id)
    }

    fn install(&self, path: &Path) -> Result<InstallReport, CatalogError> {
        // **Nothing is written down but the bank.** The folders say what is installed, and a scan
        // at every pass is what brings a package back.
        self.allowed(Change::Install)?;
        self.installer().install(self.0.as_ref(), path)
    }

    fn install_copied(&self, path: &Path) -> Result<InstallReport, CatalogError> {
        // Before the copy, so a host that refuses puts nothing in its folder.
        self.allowed(Change::Install)?;
        // **One copy policy for every route in**: the manifest names the file, the same id replaces
        // it, `.part` then rename. See [`crate::place`].
        let host: &dyn Host = self.0.as_ref();
        let (destination, _id) = crate::adopt(host, &self.0.packages_write_dir(), path)
            .map_err(CatalogError::Rejected)?;
        self.install(&destination)
    }

    fn rescan(&self) -> Result<RescanReport, CatalogError> {
        // Infallible in itself: a folder that cannot be read is a warning and an empty scan, not a
        // failed request. The `Result` is the trait's, for a double that wants to refuse.
        // A host that refuses has no folders to read, and answers with an empty pass.
        if self.0.refuse(Change::Rescan).is_some() {
            return Ok(RescanReport::default());
        }
        Ok(self.installer().rescan(self.0.as_ref()))
    }

    fn uninstall(&self, package_id: &str) -> Result<usize, CatalogError> {
        // **The file goes first**, then the rows, then the bank. See `Installer::uninstall`.
        self.allowed(Change::Remove)?;
        self.installer().uninstall(self.0.as_ref(), package_id)
    }

    fn why_not_removable(&self, package: &InstalledPackage) -> Option<String> {
        self.0.why_not_removable(Path::new(&package.path))
    }

    fn package_bytes(&self, package: &InstalledPackage) -> Option<u64> {
        bytes_of(&package.path)
    }

    /// Moves a package to another block of a thousand, refused while [`Host::busy`].
    fn set_package_bank(&self, package_id: &str, bank: u16) -> Result<usize, CatalogError> {
        self.allowed(Change::MoveBank)?;
        self.installer()
            .set_package_bank(self.0.as_ref(), package_id, bank)
    }

    fn song_count(&self) -> Result<usize, CatalogError> {
        self.installer()
            .lock_library()
            .song_count()
            .map_err(library_failed)
    }

    fn export(
        &self,
        after: Option<SongCode>,
        limit: usize,
    ) -> Result<Vec<CatalogSong>, CatalogError> {
        self.installer()
            .lock_library()
            .export_after(after, limit)
            .map_err(library_failed)
    }

    fn catalog_version(&self) -> Result<u64, CatalogError> {
        self.installer()
            .lock_library()
            .catalog_version()
            .map_err(library_failed)
    }

    fn artists(
        &self,
        contains: Option<&str>,
        hidden: &[String],
    ) -> Result<Vec<(String, usize)>, CatalogError> {
        self.installer()
            .lock_library()
            .artists(contains, hidden)
            .map_err(library_failed)
    }

    fn languages(&self, hidden: &[String]) -> Result<Vec<(String, usize)>, CatalogError> {
        self.installer()
            .lock_library()
            .languages(hidden)
            .map_err(library_failed)
    }

    fn tags(&self, hidden: &[String]) -> Result<Vec<(String, usize)>, CatalogError> {
        self.installer()
            .lock_library()
            .tags(hidden)
            .map_err(library_failed)
    }

    fn letters(&self, hidden: &[String]) -> Result<Vec<(char, usize)>, CatalogError> {
        self.installer()
            .lock_library()
            .letters(hidden)
            .map_err(library_failed)
    }
}
