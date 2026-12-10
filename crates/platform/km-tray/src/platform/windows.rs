//! Windows: the tray's picture, and no application menu.

use anyhow::Result;

use crate::{AppMenu, Command};

/// No menu bar to hold anything for.
pub(crate) type MenuHeld = ();

/// The picture, out of this executable's own resources.
///
/// `winresource`'s `DEFAULT_APPLICATION_ICON_ID` is ordinal 1, which is what each shell's `build.rs`
/// writes — the same pair `desktop.rs` relies on for the title bar, and the same reason
/// [`DEFAULT_ICON_ORDINAL`] is named here rather than spelled at the call site. A build made without
/// `rc.exe` has no resource to find, which is why `None` is an ordinary answer.
///
/// [`DEFAULT_ICON_ORDINAL`]: crate::DEFAULT_ICON_ORDINAL
pub(crate) fn icon(_png: &[u8], ordinal: u16) -> Option<tray_icon::Icon> {
    /// What the notification area draws at, and the frame asked for out of the `.ico`.
    ///
    /// Asked for rather than left to default, for the reason `desktop.rs` gives at length: the
    /// default is `LR_DEFAULTSIZE`, which means the 32-pixel metric, and a 32-pixel drawing squashed
    /// into 16 is the difference between a microphone and a smudge. Every `.ico` here carries an
    /// exact 16 frame.
    const TRAY_ICON: u32 = 16;

    match tray_icon::Icon::from_resource(ordinal, Some((TRAY_ICON, TRAY_ICON))) {
        Ok(icon) => Some(icon),
        Err(error) => {
            tracing::debug!(%error, "no icon in this executable; the tray gets the platform's default");
            None
        }
    }
}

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
