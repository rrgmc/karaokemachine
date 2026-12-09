//! COM's multithreaded apartment, for a thread that talks to WASAPI.
//!
//! **cpal joins the thread it first touches to COM's single-threaded apartment**, which is meant for
//! a thread that pumps window messages. The thread that opens the machine's output stream never
//! does. When Bluetooth headphones went away under PianoMachine, a sibling project on the same cpal,
//! the stream ended and opening it again on the computer's own device failed with
//! `RPC_E_CHANGED_MODE`, "cannot change thread mode". The answer there was to join the
//! multithreaded apartment first, which cpal then keeps, and this is that guard.
//!
//! [`Mta`] is a no-op away from Windows, so a caller holds one without a `cfg` of its own.

/// Holds the calling thread in COM's multithreaded apartment while it lives.
///
/// Two uses, and one guard for both: [`crate::level`] holds one for the length of a call made from
/// a blocking pool whose threads are not this crate's, and the machine's audio thread holds one for
/// its whole life. **A thread already in the other apartment stays there**, and the guard then
/// leaves nothing on drop: it pairs its own `CoInitializeEx` and no other.
///
/// Not `Send`: an apartment belongs to a thread, and leaving it from another is undefined.
#[derive(Debug)]
pub struct Mta {
    #[cfg(target_os = "windows")]
    joined: bool,
    #[cfg(target_os = "windows")]
    refused: bool,
    _thread: std::marker::PhantomData<*const ()>,
}

impl Mta {
    /// Joins the calling thread to the multithreaded apartment.
    pub fn enter() -> Self {
        #[cfg(target_os = "windows")]
        {
            let result = platform::initialize();
            Self {
                joined: result.is_ok(),
                refused: result.is_err(),
                _thread: std::marker::PhantomData,
            }
        }
        #[cfg(not(target_os = "windows"))]
        Self {
            _thread: std::marker::PhantomData,
        }
    }

    /// Whether the thread was already in the single-threaded apartment and stayed there.
    ///
    /// Not an error for a call made from somebody else's thread. For a thread that opens output
    /// streams it is the state this exists to prevent, and worth a line in the log.
    #[must_use]
    pub fn refused(&self) -> bool {
        #[cfg(target_os = "windows")]
        {
            self.refused
        }
        #[cfg(not(target_os = "windows"))]
        false
    }
}

#[cfg(target_os = "windows")]
impl Drop for Mta {
    fn drop(&mut self) {
        if self.joined {
            platform::uninitialize();
        }
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};

    #[expect(
        unsafe_code,
        reason = "CoInitializeEx has no safe wrapper and must run on the calling thread"
    )]
    pub(super) fn initialize() -> windows::core::Result<()> {
        // SAFETY: takes no pointer this code owns. A thread already in the other apartment answers
        // RPC_E_CHANGED_MODE, and one already in this one S_FALSE, which is still a success and
        // still wants its uninitialise; the caller keeps the result to pair exactly its own call.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()
    }

    #[expect(
        unsafe_code,
        reason = "CoUninitialize balances the CoInitializeEx above and has no safe wrapper"
    )]
    pub(super) fn uninitialize() {
        // SAFETY: reached only from a guard whose own `CoInitializeEx` succeeded, on the thread that
        // made it, because the guard is not `Send`. Every interface obtained under it is dropped by
        // then: the level calls drop theirs before returning, and the audio thread drops its
        // stream before the guard it declared first.
        unsafe { CoUninitialize() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh thread joins, and a second guard on it nests rather than refusing.
    #[test]
    fn a_fresh_thread_joins_and_a_nested_guard_does_too() {
        std::thread::spawn(|| {
            let outer = Mta::enter();
            let inner = Mta::enter();
            assert!(!outer.refused());
            assert!(!inner.refused());
        })
        .join()
        .expect("the thread ran");
    }
}
