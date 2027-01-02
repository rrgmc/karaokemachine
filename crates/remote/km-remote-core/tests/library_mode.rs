//! The offline remote copies the catalog of a machine that uses a song library, and nothing changes
//! for it.
//!
//! **What this holds, and why not against the machine itself.** A machine in library mode keeps a
//! copy of the library's catalog in its own `km_catalog::Library` (`replace_with_copy`), and serves
//! `/songs/export` from that as it always did, so the remote talks to the machine exactly as before.
//! The machine's crate links SDL and the audio engine, which this crate does not take, so the double
//! here is `km-api`'s. What it holds is the half that decides whether the remote would need anything
//! new: **every route a catalog copy reads is one every host shares** —
//! `km_api::routes::shared_router`, which a library serves and a machine mounts too — and a copy
//! made over that router alone, with no route of a machine's own in reach, arrives whole.
//!
//! The server binds an ephemeral loopback port and advertises nothing, by `No test binds a
//! non-loopback address`.

use std::sync::{Arc, Mutex};

use km_api::testing::TestMachine;
use km_api::{ApiConfig, ApiState};
use km_remote_core::client::Api;
use km_remote_core::mirror::Mirror;
use km_remote_core::sync::{Outcome, refresh, refresh_telling};

/// The three reads a catalog copy makes, as `sync::refresh` makes them.
///
/// Spelled here because the client builds them inside its own methods; the test below is what
/// catches a fourth one, since a route the shared router does not mount answers `unknown_endpoint`.
const A_COPY_READS: &[(&str, &str)] = &[
    ("GET", "/discover"),
    ("GET", "/songs/export"),
    ("GET", "/packages"),
];

/// Every route a catalog copy reads is one every host mounts.
#[test]
fn a_catalog_copy_reads_only_routes_every_host_shares() {
    for read in A_COPY_READS {
        assert!(
            km_api::routes::SHARED_SURFACE.contains(read),
            "{read:?} is not shared, so a library-mode machine might not answer it"
        );
    }
}

/// A copy made over the shared routes alone arrives whole, and a second one downloads nothing.
#[tokio::test]
async fn a_catalog_is_copied_over_the_shared_routes_alone() {
    let state = ApiState::from_machine(
        TestMachine::with_catalog(25).shared(),
        ApiConfig::default().without_mdns().on_ephemeral_port(),
    );
    let listener = tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("a loopback port");
    let base = format!("http://{}", listener.local_addr().expect("an address"));
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, km_api::routes::shared_router(state)).await;
    });

    let api = Api::new(base);
    let folder = km_testkit::Scratch::new("library-mode-copy");
    let mirror = Arc::new(Mutex::new(Mirror::open(folder.path()).expect("a mirror")));

    let told = Mutex::new(Vec::new());
    let first = refresh_telling(&api, &mirror, false, |copied, of| {
        told.lock().expect("not poisoned").push((copied, of));
    })
    .await
    .expect("the copy");
    assert!(
        matches!(first.outcome, Outcome::Imported { songs: 25, .. }),
        "{:?}",
        first.outcome
    );
    assert_eq!(
        mirror.lock().expect("not poisoned").count().expect("count"),
        25
    );

    // Somebody waiting for it is told how many there will be before the first page arrives.
    assert_eq!(
        *told.lock().expect("not poisoned"),
        [(0, Some(25)), (25, Some(25))]
    );

    let second = refresh(&api, &mirror, false)
        .await
        .expect("the second look");
    assert_eq!(second.outcome, Outcome::AlreadyCurrent { songs: 25 });
    task.abort();
}
