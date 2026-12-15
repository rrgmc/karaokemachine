//! Wiring the owner's page into this machine.
//!
//! `crates/machine/km-admin-pages` renders the pages and knows which API route each control is
//! about to exercise; this says whether the caller may exercise it. The division is the one
//! `remote.rs` already draws for the singer's remote, and the implementation is the same shape —
//! deliberately, because a second authorization path is the thing worth not having.
//!
//! **The guard is `km_admin_pages::in_process::AclGuard`**, beside the in-process implementation of
//! the pages' traits, because `km-library` serves the same pages from its own process against the
//! same kind of state, and two copies of one authorization path is the thing this file was written
//! to avoid.

use std::sync::Arc;

use km_admin_pages::in_process::{AclGuard, ThisMachine};
use km_api::ApiState;

use crate::library_source::SourceCard;
use crate::machine::Machine;

/// The owner's page, ready to be nested under `/admin`.
///
/// Returns only a router, unlike [`crate::remote::build`], because there is nothing to pump: this
/// page reloads rather than holding an event stream open, which is the right trade for a surface
/// somebody uses once rather than all evening.
///
/// **One `ThisMachine` behind every trait object**, because they are groupings of one machine rather
/// than several things: the seam is split by *tab* so the strip and the traits can be read against
/// each other, not because a host might answer them from different places. A host that genuinely
/// could — one talking to two machines — is not a thing this product has.
///
/// **`machine` is for the one card no other host has**: where the songs come from. Switching to a
/// song library writes this machine's settings and signs in to the library from here, which the
/// `ApiState` the other tabs go through has no way to do.
pub fn build(state: ApiState, machine: Arc<Machine>) -> axum::Router {
    let guard = Arc::new(AclGuard::new(state.clone()));
    let this = machine;
    let machine = Arc::new(ThisMachine::new(state));
    km_admin_pages::router(
        km_admin_pages::Admin::over(
            km_admin_pages::machine::Capabilities::machine(),
            km_admin_pages::ICON_MACHINE_PNG,
            guard,
            machine.clone(),
        )
        .with_problems(machine)
        .with_song_source(Arc::new(SourceCard::new(this))),
    )
}
