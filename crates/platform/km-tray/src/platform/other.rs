//! Neither an application menu nor an icon bar: Linux, and every platform not Windows or macOS.

use anyhow::Result;

use crate::{AppMenu, Command};

/// No menu bar to hold anything for.
pub(crate) type MenuHeld = ();

/// Everywhere else there is no application menu to put anything in.
///
/// **Windows is one of those places as much as Linux is**, which makes this the one function here
/// whose two halves split on macOS rather than on Linux: that platform has an icon bar and no
/// application menu bar, and a per-window menu is not the same thing and not wanted.
pub fn install_app_menu(
    _app_name: &str,
    _on: impl Fn(Command) + Send + Sync + 'static,
) -> Result<AppMenu> {
    anyhow::bail!("this platform has no application menu")
}
