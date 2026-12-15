//! Windows: a value under the current user's `Run` key.
//!
//! **Per user, and no elevation.** `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` is what
//! the setup's **Start the song library when I sign in** task asks this program to write, and what
//! Task Manager's Startup tab lists.
//!
//! **Task Manager can switch a value off without removing it**, by writing a disabled mark under
//! `Explorer\StartupApproved\Run`. That is the owner changing the registration where the system
//! keeps it, so [`registration`] reads it, and turning the library on clears it — or the checkbox
//! would say *on* about a library Windows will not start.

use anyhow::Context as _;
use windows_registry::CURRENT_USER;

use super::{Launch, RUN_VALUE, Registration};

/// Where the value lives, under `HKEY_CURRENT_USER`.
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

/// Where Task Manager marks a `Run` value enabled or disabled.
const APPROVED_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

pub fn registration() -> Registration {
    let present = CURRENT_USER
        .open(RUN_KEY)
        .and_then(|key| key.get_string(RUN_VALUE))
        .is_ok();
    if present && !switched_off_in_task_manager() {
        Registration::On
    } else {
        Registration::Off
    }
}

pub fn set(on: bool, launch: &Launch) -> anyhow::Result<()> {
    if on {
        CURRENT_USER
            .create(RUN_KEY)
            .and_then(|key| key.set_string(RUN_VALUE, launch.command_line()))
            .context("could not write the Run value")?;
        // A value Task Manager disabled stays disabled when it is rewritten; the mark has to go.
        if let Ok(key) = writable(APPROVED_KEY)
            && key.get_value(RUN_VALUE).is_ok()
        {
            key.remove_value(RUN_VALUE)
                .context("could not clear Task Manager's mark")?;
        }
        return Ok(());
    }
    if let Ok(key) = writable(RUN_KEY)
        && key.get_string(RUN_VALUE).is_ok()
    {
        key.remove_value(RUN_VALUE)
            .context("could not remove the Run value")?;
    }
    Ok(())
}

/// Opens a key under `HKEY_CURRENT_USER` to remove a value from it.
///
/// **`CURRENT_USER.open` asks for read access only**, so a `remove_value` on what it returns fails
/// with access denied: `--autostart off` used to leave the `Run` value in place, and turning the
/// library on left Task Manager's disabled mark.
fn writable(path: &str) -> windows_registry::Result<windows_registry::Key> {
    CURRENT_USER.options().read().write().open(path)
}

/// Whether Task Manager's Startup tab has this value switched off.
///
/// Its mark is twelve bytes whose first is even when the value is enabled and odd when it is not.
fn switched_off_in_task_manager() -> bool {
    CURRENT_USER
        .open(APPROVED_KEY)
        .and_then(|key| key.get_value(RUN_VALUE))
        .is_ok_and(|value| value.first().is_some_and(|byte| byte & 1 == 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On a scratch key of its own, never the `Run` key: a test must not register anything on the
    /// computer it runs on.
    #[test]
    fn a_value_is_removed_from_a_key_opened_to_remove_it() {
        let path = format!(r"Software\km-library-test-{}", std::process::id());
        CURRENT_USER
            .create(&path)
            .and_then(|key| key.set_string(RUN_VALUE, "x"))
            .unwrap();
        let read_only = CURRENT_USER.open(&path).unwrap().remove_value(RUN_VALUE);
        let removed = writable(&path).and_then(|key| key.remove_value(RUN_VALUE));
        let left = CURRENT_USER.open(&path).unwrap().get_string(RUN_VALUE);
        CURRENT_USER.remove_tree(&path).unwrap();
        assert!(read_only.is_err(), "a key opened to read refuses a removal");
        removed.unwrap();
        assert!(left.is_err(), "the value is gone");
    }
}
