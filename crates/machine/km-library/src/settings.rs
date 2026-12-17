//! What the library remembers between starts, in `settings.json`, and where its files are.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The folder under the per-user directories, and the name a portable copy's folder takes.
pub const APP_DIR: &str = "km-library";

/// The settings file's name, in the config folder.
pub const SETTINGS_FILE: &str = "settings.json";

/// What a library is called until its owner names it.
pub const DEFAULT_NAME: &str = "Song library";

/// Where the library keeps its files.
///
/// **Two folders, and one with `--data-dir`**, exactly as the machine's `Paths` are: settings in
/// the config folder, the catalog and the files it holds in the data folder. Every path the
/// library writes is named here and nowhere else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dirs {
    /// `settings.json`.
    pub config: PathBuf,
    /// The catalog, the packages, the wallpaper packs, the upload staging and the logs.
    pub data: PathBuf,
}

impl Dirs {
    /// Everything in one folder, which is what `--data-dir` asks for.
    pub fn at(dir: impl Into<PathBuf>) -> Self {
        let dir = dir.into();
        Self {
            config: dir.clone(),
            data: dir,
        }
    }

    /// The per-user directories, or the folder beside a portable copy.
    ///
    /// `None` where the platform names no home directory; `--data-dir` is then the only way.
    pub fn discover() -> Option<Self> {
        km_dirs::for_app(APP_DIR).map(|dirs| Self {
            config: dirs.config,
            data: dirs.data,
        })
    }

    /// The settings file.
    pub fn settings_file(&self) -> PathBuf {
        self.config.join(SETTINGS_FILE)
    }

    /// The catalog.
    pub fn catalog_file(&self) -> PathBuf {
        self.data.join("library.sqlite")
    }

    /// The packages folder, which is scanned and which an upload is copied into.
    pub fn packages_dir(&self) -> PathBuf {
        self.data.join("packages")
    }

    /// The wallpaper packs, served to every machine for mirroring.
    pub fn wallpapers_dir(&self) -> PathBuf {
        self.data.join("wallpapers")
    }

    /// Where an upload lands while it arrives. Emptied at each upload and at each start.
    pub fn upload_dir(&self) -> PathBuf {
        self.data.join("upload")
    }

    /// The log files.
    pub fn logs_dir(&self) -> PathBuf {
        self.data.join("logs")
    }

    /// The window's webview profile, on Windows and macOS. Here rather than beside the executable,
    /// so an installed folder does not grow a browser profile inside itself.
    pub fn webview_dir(&self) -> PathBuf {
        self.data.join("webview")
    }
}

/// The settings file.
///
/// **Folders, never a content file**: `package_dirs` and `linked_packages_dir` name folders, and
/// nothing here names a package. See the non-goal in `CLAUDE.md`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// This library's id, which a machine anchors on. Generated once, at the first start.
    pub id: String,
    /// What a list calls it.
    pub name: String,
    /// The admin password's hash.
    pub admin_password_hash: Option<String>,
    /// The PIN the library generated, while it is still the password in force.
    ///
    /// Printed at every start until the owner sets their own; cleared when they do.
    pub admin_factory_pin: Option<String>,
    /// The read password's hash, or `None` for a library anybody on the network may read.
    pub read_password_hash: Option<String>,
    /// Bumped to sign every admin out at once.
    pub session_epoch: u64,
    /// The bank each package was given. The library assigns the banks for every machine.
    pub package_banks: BTreeMap<String, u16>,
    /// Folders scanned after the library's own packages folder, in order.
    pub package_dirs: Vec<PathBuf>,
    /// The folder linked packages read their song files from, if they are welcome at all.
    pub linked_packages_dir: Option<PathBuf>,
    /// Whether the first start has asked about starting at sign-in, on macOS where it asks.
    ///
    /// **That it asked, and never the answer**: whether the library starts at sign-in is the
    /// operating system's to say, and a copy here would be a second answer that could disagree.
    /// See `crate::autostart`.
    pub autostart_asked: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            id: km_api::discover::new_instance_id(),
            name: DEFAULT_NAME.to_owned(),
            admin_password_hash: None,
            admin_factory_pin: None,
            read_password_hash: None,
            session_epoch: 0,
            package_banks: BTreeMap::new(),
            package_dirs: Vec::new(),
            linked_packages_dir: None,
            autostart_asked: false,
        }
    }
}

impl Settings {
    /// Reads the settings file, or the defaults when there is none.
    ///
    /// # Errors
    ///
    /// A file that is there and will not read. A library that silently started over would hand
    /// out a new id and new banks, which every machine would then disagree with.
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|error| anyhow::anyhow!("{} could not be read: {error}", path.display())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(anyhow::anyhow!("{}: {error}", path.display())),
        }
    }

    /// Writes the settings file whole.
    ///
    /// # Errors
    ///
    /// A folder or file that cannot be written.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut bytes = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        bytes.push(b'\n');
        km_api::files::replace(path, &bytes)
    }

    /// Gives a library with no admin password one it generated, and returns the PIN.
    ///
    /// `None` when there is already a password, whichever kind.
    ///
    /// # Panics
    ///
    /// If the PIN cannot be hashed, which happens only without entropy: a library that cannot make
    /// a password cannot be administered at all.
    pub fn ensure_admin_password(&mut self) -> Option<String> {
        if self.admin_password_hash.is_some() {
            return None;
        }
        let pin = km_api::auth::generate_factory_pin();
        self.admin_password_hash =
            Some(km_api::AdminAuth::hash_password(&pin).expect("a generated PIN must hash"));
        self.admin_factory_pin = Some(pin.clone());
        Some(pin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_path_the_library_writes_is_inside_its_folders() {
        let dirs = Dirs::at("/srv/km-library");
        for path in [
            dirs.settings_file(),
            dirs.catalog_file(),
            dirs.packages_dir(),
            dirs.wallpapers_dir(),
            dirs.upload_dir(),
            dirs.logs_dir(),
            dirs.webview_dir(),
        ] {
            assert!(path.starts_with("/srv/km-library"), "{}", path.display());
        }
    }

    #[test]
    fn a_first_start_generates_a_pin_and_a_later_one_keeps_it() {
        let mut settings = Settings::default();
        let pin = settings
            .ensure_admin_password()
            .expect("a PIN at first start");
        assert_eq!(pin.len(), 6);
        assert_eq!(settings.admin_factory_pin.as_deref(), Some(pin.as_str()));
        assert!(
            settings.ensure_admin_password().is_none(),
            "the PIN is kept"
        );
    }

    #[test]
    fn settings_round_trip_and_tolerate_a_missing_field() {
        let scratch = km_testkit::Scratch::new("library-settings");
        let path = scratch.join(SETTINGS_FILE);
        let mut settings = Settings::default();
        settings.package_banks.insert("vol1".to_owned(), 7);
        settings.save(&path).expect("save");
        assert_eq!(Settings::load(&path).expect("load"), settings);

        std::fs::write(&path, br#"{"id":"abc"}"#).expect("write");
        let partial = Settings::load(&path).expect("load a partial file");
        assert_eq!(partial.id, "abc");
        assert_eq!(partial.name, DEFAULT_NAME);
        assert!(
            !partial.autostart_asked,
            "a library from before the question has not been asked it"
        );
    }

    #[test]
    fn that_the_first_start_asked_is_remembered_and_nothing_else_about_it() {
        let scratch = km_testkit::Scratch::new("library-settings-asked");
        let path = scratch.join(SETTINGS_FILE);
        let settings = Settings {
            autostart_asked: true,
            ..Settings::default()
        };
        settings.save(&path).expect("save");
        assert!(Settings::load(&path).expect("load").autostart_asked);

        let written = std::fs::read_to_string(&path).expect("read");
        let keys: Vec<&str> = written
            .lines()
            .filter_map(|line| line.trim().strip_prefix('"')?.split('"').next())
            .filter(|key| key.contains("autostart"))
            .collect();
        assert_eq!(
            keys,
            ["autostart_asked"],
            "the registration itself is the system's, never a setting"
        );
    }
}
