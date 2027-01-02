//! Where this library's log lines go.
//!
//! logcat on Android, where a process has no standard output. Everywhere else the standard error,
//! which Xcode's console and a terminal show. `km-remote-web-android` and `km-remote-web-ios` do the same.
//!
//! **A secret is never logged**: no code that somebody typed, no access token and no singer's token.
//! The types that hold one here print a mark in its place.

use std::sync::Once;

static ONCE: Once = Once::new();

/// Installs the subscriber and the panic hook, once for the process.
///
/// A process that has a subscriber already keeps it: a test does, and so may a program that holds
/// this library beside another one.
pub fn install() {
    ONCE.call_once(|| {
        let lines = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_env_filter(filter());
        #[cfg(target_os = "android")]
        let installed = lines
            // `adb logcat -s km-remote` shows this app and no other.
            .with_writer(sm_androidlog::Logcat::new(c"km-remote"))
            // logcat stamps every line already.
            .without_time()
            .try_init()
            .is_ok();
        #[cfg(not(target_os = "android"))]
        let installed = lines.with_writer(std::io::stderr).try_init().is_ok();
        if installed {
            install_panic_logger();
        }
    });
}

/// `info` in a release build, and `debug` for this remote's own crates in a debug build.
fn filter() -> tracing_subscriber::EnvFilter {
    let own = env!("CARGO_CRATE_NAME");
    let (core, flows) = (km_remote_core::LOG_TARGET, km_remote_core::FLOWS_LOG_TARGET);
    let default = if cfg!(debug_assertions) {
        format!("info,{own}=debug,{core}=debug,{flows}=debug")
    } else {
        "info".to_owned()
    };
    tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| default.into())
}

/// Logs a panic with its frames before the default hook runs.
///
/// A call that panics answers with an error, so without this line nothing would say where.
#[cfg(target_os = "android")]
fn install_panic_logger() {
    sm_androidlog::install_panic_logger();
}

/// Logs a panic with its frames before the default hook runs.
///
/// A call that panics answers with an error, so without this line nothing would say where.
#[cfg(not(target_os = "android"))]
fn install_panic_logger() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let backtrace = std::backtrace::Backtrace::force_capture();
        tracing::error!("panic: {info}\n{backtrace}");
        previous(info);
    }));
}
