//! Whether a newer release is out: the machine's side of `km-updates`.
//!
//! **The second thing in the machine that opens an outbound socket**, after [`crate::fetch`], and
//! the only one nobody asked for. `Nothing downloads` was narrowed to allow it, and what keeps it
//! narrow is enforced in `km-updates`: one small file at most once a day, on a thread of its own,
//! installing nothing, and a failure that changes nothing. The decision is
//! `The machine and the remote say when a newer release is out` in
//! `docs/decisions/distribution.md`.
//!
//! What is here is the machine's half: which download this build is offered, and the API's words for
//! what the checker knows.

use km_api::machine::{UpdateCheckEnd, UpdateDownload, UpdateRelease, Updates};
use std::sync::atomic::{AtomicBool, Ordering};

use km_updates::{Checker, Config, Downloads, Last, Platform, Status};

use crate::settings::{Paths, Settings};

/// Whether a store installed this copy, as the shell said before the machine was built.
static FROM_STORE: AtomicBool = AtomicBool::new(false);

/// Says who installed this copy: the package name Android gives, or `None` where it names nobody.
///
/// Called before the machine is built. Android's `MainActivity` calls it before SDL starts the
/// thread the machine runs on.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn installed_by(installer: Option<&str>) {
    FROM_STORE.store(km_updates::updated_by_store(installer), Ordering::Relaxed);
}

/// Says that the App Store or TestFlight installed this copy.
///
/// Called before the machine is built, by the iOS shell. iOS names no installer, so the shell asks
/// whether the app carries a provisioning profile: every sideloaded copy does and a store's has none.
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub fn installed_by_store() {
    FROM_STORE.store(true, Ordering::Relaxed);
}

/// Android's shell, saying who installed the app.
#[cfg(target_os = "android")]
#[path = "updates/android.rs"]
mod android;

/// The checker for this machine. Starts nothing; [`Checker::start`] does, from `run` only, so no
/// test that builds a machine reaches the network.
pub fn checker(paths: &Paths, settings: &Settings) -> Checker {
    Checker::new(Config {
        app: crate::settings::APP_NAME.to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        data_dir: paths.data_dir.clone(),
        automatic: settings.updates.check,
        // `settings.json` keeps it, and `Controller::set_update_check` writes it there.
        keeps_switch: false,
        downloads: downloads(),
        manifest_url: km_updates::manifest_url(),
        from_store: FROM_STORE.load(Ordering::Relaxed),
    })
}

/// Which file a notice offers this build.
///
/// **The carrier this build came from, where the build can know it.** A Samsung or LG television is
/// a Linux build with a feature on, so it names its own key rather than being handed a `.deb`.
/// **Android gets the release page**, because one Android build runs on a phone, a television and a
/// headset and no Rust code knows which: a direct link would hand a headset the phone's APK.
fn downloads() -> Downloads {
    let port = |os: &str| {
        Downloads::ThisBuild(Some(Platform {
            os: os.to_owned(),
            arch: std::env::consts::ARCH.to_owned(),
        }))
    };
    if cfg!(feature = "tizen") {
        port("tizen")
    } else if cfg!(feature = "webos") {
        port("webos")
    } else if cfg!(target_os = "android") {
        Downloads::ReleasePage
    } else {
        Downloads::ThisBuild(None)
    }
}

/// What the checker knows, in the API's words.
pub fn api(status: Status) -> Updates {
    let (last, problem) = match status.last {
        Last::Never => (UpdateCheckEnd::Never, None),
        Last::UpToDate => (UpdateCheckEnd::UpToDate, None),
        Last::Found => (UpdateCheckEnd::Found, None),
        Last::Failed(why) => (UpdateCheckEnd::Failed, Some(why)),
    };
    Updates {
        supported: status.supported,
        current: status.current,
        automatic: status.automatic,
        declined: status.declined,
        checking: status.checking,
        last_check: status
            .last_check
            .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|since| since.as_secs()),
        last,
        problem,
        available: status.available.map(|found| UpdateRelease {
            version: found.version,
            notes: found.notes,
            published: found.published,
            page: found.page,
            download: found.download.map(|file| UpdateDownload {
                name: file.name,
                url: file.url,
                size: file.size,
            }),
        }),
        skipped: status.skipped,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_desktop_build_is_offered_its_own_carrier() {
        if cfg!(any(
            feature = "tizen",
            feature = "webos",
            target_os = "android"
        )) {
            return;
        }
        assert_eq!(downloads(), Downloads::ThisBuild(None));
    }

    #[test]
    fn a_failed_check_now_carries_its_sentence_to_the_api() {
        let status = Status {
            supported: true,
            current: "1.0.0".to_owned(),
            automatic: true,
            declined: false,
            checking: false,
            last_check: None,
            last: Last::Failed("The release page could not be reached.".to_owned()),
            available: None,
            skipped: None,
        };
        let updates = api(status);
        assert!(updates.supported);
        assert_eq!(updates.last, UpdateCheckEnd::Failed);
        assert_eq!(
            updates.problem.as_deref(),
            Some("The release page could not be reached.")
        );
    }
}
