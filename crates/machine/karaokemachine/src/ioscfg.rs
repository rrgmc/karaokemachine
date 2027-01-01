//! The two directories an iOS application is given (from [`sm_ios`]), plus KaraokeMachine's phone
//! shell attachment.

pub use sm_ios::{Dirs, dirs, install_panic_logger, publish_dirs as publish};

/// Queues a package the person chose in the shell's file browser.
pub use crate::opened::open_package;

/// Asks the display loop to open the native Songs panel.
pub use crate::opened::open_songs;

/// Takes the next pending shell action (`0` = none, `1` = install package, `2` = open setup).
pub use crate::opened::take_shell_action;

/// Says that the App Store or TestFlight installed this copy.
pub use crate::updates::installed_by_store;

#[expect(
    unsafe_code,
    reason = "declaring the one function the shell defines for Rust to call"
)]
unsafe extern "C" {
    /// Defined by the shell, in `ports/machine/ios/KaraokeMachine/KMPhoneShell.m`.
    fn km_phone_shell_attach(window: *mut std::ffi::c_void);
}

/// Hands the window to the shell, which puts the phone's own controls over it.
///
/// **Called once the canvas exists, and not before.** SDL's renderer replaces its view controller's
/// view with a Metal view when it is created. A control added to the first view would leave the
/// window with it.
#[expect(
    unsafe_code,
    reason = "two SDL calls for the UIWindow, which sdl3-rs does not wrap, and one call to the shell"
)]
pub(crate) fn attach_shell(window: &sdl3::video::Window) {
    use sdl3::sys::properties::SDL_GetPointerProperty;
    use sdl3::sys::video::{SDL_GetWindowProperties, SDL_PROP_WINDOW_UIKIT_WINDOW_POINTER};
    // SAFETY: the window is live for the call, and the property names SDL's own `UIWindow`.
    let uiwindow = unsafe {
        let props = SDL_GetWindowProperties(window.raw());
        SDL_GetPointerProperty(
            props,
            SDL_PROP_WINDOW_UIKIT_WINDOW_POINTER,
            std::ptr::null_mut(),
        )
    };
    if uiwindow.is_null() {
        tracing::warn!("SDL named no UIWindow, so the phone's controls are not shown");
        return;
    }
    // SAFETY: a live `UIWindow`, on the main thread SDL runs the machine's loop on.
    unsafe { km_phone_shell_attach(uiwindow) };
}
