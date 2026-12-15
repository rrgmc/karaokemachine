//! When a run with no icon is asked to stop.
//!
//! **A headless library stops the way `Quit` stops one with an icon**: the server is told to shut
//! down, the requests in flight are given a bounded time to finish, and the advertisement is
//! withdrawn so the machines in the house stop seeing a library that has gone. What differs per
//! platform is only what "asked to stop" is, so that is all this module holds.

#[cfg(unix)]
#[path = "stop/unix.rs"]
mod platform;

#[cfg(not(unix))]
#[path = "stop/other.rs"]
mod platform;

/// Resolves once the operating system or the person at the console asks the library to stop.
///
/// Never resolves when nothing can ask, rather than returning at once: a `select!` branch that
/// completed immediately would stop a library that was asked nothing.
pub(crate) async fn requested() {
    platform::requested().await;
}
