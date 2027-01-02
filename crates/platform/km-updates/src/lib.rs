//! Whether a newer release is out, for the machine and the installed remote.
//!
//! The check itself is the shared `update-check` crate: it reads the `update.json` that
//! `tools/dist/release.sh` attaches to a release, compares versions, and installs nothing. This crate
//! is what both programs need around it: a named thread that checks at most once a day, a
//! **Check now** that always works, the bookkeeping file, and the one rule that keeps a checkout
//! quiet. The decision is `The machine and the remote say when a newer release is out` in
//! `docs/decisions/distribution.md`.
//!
//! **The machine keeps the switch in `settings.json`, and tells this crate.** The remote has no
//! settings file -- its preferences are cookies, one set per browser -- so it asks this crate to
//! keep the switch, with [`Config::keeps_switch`]. When the last check ran, which version was
//! skipped and what was found are bookkeeping, and they live in [`BOOKKEEPING_FILE`] in the
//! program's data folder.
//!
//! **A failed automatic check changes nothing and is logged quietly.** A machine with no internet
//! behaves exactly as one with no update code at all. A failed **Check now** is reported, because
//! somebody pressed it and is waiting.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use update_check::{Outcome, State, Trigger};

/// A platform in the manifest's vocabulary, for a build that names its own key.
pub use update_check::Platform;

/// Where releases are published.
pub const OWNER: &str = "rrgmc";
/// The repository releases are published from.
pub const REPOSITORY: &str = "karaokemachine";

/// The file the bookkeeping is kept in, inside the program's data folder.
pub const BOOKKEEPING_FILE: &str = "update-check.json";

/// The environment variable that declines the automatic check.
///
/// The shape of `KM_NO_MDNS`: any value but `0` declines, so `KM_NO_UPDATE_CHECK=0` asks for the
/// check back for one command where `.cargo/config.toml` sets it for everything else. It declines
/// only the automatic check; **Check now** is somebody asking, and it still runs.
///
/// **A debug build declines without it.** No release holds one, and an app that Xcode or Gradle starts on
/// a device never sees cargo's variables.
pub const NO_UPDATE_CHECK_ENV_VAR: &str = "KM_NO_UPDATE_CHECK";

/// The environment variable that points a run at a manifest of its own, a `file://` path or a local
/// server.
pub const UPDATE_URL_ENV_VAR: &str = "KM_UPDATE_URL";

/// The installer names of the stores that update what they install. Google Play is the only one.
const STORES: &[&str] = &["com.android.vending"];

/// Whether the store that installed this program also updates it.
///
/// `installer` is the package name Android gives for whoever installed the app, or `None` where
/// nobody is named. Google Play does not allow an app it installed to be updated from anywhere
/// else, so such a copy neither checks nor links to the release page. See
/// `The machine and the remote say when a newer release is out` in `docs/decisions/distribution.md`.
#[must_use]
pub fn updated_by_store(installer: Option<&str>) -> bool {
    installer.is_some_and(|installer| STORES.contains(&installer))
}

/// How long after the program starts the first automatic check waits, so it never competes with a
/// catalog loading.
const FIRST_DELAY: Duration = Duration::from_secs(60);

/// How often the thread asks whether a check is due. The check itself is throttled to once a day by
/// `update-check`; this is only how soon after that day is up it notices.
const TICK: Duration = Duration::from_secs(60 * 60);

/// What the variable means, apart from the process it is read from, so the rule is a unit test.
fn declined_by(value: Option<&std::ffi::OsStr>, debug: bool) -> bool {
    value.map_or(debug, |value| value != "0")
}

/// Whether this process was told not to check on its own. Read once and held.
#[must_use]
pub fn automatic_declined() -> bool {
    static DECLINED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *DECLINED.get_or_init(|| {
        let value = std::env::var_os(NO_UPDATE_CHECK_ENV_VAR);
        declined_by(value.as_deref(), cfg!(debug_assertions))
    })
}

/// The manifest this process reads: [`UPDATE_URL_ENV_VAR`] when set, the latest release otherwise.
#[must_use]
pub fn manifest_url() -> String {
    std::env::var(UPDATE_URL_ENV_VAR)
        .ok()
        .filter(|url| !url.trim().is_empty())
        .unwrap_or_else(|| update_check::manifest_url(OWNER, REPOSITORY))
}

/// Which download a notice offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Downloads {
    /// The release's file for this build, looked up under this platform's key, or the platform
    /// this build targets when `None`. A release with no file for it links the page.
    ThisBuild(Option<Platform>),
    /// Always the release page, for a program whose carrier the manifest does not name.
    ReleasePage,
}

/// What a program tells the checker about itself.
#[derive(Debug, Clone)]
pub struct Config {
    /// The program's name, for the `User-Agent`: `karaokemachine` or `km-remote`.
    pub app: String,
    /// The running version.
    pub version: String,
    /// Where [`BOOKKEEPING_FILE`] goes.
    pub data_dir: PathBuf,
    /// The switch, as the program's settings hold it, or its first value when [`Self::keeps_switch`].
    pub automatic: bool,
    /// Whether the switch is kept in [`BOOKKEEPING_FILE`], for a program with no settings file of its
    /// own. A value kept there wins over [`Self::automatic`].
    pub keeps_switch: bool,
    /// Which download a notice offers.
    pub downloads: Downloads,
    /// The manifest to read; [`manifest_url`] in a real program.
    pub manifest_url: String,
    /// Whether a store installed this copy and updates it, as [`updated_by_store`] says. Such a
    /// copy never checks, **Check now** included, and never tells of a release.
    pub from_store: bool,
}

/// A newer release, as a notice shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Available {
    /// Its version, without a leading `v`.
    pub version: String,
    /// Its notes, Markdown; may be empty.
    #[serde(default)]
    pub notes: String,
    /// When it was published, ISO 8601 UTC, when the manifest says.
    #[serde(default)]
    pub published: Option<String>,
    /// The release page.
    pub page: String,
    /// The file for this build, when there is one.
    #[serde(default)]
    pub download: Option<Download>,
}

/// One file to download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Download {
    /// Its file name.
    pub name: String,
    /// Where it is.
    pub url: String,
    /// Its size in bytes, when the manifest says.
    #[serde(default)]
    pub size: Option<u64>,
}

/// How the last check this process ran ended.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Last {
    /// None has run since the program started.
    #[default]
    Never,
    /// The manifest was read and nothing newer is out, or the newer one is skipped.
    UpToDate,
    /// The manifest was read and names a newer release.
    Found,
    /// **Check now** could not read the manifest, worded for a person. An automatic check that
    /// fails leaves this as it was.
    Failed(String),
}

/// Everything a page needs to draw the notice and the switch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    /// Whether this copy checks at all. A page draws nothing for one that does not.
    pub supported: bool,
    /// The running version.
    pub current: String,
    /// The switch.
    pub automatic: bool,
    /// Whether this run declines the automatic check whatever the switch says.
    pub declined: bool,
    /// A check is running now.
    pub checking: bool,
    /// When a manifest was last read, this run or an earlier one.
    pub last_check: Option<SystemTime>,
    /// How this run's last check ended.
    pub last: Last,
    /// A newer release not skipped, if one is known.
    pub available: Option<Available>,
    /// The version somebody chose to skip, if any.
    pub skipped: Option<String>,
}

/// The bookkeeping file's contents.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Bookkeeping {
    /// Seconds since the Unix epoch.
    #[serde(default)]
    last_check: Option<u64>,
    #[serde(default)]
    skipped_version: Option<String>,
    /// What the last read manifest offered, so a notice survives a restart until the next check.
    #[serde(default)]
    found: Option<Available>,
    /// The switch, for a program that [keeps it here](Config::keeps_switch).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    automatic: Option<bool>,
}

#[derive(Debug)]
struct Inner {
    state: State,
    checking: bool,
    started: bool,
    last: Last,
    available: Option<Available>,
}

#[derive(Debug)]
struct Shared {
    config: Config,
    file: PathBuf,
    inner: Mutex<Inner>,
}

/// Checks for a newer release, on a thread of its own. Cheap to clone; every clone is the same
/// checker.
#[derive(Debug, Clone)]
pub struct Checker {
    shared: Arc<Shared>,
}

impl Checker {
    /// Reads the bookkeeping and builds a checker. Starts nothing: see [`Self::start`].
    #[must_use]
    pub fn new(config: Config) -> Self {
        let file = config.data_dir.join(BOOKKEEPING_FILE);
        let kept = read_bookkeeping(&file);
        let enabled = match kept.automatic {
            Some(kept) if config.keeps_switch => kept,
            _ => config.automatic,
        };
        let state = State {
            enabled,
            last_check: kept
                .last_check
                .map(|secs| UNIX_EPOCH + Duration::from_secs(secs)),
            skipped_version: kept.skipped_version,
        };
        let available = kept.found.filter(|found| {
            !config.from_store && still_worth_telling(found, &config.version, &state)
        });
        Self {
            shared: Arc::new(Shared {
                file,
                inner: Mutex::new(Inner {
                    state,
                    checking: false,
                    started: false,
                    last: Last::Never,
                    available,
                }),
                config,
            }),
        }
    }

    /// Starts the daily thread, once. Does nothing when [`automatic_declined`], or in a copy
    /// [a store updates](Config::from_store).
    ///
    /// The thread checks a minute after starting and then whenever a day has passed since the last
    /// manifest was read. It reads the switch each time, so turning it off needs no restart.
    pub fn start(&self) {
        if self.shared.config.from_store {
            tracing::info!("not checking for a newer release: a store updates this copy");
            return;
        }
        if automatic_declined() {
            tracing::info!(
                "not checking for a newer release on its own: {NO_UPDATE_CHECK_ENV_VAR} or a debug build declines it"
            );
            return;
        }
        {
            let mut inner = self.lock();
            if inner.started {
                return;
            }
            inner.started = true;
        }
        let checker = self.clone();
        let spawned = std::thread::Builder::new()
            .name("km-update-check".to_owned())
            .spawn(move || {
                std::thread::sleep(FIRST_DELAY);
                loop {
                    checker.run(Trigger::Automatic);
                    std::thread::sleep(TICK);
                }
            });
        if let Err(error) = spawned {
            tracing::warn!(%error, "could not start the update check");
        }
    }

    /// Checks now, on a thread of its own, whatever the switch says. `Err` when one is already
    /// running, and in a copy [a store updates](Config::from_store); how it went is in
    /// [`Self::status`].
    ///
    /// **`checking` is set before this returns**, so a page drawn from the answer says the check is
    /// running rather than that none has run.
    pub fn check_now(&self) -> Result<(), String> {
        if self.shared.config.from_store {
            return Err("the store that installed this app updates it".to_owned());
        }
        {
            let mut inner = self.lock();
            if inner.checking {
                return Err("a check is already running".to_owned());
            }
            inner.checking = true;
        }
        let checker = self.clone();
        let spawned = std::thread::Builder::new()
            .name("km-update-check-now".to_owned())
            .spawn(move || checker.finish(Trigger::Manual));
        match spawned {
            Ok(_) => Ok(()),
            Err(error) => {
                self.lock().checking = false;
                Err(format!("could not start the check: {error}"))
            }
        }
    }

    /// Moves the switch. The program writes it into its own settings, unless this crate
    /// [keeps it](Config::keeps_switch), in which case it is written down here.
    pub fn set_automatic(&self, on: bool) {
        let mut inner = self.lock();
        inner.state.enabled = on;
        if self.shared.config.keeps_switch {
            self.save(&inner);
        }
    }

    /// Hides `version` until a newer one is out, and forgets a notice for it.
    pub fn skip(&self, version: &str) -> Result<(), String> {
        let version = version.trim();
        if !update_check::is_valid_version(version) {
            return Err(format!("{version:?} is not a version"));
        }
        let mut inner = self.lock();
        inner.state.skipped_version = Some(version.to_owned());
        if inner.available.as_ref().is_some_and(|found| {
            update_check::compare_versions(&found.version, version)
                .is_some_and(|order| order.is_le())
        }) {
            inner.available = None;
        }
        self.save(&inner);
        Ok(())
    }

    /// What a page draws.
    #[must_use]
    pub fn status(&self) -> Status {
        let inner = self.lock();
        Status {
            supported: !self.shared.config.from_store,
            current: self.shared.config.version.clone(),
            automatic: inner.state.enabled,
            declined: automatic_declined(),
            checking: inner.checking,
            last_check: inner.state.last_check,
            last: inner.last.clone(),
            available: inner.available.clone(),
            skipped: inner.state.skipped_version.clone(),
        }
    }

    /// One check, on the calling thread, unless one is already running.
    fn run(&self, trigger: Trigger) {
        {
            let mut inner = self.lock();
            if inner.checking {
                return;
            }
            inner.checking = true;
        }
        self.finish(trigger);
    }

    /// The check, once `checking` has been claimed for it.
    fn finish(&self, trigger: Trigger) {
        let state = self.lock().state.clone();
        let config = &self.shared.config;
        let mut options =
            update_check::Options::new(&config.app, &config.version, &config.manifest_url);
        if let Downloads::ThisBuild(Some(platform)) = &config.downloads {
            options.platform = Some(platform.clone());
        }
        let result = update_check::check(&options, &state, trigger);

        let mut inner = self.lock();
        inner.checking = false;
        // The switch and the skip may have moved while the request was out; only the time of the
        // check is the check's to change.
        inner.state.last_check = result.state.last_check;
        match result.outcome {
            Outcome::NotDue => return,
            Outcome::Failed(error) => {
                if trigger == Trigger::Manual {
                    tracing::warn!(%error, "could not check for a newer release");
                    inner.last = Last::Failed(
                        "The release page could not be reached. Check the network and try again."
                            .to_owned(),
                    );
                } else {
                    tracing::debug!(%error, "the automatic update check did not finish");
                }
                return;
            }
            Outcome::UpToDate => {
                inner.last = Last::UpToDate;
                inner.available = None;
            }
            Outcome::UpdateAvailable(update) => {
                tracing::info!(version = %update.version, "a newer release is out");
                let download = match config.downloads {
                    Downloads::ThisBuild(_) => update.asset.map(|asset| Download {
                        name: asset.name,
                        url: asset.url,
                        size: asset.size,
                    }),
                    Downloads::ReleasePage => None,
                };
                inner.last = Last::Found;
                inner.available = Some(Available {
                    version: update.version,
                    notes: update.notes,
                    published: update.published,
                    page: update.url,
                    download,
                });
            }
        }
        self.save(&inner);
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.shared
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Writes the bookkeeping. A failure is logged: the next check will try again.
    fn save(&self, inner: &Inner) {
        let kept = Bookkeeping {
            last_check: inner
                .state
                .last_check
                .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
                .map(|since| since.as_secs()),
            skipped_version: inner.state.skipped_version.clone(),
            found: inner.available.clone(),
            automatic: self
                .shared
                .config
                .keeps_switch
                .then_some(inner.state.enabled),
        };
        if let Err(error) = write_bookkeeping(&self.shared.file, &kept) {
            tracing::warn!(%error, file = %self.shared.file.display(), "could not write the update check's bookkeeping");
        }
    }
}

/// Whether a notice read back from the file still applies: newer than this build, which a
/// program that has just been upgraded no longer is, and not skipped.
fn still_worth_telling(found: &Available, current: &str, state: &State) -> bool {
    let newer =
        update_check::compare_versions(&found.version, current).is_some_and(|order| order.is_gt());
    let skipped = state.skipped_version.as_deref().is_some_and(|skipped| {
        update_check::compare_versions(&found.version, skipped).is_some_and(|order| order.is_le())
    });
    newer && !skipped
}

/// The file's contents, or nothing remembered when it is missing or unreadable.
fn read_bookkeeping(file: &Path) -> Bookkeeping {
    match std::fs::read(file) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|error| {
            tracing::warn!(%error, file = %file.display(), "ignoring unreadable update bookkeeping");
            Bookkeeping::default()
        }),
        Err(_) => Bookkeeping::default(),
    }
}

/// Writes through a temporary file, so a power cut leaves the old file or the new one.
fn write_bookkeeping(file: &Path, kept: &Bookkeeping) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_vec_pretty(kept).map_err(std::io::Error::other)?;
    let part = file.with_extension("json.part");
    std::fs::write(&part, json)?;
    std::fs::rename(&part, file)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of its own per test, from the thread id, as the other crates here do.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "km-updates-{name}-{:?}",
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        dir
    }

    fn manifest(dir: &Path, version: &str) -> String {
        let path = dir.join("update.json");
        let json = format!(
            r#"{{"schema": 1, "version": "{version}", "tag": "v{version}",
                "published": "2026-12-10T12:00:00Z", "prerelease": false, "notes": "Fixed.",
                "url": "https://github.com/rrgmc/karaokemachine/releases/tag/v{version}",
                "assets": {{"tizen": {{"name": "karaokemachine-{version}-tizen.tpk",
                  "url": "https://example.invalid/k.tpk", "sha256": "", "size": 7}}}}}}"#
        );
        std::fs::write(&path, json).expect("write the manifest");
        format!("file://{}", path.display().to_string().replace('\\', "/"))
    }

    fn config(dir: &Path, url: String, downloads: Downloads) -> Config {
        Config {
            app: "karaokemachine".to_owned(),
            version: "1.30.1".to_owned(),
            data_dir: dir.to_path_buf(),
            automatic: true,
            keeps_switch: false,
            downloads,
            manifest_url: url,
            from_store: false,
        }
    }

    fn settle(checker: &Checker) -> Status {
        for _ in 0..200 {
            let status = checker.status();
            if !status.checking && status.last != Last::Never {
                return status;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("the check did not finish");
    }

    #[test]
    fn zero_asks_for_the_check_back_and_anything_else_declines() {
        for debug in [false, true] {
            assert!(!declined_by(Some("0".as_ref()), debug));
            assert!(declined_by(Some("1".as_ref()), debug));
            assert!(declined_by(Some("".as_ref()), debug));
        }
        assert!(!declined_by(None, false), "a release checks");
        assert!(declined_by(None, true), "a debug build does not");
    }

    #[test]
    fn google_play_updates_what_it_installs_and_nobody_else_does() {
        assert!(updated_by_store(Some("com.android.vending")));
        assert!(!updated_by_store(None), "a cable names nobody");
        assert!(!updated_by_store(Some("")));
        for other in [
            "com.google.android.packageinstaller",
            "com.android.chrome",
            "com.android.vending.other",
        ] {
            assert!(!updated_by_store(Some(other)), "{other}");
        }
    }

    #[test]
    fn a_copy_from_a_store_checks_nothing_and_tells_nothing() {
        let dir = scratch("store");
        let url = manifest(&dir, "1.31.0");
        // A copy from the release page finds the release and writes it down.
        let sideloaded = Checker::new(config(&dir, url.clone(), Downloads::ReleasePage));
        assert!(sideloaded.status().supported);
        sideloaded.check_now().expect("a check starts");
        assert!(settle(&sideloaded).available.is_some());

        // The same data folder, once a store has installed over it.
        let store = Checker::new(Config {
            from_store: true,
            ..config(&dir, url, Downloads::ReleasePage)
        });
        store.start();
        assert!(!store.lock().started, "no daily thread");
        assert!(store.check_now().is_err());
        let status = store.status();
        assert!(!status.supported);
        assert!(!status.checking);
        assert_eq!(status.last, Last::Never);
        assert_eq!(status.available, None, "an earlier notice is not shown");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_newer_release_is_found_with_this_builds_download() {
        let dir = scratch("found");
        let tizen = Platform {
            os: "tizen".to_owned(),
            arch: "arm".to_owned(),
        };
        let checker = Checker::new(config(
            &dir,
            manifest(&dir, "1.31.0"),
            Downloads::ThisBuild(Some(tizen)),
        ));
        checker.check_now().expect("a check starts");
        let status = settle(&checker);

        assert_eq!(status.last, Last::Found);
        let found = status.available.expect("a newer release");
        assert_eq!(found.version, "1.31.0");
        assert!(found.page.ends_with("/v1.31.0"), "{}", found.page);
        assert_eq!(
            found.download.map(|file| file.name).as_deref(),
            Some("karaokemachine-1.31.0-tizen.tpk")
        );
        assert!(status.last_check.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_release_page_is_all_a_program_without_a_carrier_is_offered() {
        let dir = scratch("page");
        let checker = Checker::new(config(
            &dir,
            manifest(&dir, "1.31.0"),
            Downloads::ReleasePage,
        ));
        checker.check_now().expect("a check starts");
        let found = settle(&checker).available.expect("a newer release");
        assert_eq!(found.download, None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_same_version_is_up_to_date() {
        let dir = scratch("same");
        let checker = Checker::new(config(
            &dir,
            manifest(&dir, "1.30.1"),
            Downloads::ReleasePage,
        ));
        checker.check_now().expect("a check starts");
        let status = settle(&checker);
        assert_eq!(status.last, Last::UpToDate);
        assert_eq!(status.available, None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_check_now_is_reported_and_remembers_nothing() {
        let dir = scratch("failed");
        let missing = format!(
            "file://{}",
            dir.join("absent.json")
                .display()
                .to_string()
                .replace('\\', "/")
        );
        let checker = Checker::new(config(&dir, missing, Downloads::ReleasePage));
        checker.check_now().expect("a check starts");
        let status = settle(&checker);
        assert!(matches!(status.last, Last::Failed(_)), "{:?}", status.last);
        assert_eq!(status.last_check, None, "a failure is not a check");
        assert!(!dir.join(BOOKKEEPING_FILE).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_skipped_version_is_forgotten_and_stays_forgotten_after_a_restart() {
        let dir = scratch("skip");
        let url = manifest(&dir, "1.31.0");
        let checker = Checker::new(config(&dir, url.clone(), Downloads::ReleasePage));
        checker.check_now().expect("a check starts");
        assert!(settle(&checker).available.is_some());

        checker.skip("1.31.0").expect("a version");
        assert_eq!(checker.status().available, None);
        assert!(checker.skip("soon").is_err(), "not a version");

        let again = Checker::new(config(&dir, url, Downloads::ReleasePage));
        let status = again.status();
        assert_eq!(status.skipped.as_deref(), Some("1.31.0"));
        assert_eq!(status.available, None);
        assert!(status.last_check.is_some(), "the time survives the restart");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_notice_survives_a_restart_until_the_program_is_upgraded() {
        let dir = scratch("restart");
        let url = manifest(&dir, "1.31.0");
        let checker = Checker::new(config(&dir, url.clone(), Downloads::ReleasePage));
        checker.check_now().expect("a check starts");
        settle(&checker);

        let restarted = Checker::new(config(&dir, url.clone(), Downloads::ReleasePage));
        assert_eq!(
            restarted.status().available.map(|found| found.version),
            Some("1.31.0".to_owned())
        );

        let upgraded = Checker::new(Config {
            version: "1.31.0".to_owned(),
            ..config(&dir, url, Downloads::ReleasePage)
        });
        assert_eq!(upgraded.status().available, None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_switch_is_the_programs_and_starts_as_it_was_given() {
        let dir = scratch("switch");
        let checker = Checker::new(Config {
            automatic: false,
            ..config(&dir, manifest(&dir, "1.31.0"), Downloads::ReleasePage)
        });
        assert!(!checker.status().automatic);
        checker.set_automatic(true);
        assert!(checker.status().automatic);
        assert!(
            !dir.join(BOOKKEEPING_FILE).exists(),
            "a program that keeps its own switch is not written for"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_program_with_no_settings_file_has_its_switch_kept_here() {
        let dir = scratch("kept");
        let url = manifest(&dir, "1.31.0");
        let keeping = || Config {
            keeps_switch: true,
            ..config(&dir, url.clone(), Downloads::ReleasePage)
        };
        let checker = Checker::new(keeping());
        assert!(checker.status().automatic, "on until somebody turns it off");
        checker.set_automatic(false);

        let restarted = Checker::new(keeping());
        assert!(!restarted.status().automatic, "off survives a restart");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
