//! The owner's codes in a file of their own, on a platform that copies the settings elsewhere.
//!
//! **Android backs an app's files up to the owner's account, and copies them to a new device.** The
//! settings belong in that copy, and the codes in them do not: the PIN, the hashes of the password
//! and of the access codes, and the number that ends sessions. A token is signed with the password's
//! hash, so the hash is a key. The id a remote knows the machine by stays behind too, because a
//! restored device is another machine on the same network.
//!
//! So [`Paths::codes_dir`] names a folder there that the backup rules leave out, and
//! [`Settings::load`] and [`Settings::save`] join and part the two files. The rest of the program
//! sees one [`Settings`]. Everywhere else the folder is absent, and the codes are in `settings.json`
//! as they always were.
//!
//! See `Android's backup leaves out the codes and what can be made again` in
//! `docs/decisions/distribution.md`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{Paths, Settings};

/// What the file is called, in [`Paths::codes_dir`].
const FILE: &str = "machine.json";

/// What the file holds, under the names the fields have in `settings.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Codes {
    admin_password_hash: Option<String>,
    admin_factory_pin: Option<String>,
    session_epoch: u64,
    queue_code_hash: Option<String>,
    control_code_hash: Option<String>,
    host_code_hash: Option<String>,
    instance_id: String,
}

/// Where the codes are, or `None` where they stay in `settings.json`.
fn file(paths: &Paths) -> Option<PathBuf> {
    paths.codes_dir.as_ref().map(|dir| dir.join(FILE))
}

/// Puts the codes into settings just read from `settings.json`. Answers whether `settings.json` held
/// codes itself, which the next write takes out.
///
/// **Codes in `settings.json` win**, whole and not one by one. A version of the app from before the
/// folder wrote them, so they are the newer set, and an access code its owner removed there must not
/// come back.
pub(super) fn join(paths: &Paths, settings: &mut Settings) -> bool {
    let Some(file) = file(paths) else {
        return false;
    };
    if settings.api.admin_password_hash.is_some() {
        return true;
    }
    let codes = read(&file).unwrap_or_default();
    settings.api.admin_password_hash = codes.admin_password_hash;
    settings.api.admin_factory_pin = codes.admin_factory_pin;
    settings.api.session_epoch = codes.session_epoch;
    settings.api.queue_code_hash = codes.queue_code_hash;
    settings.api.control_code_hash = codes.control_code_hash;
    settings.api.host_code_hash = codes.host_code_hash;
    if settings.machine.instance_id.is_empty() {
        settings.machine.instance_id = codes.instance_id;
    }
    false
}

/// Moves the codes out of `settings`, which are about to be written, into the file of their own.
///
/// **Written first, and a failure stops there**: `settings.json` is then left as it was, with the
/// codes it may still hold, so no moment has them in neither file.
pub(super) fn part(paths: &Paths, settings: &mut Settings) -> std::io::Result<()> {
    let Some(file) = file(paths) else {
        return Ok(());
    };
    let api = &mut settings.api;
    let codes = Codes {
        admin_password_hash: api.admin_password_hash.take(),
        admin_factory_pin: api.admin_factory_pin.take(),
        session_epoch: std::mem::take(&mut api.session_epoch),
        queue_code_hash: api.queue_code_hash.take(),
        control_code_hash: api.control_code_hash.take(),
        host_code_hash: api.host_code_hash.take(),
        instance_id: std::mem::take(&mut settings.machine.instance_id),
    };
    let mut text = serde_json::to_string_pretty(&codes)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    text.push('\n');
    // Most saves move a volume and no code, and a write waits for the disk.
    if std::fs::read_to_string(&file).is_ok_and(|there| there == text) {
        return Ok(());
    }
    km_api::files::replace(&file, text.as_bytes())
}

/// The codes on disk. A file that does not parse is kept beside itself as `.json.bad`, inside the
/// folder the backup leaves out, and the machine makes itself a new PIN.
fn read(file: &Path) -> Option<Codes> {
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        Err(error) => {
            tracing::error!(%error, "the codes could not be opened");
            return None;
        }
    };
    match serde_json::from_str(&text) {
        Ok(codes) => Some(codes),
        Err(error) => {
            let broken = file.with_extension("json.bad");
            tracing::error!(%error, kept = %broken.display(), "the codes could not be read");
            let _ = std::fs::rename(file, &broken);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use km_testkit::Scratch;

    use super::*;

    /// A machine whose platform backs its files up.
    fn backed_up(scratch: &Scratch) -> Paths {
        Paths {
            codes_dir: Some(scratch.path().join("codes")),
            ..Paths::rooted_at(scratch.path())
        }
    }

    /// Settings with something in every field that is a code.
    fn with_codes(settings: &mut Settings) {
        settings.api.admin_password_hash = Some("password-hash".to_owned());
        settings.api.admin_factory_pin = Some("314159".to_owned());
        settings.api.session_epoch = 7;
        settings.api.queue_code_hash = Some("queue-hash".to_owned());
        settings.api.control_code_hash = Some("control-hash".to_owned());
        settings.api.host_code_hash = Some("host-hash".to_owned());
        settings.machine.instance_id = "0123456789abcdef".to_owned();
    }

    const CODES: [&str; 6] = [
        "password-hash",
        "314159",
        "queue-hash",
        "control-hash",
        "host-hash",
        "0123456789abcdef",
    ];

    fn settings_text(paths: &Paths) -> String {
        std::fs::read_to_string(paths.settings_file()).expect("a settings file")
    }

    #[test]
    fn no_code_is_in_the_settings_file_and_every_one_comes_back() {
        let scratch = Scratch::new("codes-parted");
        let paths = backed_up(&scratch);
        let mut settings = Settings::default();
        settings.machine.name = "Living room".to_owned();
        with_codes(&mut settings);
        settings.save(&paths).expect("save");

        let text = settings_text(&paths);
        for code in CODES {
            assert!(!text.contains(code), "{code} is in settings.json");
        }
        assert!(text.contains("Living room"), "the rest is");

        let (loaded, written) = Settings::load(&paths);
        assert!(!written, "nothing needed a repair");
        assert_eq!(
            serde_json::to_value(&loaded).expect("json"),
            serde_json::to_value(Settings {
                settings_version: loaded.settings_version,
                ..settings
            })
            .expect("json")
        );
    }

    /// An update from a version that kept everything in one file loses nobody's code, and takes the
    /// codes out of the file that is backed up.
    #[test]
    fn the_codes_of_an_older_settings_file_move_at_the_first_start() {
        let scratch = Scratch::new("codes-moved");
        let mut settings = Settings::default();
        with_codes(&mut settings);
        settings
            .save(&Paths::rooted_at(scratch.path()))
            .expect("the older version");

        let paths = backed_up(&scratch);
        assert!(settings_text(&paths).contains("password-hash"));
        let (loaded, written) = Settings::load(&paths);
        assert!(written);
        assert_eq!(loaded.api.admin_factory_pin.as_deref(), Some("314159"));
        assert_eq!(loaded.api.session_epoch, 7);
        assert_eq!(loaded.machine.instance_id, "0123456789abcdef");
        let text = settings_text(&paths);
        for code in CODES {
            assert!(!text.contains(code), "{code} is still in settings.json");
        }
    }

    /// The set in `settings.json` is the newer one, whole: a code removed there stays removed.
    #[test]
    fn codes_in_the_settings_file_win_over_the_folder() {
        let scratch = Scratch::new("codes-win");
        let paths = backed_up(&scratch);
        let mut settings = Settings::default();
        with_codes(&mut settings);
        settings.save(&paths).expect("save");
        settings.api.admin_password_hash = Some("another-hash".to_owned());
        settings.api.queue_code_hash = None;
        settings
            .save(&Paths::rooted_at(scratch.path()))
            .expect("a version from before the folder");

        let (loaded, _) = Settings::load(&paths);
        assert_eq!(
            loaded.api.admin_password_hash.as_deref(),
            Some("another-hash")
        );
        assert!(loaded.api.queue_code_hash.is_none());
        let (again, _) = Settings::load(&paths);
        assert!(again.api.queue_code_hash.is_none());
    }

    /// A restored device has the settings and not the folder: a new PIN and a new id, and the
    /// owner's own settings as they were.
    #[test]
    fn a_restored_device_is_another_machine_with_the_same_settings() {
        let scratch = Scratch::new("codes-restored");
        let paths = backed_up(&scratch);
        let mut settings = Settings::default();
        settings.machine.name = "Living room".to_owned();
        with_codes(&mut settings);
        settings.save(&paths).expect("save");
        std::fs::remove_dir_all(paths.codes_dir.as_ref().expect("a folder")).expect("remove");

        let (restored, written) = Settings::load(&paths);
        assert!(written);
        assert_eq!(restored.machine.name, "Living room");
        assert!(!restored.machine.instance_id.is_empty());
        assert_ne!(restored.machine.instance_id, "0123456789abcdef");
        let pin = restored.api.admin_factory_pin.clone().expect("a new PIN");
        assert_ne!(pin, "314159");
        assert!(restored.api.queue_code_hash.is_none());

        let (again, _) = Settings::load(&paths);
        assert_eq!(again.api.admin_factory_pin, Some(pin), "and it is kept");
    }

    #[test]
    fn a_folder_that_cannot_be_written_leaves_the_codes_where_they_were() {
        let scratch = Scratch::new("codes-unwritable");
        let mut settings = Settings::default();
        with_codes(&mut settings);
        settings
            .save(&Paths::rooted_at(scratch.path()))
            .expect("the older version");
        // A file stands where the folder would.
        std::fs::write(scratch.path().join("codes"), b"").expect("write");

        let paths = backed_up(&scratch);
        let (loaded, written) = Settings::load(&paths);
        assert!(!written);
        assert_eq!(loaded.api.admin_factory_pin.as_deref(), Some("314159"));
        assert!(settings_text(&paths).contains("314159"), "nothing is lost");
    }

    #[test]
    fn codes_that_do_not_parse_are_kept_and_replaced() {
        let scratch = Scratch::new("codes-broken");
        let paths = backed_up(&scratch);
        let mut settings = Settings::default();
        with_codes(&mut settings);
        settings.save(&paths).expect("save");
        let file = file(&paths).expect("a file");
        std::fs::write(&file, "{ not json").expect("write");

        let (loaded, _) = Settings::load(&paths);
        assert!(loaded.api.admin_factory_pin.is_some());
        assert!(file.with_extension("json.bad").exists());
        assert!(file.exists(), "the new PIN is written down");
    }

    /// Every file of the machine's that must stay out of Android's backup is named in all three
    /// lists: the cloud backup, the copy to a new device, and the one older versions read. The
    /// owner's songs and banks are left out of the backup, whose limit is 25 MB, and stay in the
    /// copy, whose limit is 2 GB.
    #[test]
    fn the_android_backup_rules_leave_out_every_file_they_must() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../ports/machine/android/app/src/main/res/xml");
        let read = |name: &str| std::fs::read_to_string(folder.join(name)).expect("a rules file");
        let excluded = |text: &str, domain: &str| -> Vec<String> {
            let start = format!("<exclude domain=\"{domain}\" path=\"");
            text.lines()
                .filter_map(|line| line.trim().strip_prefix(&start))
                .filter_map(|rest| rest.strip_suffix("\" />"))
                .map(str::to_owned)
                .collect()
        };
        let newer = read("data_extraction_rules.xml");
        let (cloud, transfer) = newer.split_once("<device-transfer>").expect("two lists");
        let older = read("backup_rules.xml");
        for domain in ["file", "external"] {
            assert_eq!(excluded(cloud, domain), excluded(&older, domain));
        }

        let paths = Paths::rooted_at(Path::new(""));
        let songs = format!("{}/", paths.packages_dir().display());
        let banks = format!("{}/", paths.soundfonts_dir().display());
        assert_eq!(excluded(cloud, "external"), [songs.clone(), banks]);
        assert!(excluded(transfer, "external").is_empty());
        let mut kept_from_both = excluded(cloud, "file");
        assert_eq!(kept_from_both.pop(), Some(songs));
        assert_eq!(kept_from_both, excluded(transfer, "file"));

        let files = [
            paths.evening_file(),
            paths.evening_file().with_extension("json.bad"),
            paths.evening_previous_file(),
            paths.settings_file().with_extension("json.bad"),
            crate::firstrun::file(&paths),
        ];
        let folders = [
            paths.soundfonts_dir(),
            paths.stream_dir(),
            paths.logs_dir(),
            PathBuf::from("codes"),
            PathBuf::from("library"),
        ];
        let name = |path: &PathBuf| path.to_string_lossy().into_owned();
        let wanted = (files.iter().map(name)).chain(folders.iter().map(|at| name(at) + "/"));
        for path in wanted {
            assert!(kept_from_both.contains(&path), "{path} is not left out");
        }
        assert!(!kept_from_both.contains(&"settings.json".to_owned()));
    }

    /// Everywhere but on such a platform, one file holds everything.
    #[test]
    fn without_a_folder_the_codes_stay_in_the_settings_file() {
        let scratch = Scratch::new("codes-together");
        let paths = Paths::rooted_at(scratch.path());
        let mut settings = Settings::default();
        with_codes(&mut settings);
        settings.save(&paths).expect("save");
        let text = settings_text(&paths);
        for code in CODES {
            assert!(text.contains(code), "{code}");
        }
        assert!(!scratch.path().join("codes").exists());
    }
}
