//! The log on a device: Android's logcat, iOS's stderr, a Samsung television's host logger, and the
//! tap beside each.

/// Installs the subscriber, the tap and the panic hook, once.
///
/// **Idempotent, because two callers reach it on iOS and the second `init()` would panic.**
/// `km_machine_configure` calls it so that a complaint about the container's directories has
/// somewhere to be read, and [`run_on_phone`] calls it because on Android nothing else does. A
/// `Once` is what lets either order work.
///
/// Public for the same reason [`ioscfg`] is: the iOS shell is a separate crate.
///
/// [`run_on_phone`]: crate::run_on_phone
/// [`ioscfg`]: crate::ioscfg
pub fn install_logging() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(install_logging_now);
}

/// The body of [`install_logging`], run under its `Once`.
fn install_logging_now() {
    // This has to happen here, and it is not the same call `main.rs` makes. Without a subscriber
    // every `tracing` event is dropped on the floor, and the default one writes to a stdout that
    // Android has pointed at /dev/null — either way the device fails in complete silence. See
    // `sm-androidlog`, which is shared with the offline remote's Android shell and takes the tag
    // because that is the only thing the two applications differ in.
    //
    // **A `registry` and not the `fmt()` builder, because there are two layers here.** That builder
    // describes one destination and has nowhere to put a second; logcat is still the first, and the
    // tap beside it is what lets a phone on the same network read this device's log instead of
    // somebody finding a cable and `adb`. Which is the host where that is worth the most: a
    // television has no console at all.
    //
    // `km_app`, not `karaokemachine`. The package is named `karaokemachine` but the library is
    // `km_app`, and a tracing target is the module path — which is rooted at the *library* name.
    // `karaokemachine=debug` therefore matched nothing at all, and every `tracing::debug!` in this
    // crate was discarded on both platforms. It cost a round of Android debugging to notice, because
    // the symptom is silence rather than an error.
    //
    // `info` and not `info,km_app=debug`: the debug stream is a developer's, and there is no `-v` to
    // ask for it here, so `RUST_LOG` is how it is turned on. See `Cli::log_filter` in `cli.rs` for
    // the ladder the desktop offers instead.
    // Imported here rather than at the top of the file: this is the only Android-only code that
    // needs them, and a module-level `use` would be an unused import on every other platform.
    use tracing_subscriber::layer::SubscriberExt as _;
    use tracing_subscriber::util::SubscriberInitExt as _;

    // A television has no environment to set, so its filter comes in `km_probe_run`'s `log=`.
    #[cfg(not(feature = "tizen"))]
    let filter = std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into());
    #[cfg(feature = "tizen")]
    let filter = crate::tizen::entry::log_filter();
    let tap = km_logtap::LogTap::new().with_filter(filter.clone());
    let registry = tracing_subscriber::registry().with(tracing_subscriber::EnvFilter::new(filter));
    // **The destination is the one thing the two platforms genuinely disagree about here.** Android
    // has pointed stdout at /dev/null, so a line only exists if logcat is written to; iOS leaves
    // stderr working and Xcode's console reads it, which is why there is no `km-ioslog` beside
    // `sm-androidlog` and why the offline remote's iOS shell writes to stderr too.
    #[cfg(target_os = "android")]
    registry
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(sm_androidlog::Logcat::new(c"karaokemachine"))
                // No terminal on the other end; escape codes would just be noise in logcat.
                .with_ansi(false)
                // Nor a clock worth printing: logcat stamps every line already.
                .without_time(),
        )
        .with(tap.layer())
        .init();
    #[cfg(target_os = "ios")]
    registry
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(std::io::stderr)
                // Xcode's console renders escape codes literally. The timestamp is kept, unlike
                // logcat's, because nothing else on this path stamps a line.
                .with_ansi(false),
        )
        .with(tap.layer())
        .init();
    // Through the host's line logger, which the probe app shows on screen and serves at `/log`.
    // Short lines: no clock (the host stamps each), no target, no escape codes.
    #[cfg(feature = "tizen")]
    registry
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(crate::tizen::entry::HostLogWriter::make)
                .with_ansi(false)
                .without_time()
                .with_target(false),
        )
        .with(tap.layer())
        .init();
    km_logtap::install(tap);
    // After the subscriber, because the hook reports through it — and so the panic it reports is
    // taken by the tap as well, which is the one line somebody reading a device's log most wants.
    #[cfg(target_os = "android")]
    sm_androidlog::install_panic_logger();
    #[cfg(target_os = "ios")]
    crate::ioscfg::install_panic_logger();
    #[cfg(feature = "tizen")]
    crate::tizen::entry::install_panic_logger();
}
