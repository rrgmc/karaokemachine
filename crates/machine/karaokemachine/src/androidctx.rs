//! Publishing the Android context for cpal, backed by [`sm_android::context`].

use std::ffi::c_void;

/// Android's entry point for a freshly loaded native library.
///
/// Captures the `JavaVM*` for [`publish`] and returns JNI 1.6.
#[expect(
    unsafe_code,
    reason = "exporting the C symbol Android's loader looks for; the body only stores a pointer"
)]
#[unsafe(no_mangle)]
pub extern "C" fn JNI_OnLoad(vm: *mut c_void, _reserved: *mut c_void) -> i32 {
    sm_android::context::on_load(vm);
    sm_android::context::JNI_VERSION_1_6
}

/// Publishes the `JavaVM` and SDL's `Activity` for cpal to find, at most once.
#[expect(
    unsafe_code,
    reason = "calling SDL_GetAndroidActivity to obtain SDL's local Activity reference"
)]
pub fn publish() {
    sm_android::context::publish(|| {
        // SAFETY: SDL is initialized by the time this runs, and SDL documents this call as safe
        // from any thread. `sm_android::context::publish` promotes the local reference to a global
        // reference.
        unsafe { sdl3::sys::system::SDL_GetAndroidActivity() }
    });
}
