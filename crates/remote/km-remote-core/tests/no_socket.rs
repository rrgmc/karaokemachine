//! The remote opens, follows a machine and stops, with no socket and no page.
//!
//! This is what a remote with native screens does. It holds in both builds of the crate, and
//! `cargo km-test-no-pages` runs it in the one without the `pages` feature.
//!
//! The machine is `km-api`'s double, on an ephemeral loopback port, and nothing is looked for on the
//! network.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use km_api::testing::TestMachine;
use km_api::{ApiConfig, ApiState};
use km_remote_core::find::NoLocator;
use km_remote_core::sync::{Copying, Outcome};
use km_remote_core::{Config, Core};
use km_remote_flows::feed::{Listener, Update};
use km_remote_flows::machine::{BrowseQuery, CopyOutcome};
use km_songcode::SongCode;
use tokio::sync::mpsc;

/// Longer than anything here takes, so that a slow computer does not fail a test.
const PATIENCE: Duration = Duration::from_secs(30);

/// A machine on a runtime of its own, so that switching it off ends its open connections too, as a
/// power cut does.
struct Television {
    runtime: tokio::runtime::Runtime,
    address: SocketAddr,
}

impl Television {
    /// Switches one on at an address, or at any free port when that is 0.
    async fn on(address: SocketAddr) -> Self {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .expect("a runtime");
        let (told, listening) = tokio::sync::oneshot::channel();
        runtime.spawn(async move {
            let state = ApiState::from_machine(
                TestMachine::with_catalog(25).shared(),
                ApiConfig::default().without_mdns().on_ephemeral_port(),
            );
            let listener = tokio::net::TcpListener::bind(address)
                .await
                .expect("a loopback port");
            let _ = told.send(listener.local_addr().expect("an address"));
            let _ = axum::serve(listener, km_api::routes::router(state)).await;
        });
        Self {
            runtime,
            address: listening.await.expect("the machine is listening"),
        }
    }

    fn url(&self) -> String {
        format!("http://{}", self.address)
    }

    /// Switches it off, connections and all.
    fn off(self) -> SocketAddr {
        self.runtime.shutdown_background();
        self.address
    }
}

/// A listener that passes on what it hears.
struct Screen(mpsc::UnboundedSender<Update>);

impl Listener for Screen {
    async fn hear(&mut self, update: Update) {
        let _ = self.0.send(update);
    }
}

/// Waits for the first update that `wanted` accepts.
async fn heard(
    updates: &mut mpsc::UnboundedReceiver<Update>,
    what: &str,
    wanted: impl Fn(&Update) -> bool,
) {
    tokio::time::timeout(PATIENCE, async {
        loop {
            let update = updates.recv().await.expect("the screen is still followed");
            if wanted(&update) {
                return;
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("never heard: {what}"));
}

fn anywhere() -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], 0))
}

fn online(wanted: bool) -> impl Fn(&Update) -> bool {
    move |update| matches!(update, Update::Connection(now) if now.online == wanted)
}

/// A first run with nothing on the network, a machine whose address somebody types, that machine
/// switched off and on again, and the end.
#[tokio::test]
async fn a_remote_with_no_socket_follows_a_machine_and_stops() {
    let tasks = || {
        tokio::runtime::Handle::current()
            .metrics()
            .num_alive_tasks()
    };
    let before = tasks();
    let folder = km_testkit::Scratch::new("no-socket");
    let config = Config::new(folder.path()).with_locator(Arc::new(NoLocator));

    let core = Core::open(config).await.expect("opens with no machine");
    assert!(core.opened().machine.is_none());
    assert_eq!(core.opened().songs, Ok(0));

    let (screen, mut updates) = mpsc::unbounded_channel();
    core.start();
    core.follow(Screen(screen));
    heard(&mut updates, "no machine yet", online(false)).await;

    // Connecting copies the catalog, and says how that went.
    let mut copying = core.copying();
    assert_eq!(*copying.borrow_and_update(), Copying::Idle);
    let television = Television::on(anywhere()).await;
    let copied = core
        .connect()
        .connect_to(&television.url())
        .await
        .expect("connects");
    assert_eq!(copied.outcome, CopyOutcome::Imported(25));
    assert!(matches!(
        &*copying.borrow_and_update(),
        Copying::Done(Outcome::Imported { songs: 25, .. })
    ));
    heard(&mut updates, "the machine is there", online(true)).await;

    // The traits reach both halves: the copy here, and the machine there.
    let found = core
        .songs()
        .search(&BrowseQuery {
            limit: 10,
            ..BrowseQuery::default()
        })
        .await
        .expect("a search");
    let first: SongCode = found.songs.first().expect("a song").number;
    core.machine().enqueue(first).await.expect("queues");
    heard(
        &mut updates,
        "the song in the queue",
        |update| matches!(update, Update::Queue(queue) if queue.entries.len() == 1),
    )
    .await;
    core.favorites()
        .ensure_folder("Evening")
        .await
        .expect("a folder");

    // Switched off, the copy still answers. Switched on again, the machine is followed again.
    let address = television.off();
    heard(&mut updates, "the machine went away", online(false)).await;
    assert_eq!(core.songs().count().await, Ok(25));
    let television = Television::on(address).await;
    core.resume();
    heard(&mut updates, "the machine is back", online(true)).await;

    // Stopped, nothing speaks any more: the screen itself was dropped with the task that held it.
    core.shutdown().await;
    while updates.try_recv().is_ok() {}
    assert!(updates.is_closed(), "the task that fed the screen ended");
    assert_eq!(core.songs().count().await, Ok(25), "the copy still answers");

    // A second start does not begin it again.
    core.start();
    let (screen, mut updates) = mpsc::unbounded_channel();
    core.follow(Screen(screen));
    assert_eq!(updates.recv().await, None);

    // What is left belongs to the HTTP client, which ends its open connections when it is dropped.
    drop(core);
    tokio::time::timeout(PATIENCE, async {
        while tasks() > before {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("no task is left");
    television.off();
}

/// A machine named at the start needs nobody to press anything: starting copies its catalog.
#[tokio::test]
async fn starting_copies_the_catalog_of_the_machine_in_hand() {
    let television = Television::on(anywhere()).await;
    let folder = km_testkit::Scratch::new("no-socket-named");
    let config = Config::new(folder.path())
        .with_locator(Arc::new(NoLocator))
        .with_machine(Some(television.url()));

    let core = Core::open(config).await.expect("opens");
    assert_eq!(
        core.opened()
            .machine
            .as_ref()
            .map(|found| found.url.clone()),
        Some(television.url())
    );
    let mut copying = core.copying();
    core.start();
    tokio::time::timeout(
        PATIENCE,
        copying.wait_for(|now| matches!(now, Copying::Done(_))),
    )
    .await
    .expect("the copy ends")
    .expect("the remote is open");
    assert_eq!(core.songs().count().await, Ok(25));

    core.shutdown().await;
    television.off();
}
