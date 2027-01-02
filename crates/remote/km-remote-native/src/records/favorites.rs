use km_remote_flows::{favorites, keeping, sharing};

use super::{Said, count};

/// A folder, and whether it holds a song.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FolderChoice {
    /// The folder.
    pub id: i64,
    /// Its name.
    pub name: String,
    /// Whether the song is in it.
    pub holds: bool,
    /// How many songs it holds.
    pub songs: i32,
}

/// Every folder, for filing one song.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FolderPicker {
    /// The song's title, or its number where this device's list does not hold it.
    pub title: String,
    /// Its artist.
    pub artist: Option<String>,
    /// Whether any folder holds it, which is what its star shows.
    pub starred: bool,
    /// The folders.
    pub folders: Vec<FolderChoice>,
}

impl From<favorites::FolderPicker> for FolderPicker {
    fn from(picker: favorites::FolderPicker) -> Self {
        Self {
            starred: picker.starred(),
            title: picker.title,
            artist: picker.artist,
            folders: picker
                .folders
                .into_iter()
                .map(|choice| FolderChoice {
                    id: choice.folder.id,
                    name: choice.folder.name,
                    holds: choice.holds,
                    songs: count(choice.folder.songs),
                })
                .collect(),
        }
    }
}

/// What filing a song answers with.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FilingAnswer {
    /// The folders as they are now.
    pub picker: FolderPicker,
    /// Whether something changed. The picker stays open where nothing did.
    pub done: bool,
    /// What came of it.
    pub said: Said,
}

impl From<favorites::FilingAnswer> for FilingAnswer {
    fn from(answer: favorites::FilingAnswer) -> Self {
        let (done, said) = match answer.outcome {
            favorites::Filing::Done { said, .. } => (true, said),
            favorites::Filing::Refused { said } => (false, said),
        };
        Self {
            picker: answer.picker.into(),
            done,
            said: said.into(),
        }
    }
}

/// What a change to a folder, or to what is in it, answers with.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FolderAnswer {
    /// Whether it happened.
    pub done: bool,
    /// What came of it.
    pub said: Said,
}

impl From<favorites::FolderAnswer> for FolderAnswer {
    fn from(answer: favorites::FolderAnswer) -> Self {
        Self {
            done: answer.done,
            said: answer.said.into(),
        }
    }
}

/// A folder's code as a picture, for another phone's camera.
///
/// Draw it with a margin of four light modules on every side, dark on light in the dark theme too.
/// A reader needs both.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CodePicture {
    /// How many modules one side has.
    pub side: i32,
    /// Row by row from the top left: 1 for a dark module, and 0 for a light one.
    pub modules: Vec<u8>,
}

/// A folder's code.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum FolderCode {
    /// There is one.
    Ready {
        /// The digits, for a phone that cannot scan.
        code: String,
        /// The picture, or `None` where the folder is too large for one. The digits still work.
        picture: Option<CodePicture>,
        /// How many songs it carries, as a sentence.
        count: String,
    },
    /// There is none.
    Refused {
        /// Why.
        why: String,
    },
}

impl FolderCode {
    pub(crate) fn of(code: sharing::FolderCode, count: String) -> Self {
        match code {
            sharing::FolderCode::Ready { code, picture } => Self::Ready {
                code,
                count,
                picture: picture.map(|picture| CodePicture {
                    side: i32::try_from(picture.side).unwrap_or(0),
                    modules: picture.dark.into_iter().map(u8::from).collect(),
                }),
            },
            sharing::FolderCode::Refused { why } => Self::Refused { why },
        }
    }
}

/// What a scanned or typed code holds. Nothing is written yet.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum CodeReading {
    /// A folder.
    Folder {
        /// The name it had on the phone that made the code, where the code carries one.
        name: Option<String>,
        /// How many songs, as a sentence.
        count: String,
        /// A sentence where that name is another than the name of the folder it goes into.
        mismatch: Option<String>,
    },
    /// Not a folder's code.
    Refused {
        /// Why.
        why: String,
    },
}

impl From<sharing::CodeReading> for CodeReading {
    fn from(reading: sharing::CodeReading) -> Self {
        match reading {
            sharing::CodeReading::Folder {
                name,
                count,
                mismatch,
            } => Self::Folder {
                name,
                count,
                mismatch,
            },
            sharing::CodeReading::Refused { why } => Self::Refused { why },
        }
    }
}

/// What adding the songs of a code came to.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum MergeAnswer {
    /// The songs are in the folder.
    Merged {
        /// How many were added, and how many were there already.
        outcome: String,
        /// How many this device's list does not hold, where there are any.
        left_out: Option<String>,
    },
    /// Not a folder's code, so nothing was written.
    Refused {
        /// Why.
        why: String,
    },
}

impl From<sharing::MergeAnswer> for MergeAnswer {
    fn from(answer: sharing::MergeAnswer) -> Self {
        match answer {
            sharing::MergeAnswer::Merged { outcome, left_out } => {
                Self::Merged { outcome, left_out }
            }
            sharing::MergeAnswer::Refused { why } => Self::Refused { why },
        }
    }
}

/// What a backup file would hold now.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BackupContents {
    /// Whether there is anything to save.
    pub any: bool,
    /// How many songs in how many folders, as a sentence.
    pub holds: String,
}

impl From<keeping::BackupContents> for BackupContents {
    fn from(contents: keeping::BackupContents) -> Self {
        Self {
            any: contents.any,
            holds: contents.holds,
        }
    }
}

/// The favorites as a file, which the app hands to the platform's own way of saving one.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BackupFile {
    /// The file's name, with the day in it.
    pub name: String,
    /// The file's text, which is JSON in UTF-8.
    pub text: String,
}

impl From<keeping::BackupFile> for BackupFile {
    fn from(file: keeping::BackupFile) -> Self {
        Self {
            name: file.name,
            text: file.text,
        }
    }
}

/// What reading a backup file came to. Every sentence is drawn on a line of its own.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum RestoreAnswer {
    /// It was read.
    Restored {
        /// How many songs were added.
        added: String,
        /// How many the file holds, how many were there already, and which folders were made.
        detail: String,
        /// How many songs this device's list does not hold.
        left_out: Option<String>,
        /// Which ones, and what would bring them back.
        unplaced: Vec<String>,
        /// How many lines are no song number.
        unreadable: Option<String>,
        /// That a newer version wrote the file, and this one read what it could.
        format_note: Option<String>,
    },
    /// It is no file that this can read, and nothing was written.
    Refused {
        /// Why.
        why: String,
    },
}

impl From<keeping::RestoreAnswer> for RestoreAnswer {
    fn from(answer: keeping::RestoreAnswer) -> Self {
        match answer {
            keeping::RestoreAnswer::Restored(report) => Self::Restored {
                added: report.added,
                detail: report.detail,
                left_out: report.left_out,
                unplaced: report.unplaced,
                unreadable: report.unreadable,
                format_note: report.format_note,
            },
            keeping::RestoreAnswer::Refused { why } => Self::Refused { why },
        }
    }
}
