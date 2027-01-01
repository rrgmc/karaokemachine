//! Where the bundled assets are ordinary files: an iOS bundle, and a desktop, which carries none.

use std::path::PathBuf;

use crate::settings::Paths;

/// Whether the package is among the assets.
pub(super) fn offered(paths: &Paths) -> bool {
    paths.asset_dir.join(super::SUBPATH).is_file()
}

/// The package where it lies. The installer copies it out of the bundle.
pub(super) fn package(paths: &Paths) -> Result<PathBuf, String> {
    Ok(paths.asset_dir.join(super::SUBPATH))
}
