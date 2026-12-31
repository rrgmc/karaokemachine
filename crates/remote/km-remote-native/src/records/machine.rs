use km_remote_core::sync::{Copying, Outcome};
use km_remote_flows::said::say;
use km_remote_flows::words::code_key;
use km_remote_flows::{connecting, machine, settings};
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

/// The machine this phone uses, for the screen that changes it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct MachineCard {
    /// Which, and whether it answers.
    pub connection: Connection,
    /// How this phone came to it, as a sentence. `None` before it found one.
    pub how: Option<String>,
    /// Whether this phone stays with it, because somebody typed its address.
    pub stays: bool,
    /// How many songs this phone holds of it, as a sentence.
    pub songs: String,
    /// Whether this build can look for machines. Without it, a screen has no search button.
    pub can_search: bool,
    /// The address of the machine's own remote, for a web browser. `None` where it serves none.
    pub web_page: Option<String>,
    /// The address of the machine's song book, for a web browser. `None` where it serves none.
    pub song_book: Option<String>,
}

impl MachineCard {
    pub(crate) fn of(card: connecting::MachineCard, locale: Locale) -> Self {
        // Also while the machine does not answer, as on the web pages: the address is still its own.
        let connection = &card.status.connection;
        let address = connection.address.as_ref();
        let features = connection.features;
        Self {
            web_page: address.filter(|_| features.web_control).cloned(),
            song_book: address
                .filter(|_| features.song_book)
                .map(|address| format!("{address}/api/v1/songs/book.pdf")),
            connection: Connection::of(card.status.connection, locale),
            how: card.how,
            stays: card.status.pinned,
            songs: card.songs,
            can_search: card.status.can_browse,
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

impl FoundMachine {
    pub(crate) fn of(offer: machine::Offer) -> Self {
        Self {
            address: offer.url,
            name: offer.name,
        }
    }
}

/// What a search, an address and a copy of the song list answer with.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct MachineAnswer {
    /// The machine as it is now. Its `connection` says whether it answers.
    pub card: MachineCard,
    /// The other machines that a search found, for the person to pick from. Empty after everything
    /// else, which takes an earlier offer away.
    pub others: Vec<FoundMachine>,
    /// What came of it.
    pub said: Said,
}

/// One package of the song list, and whether this phone shows it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PackageSetting {
    /// Which, for [`Session::show_package`](crate::Session::show_package).
    pub id: String,
    /// Its name.
    pub name: String,
    /// How many songs it has, as a sentence.
    pub songs: String,
    /// Whether this phone shows its songs.
    pub shown: bool,
    /// Whether it was built straight from a folder, which a row marks with a badge.
    pub uncurated: bool,
    /// Whether its song files are outside it, which a row marks with a badge.
    pub linked: bool,
}

impl From<settings::PackageSetting> for PackageSetting {
    fn from(package: settings::PackageSetting) -> Self {
        Self {
            id: package.id,
            name: package.name,
            songs: package.songs,
            shown: package.shown,
            uncurated: package.uncurated,
            linked: package.linked,
        }
    }
}
