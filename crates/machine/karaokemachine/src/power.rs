//! Turning this box off, where this box is one that should be turned off.
//!
//! `km-api` describes the capability and mounts routes for it; this decides whether there is one.
//! Same division as the catalog and the audio device, and the reason is the same: only the binary
//! knows what it is running on.
//!
//! **One predicate and two commands, all in `power/linux.rs`.** The predicate is where the
//! judgement is. Every other platform gets `power/other.rs`, which offers nothing.

#[cfg(target_os = "linux")]
#[path = "power/linux.rs"]
mod platform;

#[cfg(not(target_os = "linux"))]
#[path = "power/other.rs"]
mod platform;

pub use platform::detect;
