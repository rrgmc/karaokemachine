use km_remote_core::sync::{Copying, Outcome};
use km_remote_flows::machine;
use km_remote_flows::said::say;
use km_remote_flows::words::code_key;
use sm_locale::Locale;

use super::{Said, count};
use crate::error::SessionError;

/// The machine in hand, and whether it answers.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Connection {
    /// Whether it answers.
    pub online: bool,
    /// Its address, or `None` while no machine was found or named.
    pub address: Option<String>,
    /// The name its owner gave it.
    pub name: Option<String>,
    /// Why it does not answer, as a sentence. **Wait a moment before you show it**: a phone that
    /// comes back to the front is offline for less than a second.
    pub reason: Option<String>,
    /// Whether it has demo songs.
    pub has_demo: bool,
    /// Whether it serves a song book, at its own address.
    pub has_song_book: bool,
}

impl Connection {
    pub(crate) fn of(connection: machine::Connection, locale: Locale) -> Self {
        Self {
            online: connection.online,
            reason: connection
                .reason
                .filter(|_| !connection.online)
                .and_then(code_key)
                .map(|key| say(locale, key)),
            address: connection.address,
            name: connection.name,
            has_demo: connection.features.demo,
            has_song_book: connection.features.song_book,
        }
    }
}

/// How the copy of the machine's song list stands.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum CopyProgress {
    /// Nothing is being copied.
    Idle,
    /// The machine is asked whether its list changed.
    Asking,
    /// Songs are arriving.
    Songs {
        /// How many so far.
        copied: i32,
        /// How many there are, where the machine said.
        of: Option<i32>,
    },
    /// The copy is complete.
    Done {
        /// How many songs it holds.
        songs: i32,
        /// Whether the list changed, so that a screen reads its rows again.
        changed: bool,
    },
    /// The copy stopped. The songs copied earlier are still there.
    Failed {
        /// Why.
        said: Said,
    },
}

impl CopyProgress {
    pub(crate) fn of(copying: &Copying, locale: Locale) -> Self {
        match copying {
            Copying::Idle => Self::Idle,
            Copying::Asking => Self::Asking,
            Copying::Songs { copied, of } => Self::Songs {
                copied: count(*copied),
                of: of.map(count),
            },
            Copying::Done(Outcome::AlreadyCurrent { songs }) => Self::Done {
                songs: count(*songs),
                changed: false,
            },
            Copying::Done(Outcome::Imported { songs, .. }) => Self::Done {
                songs: count(*songs),
                changed: true,
            },
            Copying::Failed(error) => {
                let SessionError::Failed { said, .. } = SessionError::of(error, locale);
                Self::Failed { said }
            }
        }
    }
}

/// A machine that answered a search.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FoundMachine {
    /// Its address, for [`Session::use_machine`](crate::Session::use_machine).
    pub address: String,
    /// The name its owner gave it.
    pub name: Option<String>,
}

/// What a search did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SearchOutcome {
    /// Nothing answered.
    Nothing,
    /// The remote moved to a machine that answered.
    Moved,
    /// The machine in hand answered, and the remote stays with it.
    Same,
    /// Others answered and the machine in hand did not. The remote keeps it, and the person picks.
    Kept,
}

/// What a search for machines answers with.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct MachineSearch {
    /// What it did.
    pub outcome: SearchOutcome,
    /// Every other machine that answered.
    pub others: Vec<FoundMachine>,
}

impl From<machine::Scan> for MachineSearch {
    fn from(scan: machine::Scan) -> Self {
        Self {
            outcome: match scan.outcome {
                machine::Scanned::Nothing => SearchOutcome::Nothing,
                machine::Scanned::Using(_) => SearchOutcome::Moved,
                machine::Scanned::Already(_) => SearchOutcome::Same,
                machine::Scanned::Kept => SearchOutcome::Kept,
            },
            others: scan
                .others
                .into_iter()
                .map(|offer| FoundMachine {
                    address: offer.url,
                    name: offer.name,
                })
                .collect(),
        }
    }
}
