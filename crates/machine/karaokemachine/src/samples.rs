//! The sample songs the phone apps carry, for somebody who has no songs yet.
//!
//! One small `.kmpkg`, built by `tools/dist/carols.sh`: this project's own song and sixteen
//! public-domain carols. **Nothing installs it unasked.** The idle screen offers it with a button
//! while the catalog is empty, and a press hands it to the installer a dropped file reaches, so it
//! is a package like any other afterwards and is removed like any other. See
//! `The phone apps carry sample songs` in `docs/decisions/repository.md`.
//!
//! **Whether this copy carries it is asked of the app's own files**, not of the platform. Only the
//! iOS app and the Android phone app stage it, so every other carrier answers no by not having it.

use std::path::PathBuf;

use crate::settings::Paths;

/// Where the package is among the bundled assets. `tools/port/machine/{ios,android}/assets.sh`
/// put it there.
const SUBPATH: &str = "samples/sample-songs.kmpkg";

/// An APK's assets are not files, so Android has an answer of its own.
#[cfg(target_os = "android")]
#[path = "samples/android.rs"]
mod carried;
#[cfg(not(target_os = "android"))]
#[path = "samples/file.rs"]
mod carried;

/// Whether this copy of the app has sample songs to offer on this device.
pub(crate) fn offered(paths: &Paths) -> bool {
    carried::offered(paths)
}

/// The package as a file the installer can read. The error is a sentence for the screen.
pub(crate) fn package(paths: &Paths) -> Result<PathBuf, String> {
    carried::package(paths)
}

#[cfg(all(test, not(target_os = "android")))]
mod tests {
    use super::*;

    #[test]
    fn they_are_offered_only_where_the_app_carries_them() {
        let scratch = km_testkit::Scratch::new("samples");
        let paths = Paths::rooted_at(scratch.path());
        assert!(!offered(&paths));

        let file = paths.asset_dir.join(SUBPATH);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, b"a package").unwrap();
        assert!(offered(&paths));
        assert_eq!(package(&paths), Ok(file));
    }
}
