//! Everywhere but Linux: no power controls.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use km_api::power::Power;

/// No power controls anywhere but a supervised Linux box.
///
/// Windows and macOS run this as somebody's application, and Android has a power button of its own
/// that this has no business duplicating. The `shutdown` flag is taken and dropped so the two
/// signatures match and the caller needs no `cfg` of its own.
pub fn detect(_shutdown: Arc<AtomicBool>) -> Option<Arc<dyn Power>> {
    None
}
