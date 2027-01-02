//! What this phone keeps for its owner, in one file.
//!
//! The web pages keep each of these in a cookie. The limits and the parsing are the same ones, from
//! `km_remote_flows::phone`. The first start over the web-based remote's data takes the cookies over; see
//! [`takeover`](crate::takeover).
//!
//! `preferences.json` is in the app's data folder, beside the catalog copy and the favorites. The
//! reasons for the format are in `docs/decisions/remotes.md`, *The native remote's preferences are
//! one file*.

use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use km_api::Access;
use km_remote_flows::browse::BrowseRequest;
use km_remote_flows::model::Mode;
use km_remote_flows::phone::{Kept, Phone, PhoneSeats, is_word, tidy_singer};
use serde::{Deserialize, Serialize};
use sm_locale::Locale;

use crate::takeover::{self, WebRemote};
use crate::words::locale_for;

/// The file, in the data folder.
pub const FILE: &str = "preferences.json";
/// Where a file that could not be read is kept.
pub const DAMAGED: &str = "preferences.damaged.json";

/// How long the place in the song list is kept, as in the web remote.
const PLACE_LASTS: Duration = Duration::from_secs(2 * 60 * 60);

/// The file as it is written. **An unknown key is ignored and a missing one is its default**, so an
/// older or a newer build of the app reads it.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Stored {
    /// The language chosen in the app. Absent follows the device.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) language: Option<String>,
    /// The name typed in the "singing as" box.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) singer: Option<String>,
    /// The id this phone made for itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) device: Option<String>,
    /// [`PhoneSeats`], as its own text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) seats: Option<String>,
    /// Whether the song list shows the extra buttons on its rows.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) extra_actions: bool,
    /// What a typed code bought.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) access: Option<StoredAccess>,
    /// The level that a machine last told this phone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) level: Option<ToldLevel>,
    /// Where the song list was left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) place: Option<StoredPlace>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct StoredAccess {
    pub(crate) token: String,
    /// Seconds since 1970.
    pub(crate) until: u64,
}

/// What a machine last said that this phone may do there.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToldLevel {
    /// The machine's address.
    pub machine: String,
    /// This phone's level.
    pub level: Access,
    /// The level of a phone with no code.
    pub room: Access,
}

/// A place in the song list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct StoredPlace {
    /// Seconds since 1970.
    left: u64,
    mode: Mode,
    #[serde(default)]
    text: String,
    #[serde(default)]
    language: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    initial: Option<char>,
    #[serde(default)]
    artist: Option<String>,
    #[serde(default)]
    folder: Option<i64>,
    /// The first row on the screen, counted from the top of the list.
    #[serde(default)]
    row: usize,
}

/// **By hand, because three of these are secrets** and a derived one would print them.
impl fmt::Debug for Stored {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Stored")
            .field("language", &self.language)
            .field("extra_actions", &self.extra_actions)
            .field("seats", &self.seats.is_some())
            .field("access", &self.access.is_some())
            .finish_non_exhaustive()
    }
}

/// Where somebody was in the song list.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// The list and its filters.
    pub request: BrowseRequest,
    /// The first row on the screen.
    pub row: usize,
}

/// The preferences, held in memory and written at each change.
#[derive(Debug)]
pub struct Preferences {
    folder: PathBuf,
    /// The device's languages, best first.
    device_languages: Vec<String>,
    held: Mutex<Stored>,
}

impl Preferences {
    /// Reads the file. A missing one is an app that was never opened, and begins with what the web-based
    /// remote left, if anything.
    ///
    /// **It is written at once when it was not there**, so that nothing is taken over twice, and a folder
    /// without one is known to be another app's.
    ///
    /// **A damaged one gives the defaults and is kept aside** as [`DAMAGED`]. The app opens either
    /// way: nothing here is worth a phone that cannot search.
    pub fn open(
        folder: &Path,
        device_languages: Vec<String>,
        web_remote: Option<&WebRemote>,
    ) -> Self {
        let path = folder.join(FILE);
        let (stored, is_new) = match std::fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(stored) => (stored, false),
                Err(error) => {
                    // The position and never the line, which may hold a token.
                    tracing::warn!(
                        line = error.line(),
                        column = error.column(),
                        "the preferences could not be read; starting with none and keeping the file aside"
                    );
                    if let Err(error) = std::fs::rename(&path, folder.join(DAMAGED)) {
                        tracing::warn!(%error, "could not keep the damaged preferences");
                    }
                    (Stored::default(), true)
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let stored = web_remote.map(|old| {
                    takeover::keep_machine(old, folder);
                    let stored = takeover::preferences(old, now());
                    tracing::info!(taken = ?stored, "took over from the web-based remote");
                    stored
                });
                (stored.unwrap_or_default(), true)
            }
            Err(error) => {
                tracing::warn!(%error, "could not open the preferences; starting with none");
                (Stored::default(), false)
            }
        };
        if is_new && let Err(error) = write(folder, &stored) {
            tracing::warn!(%error, "could not write the preferences");
        }
        Self {
            folder: folder.to_owned(),
            device_languages,
            held: Mutex::new(stored),
        }
    }

    fn held(&self) -> MutexGuard<'_, Stored> {
        self.held
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Changes what is held, and writes the file when that made a difference.
    ///
    /// A file that could not be written is logged. The change still holds until the app ends.
    fn change(&self, change: impl FnOnce(&mut Stored)) {
        let mut held = self.held();
        let before = held.clone();
        change(&mut held);
        if *held == before {
            return;
        }
        if let Err(error) = write(&self.folder, &held) {
            tracing::warn!(%error, "could not write the preferences");
        }
    }

    /// The language to speak: the chosen one, or the first of the device's that is spoken here.
    pub fn locale(&self) -> Locale {
        locale_for(self.held().language.as_deref(), &self.device_languages)
    }

    /// The language chosen in the app, or `None` while it follows the device.
    pub fn chosen_language(&self) -> Option<Locale> {
        self.held().language.as_deref().and_then(Locale::parse)
    }

    /// Chooses a language, or follows the device again. An unknown tag follows the device.
    pub fn choose_language(&self, tag: Option<&str>) {
        let chosen = tag.and_then(Locale::parse);
        self.change(|held| held.language = chosen.map(|locale| locale.tag().to_owned()));
    }

    /// What a step needs to know about this phone.
    pub fn phone(&self) -> Phone {
        let locale = self.locale();
        let held = self.held();
        Phone {
            locale,
            token: held
                .access
                .as_ref()
                .filter(|access| access.until > now())
                .map(|access| access.token.clone())
                .filter(|token| !token.is_empty()),
            // Only the web remote offers the choice.
            hidden_packages: Vec::new(),
            singer: held.singer.as_deref().and_then(tidy_singer),
            device: held.device.clone().filter(|id| is_word(id)),
            seats: held
                .seats
                .as_deref()
                .map(PhoneSeats::parse)
                .unwrap_or_default(),
        }
    }

    /// Keeps the name typed in the "singing as" box, or forgets it.
    pub fn keep_singer(&self, name: Option<String>) {
        self.change(|held| held.singer = name);
    }

    /// Keeps this phone's id and its singers.
    pub fn keep(&self, kept: &Kept) {
        self.change(|held| {
            held.device = Some(kept.device.clone());
            held.seats = kept.seats.to_text();
        });
    }

    /// Makes one of this phone's singers the one who is singing. One it does not hold changes nothing.
    pub fn choose_singer(&self, id: u64) {
        self.change(|held| {
            let mut seats = held
                .seats
                .as_deref()
                .map(PhoneSeats::parse)
                .unwrap_or_default();
            if seats.choose(id) {
                held.seats = seats.to_text();
                // The box shows the chosen singer's name, which the machine knows.
                held.singer = None;
            }
        });
    }

    /// Keeps the singers that the machine still knows, out of the ones it was `asked` about.
    ///
    /// Nothing is kept when this phone's singers changed in the meantime: the answer is then about
    /// an older list, and would drop a singer who was just added.
    pub fn keep_known(&self, asked: &PhoneSeats, known: &PhoneSeats) {
        self.change(|held| {
            if held.seats == asked.to_text() {
                held.seats = known.to_text();
            }
        });
    }

    /// Whether the rows of a song list show their extra buttons, such as *play now*.
    pub fn extra_actions(&self) -> bool {
        self.held().extra_actions
    }

    /// Shows or hides the extra buttons.
    pub fn show_extra_actions(&self, shown: bool) {
        self.change(|held| held.extra_actions = shown);
    }

    /// Keeps the access token that a code bought, for as long as the machine said.
    pub fn keep_access(&self, token: &str, lasts: Duration) {
        self.change(|held| {
            held.access = Some(StoredAccess {
                token: token.to_owned(),
                until: now().saturating_add(lasts.as_secs()),
            });
        });
    }

    /// Forgets the access token, and the level that it opened.
    pub fn forget_access(&self) {
        self.change(|held| {
            held.access = None;
            held.level = None;
        });
    }

    /// Keeps the level that a machine told this phone.
    pub fn keep_level(&self, told: ToldLevel) {
        self.change(|held| held.level = Some(told));
    }

    /// The level that this machine told last. With no address, no machine is in hand yet, and the last one
    /// that was counts.
    pub fn told_level(&self, machine: Option<&str>) -> Option<ToldLevel> {
        let told = self.held().level.clone()?;
        machine
            .is_none_or(|address| address == told.machine)
            .then_some(told)
    }

    /// Forgets the level of every machine but this one.
    pub fn drop_level_of_others(&self, machine: &str) {
        self.change(|held| {
            if held
                .level
                .as_ref()
                .is_some_and(|told| told.machine != machine)
            {
                held.level = None;
            }
        });
    }

    /// Keeps the place in the song list.
    pub fn keep_place(&self, place: &Place) {
        let request = &place.request;
        self.change(|held| {
            held.place = Some(StoredPlace {
                left: now(),
                mode: request.mode,
                text: request.text.clone(),
                language: request.language.clone(),
                tags: request.tags.clone(),
                initial: request.initial,
                artist: request.artist.clone(),
                folder: request.folder,
                row: place.row,
            });
        });
    }

    /// The place in the song list, for two hours after it was left.
    pub fn place(&self) -> Option<Place> {
        let held = self.held().place.clone()?;
        // A clock that was set back reads as a place left just now.
        if now().saturating_sub(held.left) > PLACE_LASTS.as_secs() {
            return None;
        }
        Some(Place {
            request: BrowseRequest {
                mode: held.mode,
                text: held.text,
                language: held.language,
                tags: held.tags,
                initial: held.initial,
                artist: held.artist,
                folder: held.folder,
                ..BrowseRequest::default()
            },
            row: held.row,
        })
    }
}

/// Writes the file whole or not at all: a phone that loses power keeps the old one.
fn write(folder: &Path, stored: &Stored) -> std::io::Result<()> {
    let mut bytes = serde_json::to_vec_pretty(stored)?;
    bytes.push(b'\n');
    let new = folder.join("preferences.json.new");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // It holds an access token.
        options.mode(0o600);
    }
    let mut file = options.open(&new)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&new, folder.join(FILE))
}

/// Seconds since 1970.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use km_testkit::Scratch;

    fn open(folder: &Scratch) -> Preferences {
        open_over(folder, None)
    }

    fn open_over(folder: &Scratch, web_remote: Option<&WebRemote>) -> Preferences {
        Preferences::open(folder.path(), vec!["pt-BR".to_owned()], web_remote)
    }

    #[test]
    fn everything_comes_back_after_the_app_is_closed() {
        let folder = Scratch::new("preferences-back");
        let before = open(&folder);
        let mut seats = PhoneSeats::default();
        seats.hold("e0e0", 3, "abc123");
        before.keep(&Kept {
            device: "d0d0".to_owned(),
            seats: seats.clone(),
        });
        before.keep_singer(Some("Ana".to_owned()));
        before.keep_access("t0t0", Duration::from_secs(60));
        before.choose_language(Some("en"));
        let place = Place {
            request: BrowseRequest {
                mode: Mode::Artists,
                text: "agu".to_owned(),
                initial: Some('A'),
                ..BrowseRequest::default()
            },
            row: 120,
        };
        before.keep_place(&place);
        assert!(!before.extra_actions(), "off until somebody asks");
        before.show_extra_actions(true);

        let after = open(&folder);
        assert_eq!(
            after.phone(),
            Phone {
                locale: Locale::English,
                token: Some("t0t0".to_owned()),
                hidden_packages: Vec::new(),
                singer: Some("Ana".to_owned()),
                device: Some("d0d0".to_owned()),
                seats,
            }
        );
        assert_eq!(after.place(), Some(place));
        assert!(after.extra_actions());
        after.show_extra_actions(false);
        assert!(!open(&folder).extra_actions());
        after.choose_language(None);
        assert_eq!(open(&folder).locale(), Locale::BrazilianPortuguese);
    }

    #[test]
    fn a_damaged_file_gives_the_defaults_and_is_kept_aside() {
        let folder = Scratch::new("preferences-damaged");
        folder.write(FILE, br#"{"singer": "Ana", "#);
        let preferences = open(&folder);
        assert_eq!(preferences.phone().singer, None);
        assert_eq!(
            std::fs::read(folder.path().join(DAMAGED)).expect("kept aside"),
            br#"{"singer": "Ana", "#
        );
        preferences.keep_singer(Some("Rui".to_owned()));
        assert_eq!(open(&folder).phone().singer.as_deref(), Some("Rui"));
    }

    #[test]
    fn the_web_remotes_data_is_taken_over_once() {
        let left_by = |singer: &str| WebRemote {
            cookies: vec![crate::WebCookie {
                name: "km_singer".to_owned(),
                value: singer.to_owned(),
                ends: None,
            }],
            machine: Some("192.168.1.5".to_owned()),
        };
        let folder = Scratch::new("preferences-takeover");
        let first = open_over(&folder, Some(&left_by("Ana")));
        assert_eq!(first.phone().singer.as_deref(), Some("Ana"));
        assert!(km_remote_core::find::known(folder.path()).is_some());
        let second = open_over(&folder, Some(&left_by("Rui")));
        assert_eq!(second.phone().singer.as_deref(), Some("Ana"));

        // A damaged file was the app's own, and what the web remote left is older.
        folder.write(FILE, b"{");
        let damaged = open_over(&folder, Some(&left_by("Rui")));
        assert_eq!(damaged.phone().singer, None);
        assert_eq!(
            open_over(&folder, Some(&left_by("Rui"))).phone().singer,
            None
        );

        // And an app that found nothing to take over does not look again.
        let new = Scratch::new("preferences-takeover-new");
        open(&new);
        assert_eq!(open_over(&new, Some(&left_by("Rui"))).phone().singer, None);
    }

    #[test]
    fn a_key_of_a_newer_build_is_ignored_and_a_wrong_value_is_tidied() {
        let folder = Scratch::new("preferences-newer");
        folder.write(
            FILE,
            br#"{"future": [1], "device": "not a word", "seats": "?"}"#,
        );
        assert_eq!(
            open(&folder).phone(),
            Phone {
                locale: Locale::BrazilianPortuguese,
                ..Phone::default()
            }
        );
    }

    /// A file may still name packages to hide. Every package is shown, and the rest of the file counts.
    #[test]
    fn a_file_that_hides_packages_hides_nothing() {
        let folder = Scratch::new("preferences-packages");
        folder.write(
            FILE,
            br#"{"singer": "Ana", "hidden_packages": ["0123456789abcdef"], "extra_actions": true}"#,
        );
        let preferences = open(&folder);
        assert!(preferences.phone().hidden_packages.is_empty());
        assert_eq!(preferences.phone().singer.as_deref(), Some("Ana"));
        assert!(preferences.extra_actions());
        preferences.show_extra_actions(false);
        let written = std::fs::read_to_string(folder.path().join(FILE)).expect("written");
        assert!(!written.contains("hidden_packages"), "{written}");
    }

    #[test]
    fn a_told_level_is_for_one_machine_and_ends_with_the_code() {
        let folder = Scratch::new("preferences-level");
        let told = ToldLevel {
            machine: "http://192.168.1.5:8177".to_owned(),
            level: Access::Host,
            room: Access::Request,
        };
        open(&folder).keep_level(told.clone());
        let after = open(&folder);
        assert_eq!(after.told_level(Some(&told.machine)), Some(told.clone()));
        assert_eq!(after.told_level(None), Some(told.clone()));
        assert_eq!(after.told_level(Some("http://192.168.1.6:8177")), None);
        after.drop_level_of_others(&told.machine);
        assert_eq!(after.told_level(None), Some(told.clone()));
        after.drop_level_of_others("http://192.168.1.6:8177");
        assert_eq!(after.told_level(Some(&told.machine)), None);

        after.keep_level(told);
        after.forget_access();
        assert_eq!(open(&folder).told_level(None), None);
    }

    #[test]
    fn an_access_token_and_a_place_end() {
        let folder = Scratch::new("preferences-end");
        let old = now() - PLACE_LASTS.as_secs() - 1;
        folder.write(
            FILE,
            format!(
                r#"{{"access": {{"token": "t0", "until": {old}}},
                    "place": {{"left": {old}, "mode": "songs"}}}}"#
            ),
        );
        let preferences = open(&folder);
        assert_eq!(preferences.phone().token, None);
        assert_eq!(preferences.place(), None);
    }

    #[test]
    fn a_secret_is_not_printed() {
        let folder = Scratch::new("preferences-secret");
        let preferences = open(&folder);
        preferences.keep_access("t0ps3cret", Duration::from_secs(60));
        let mut seats = PhoneSeats::default();
        seats.hold("e0e0", 3, "s3at");
        preferences.keep_known(&PhoneSeats::default(), &seats);
        assert_eq!(preferences.phone().seats, seats);
        preferences.keep_known(&PhoneSeats::default(), &PhoneSeats::default());
        assert_eq!(
            preferences.phone().seats,
            seats,
            "an answer about an older list"
        );
        let printed = format!("{preferences:?}");
        assert!(
            !printed.contains("t0ps3cret") && !printed.contains("s3at"),
            "{printed}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn only_the_app_reads_the_file() {
        use std::os::unix::fs::PermissionsExt;
        let folder = Scratch::new("preferences-mode");
        open(&folder).keep_singer(Some("Ana".to_owned()));
        let mode = std::fs::metadata(folder.path().join(FILE))
            .expect("written")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}
