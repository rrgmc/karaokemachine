//! The offline remote for screens written in Swift and Kotlin.

mod error;
mod log;
mod preferences;
mod records;
mod session;
mod updates;
mod words;

use std::sync::{Arc, OnceLock};

use km_remote_core::find::Locator;

pub use error::{FaultKind, SessionError};
pub use records::*;
pub use session::{Session, SessionConfig};
pub use updates::{SessionListener, Update};
pub use words::{Language, WordValue, Words, languages};

uniffi::setup_scaffolding!();

/// How this build looks for a machine.
///
/// **One for the process, and never one for each session.** The mDNS daemon lives until the process
/// ends, so an app that opens a second session would run a second daemon.
fn locator() -> Arc<dyn Locator> {
    static LOCATOR: OnceLock<Arc<dyn Locator>> = OnceLock::new();
    Arc::clone(LOCATOR.get_or_init(|| {
        #[cfg(feature = "sweep")]
        return Arc::new(km_remote_core::find::Sweep::new());
        #[cfg(all(feature = "mdns", not(feature = "sweep")))]
        return Arc::new(km_remote_core::find::Mdns::new());
        #[cfg(not(any(feature = "mdns", feature = "sweep")))]
        return Arc::new(km_remote_core::find::NoLocator);
    }))
}
