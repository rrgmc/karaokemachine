//! Where a program keeps its files: the per-user directories, or a folder beside a portable copy.
//!
//! **Every program asks here, and nothing else names a per-user directory.** The rule this serves is
//! `A portable copy keeps its state beside its programs` in `docs/decisions/distribution.md`. A
//! portable copy must never read or write the per-user directories, and a rule of *never* holds
//! only where one function gives the answer. `clippy.toml` refuses `ProjectDirs::from` anywhere
//! else.
//!
//! # What makes a copy portable
//!
//! **A file named [`MARKER`] beside the executable.** The portable archive carries it, and a setup
//! program does not. So one build serves both, and the folder says which one it is.
//!
//! A portable copy keeps everything under [`DATA_FOLDER`] beside the executable, one folder per
//! program. Settings and data share that folder, and the cache takes a folder inside it.
//!
//! **This crate names directories and creates none.** A program creates its own, and reports its
//! own failure. A portable folder that cannot be written is therefore an error at the program that
//! tried, and never a quiet return to the per-user directories.
//!
//! # Library mode
//!
//! **[`library_files`] names every file a machine writes while it takes its songs from a library**,
//! all of them below `library/<library id>/` in its data directory. Naming them in one function is
//! what lets a test show that library mode and local mode share no file.
//!
//! # Where the marker counts
//!
//! **Windows and Linux.** A macOS bundle is sealed by its signature and cannot hold files that
//! change, so macOS reads no marker.

use std::path::{Path, PathBuf};

/// The file that makes the folder holding it a portable copy.
pub const MARKER: &str = "karaokemachine-portable.txt";

/// The folder beside the executable where a portable copy keeps every program's files.
pub const DATA_FOLDER: &str = "data";

/// The three directories one program keeps its files in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dirs {
    /// Settings, and what a person chose.
    pub config: PathBuf,
    /// What the program built up: a catalog, packages, logs.
    pub data: PathBuf,
    /// What can be deleted and made again.
    pub cache: PathBuf,
    /// Whether these are beside the executable.
    pub portable: bool,
}

/// The directories of the program named `app`, for the executable that is running.
///
/// `None` when the copy is not portable and the platform names no home directory.
#[must_use]
pub fn for_app(app: &str) -> Option<Dirs> {
    from(exe_dir().as_deref(), app)
}

/// Whether the executable that is running belongs to a portable copy.
#[must_use]
pub fn is_portable() -> bool {
    portable_root(exe_dir().as_deref()).is_some()
}

/// The directories of `app`, decided from the executable's folder.
///
/// Kept apart from reading `current_exe`, so a test can ask about a folder it made.
#[must_use]
pub fn from(exe_dir: Option<&Path>, app: &str) -> Option<Dirs> {
    if let Some(root) = portable_root(exe_dir) {
        let own = root.join(app);
        // One folder for settings and data, as `--data-dir` gives. A person who opens the folder
        // finds `packages` one level down, and no file of one kind shares a name with the other.
        return Some(Dirs {
            config: own.clone(),
            cache: own.join("cache"),
            data: own,
            portable: true,
        });
    }
    per_user(app)
}

/// The folder a portable copy keeps its files in, or `None` when `exe_dir` is not a portable copy.
#[must_use]
pub fn portable_root(exe_dir: Option<&Path>) -> Option<PathBuf> {
    if !cfg!(any(windows, target_os = "linux")) {
        return None;
    }
    let dir = exe_dir?;
    dir.join(MARKER).is_file().then(|| dir.join(DATA_FOLDER))
}

/// The folder below a machine's data directory that library mode keeps everything in.
pub const LIBRARY_FOLDER: &str = "library";

/// The longest library id [`library_files`] takes. An id is sixteen hex digits today.
pub const MAX_LIBRARY_ID: usize = 64;

/// Every file and folder a machine writes while it takes its songs from one library.
///
/// **One answer, so that "the two modes write no file in common" holds where it is decided.** The
/// rule is `A machine takes its songs from its own folders or from one library, never both` in
/// `docs/decisions/library.md`. Each path is below `<data>/library/<library id>/`, and
/// [`LibraryFiles::all`] lists them for the test that says so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryFiles {
    /// `<data>/library/<library id>`, holding everything below.
    pub root: PathBuf,
    /// The copy of the library's catalog. Never the machine's own `library.sqlite`.
    pub catalog: PathBuf,
    /// Where a new copy of the catalog is gathered page by page, before it replaces [`Self::catalog`]
    /// in one transaction. Removed once it has.
    pub catalog_incoming: PathBuf,
    /// Song bytes fetched when a song is queued.
    pub cache: PathBuf,
    /// The copy of the library's wallpaper packs.
    pub wallpapers: PathBuf,
    /// The read token the library issued, when it has a read password.
    pub token: PathBuf,
    /// The evening kept across a restart while on this library.
    pub evening: PathBuf,
    /// The earlier copy of [`Self::evening`].
    pub evening_previous: PathBuf,
}

impl LibraryFiles {
    /// Every path above, for a check that walks them all.
    #[must_use]
    pub fn all(&self) -> [&Path; 8] {
        [
            &self.root,
            &self.catalog,
            &self.catalog_incoming,
            &self.cache,
            &self.wallpapers,
            &self.token,
            &self.evening,
            &self.evening_previous,
        ]
    }
}

/// The files library mode writes for the library `library_id`, below the data directory `data`.
///
/// `None` for an id that cannot be one folder name: empty, longer than [`MAX_LIBRARY_ID`], or
/// holding anything but ASCII letters, digits, `-` and `_`. **The id arrives from the network**, in
/// a library's advert, so it is checked here and not trusted to be well formed. A `..` or a
/// separator would otherwise put a library's files outside [`LIBRARY_FOLDER`].
#[must_use]
pub fn library_files(data: &Path, library_id: &str) -> Option<LibraryFiles> {
    let well_formed = !library_id.is_empty()
        && library_id.len() <= MAX_LIBRARY_ID
        && library_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
    if !well_formed {
        return None;
    }
    let root = data.join(LIBRARY_FOLDER).join(library_id);
    Some(LibraryFiles {
        catalog: root.join("catalog.sqlite"),
        catalog_incoming: root.join("catalog.incoming.sqlite"),
        cache: root.join("cache"),
        wallpapers: root.join("wallpapers"),
        token: root.join("token"),
        evening: root.join("evening.json"),
        evening_previous: root.join("evening.previous.json"),
        root,
    })
}

/// The folder holding the executable that is running.
fn exe_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    exe.parent().map(Path::to_path_buf)
}

/// The platform's per-user directories for `app`.
#[allow(clippy::disallowed_methods)]
fn per_user(app: &str) -> Option<Dirs> {
    let dirs = directories::ProjectDirs::from("", "", app)?;
    Some(Dirs {
        config: dirs.config_dir().to_path_buf(),
        data: dirs.data_dir().to_path_buf(),
        cache: dirs.cache_dir().to_path_buf(),
        portable: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An empty folder of this test's own, under the build's scratch directory.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("km-dirs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        dir
    }

    #[test]
    fn a_folder_without_the_marker_takes_the_per_user_directories() {
        let dir = scratch("plain");
        assert_eq!(portable_root(Some(&dir)), None);
        assert_eq!(from(Some(&dir), "km-example"), per_user("km-example"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn no_executable_folder_is_not_a_portable_copy() {
        assert_eq!(portable_root(None), None);
    }

    #[cfg(any(windows, target_os = "linux"))]
    #[test]
    fn a_folder_with_the_marker_keeps_everything_beside_the_executable() {
        let dir = scratch("portable");
        std::fs::write(dir.join(MARKER), "").expect("the marker");

        let dirs = from(Some(&dir), "km-example").expect("a portable copy always has an answer");
        let own = dir.join(DATA_FOLDER).join("km-example");
        assert!(dirs.portable);
        assert_eq!(dirs.config, own);
        assert_eq!(dirs.data, own);
        assert_eq!(dirs.cache, own.join("cache"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(any(windows, target_os = "linux"))]
    #[test]
    fn two_programs_in_one_portable_copy_keep_apart() {
        let dir = scratch("two");
        std::fs::write(dir.join(MARKER), "").expect("the marker");

        let one = from(Some(&dir), "km-one").expect("an answer");
        let two = from(Some(&dir), "km-two").expect("an answer");
        assert_ne!(one.config, two.config);
        assert_ne!(one.cache, two.cache);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(any(windows, target_os = "linux"))]
    #[test]
    fn a_folder_named_like_the_marker_is_not_the_marker() {
        let dir = scratch("folder");
        std::fs::create_dir_all(dir.join(MARKER)).expect("a folder");
        assert_eq!(portable_root(Some(&dir)), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn every_library_mode_file_is_below_the_library_folder() {
        let data = Path::new("data");
        let below = data.join(LIBRARY_FOLDER);
        for id in [
            "3f9a0c21d4e5b6a7",
            "a",
            "living-room_2",
            &"f".repeat(MAX_LIBRARY_ID),
        ] {
            let files = library_files(data, id).expect("a well-formed id");
            assert_eq!(files.root, below.join(id));
            for path in files.all() {
                assert!(
                    path.starts_with(&files.root),
                    "{} is outside {}",
                    path.display(),
                    files.root.display()
                );
            }
            // No two are the same file, and none is the machine's own catalog or folders.
            let all = files.all();
            for (index, path) in all.iter().enumerate() {
                assert!(!all[index + 1..].contains(path), "{} twice", path.display());
                for local in ["library.sqlite", "packages", "wallpapers", "evening.json"] {
                    assert_ne!(*path, data.join(local));
                }
            }
        }
    }

    #[test]
    fn an_id_that_is_not_one_folder_name_has_no_files() {
        let data = Path::new("data");
        for id in [
            "",
            ".",
            "..",
            "../x",
            "a/b",
            "a\\b",
            "/abs",
            "C:",
            "a b",
            "caf\u{e9}",
            &"f".repeat(MAX_LIBRARY_ID + 1),
        ] {
            assert_eq!(library_files(data, id), None, "{id:?}");
        }
    }

    #[cfg(not(any(windows, target_os = "linux")))]
    #[test]
    fn this_platform_reads_no_marker() {
        let dir = scratch("ignored");
        std::fs::write(dir.join(MARKER), "").expect("the marker");
        assert_eq!(portable_root(Some(&dir)), None);
        let _ = std::fs::remove_dir_all(dir);
    }
}
