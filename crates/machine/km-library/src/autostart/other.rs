//! Linux, and anything else: no sign-in to start at.
//!
//! **A Linux library is a service, not a login.** The box it runs on has nobody signing in, so it
//! starts with the computer: the `.deb` installs a systemd unit, disabled, because installing a
//! package should not by itself open a port on the network. `--autostart` therefore registers
//! nothing here and says what to type instead, and exits non-zero so a script notices.

use super::{Launch, Registration};

/// What to do on this platform instead.
const INSTEAD: &str = "On Linux the library starts with the computer rather than at sign-in: \
                       `sudo systemctl enable --now km-library` starts it now and at every boot, \
                       and `sudo systemctl disable km-library` stops that.";

pub fn registration() -> Registration {
    Registration::Unavailable(INSTEAD.to_owned())
}

pub fn set(_on: bool, _launch: &Launch) -> anyhow::Result<()> {
    anyhow::bail!("{INSTEAD}")
}
