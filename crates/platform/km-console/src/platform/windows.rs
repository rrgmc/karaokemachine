// **The workspace denies `unsafe_code`, and this is its only whole-module allowance.**
//
// The rule is worth keeping and worth breaking exactly here. There is no safe wrapper for either
// of these two calls — every function in `windows-sys` is an `unsafe fn` — and the allowance has
// stayed at two: the handle check below is `AsRawHandle`, which is safe.
//
// Both calls are trivially sound. Neither takes a pointer we did not allocate, neither can
// observe uninitialized memory, and both are documented as safe to call at any time from any
// thread. The buffer handed to `GetConsoleProcessList` is a stack array whose length is passed
// alongside it.
//
// Nothing else in this crate may use `unsafe`, and that this file is shared by three programs
// rather than owned by one is what keeps the allowance at one module. Elsewhere in the workspace
// an exception is a `#[expect(unsafe_code, reason = "…")]` on a single item — thirty-eight of
// them, in the machine, its shells, `km-display` and `km-audio`, each naming the FFI call, the
// SDL ordering rule or the mixer it exists for. See the `Unsafe code, once` decision in
// `docs/decisions/`.
#![allow(unsafe_code)]

use std::os::windows::io::AsRawHandle;

use windows_sys::Win32::System::Console::{FreeConsole, GetConsoleProcessList};

/// Whether anything printed from here would go nowhere, freeing an unwanted console on the way.
///
/// **The process count is the whole of the first test, and it is exact rather than a heuristic.**
/// Launched from `cmd`, PowerShell or Git Bash, the shell is attached to the same console and the
/// count is at least two. Launched by double-clicking a file, Windows creates a console for this
/// process alone and the count is one. So "am I the only one here?" answers "did a person type
/// this?" without guessing at parent process names or window titles.
///
/// **Zero is the GUI-subsystem case and needs the second test.** No console was ever created, so
/// there is nothing to free — but standard handles are inherited regardless of subsystem, so a
/// run with a pipe or a redirect on it can still be read. Answer "not detached" here and the
/// first `println!` of every double-click of the windowed build panics; answer "nowhere"
/// unconditionally and `--version` prints nothing down a pipe, which is how releases are
/// staged.
///
/// **One is where the count stops being the whole answer.** It says a console exists and
/// nobody typed into it — but "nobody typed this" is not the same as
/// "nobody will read it", and for a console twin it is exactly backwards: somebody
/// double-clicked the executable that exists to print, and freeing its console makes the window
/// appear and vanish. So the count says what was arranged and [`super::Console`] says what this
/// executable wanted, and only the two together decide.
pub fn nothing_is_listening(console: super::Console) -> bool {
    let mut owners = [0u32; 4];
    // Returns how many processes are attached, filling as much of the buffer as fits.
    let attached = unsafe { GetConsoleProcessList(owners.as_mut_ptr(), owners.len() as u32) };
    if attached == 0 {
        return stdout_goes_nowhere();
    }
    // Ignoring nothing here deliberately: a console we were told we own but cannot free is one
    // we can still print to, so the answer follows whether the call worked.
    super::frees_the_console(attached, console) && unsafe { FreeConsole() != 0 }
}

/// Whether this process's standard output is a handle that cannot be written to.
///
/// `GetStdHandle` answers null when nothing was inherited and `INVALID_HANDLE_VALUE` when it
/// failed; both are checked, because the two mean the same thing to a caller and only one of them
/// is the common case. Reached through `AsRawHandle` rather than a third `windows-sys` call, so
/// this costs no `unsafe`.
pub(super) fn stdout_goes_nowhere() -> bool {
    let handle = std::io::stdout().as_raw_handle();
    handle.is_null() || handle == INVALID_HANDLE_VALUE
}

/// What `GetStdHandle` returns on failure, spelled here rather than pulled in as a second
/// `windows-sys` feature for one constant.
const INVALID_HANDLE_VALUE: std::os::windows::io::RawHandle = -1isize as _;
