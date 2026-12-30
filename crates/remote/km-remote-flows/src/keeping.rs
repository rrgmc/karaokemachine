//! Keeping the favorites in a file, and reading one back.
//!
//! The file itself is [`crate::backup`]'s.

use sm_locale::{Catalog, Locale};

use crate::Flows;
use crate::backup::{self, BackupError};
use crate::machine::{Miss, RemoteError, Resolution, SongRef};
use crate::said::say;
use crate::sentences::{song_count, unplaced_lines};
use crate::sharing::{added_line, already_line, counted, left_out_line};
use crate::words;

/// The most bytes a restore will read.
///
/// Generous on purpose: an eleven-hundred-song file — past the point one folder fits in any QR
/// code — is under a hundred kilobytes, so this is two orders of magnitude of room and still small
/// enough that a file picked by mistake fails fast.
pub const MAX_DOCUMENT: usize = 2 << 20;

/// What a backup file would hold now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupContents {
    /// Whether there is anything to write.
    pub any: bool,
    /// How many songs, in how many folders, as a sentence.
    pub holds: String,
}

/// A backup file, ready to be saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupFile {
    /// The file's name, with the day in it.
    pub name: String,
    /// The file's text, which is JSON.
    pub text: String,
}

/// What reading a backup file back came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoreAnswer {
    /// It was read.
    Restored(Restored),
    /// It is not a file this can read, and nothing was written.
    Refused {
        /// Why.
        why: String,
    },
}

/// The report after a file was read back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Restored {
    /// `142 songs added`.
    pub added: String,
    /// `168 read from 4 folders, 26 already here, 1 folder created`.
    pub detail: String,
    /// How many songs this device's catalog cannot show, dropped before the write.
    pub left_out: Option<String>,
    /// Which of those were left out, and what would fix each: one line per remedy.
    pub unplaced: Vec<String>,
    /// How many lines in the file were not song numbers at all.
    pub unreadable: Option<String>,
    /// That a newer version wrote the file, and this one read what it could. Reported and never
    /// enforced: a file refused by an older build is a recovery that did not happen.
    pub format_note: Option<String>,
}

/// `4 folders`.
fn folder_count(words: &Catalog, folders: usize) -> String {
    counted(words, "count-folders", "count", folders)
}

/// One song as the file holds it.
///
/// **A song the catalog cannot name is still written, code alone.** Export preserves and import
/// filters, and the asymmetry is deliberate: dropping it here would lose it for good.
///
/// **The identity is written even then, from what the favorite itself holds.** That is the case this
/// file most needs to carry: a favorite of a package that is not installed today has no title to
/// write, and its hash is the only thing that will ever find it again. The catalog's answer is
/// preferred where there is one, because it is the fresher of the two.
fn written(resolution: &Resolution) -> backup::SongDoc {
    let asked = &resolution.asked;
    let found = resolution.song();
    backup::SongDoc {
        code: asked.code.to_string(),
        title: found.map(|song| song.title.clone()),
        artist: found.and_then(|song| song.artist.clone()),
        package_id: found
            .map(|song| song.package_id.clone())
            .or_else(|| asked.package_id.clone()),
        content_hash: found
            .and_then(|song| song.content_hash.clone())
            .or_else(|| asked.content_hash.clone()),
    }
}

impl Flows {
    /// What a backup file would hold now.
    ///
    /// Counted over what the *file* will hold, so an empty folder is in neither number: a page
    /// promising four folders that writes three is worse than one that says three.
    pub async fn backup_contents(&self, locale: Locale) -> Result<BackupContents, RemoteError> {
        let folders = self.collection()?.folders().await?;
        let carried = folders.iter().filter(|folder| folder.songs > 0);
        let songs: usize = carried.clone().map(|folder| folder.songs).sum();
        let words = words::messages(locale);
        Ok(BackupContents {
            any: songs > 0,
            holds: words
                .msg_with(
                    "backup-save-sub",
                    &[
                        ("songs", song_count(words, songs).into()),
                        ("folders", folder_count(words, carried.count()).into()),
                    ],
                )
                .into_owned(),
        })
    }

    /// The favorites as a file.
    pub async fn write_backup(&self) -> Result<BackupFile, RemoteError> {
        let favorites = self.collection()?;
        let mut carried = Vec::new();
        for folder in favorites.folders().await? {
            let songs = favorites.song_refs(folder.id).await?;
            if songs.is_empty() {
                continue; // an empty folder carries nothing and restores to nothing
            }
            let named = self.songs.resolve(&songs).await?;
            carried.push(backup::FolderDoc {
                name: folder.name,
                songs: named.iter().map(written).collect(),
            });
        }
        let document = backup::Document::of(carried);
        let text = document
            .to_json()
            .map_err(|_| RemoteError::Failed("the file could not be written".to_owned()))?;
        tracing::info!(
            folders = document.folders.len(),
            songs = document.songs(),
            "wrote a favorites backup"
        );
        Ok(BackupFile {
            name: document.filename(),
            text,
        })
    }

    /// Reads a backup file back into the collection.
    ///
    /// It only adds, and reading one twice changes nothing. So it needs no confirmation.
    pub async fn restore_backup(
        &self,
        text: &str,
        locale: Locale,
    ) -> Result<RestoreAnswer, RemoteError> {
        // Before the file is even looked at: a remote with no collection has nothing to restore
        // *into*, and saying so beats reporting what was wrong with a file that could never have
        // landed.
        let favorites = self.collection()?;
        let read = if text.trim().is_empty() {
            Err(BackupError::NoFile)
        } else if text.len() > MAX_DOCUMENT {
            Err(BackupError::TooLarge)
        } else {
            backup::read(text)
        };
        let (document, restorable) = match read {
            Ok(read) => read,
            Err(error) => {
                return Ok(RestoreAnswer::Refused {
                    why: say(locale, error.message_key()),
                });
            }
        };

        let (mut added, mut already, mut unknown, mut created) = (0, 0, 0, 0);
        let mut unplaced: Vec<(SongRef, Miss)> = Vec::new();
        let read: usize = restorable.iter().map(|folder| folder.songs.len()).sum();
        let unreadable: usize = restorable.iter().map(|folder| folder.unreadable).sum();
        // **A folder with nothing readable in it is not created**, which is the export's own rule
        // read backwards: that side leaves an empty folder out of the file and out of the count, so
        // this side must not conjure one. Reachable only from a hand-edited file, with every code
        // in one folder mistyped. Its rows are still counted, in `unreadable` above.
        let carrying: Vec<_> = restorable
            .iter()
            .filter(|folder| !folder.songs.is_empty())
            .collect();
        for folder in &carrying {
            let (target, made) = favorites.ensure_folder(&folder.name).await?;
            created += usize::from(made);
            let placed = self.placed(&folder.songs).await?;
            unknown += folder.songs.len() - placed.keep.len();
            // **Listed, not merely counted.** A count says a number went missing; this says which
            // song and what to do about it — a package that is not installed is something the owner
            // can go and install, and a recording that is not in a package they do have is not. The
            // rows are gathered across every folder and reported once, beside the counts.
            unplaced.extend(placed.missing);
            let new = favorites.add_songs(target.id, &placed.keep).await?;
            added += new;
            already += placed.keep.len() - new;
        }
        tracing::info!(
            folders = restorable.len(),
            created,
            read,
            added,
            unknown,
            unreadable,
            "restored a favorites backup"
        );
        // The report names a sample; this names all of them, because a collection somebody is
        // trying to recover is exactly the case where the rest matters and a phone screen has no
        // room for it.
        if !unplaced.is_empty() {
            let codes = unplaced
                .iter()
                .map(|(asked, _)| asked.code.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            tracing::warn!(
                count = unplaced.len(),
                %codes,
                "favorites this device's song list could not place; left out"
            );
        }

        let words = words::messages(locale);
        let mut detail = vec![
            words
                .msg_with(
                    "backup-read-from",
                    &[
                        ("read", (read as i64).into()),
                        ("folders", folder_count(words, carrying.len()).into()),
                    ],
                )
                .into_owned(),
        ];
        detail.extend(already_line(words, already));
        if created > 0 {
            detail.push(counted(words, "backup-folders-created", "count", created));
        }
        Ok(RestoreAnswer::Restored(Restored {
            added: added_line(words, added),
            detail: detail.join(", "),
            left_out: left_out_line(words, unknown),
            unplaced: unplaced_lines(words, &unplaced),
            unreadable: (unreadable > 0)
                .then(|| counted(words, "backup-unreadable", "count", unreadable)),
            format_note: backup::is_from_the_future(&document)
                .then(|| say(locale, "backup-format-newer")),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeFavorites, FakeMachine, FakeSongs, Stage, song};

    const EN: Locale = Locale::English;

    fn stage(numbers: &[u32], favorites: FakeFavorites) -> Stage {
        let songs = numbers.iter().map(|n| song(*n, "Garota", None)).collect();
        Stage::new(FakeMachine::default(), FakeSongs::holding(songs)).favorites(favorites)
    }

    async fn restore(stage: &Stage, text: &str) -> Restored {
        match stage.flows.restore_backup(text, EN).await.expect("read") {
            RestoreAnswer::Restored(report) => report,
            RestoreAnswer::Refused { why } => panic!("{why}"),
        }
    }

    #[tokio::test]
    async fn a_file_brings_the_favorites_to_another_phone() {
        let favorites = FakeFavorites::default();
        favorites.file("Bossa", &[1001, 1002]);
        favorites.file("Empty", &[]);
        let sender = stage(&[1001, 1002], favorites);
        let contents = sender.flows.backup_contents(EN).await.expect("counted");
        assert!(contents.any);
        assert!(contents.holds.contains("1 folder"), "{}", contents.holds);
        let file = sender.flows.write_backup().await.expect("written");
        assert!(file.name.ends_with(".json"), "{}", file.name);

        // The other phone's catalog holds one of the two.
        let receiver = stage(&[1001], FakeFavorites::default());
        let report = restore(&receiver, &file.text).await;
        assert_eq!(report.added, "1 song added");
        assert_eq!(report.detail, "2 read from 1 folder, 1 folder created");
        assert!(report.left_out.is_some());
        assert_eq!(report.unplaced.len(), 1);
        assert_eq!((report.unreadable, report.format_note), (None, None));

        let again = restore(&receiver, &file.text).await;
        assert_eq!(again.added, "0 songs added");
        assert_eq!(again.detail, "2 read from 1 folder, 1 already here");
    }

    #[tokio::test]
    async fn what_is_no_backup_is_refused_with_a_sentence() {
        let stage = stage(&[], FakeFavorites::default());
        let huge = "x".repeat(MAX_DOCUMENT + 1);
        for text in ["", "  ", "hello", "{}", huge.as_str()] {
            let answer = stage.flows.restore_backup(text, EN).await;
            assert!(matches!(answer, Ok(RestoreAnswer::Refused { .. })));
        }
    }

    #[tokio::test]
    async fn a_remote_with_no_favorites_has_nothing_to_keep() {
        let stage = Stage::with(FakeMachine::default());
        assert!(stage.flows.backup_contents(EN).await.is_err());
        assert!(stage.flows.write_backup().await.is_err());
        assert!(stage.flows.restore_backup("", EN).await.is_err());
    }
}
