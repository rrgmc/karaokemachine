//! Android and iOS: the one body both mobile shells run, and the symbol Android calls it through.

use crate::Options;
use crate::settings::{Paths, Settings};

/// Everything a mobile entry point does, on the thread SDL intends to own.
///
/// **One body for both mobile platforms, because SDL asks the same thing of each.** What differs is
/// only who calls it: on Android `SDLActivity` loads this library and calls the `SDL_main` below, and
/// on iOS `main.m` hands `SDL_RunApp` the one `km-machine-ios` exports. Either way this must block
/// for the life of the application exactly as `main` does on a desktop.
///
/// **The C symbol is not here on iOS, and that is a linking matter rather than a preference.** A
/// `no_mangle` symbol defined in an upstream rlib is not guaranteed to reach a `staticlib` that
/// never references it, and the failure is an undefined `_SDL_main` at the point Xcode links the
/// app. So the shim crate defines its own and calls this, which is a symbol it cannot drop.
///
/// There is no command line, so [`Options`] stays at its defaults but for the question about the
/// recommended bank: no `--play`, and windowed rather than headless. Everything else comes from the
/// same `settings.json`, in the private directory
/// [`Paths::discover`] resolves — through SDL on Android, and from the pair Swift published
/// on iOS.
///
/// **What the two platforms do not share is the two steps below the subscriber.** Android publishes a
/// JavaVM cpal expects somebody else to have published, and unpacks assets that are not files. A
/// bundle needs neither: cpal's CoreAudio backend asks for no context, and an `.app` is an ordinary
/// filesystem.
pub fn run_on_phone() -> std::ffi::c_int {
    crate::install_logging();
    // Before `run`, because the audio thread it starts is the first thing to ask for this.
    #[cfg(target_os = "android")]
    crate::androidctx::publish();

    let paths = Paths::discover();
    tracing::info!(
        settings = %paths.settings_file().display(),
        assets = %paths.asset_dir.display(),
        packages = ?paths.extra_data_dir,
        "starting on a phone"
    );
    // Before `run`, because everything it starts expects the assets to be files already: the engine
    // opens the SoundFont, the display opens the font and the wallpapers, and the API serves the dev
    // remote out of the same directory. A bundle needs none of it: the tree is already files.
    #[cfg(target_os = "android")]
    crate::androidassets::unpack(&paths);
    let (settings, _) = Settings::load(&paths);
    let options = Options {
        ask_about_soundfont: true,
        ..Options::default()
    };
    match crate::run(paths, settings, options) {
        Ok(()) => {
            // Said, because a clean return here ends the app — and on a device that looks
            // identical to a crash: the window simply vanishes.
            tracing::info!("the machine stopped normally");
            0
        }
        Err(error) => {
            // Nothing above this frame will print it: returning non-zero to SDL is the only other
            // signal, and it is not one anybody reads.
            tracing::error!(%error, "the machine stopped with an error");
            1
        }
    }
}

/// The entry point Android calls.
///
/// `SDLActivity` loads this library and calls this symbol on the thread it intends SDL to own. The
/// body is [`run_on_phone`], shared with the iOS shell; nothing platform-specific belongs here.
///
/// **iOS has no counterpart in this crate**, for the linking reason [`run_on_phone`] gives:
/// `km-machine-ios` defines its own so that the symbol is one the staticlib cannot drop.
#[cfg(target_os = "android")]
#[expect(
    unsafe_code,
    reason = "exporting a C symbol for SDLActivity to call is the only way in on Android; the \
              signature is SDL's and the body touches no raw pointers"
)]
#[unsafe(no_mangle)]
pub extern "C" fn SDL_main(
    _argc: std::ffi::c_int,
    _argv: *mut *mut std::ffi::c_char,
) -> std::ffi::c_int {
    run_on_phone()
}
