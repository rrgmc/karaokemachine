//! Filing songs in folders.
//!
//! The collection is this device's own, so nothing here asks a machine or needs a level. The
//! machine's own remote keeps no collection, and every step then answers with the refusal that says
//! so.

use std::collections::HashSet;
use std::sync::Arc;

use km_songcode::SongCode;
use sm_locale::Locale;

use crate::Flows;
use crate::machine::{Favorites, FolderRow, NO_FAVORITES, RemoteError};
use crate::said::{Said, message_for, say};
use crate::words;

/// A folder, and whether the song is in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderChoice {
    /// The folder.
    pub folder: FolderRow,
    /// Whether it holds the song.
    pub holds: bool,
}

/// Every folder, for filing one song.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderPicker {
    /// Which song.
    pub number: SongCode,
    /// What it is called, or its number where the catalog does not hold it.
    pub title: String,
    /// Its artist, for telling two songs of one name apart.
    pub artist: Option<String>,
    /// The folders.
    pub folders: Vec<FolderChoice>,
}

impl FolderPicker {
    /// Whether the song is in any folder, which is what its star shows.
    #[must_use]
    pub fn starred(&self) -> bool {
        self.folders.iter().any(|choice| choice.holds)
    }
}

/// What filing a song answers with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilingAnswer {
    /// The folders as they now stand, read again.
    pub picker: FolderPicker,
    /// What came of it.
    pub outcome: Filing,
}

/// What came of filing a song.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filing {
    /// The song is in the folder now, or out of it.
    Done {
        /// Whether it went in.
        added: bool,
        /// The sentence, with the folder's name.
        said: Said,
    },
    /// Nothing changed.
    Refused {
        /// Why. An interface shows it in the picker, which stays open.
        said: Said,
    },
}

/// What a change to a folder, or to what is in it, answers with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderAnswer {
    /// Whether it happened.
    pub done: bool,
    /// The sentence either way.
    pub said: Said,
}

impl FolderAnswer {
    fn of(result: Result<Said, RemoteError>, locale: Locale) -> Self {
        Self {
            done: result.is_ok(),
            said: result.unwrap_or_else(|error| message_for(&error, locale)),
        }
    }
}

/// The question before a song leaves the folder it is listed in.
#[must_use]
pub fn unfavorite_question(title: &str, locale: Locale) -> String {
    words::messages(locale)
        .msg_with("song-unfavorite-confirm", &[("title", title.into())])
        .into_owned()
}

/// A sentence with a folder's name in it.
pub(crate) fn in_folder(locale: Locale, key: &str, folder: &str) -> String {
    words::messages(locale)
        .msg_with(key, &[("folder", folder.into())])
        .into_owned()
}

impl Flows {
    /// The collection, or the refusal of a remote that keeps none.
    pub fn collection(&self) -> Result<&Arc<dyn Favorites>, RemoteError> {
        self.favorites
            .as_ref()
            .ok_or_else(|| RemoteError::Unavailable {
                code: NO_FAVORITES.to_owned(),
                message: "this remote has no favorites".to_owned(),
            })
    }

    /// The folders, for filing one song.
    ///
    /// Read from the database every time and never patched in place: two phones can file the same
    /// song at once, and a patched picker would show one of them a state that never existed.
    pub async fn folder_picker(&self, number: SongCode) -> Result<FolderPicker, RemoteError> {
        let favorites = self.collection()?;
        let song = self.songs.song(number).await?;
        let folders = favorites.folders().await?;
        let inside: HashSet<i64> = favorites
            .folders_for_song(number)
            .await?
            .into_iter()
            .collect();
        let (title, artist) = match song {
            Some(song) => (song.title, song.artist),
            None => (format!("#{number}"), None),
        };
        Ok(FolderPicker {
            number,
            title,
            artist,
            folders: folders
                .into_iter()
                .map(|folder| FolderChoice {
                    holds: inside.contains(&folder.id),
                    folder,
                })
                .collect(),
        })
    }

    /// Files a song in a folder, or takes it back out.
    pub async fn toggle_favorite(
        &self,
        folder: i64,
        number: SongCode,
        locale: Locale,
    ) -> Result<FilingAnswer, RemoteError> {
        let result = self.toggle(folder, number).await;
        self.filing_answer(number, result, locale).await
    }

    async fn toggle(
        &self,
        folder: i64,
        number: SongCode,
    ) -> Result<(FolderRow, bool), RemoteError> {
        let favorites = self.collection()?;
        let row = favorites
            .folder(folder)
            .await?
            .ok_or(RemoteError::NotFound)?;
        let added = favorites.toggle(folder, number).await?;
        Ok((row, added))
    }

    /// Makes a folder and files a song in it at once.
    ///
    /// The first folder has to be makeable at the moment somebody wants one, or it never gets made.
    /// A name that is taken files the song in the folder that has it.
    pub async fn file_in_new_folder(
        &self,
        typed: &str,
        number: SongCode,
        locale: Locale,
    ) -> Result<FilingAnswer, RemoteError> {
        let name = typed.trim();
        if name.is_empty() {
            return Ok(FilingAnswer {
                picker: self.folder_picker(number).await?,
                outcome: Filing::Refused {
                    said: Said::warn(say(locale, "folder-needs-name")),
                },
            });
        }
        let result = self.file_in(name, number).await;
        self.filing_answer(number, result, locale).await
    }

    async fn file_in(
        &self,
        name: &str,
        number: SongCode,
    ) -> Result<(FolderRow, bool), RemoteError> {
        let favorites = self.collection()?;
        let (folder, _) = favorites.ensure_folder(name).await?;
        // Added and never toggled. The folder may be an old one that holds the song already, and a
        // toggle would take it out.
        favorites.add_songs(folder.id, &[number]).await?;
        Ok((folder, true))
    }

    /// The answer once a song was filed or was not.
    async fn filing_answer(
        &self,
        number: SongCode,
        result: Result<(FolderRow, bool), RemoteError>,
        locale: Locale,
    ) -> Result<FilingAnswer, RemoteError> {
        Ok(FilingAnswer {
            picker: self.folder_picker(number).await?,
            outcome: match result {
                Ok((folder, true)) => Filing::Done {
                    added: true,
                    said: Said::good(in_folder(locale, "favorite-added", &folder.name)),
                },
                Ok((folder, false)) => Filing::Done {
                    added: false,
                    said: Said::info(in_folder(locale, "favorite-removed", &folder.name)),
                },
                Err(error) => Filing::Refused {
                    said: message_for(&error, locale),
                },
            },
        })
    }

    /// Makes a folder. A name that is taken changes nothing and is no failure.
    pub async fn make_folder(&self, typed: &str, locale: Locale) -> FolderAnswer {
        let name = typed.trim();
        if name.is_empty() {
            return FolderAnswer {
                done: false,
                said: Said::warn(say(locale, "folder-needs-name")),
            };
        }
        let made = match self.collection() {
            Ok(favorites) => favorites.ensure_folder(name).await,
            Err(refused) => Err(refused),
        };
        let said =
            made.map(|(folder, _)| Said::good(in_folder(locale, "folder-made", &folder.name)));
        FolderAnswer::of(said, locale)
    }

    /// Renames a folder.
    pub async fn rename_folder(&self, folder: i64, typed: &str, locale: Locale) -> FolderAnswer {
        let name = typed.trim();
        let renamed = match self.collection() {
            Ok(favorites) => favorites.rename_folder(folder, name).await,
            Err(refused) => Err(refused),
        };
        let said = renamed.map(|()| Said::good(in_folder(locale, "folder-renamed", name)));
        FolderAnswer::of(said, locale)
    }

    /// Deletes a folder and what is filed in it. The songs stay in the catalog.
    pub async fn delete_folder(&self, folder: i64, locale: Locale) -> FolderAnswer {
        let deleted = match self.collection() {
            Ok(favorites) => favorites.delete_folder(folder).await,
            Err(refused) => Err(refused),
        };
        let said = deleted.map(|()| Said::good(say(locale, "folder-deleted")));
        FolderAnswer::of(said, locale)
    }

    /// Takes a song out of the folder it is listed in. See [`unfavorite_question`].
    pub async fn unfavorite(&self, folder: i64, number: SongCode, locale: Locale) -> FolderAnswer {
        let removed = match self.collection() {
            Ok(favorites) => favorites.remove(folder, number).await,
            Err(refused) => Err(refused),
        };
        let said = removed.map(|()| Said::info(say(locale, "favorite-removed-short")));
        FolderAnswer::of(said, locale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::said::Tone;
    use crate::testing::{FakeFavorites, FakeMachine, FakeSongs, Stage, song};

    const ONE: SongCode = SongCode::new(1001);
    const EN: Locale = Locale::English;

    fn stage(favorites: FakeFavorites) -> Stage {
        let songs = FakeSongs::holding(vec![song(1001, "Garota de Ipanema", Some("Tom Jobim"))]);
        Stage::new(FakeMachine::default(), songs).favorites(favorites)
    }

    #[tokio::test]
    async fn a_song_goes_in_and_out_of_a_folder() {
        let favorites = FakeFavorites::default();
        let folder = favorites.file("Bossa", &[]);
        let stage = stage(favorites);
        let picker = stage.flows.folder_picker(ONE).await.expect("the picker");
        assert_eq!(picker.title, "Garota de Ipanema");
        assert!(!picker.starred());

        for added in [true, false] {
            let answer = stage.flows.toggle_favorite(folder, ONE, EN).await;
            let answer = answer.expect("filed");
            assert_eq!(answer.picker.starred(), added);
            let Filing::Done {
                added: went_in,
                said,
            } = answer.outcome
            else {
                panic!("{:?}", answer.outcome);
            };
            assert_eq!(went_in, added);
            assert!(said.text.contains("Bossa"), "{}", said.text);
        }
    }

    #[tokio::test]
    async fn a_folder_that_is_gone_leaves_the_picker_open_with_the_reason() {
        let stage = stage(FakeFavorites::default());
        let answer = stage.flows.toggle_favorite(9, ONE, EN).await;
        let outcome = answer.expect("the picker").outcome;
        let Filing::Refused { said } = outcome else {
            panic!("{outcome:?}");
        };
        assert_eq!(said, message_for(&RemoteError::NotFound, EN));
    }

    #[tokio::test]
    async fn a_new_folder_takes_the_song_with_it() {
        let favorites = FakeFavorites::default();
        favorites.file("Bossa", &[1001]);
        let stage = stage(favorites);
        let answer = stage.flows.file_in_new_folder(" Samba ", ONE, EN).await;
        let picker = answer.expect("filed").picker;
        assert_eq!(picker.folders.len(), 2);
        assert!(picker.folders[1].holds);
        assert_eq!(picker.folders[1].folder.name, "Samba");

        // The name of a folder that holds the song already keeps the song in it.
        let answer = stage.flows.file_in_new_folder("Bossa", ONE, EN).await;
        let picker = answer.expect("filed").picker;
        assert_eq!(picker.folders.len(), 2);
        assert!(picker.folders[0].holds);

        let answer = stage.flows.file_in_new_folder("  ", ONE, EN).await;
        let outcome = answer.expect("the picker").outcome;
        assert!(matches!(outcome, Filing::Refused { .. }));
    }

    #[tokio::test]
    async fn folders_are_made_renamed_and_deleted() {
        let stage = stage(FakeFavorites::default());
        let flows = &stage.flows;
        assert_eq!(flows.make_folder("", EN).await.said.tone, Tone::Warn);
        assert!(flows.make_folder("Bossa", EN).await.done);
        assert!(flows.make_folder("Samba", EN).await.done);
        let answer = flows.rename_folder(1, "Samba", EN).await;
        assert!(!answer.done);
        assert_eq!(
            answer.said.text,
            "There is already a folder with that name."
        );
        assert!(flows.rename_folder(1, " Choro ", EN).await.done);
        assert!(flows.delete_folder(2, EN).await.done);
        let picker = flows.folder_picker(ONE).await.expect("the picker");
        assert_eq!(picker.folders[0].folder.name, "Choro");
    }

    #[tokio::test]
    async fn a_song_leaves_the_folder_it_is_listed_in() {
        let favorites = FakeFavorites::default();
        let folder = favorites.file("Bossa", &[1001]);
        let stage = stage(favorites);
        assert!(stage.flows.unfavorite(folder, ONE, EN).await.done);
        let picker = stage.flows.folder_picker(ONE).await.expect("the picker");
        assert!(!picker.starred());
    }

    #[tokio::test]
    async fn the_machines_own_remote_says_that_it_keeps_no_favorites() {
        let stage = Stage::with(FakeMachine::default());
        assert!(stage.flows.folder_picker(ONE).await.is_err());
        let answer = stage.flows.make_folder("Bossa", EN).await;
        assert!(!answer.done);
        assert_eq!(answer.said.tone, Tone::Warn);
    }
}
