//! The installed remote's check for a newer release.
//!
//! Behind the `updates` feature, for both remotes: the one with pages and the native apps.

use std::path::Path;

/// Whether the store that installed this program updates it, given the name Android has for it.
pub use km_updates::updated_by_store;

/// The remote's update check, not started yet.
///
/// **The release page, never a file.** `update.json` maps one download per platform, and that is
/// the machine's; the remote's own carrier sits beside it on the page. **The switch is kept in the
/// bookkeeping file**, because a daily check is a fact about the installation, and the web pages'
/// preferences are cookies, one set per browser. On until somebody turns it off, as the decision
/// `The machine and the remote say when a newer release is out` says.
#[must_use]
pub fn checker(data_dir: &Path, manifest_url: String, from_store: bool) -> km_updates::Checker {
    km_updates::Checker::new(km_updates::Config {
        app: "km-remote".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        data_dir: data_dir.to_path_buf(),
        automatic: true,
        keeps_switch: true,
        downloads: km_updates::Downloads::ReleasePage,
        manifest_url,
        from_store,
    })
}
