//! No icon bar: Linux, and every platform that is not Windows or macOS.

use anyhow::Result;

use super::{Command, Spec, Tray};

/// Nothing to hold where nothing was built.
pub(crate) type Held = ();

/// The same where there is no icon bar. [`build`] refuses on those platforms, so nothing can hold a
/// [`Tray`] to call this on; it exists so a shell needs no `cfg` of its own.
pub(crate) fn set_url(_held: &Held, _url: &str) {}

/// Everywhere else there is no bar to put an icon in. See the module documentation for why Linux is
/// one of those places.
pub fn build(_spec: Spec, _on: impl Fn(Command) + Send + Sync + 'static) -> Result<Tray> {
    anyhow::bail!("this platform has no icon bar")
}
