//! Packages a file browser handed over, waiting for the display loop to install them.
//!
//! **A static queue, because the three people who fill it cannot reach the loop.** iOS's shell calls
//! [`open_package`] through `km_machine_open_package` from Objective-C. Android's shell calls it
//! through `MainActivity.nativeOpen`, below. SDL's own file dialog calls it from a callback that SDL
//! runs on a thread of its own on Windows. None has the installer. The display loop drains
//! [`take_opened`] once a frame and hands each path to the installer a dropped file reaches, so a
//! chosen file and a dropped one go the same way.
//!
//! **Android cannot use SDL's drop event for this.** SDL discards a drop sent before `SDL_Init`, and
//! a package opened from a file manager on a cold start is staged while the machine is still
//! starting. The queue keeps it until the loop runs.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// Packages chosen since the display loop last looked, oldest first.
static OPENED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Whether a mobile or headset shell asked to open the native Songs panel since the last frame.
static OPEN_SONGS: AtomicBool = AtomicBool::new(false);

/// Queues a package the person chose in a file browser.
///
/// The display loop takes it within a frame. Call it on any thread.
pub fn open_package(path: impl AsRef<Path>) {
    let path = path.as_ref().to_path_buf();
    tracing::info!(path = %path.display(), "a package was chosen in the file browser");
    OPENED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push(path);
}

/// The packages chosen since the last call, oldest first.
pub(crate) fn take_opened() -> Vec<PathBuf> {
    let mut opened = OPENED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    std::mem::take(&mut *opened)
}

/// Asks the display loop to open the native Songs panel on the next frame.
///
/// Called by the Android, iOS, and Meta Quest shells when the user taps *Choose songs* (or the
/// headset's *Songs* control). Call it on any thread.
pub fn open_songs() {
    tracing::debug!("the shell asked to open the Songs panel");
    OPEN_SONGS.store(true, Ordering::Relaxed);
}

/// Whether a shell asked to open the Songs panel since the last call.
pub(crate) fn take_open_songs() -> bool {
    OPEN_SONGS.swap(false, Ordering::Relaxed)
}

/// Android's shell, handing over a document it staged.
#[cfg(target_os = "android")]
#[path = "opened/android.rs"]
mod android;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chosen_package_is_taken_once_in_the_order_it_came() {
        // One test owns the static, so no other test can drain it underneath this one.
        let _ = take_opened();
        open_package("first.kmpkg");
        open_package("second.kmpkg");
        assert_eq!(
            take_opened(),
            [PathBuf::from("first.kmpkg"), PathBuf::from("second.kmpkg")]
        );
        assert!(take_opened().is_empty());
    }

    #[test]
    fn open_songs_request_is_taken_once() {
        let _ = take_open_songs();
        assert!(!take_open_songs());
        open_songs();
        assert!(take_open_songs());
        assert!(!take_open_songs());
    }
}
