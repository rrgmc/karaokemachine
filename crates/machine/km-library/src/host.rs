//! The library as `km_install`'s host and as `km_api`'s controller.
//!
//! **The catalog half is the machine's own.** [`LibraryHost`] is a [`km_install::Host`] over the
//! library's settings and folders, so a package installs, takes a bank and is reconciled exactly as
//! on a machine, and [`km_install::HostCatalog`] over it is what every catalog route answers from.
//!
//! **The controller half is a library's**, which has no screen and no sound. It answers what the
//! shared routes ask of a controller — the wallpaper packs, the uploads, the admin password — and
//! refuses the rest with a 409 that says a library does not do that. None of those refusals is
//! reachable through the library's own router, which mounts only the shared routes; they are there
//! because the trait is the machine's.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use km_api::machine::{
    AudioOutputs, Audition, ControlError, DemoState, EveningState, Picture,
    Settings as ApiSettings, SettingsPatch, Snapshot, SoundFontStatus, TransportCommand, Upload,
    WallpaperSource, WallpaperState,
};
use km_install::wallpapers::{is_pack, move_into, packs_in, picture_id, pictures_in};
use km_install::{CatalogHost, Installer};
use km_kmpkg::Package;
use km_queue::evening::{Proof, Request, RequestError, RequestedSong};
use km_queue::mics::{MicChannel, MicPatch};
use km_queue::queue::{QueueEntry, QueueRequest};
use km_queue::seats::{Issued, Seat, SeatError, SeatName};

use crate::settings::{Dirs, Settings};

/// What a library says when asked to do something only a machine does.
fn not_a_library(what: &str) -> ControlError {
    ControlError::Unavailable(format!("a song library has no {what}").into())
}

/// The library's catalog, folders and settings.
pub struct LibraryHost {
    dirs: Dirs,
    installer: Installer,
    settings: Mutex<Settings>,
}

impl std::fmt::Debug for LibraryHost {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("LibraryHost")
            .field("dirs", &self.dirs)
            .finish_non_exhaustive()
    }
}

impl LibraryHost {
    /// A host over an open catalog and loaded settings.
    pub fn new(dirs: Dirs, installer: Installer, settings: Settings) -> Self {
        Self {
            dirs,
            installer,
            settings: Mutex::new(settings),
        }
    }

    /// Where the library keeps its files.
    pub fn dirs(&self) -> &Dirs {
        &self.dirs
    }

    /// The settings, locked. Never held across a call into the installer.
    pub fn lock_settings(&self) -> MutexGuard<'_, Settings> {
        self.settings
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// A copy of the settings.
    pub fn settings(&self) -> Settings {
        self.lock_settings().clone()
    }

    /// Changes the settings and writes them down at once.
    ///
    /// Straight to disk, for the machine's reason: a password or a bank that came back changed
    /// after a power cut would be a library that silently forgot what it told every machine.
    pub fn change(&self, change: impl FnOnce(&mut Settings)) -> Result<(), ControlError> {
        let snapshot = {
            let mut settings = self.lock_settings();
            change(&mut settings);
            settings.clone()
        };
        snapshot
            .save(&self.dirs.settings_file())
            .map_err(|error| ControlError::Failed(format!("could not write settings: {error}")))
    }

    /// The installed package with this id, and its file.
    pub fn package_file(&self, id: &str) -> Option<PathBuf> {
        self.installer
            .lock_library()
            .packages()
            .ok()?
            .into_iter()
            .find(|package| package.id == id)
            .map(|package| PathBuf::from(package.path))
    }

    /// The linked package with this id, opened, and the folder its files are read from.
    pub fn linked_package(&self, id: &str) -> Option<(Package, PathBuf)> {
        let path = self.package_file(id)?;
        let package = Package::open(&path).ok()?;
        if !package.is_linked() {
            return None;
        }
        let folder = self.lock_settings().linked_packages_dir.clone()?;
        Some((package, folder))
    }

    /// Whether a path is one of this library's own files, inside one of its own folders.
    fn is_mine(&self, path: &Path) -> bool {
        let tidy = km_install::tidy(path);
        [self.dirs.packages_dir(), self.dirs.wallpapers_dir()]
            .iter()
            .any(|dir| tidy.parent() == Some(km_install::tidy(dir).as_path()))
    }

    /// The wallpaper packs, one row per file.
    fn pictures(&self) -> Vec<Picture> {
        packs_in(&self.dirs.wallpapers_dir())
            .into_iter()
            .filter_map(|path| {
                let id = picture_id(&path)?;
                let name = path.file_name()?.to_str()?.to_owned();
                Some(Picture {
                    id,
                    name,
                    images: pictures_in(&path),
                    bytes: std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0),
                    why_not_removable: None,
                })
            })
            .collect()
    }
}

impl km_install::Host for LibraryHost {
    /// None: a library names no file by hand.
    fn named_packages(&self) -> Vec<PathBuf> {
        Vec::new()
    }

    /// Its own packages folder first, then any the owner named.
    fn package_dirs(&self) -> Vec<PathBuf> {
        let mut dirs = vec![self.dirs.packages_dir()];
        dirs.extend(self.lock_settings().package_dirs.iter().cloned());
        dirs
    }

    fn recorded_bank(&self, package_id: &str) -> Option<u16> {
        self.lock_settings().package_banks.get(package_id).copied()
    }

    fn recorded_banks(&self) -> Vec<u16> {
        self.lock_settings()
            .package_banks
            .values()
            .copied()
            .collect()
    }

    fn record_bank(&self, package_id: &str, bank: u16) {
        if let Err(error) = self.change(|settings| {
            settings.package_banks.insert(package_id.to_owned(), bank);
        }) {
            tracing::error!(%error, package = package_id, "could not write a bank down");
        }
    }

    fn forget_bank(&self, package_id: &str) {
        if !self.lock_settings().package_banks.contains_key(package_id) {
            return;
        }
        if let Err(error) = self.change(|settings| {
            settings.package_banks.remove(package_id);
        }) {
            tracing::error!(%error, package = package_id, "could not release a bank");
        }
    }

    /// A package that bundles its files always; a linked one only with a folder to read from.
    fn admit(&self, package: &Package) -> Result<(), String> {
        if !package.is_linked() || self.lock_settings().linked_packages_dir.is_some() {
            return Ok(());
        }
        Err(
            "it is a linked package, and this library has no folder for linked packages: set \
             linked_packages_dir in its settings.json"
                .to_owned(),
        )
    }

    fn linked_folder(&self) -> Result<PathBuf, String> {
        match self.lock_settings().linked_packages_dir.clone() {
            Some(dir) if dir.is_dir() => Ok(dir),
            Some(dir) => Err(format!(
                "the folder for linked packages, {}, does not exist",
                dir.display()
            )),
            None => Err("this library has no folder for linked packages".to_owned()),
        }
    }

    /// Never: nothing plays on a library, so no queue holds its numbers.
    ///
    /// A machine copying the catalog follows `catalog_version` and replaces its copy whole, so a
    /// renumbering reaches it as a new catalog rather than under a live queue.
    fn busy(&self) -> bool {
        false
    }

    fn why_not_removable(&self, path: &Path) -> Option<String> {
        if self.is_mine(path) {
            return None;
        }
        Some(format!(
            "\"{}\" is not in the library's own packages folder, so it is not the library's to \
             delete: remove the file yourself, and the next pass will drop its songs",
            path.display()
        ))
    }
}

impl CatalogHost for LibraryHost {
    fn installer(&self) -> &Installer {
        &self.installer
    }

    fn packages_write_dir(&self) -> PathBuf {
        self.dirs.packages_dir()
    }
}

impl km_api::Controller for LibraryHost {
    fn snapshot(&self) -> Snapshot {
        Snapshot::default()
    }

    fn queue(&self) -> Vec<QueueEntry> {
        Vec::new()
    }

    fn queue_add(&self, _request: QueueRequest) -> Result<u64, ControlError> {
        Err(not_a_library("queue"))
    }

    fn queue_remove(&self, _id: u64) -> Result<QueueEntry, ControlError> {
        Err(not_a_library("queue"))
    }

    fn queue_move(&self, _id: u64, _to_index: usize) -> Result<(), ControlError> {
        Err(not_a_library("queue"))
    }

    fn queue_clear(&self) -> Result<usize, ControlError> {
        Err(not_a_library("queue"))
    }

    fn seats(&self) -> Vec<Seat> {
        Vec::new()
    }

    fn seat_register(
        &self,
        _device: &str,
        _name: Option<SeatName>,
        _token: String,
    ) -> Result<Issued, SeatError> {
        Err(SeatError::NotFound)
    }

    fn seat_rename(&self, _id: u64, _token: &str, _name: SeatName) -> Result<Seat, SeatError> {
        Err(SeatError::NotFound)
    }

    fn seat_open(&self, _id: u64) -> Result<Seat, SeatError> {
        Err(SeatError::NotFound)
    }

    fn seat_create(&self, _name: Option<SeatName>) -> Result<Seat, SeatError> {
        Err(SeatError::NotFound)
    }

    fn seat_remove(&self, _id: u64) -> Result<Seat, SeatError> {
        Err(SeatError::NotFound)
    }

    fn seat_merge(&self, _from: u64, _into: u64) -> Result<Seat, SeatError> {
        Err(SeatError::NotFound)
    }

    fn requests(&self) -> Vec<Request> {
        Vec::new()
    }

    fn request_add(
        &self,
        _seat: u64,
        _proof: Proof<'_>,
        _song: RequestedSong,
    ) -> Result<Request, RequestError> {
        Err(RequestError::Closed)
    }

    fn request_withdraw(&self, _id: u64, _token: &str) -> Result<Request, RequestError> {
        Err(RequestError::Closed)
    }

    fn request_decline(&self, _id: u64) -> Result<Request, RequestError> {
        Err(RequestError::Closed)
    }

    fn request_accept(&self, _id: u64, _next: bool) -> Result<Request, RequestError> {
        Err(RequestError::Closed)
    }

    fn evening(&self) -> EveningState {
        EveningState::default()
    }

    fn set_accepting(&self, _accepting: bool) {}

    fn evening_reset(&self) {}

    fn transport(&self, _command: TransportCommand) -> Result<(), ControlError> {
        Err(not_a_library("player"))
    }

    fn update_settings(&self, _patch: &SettingsPatch) -> Result<ApiSettings, ControlError> {
        Err(not_a_library("player"))
    }

    fn mics(&self) -> Vec<MicChannel> {
        Vec::new()
    }

    fn update_mic(&self, _id: &str, _patch: &MicPatch) -> Result<MicChannel, ControlError> {
        Err(not_a_library("microphones"))
    }

    fn audio_outputs(&self) -> Result<AudioOutputs, ControlError> {
        Err(not_a_library("sound"))
    }

    fn set_audio_output(&self, _id: &str) -> Result<AudioOutputs, ControlError> {
        Err(not_a_library("sound"))
    }

    fn soundfont(&self) -> SoundFontStatus {
        SoundFontStatus::default()
    }

    fn set_soundfont(&self, _id: &str) -> Result<(), ControlError> {
        Err(not_a_library("SoundFonts"))
    }

    fn fetch_soundfont(&self, _id: &str) -> Result<(), ControlError> {
        Err(not_a_library("SoundFonts"))
    }

    fn delete_soundfont(&self, _id: &str) -> Result<(), ControlError> {
        Err(not_a_library("SoundFonts"))
    }

    fn set_demo(&self, _enabled: bool, _persist: bool) -> Result<DemoState, ControlError> {
        Err(not_a_library("demo"))
    }

    fn start_demo_song(&self) -> Result<DemoState, ControlError> {
        Err(not_a_library("demo"))
    }

    fn set_session_epoch(&self, epoch: u64) -> Result<(), ControlError> {
        self.change(|settings| settings.session_epoch = epoch)
    }

    fn set_room_access(&self, _room: km_api::Access) -> Result<(), ControlError> {
        Err(not_a_library("room"))
    }

    fn set_access_code(
        &self,
        _level: km_api::Access,
        _hash: Option<String>,
    ) -> Result<(), ControlError> {
        Err(not_a_library("room"))
    }

    fn set_debug_enabled(&self, _enabled: bool) -> Result<(), ControlError> {
        Err(not_a_library("debugging mode"))
    }

    fn set_dev_remote_enabled(&self, _enabled: bool) -> Result<(), ControlError> {
        Err(not_a_library("development console"))
    }

    fn set_machine_name(&self, name: &str) -> Result<(), ControlError> {
        self.change(|settings| name.clone_into(&mut settings.name))
    }

    fn set_machine_locale(&self, _locale: sm_locale::Locale) -> Result<(), ControlError> {
        Err(not_a_library("screen"))
    }

    /// The packs, counted: a library shows no picture, so nothing is current.
    fn wallpapers(&self) -> WallpaperState {
        let pictures = self.pictures();
        WallpaperState {
            count: pictures.iter().map(|picture| picture.images).sum(),
            source: WallpaperSource::Owner,
            ..WallpaperState::default()
        }
    }

    fn next_wallpaper(&self) -> Result<(), ControlError> {
        Err(not_a_library("screen"))
    }

    fn wallpaper_pictures(&self) -> Vec<Picture> {
        self.pictures()
    }

    /// Removes a pack, found by a fresh listing rather than by joining the id onto the folder.
    fn delete_wallpaper(&self, id: &str) -> Result<(), ControlError> {
        let path = packs_in(&self.dirs.wallpapers_dir())
            .into_iter()
            .find(|path| picture_id(path).as_deref() == Some(id))
            .ok_or_else(|| ControlError::Rejected(format!("no wallpaper called {id}")))?;
        std::fs::remove_file(&path).map_err(|error| {
            ControlError::Rejected(format!("{} could not be removed: {error}", path.display()))
        })?;
        tracing::info!(pack = %path.display(), id, "removed a wallpaper pack");
        Ok(())
    }

    fn play_file(&self, _path: &Path, _decided: &Audition<'_>) -> Result<(), ControlError> {
        Err(not_a_library("player"))
    }

    fn open_audition(&self) -> Result<PathBuf, ControlError> {
        Err(not_a_library("player"))
    }

    /// Written down at once, the PIN beside it, for the machine's reason: a hash stored without
    /// clearing a stale PIN would leave the library printing a code that no longer works.
    fn set_admin_password(
        &self,
        hash: Option<String>,
        factory_pin: Option<String>,
    ) -> Result<(), ControlError> {
        let generated = factory_pin.is_some();
        self.change(|settings| {
            settings.admin_password_hash = hash;
            settings.admin_factory_pin = factory_pin;
        })?;
        tracing::info!(generated, "the admin password was written to settings");
        Ok(())
    }

    fn open_upload(&self) -> Result<PathBuf, ControlError> {
        let dir = self.dirs.upload_dir();
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).map_err(|error| {
            ControlError::Unavailable(
                format!("could not make a folder for the upload: {error}").into(),
            )
        })?;
        Ok(dir)
    }

    fn accept_upload(&self, kind: Upload, staged: &Path) -> Result<String, ControlError> {
        match kind {
            // The machine's copy policy and the machine's install, from `km_install`.
            Upload::Package => {
                let (destination, _id) = km_install::adopt(self, &self.dirs.packages_dir(), staged)
                    .map_err(ControlError::Rejected)?;
                let report = self
                    .installer
                    .install(self, &destination)
                    .map_err(|error| ControlError::Unavailable(error.to_string().into()))?;
                Ok(km_api::dto::InstallReportDto::from(&report).sentence())
            }
            Upload::Wallpaper => {
                if !is_pack(staged) {
                    return Err(ControlError::Rejected(
                        "a wallpaper is a .zip pack of pictures".to_owned(),
                    ));
                }
                let name = move_into(&self.dirs.wallpapers_dir(), staged)?;
                Ok(format!("added \"{name}\""))
            }
            // **No banks on a library.** A machine needs its bank before its first note, on an
            // evening the library is switched off too. See `SoundFonts stay on each machine`.
            Upload::SoundFont => Err(ControlError::Rejected(
                "a song library does not store SoundFonts: send it to each machine".to_owned(),
            )),
        }
    }

    fn play_audition(&self, _name: &str, _decided: &Audition<'_>) -> Result<(), ControlError> {
        Err(not_a_library("player"))
    }
}
