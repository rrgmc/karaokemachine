//! Unpacking the APK's bundled assets into app-private storage, backed by [`sm_android::assets`].

pub(crate) use sm_android::assets::{departed, is_safe_asset_path};

/// Unpacks the bundled assets into `paths.asset_dir` if they are missing or out of date.
///
/// Reports rather than fails: every asset has a documented fallback.
#[cfg(target_os = "android")]
pub fn unpack(paths: &crate::settings::Paths) {
    sm_android::assets::unpack(&paths.asset_dir, |path| {
        sdl3::iostream::IOStream::from_file(path, "rb")
            .map_err(|error| std::io::Error::other(format!("APK asset: {error}")))
    });
}
