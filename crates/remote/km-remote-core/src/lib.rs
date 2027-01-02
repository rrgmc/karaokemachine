//! The offline karaoke remote, as a library.
//!
//! Everything the remote *is* — this device's own copy of a machine's catalog, the favorites
//! collection, and the client for a machine that may be switched off. [`Core`] is all three, open.
//! Everything the remote *runs as* is somewhere else: `km-remote-web` is the desktop shell over this
//! crate, and the Android and iOS applications are two more.
//!
//! # With pages, and without
//!
//! The `pages` feature, on by default, adds [`Server`]: a [`Core`] with a socket and
//! `km-remote-pages`' web pages in front of it. The web-based remote is one of those. A remote with
//! native screens opens the [`Core`] by itself, and builds this crate without the feature: then
//! neither the pages, nor their templates, nor the HTTP server is compiled.
//!
//! # Why `core`
//!
//! A code review read this crate as four responsibilities — mirror, favorites, client, discovery —
//! under a name that says none of them, and proposed a rename. It does not survive the first line
//! above: those four are not four things sharing a bag, they are what *one* remote is, and there is
//! no arrangement in which a remote has the catalog but not the client. `core` is the half that is
//! not a host, which is exactly what the next section is about and what four shells over it make it.
//!
//! # Why this is a library and not a `main`
//!
//! **A `main` is the one part of a server that does not travel.** It reads `argv`, works out where
//! its files go, installs a log subscriber, prints a banner, and blocks until somebody presses
//! Ctrl-C — and a phone has none of those five things. So none of them are in here, and the
//! `Cargo.toml` says so by not depending on `clap`, `tracing-subscriber`, `directories` or
//! `km-console`.
//!
//! Four seams carry the differences instead, and each is a field or a phase rather than a
//! `#[cfg(target_os = …)]`. That distinction is the whole design: every one of these differs
//! between *hosts* rather than between platforms, so a `cfg` could not express it even where it
//! guessed the platform right.
//!
//! * **Where the files go is injected.** [`Config::data_dir`] has no default. The `directories`
//!   crate ships `lin.rs`, `mac.rs`, `win.rs` and `wasm.rs` and nothing else, so on Android it
//!   silently takes the Linux XDG path — which depends on `$HOME`, is normally unset there, and
//!   falls back to a working directory of `/`, which is not writable. The host knows the answer
//!   (`ProjectDirs`, `Context.getFilesDir()`, `NSDocumentDirectory`); this crate asks for it.
//! * **The bound address is readable before anything slow happens.** [`Bound`] and [`Server`] are
//!   two types rather than one call, so a port of `0` is answerable and a WebView can be pointed at
//!   a real URL while a cold first import is still running.
//! * **Shutdown is a future the caller supplies.** A closed window, an Activity's `onDestroy` and
//!   Ctrl-C are three hosts' spellings of one idea; `tokio::signal` is one of them and belongs to
//!   the desktop.
//! * **Discovery is a trait.** An mDNS browse on Android sees nothing unless Java is holding a
//!   `WifiManager.MulticastLock` for its duration, and on iOS it needs
//!   `NSLocalNetworkUsageDescription` in the bundle and a permission prompt. See [`Locator`](crate::find::Locator).
//!
//! # Starting one with pages
//!
//! Four phases, each an ordinary `async fn` the caller awaits, so a host can put its own work
//! between any two of them:
//!
//! ```no_run
//! # #[cfg(feature = "pages")]
//! # async fn example() -> anyhow::Result<()> {
//! use km_remote_core::{Bound, Config, Server, Stop};
//!
//! let config = Config::new("/some/where");
//! let bound = Bound::bind(&config).await?;          // 1. listening; the port is now knowable
//! let server = Server::open(bound, config).await?;  // 2. databases open, machine located
//! println!("{}", server.ready().url);
//!
//! let stop = Stop::default();
//! server.spawn_warm_up();                           // 3. catalog refresh, behind the pages
//! server.serve(stop.asked()).await                  // 4. answers until asked to stop
//! # }
//! ```
//!
//! **Phases rather than a callback**, and that is a considered choice rather than a style. A
//! `ready` callback cannot be awaited, forces a `Send + 'static` closure across whatever boundary
//! the host is on, and inverts control for nothing — where a phase boundary is a place a test can
//! stand and a host can do its own work. [`run`] is all four at once, for a caller with nothing to
//! say in between.

pub mod client;
pub mod favdb;
pub mod find;
pub mod link;
pub mod mirror;
#[cfg(feature = "pages")]
mod server;
pub mod sync;
#[cfg(feature = "updates")]
pub mod updates;

use std::future::Future;
#[cfg(feature = "pages")]
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use km_remote_flows::feed::{self, Listener};
use km_remote_flows::machine::{Connect, Favorites, Machine, Songs};
#[cfg(feature = "pages")]
use km_remote_pages::Capabilities;
use tokio::sync::watch;
use tokio::task::JoinSet;

use crate::client::{Api, MachineClient};
use crate::favdb::{FavDb, FavDbFavorites};
use crate::find::{Found, Locator};
use crate::link::Link;
use crate::mirror::{Mirror, MirrorSongs};
use crate::sync::Copying;

#[cfg(feature = "pages")]
pub use server::{Bound, DEFAULT_PORT, Ready, Server, Stop, run};

/// This crate's tracing target, for the shells that name it in a filter string.
///
/// Defined here so that the name is written once and a second shell cannot spell another one.
/// `CARGO_CRATE_NAME` answers for the crate doing the asking, so a host cannot derive this one for
/// itself.
pub const LOG_TARGET: &str = env!("CARGO_CRATE_NAME");

/// `km-remote-flows`' tracing target, passed on for the same shells.
///
/// They filter on it as well as on this crate, and reach it only through here. Re-exporting the name
/// costs nothing and keeps a dependency edge from being added for the sake of a string.
pub use km_remote_flows::LOG_TARGET as FLOWS_LOG_TARGET;

/// `km-remote-pages`' tracing target, passed on for the same reason.
#[cfg(feature = "pages")]
pub use km_remote_pages::LOG_TARGET as PAGES_LOG_TARGET;

/// Everything the remote needs to start, and nothing a command line had to provide.
///
/// **There is no `Default`, and that absence is the design.** A `Default` would have to invent a
/// [`data_dir`](Self::data_dir), and inventing it is exactly what goes wrong off the desktop: the
/// `directories` crate ships `lin.rs`, `mac.rs`, `win.rs` and `wasm.rs` and nothing else, so on
/// Android it silently takes the Linux XDG path — which depends on `$HOME`, is normally unset
/// there, and falls back to a working directory of `/`, which is not writable. A crate that cannot
/// answer the question should be made to ask it.
pub struct Config {
    /// Where `catalog.sqlite`, `favorites.sqlite` and `last-machine.json` live. Created if absent.
    pub data_dir: PathBuf,

    /// Which interface, and which port. For the [`Server`] alone.
    ///
    /// `port: 0` is supported and means "whatever is free"; [`Bound::address`] is how the caller
    /// learns what it got. A `--lan` flag does not appear here — choosing loopback or `0.0.0.0` is
    /// the host's decision, and this is where that decision lands rather than a second spelling of
    /// it.
    #[cfg(feature = "pages")]
    pub bind: SocketAddr,

    /// An address somebody named, or `None` to try what was remembered and then the network.
    pub machine: Option<String>,

    /// Re-read the whole catalog even when `catalog_version` says nothing has changed.
    pub force_refresh: bool,
    /// Whether [`Core::open`] looks on the network when it was given no machine and remembers none.
    ///
    /// The look takes seconds. A server spends them before it is ready. An app has a screen to
    /// draw, so it turns this off, and [`Core::start`] looks instead.
    pub look_at_open: bool,

    /// How to look for a machine on the network. See [`find::Locator`] for why this is a field.
    pub locator: Arc<dyn Locator>,

    /// What the pages offer.
    ///
    /// [`Capabilities::offline`] is the only value any shell passes today. It is a field so that a
    /// host wanting a reduced remote does not have to fork this crate to get one.
    #[cfg(feature = "pages")]
    pub capabilities: Capabilities,

    /// What the browser tab shows, as PNG bytes.
    ///
    /// Beside `capabilities` and for the same reason: it is the *shell's* answer, and a shell that
    /// is not this product would want its own. The default is [`km_remote_pages::ICON_REMOTE_PNG`], the
    /// green microphone, because every shell over this crate is the offline remote — the desktop
    /// window today, an Android and an iOS application later. The machine's own remote does not come
    /// through here at all; it takes `km-remote-pages`'s default, which is the amber one.
    #[cfg(feature = "pages")]
    pub icon_png: &'static [u8],

    /// Whether this remote checks once a day for a newer release and says so on its Setup tab.
    ///
    /// **Off unless a host asks**, because only an installed remote should: one somebody downloaded
    /// from the release page, which is every shell over this crate today. A library constructor that
    /// reached for the network by default would do it in every test that builds one.
    #[cfg(feature = "pages")]
    pub update_check: bool,
}

impl Config {
    /// The only constructor. The data directory has no default; everything else does.
    pub fn new(data_dir: impl Into<PathBuf>) -> Self {
        Self {
            data_dir: data_dir.into(),
            #[cfg(feature = "pages")]
            bind: SocketAddr::from(([127, 0, 0, 1], DEFAULT_PORT)),
            machine: None,
            force_refresh: false,
            look_at_open: true,
            #[cfg(feature = "mdns")]
            locator: Arc::new(find::Mdns::new()),
            #[cfg(not(feature = "mdns"))]
            locator: Arc::new(find::NoLocator),
            #[cfg(feature = "pages")]
            capabilities: Capabilities::offline(),
            #[cfg(feature = "pages")]
            icon_png: km_remote_pages::ICON_REMOTE_PNG,
            #[cfg(feature = "pages")]
            update_check: false,
        }
    }

    /// Checks for a newer release. See [`update_check`](Self::update_check).
    #[cfg(feature = "pages")]
    #[must_use]
    pub fn with_update_check(mut self, check: bool) -> Self {
        self.update_check = check;
        self
    }

    /// Which interface and port to bind. See [`bind`](Self::bind).
    #[cfg(feature = "pages")]
    #[must_use]
    pub fn with_bind(mut self, bind: SocketAddr) -> Self {
        self.bind = bind;
        self
    }

    /// An address somebody named, skipping discovery entirely.
    #[must_use]
    pub fn with_machine(mut self, machine: Option<String>) -> Self {
        self.machine = machine;
        self
    }

    /// Re-read the catalog whatever its version says.
    #[must_use]
    pub fn with_force_refresh(mut self, force: bool) -> Self {
        self.force_refresh = force;
        self
    }

    /// Whether to look on the network before opening. See [`look_at_open`](Self::look_at_open).
    #[must_use]
    pub fn with_look_at_open(mut self, look: bool) -> Self {
        self.look_at_open = look;
        self
    }

    /// How to look for a machine — [`find::NoLocator`] to not look at all.
    #[must_use]
    pub fn with_locator(mut self, locator: Arc<dyn Locator>) -> Self {
        self.locator = locator;
        self
    }
}

/// The offline remote, open: this device's catalog copy, its favorites, and the machine it follows.
///
/// **No socket and no page.** An interface that is not a web page holds one of these. [`Server`] is
/// one of these with a socket and the pages in front of it.
///
/// ```no_run
/// # async fn example() -> anyhow::Result<()> {
/// use km_remote_core::{Config, Core};
///
/// let core = Core::open(Config::new("/some/where")).await?; // databases open, machine located
/// core.start();                                             // follows the machine from here on
/// // core.follow(listener) draws what changes.
/// // core.resume() when the app comes back to the front.
/// core.shutdown().await;                                    // no task is left running
/// # Ok(())
/// # }
/// ```
///
/// Four traits answer everything a screen asks, as they do for the pages:
///
/// | | |
/// |---|---|
/// | [`songs`](Self::songs) | search, artists, tags and packages, from the catalog copy |
/// | [`machine`](Self::machine) | the queue, the transport, the settings, the singers, and [`Machine::connection`] |
/// | [`favorites`](Self::favorites) | the folders |
/// | [`connect`](Self::connect) | which machine: a typed address, a search for others, and a refresh of the catalog copy |
///
/// It needs a tokio runtime with its IO and time drivers on, both for the methods here and for the
/// ones of the four traits.
pub struct Core {
    songs: MirrorSongs,
    favorites: FavDbFavorites,
    /// Which machine, how it was found, and everything that can change that.
    ///
    /// **One field where there were six.** [`Core::machine_watch`] needs the client, the locator, the
    /// data directory, the mirror, the force-refresh flag and whether a machine was named; the
    /// machine card wants exactly the same six, so they are a value with a name rather than a
    /// capture list written out twice. See [`crate::link`].
    link: Arc<Link>,
    opened: Opened,
    tasks: Tasks,
    started: AtomicBool,
    /// Whether [`Core::start`] looks for a machine at once, because opening did not.
    look_at_start: bool,
}

/// What [`Core::open`] found.
#[derive(Debug, Clone)]
pub struct Opened {
    /// Where the two databases are.
    pub data_dir: PathBuf,
    /// The machine this run talks to first, if one was named, remembered or found.
    ///
    /// `None` is ordinary and is not a failure: browsing, searching and favorites all answer
    /// without one. **It is a snapshot.** [`Machine::connection`] says what is true now.
    pub machine: Option<Found>,
    /// How many songs the catalog copy held, or why it could not be counted. A `String` rather than
    /// an error type because the only thing anybody does with it is show it to a person.
    pub songs: Result<usize, String>,
}

/// The tasks a remote runs behind its screens, kept so that stopping can end every one of them.
///
/// `None` once stopped. A task asked for after that is not started.
struct Tasks(Mutex<Option<JoinSet<()>>>);

impl Default for Tasks {
    fn default() -> Self {
        Self(Mutex::new(Some(JoinSet::new())))
    }
}

impl Tasks {
    fn spawn(&self, task: impl Future<Output = ()> + Send + 'static) {
        let mut held = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(set) = held.as_mut() {
            // The ones that ended by themselves, which the set holds until somebody asks.
            while set.try_join_next().is_some() {}
            set.spawn(task);
        }
    }

    async fn stop(&self) {
        let held = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        if let Some(mut set) = held {
            set.shutdown().await;
        }
    }
}

impl Core {
    /// Opens the two databases and finds a machine. Starts nothing that follows it: see
    /// [`start`](Self::start).
    ///
    /// The machine lookup runs under `spawn_blocking`: a [`Locator`] is a blocking call by design, and
    /// looking for a television that is switched off would otherwise stall the whole runtime for a
    /// second and a half.
    pub async fn open(config: Config) -> Result<Self> {
        std::fs::create_dir_all(&config.data_dir)
            .with_context(|| format!("creating {}", config.data_dir.display()))?;

        let mirror = Mirror::open(&config.data_dir).context("opening the catalog copy")?;
        let songs = MirrorSongs::new(mirror);
        let held = songs.handle();

        let favorites = FavDb::open(&config.data_dir).context("opening the favorites")?;
        favorites.seed().context("making the first folder")?;
        let favorites = FavDbFavorites::new(favorites);

        let machine = MachineClient::new();

        // **The radar comes first, so it is already listening while everything below runs.** That
        // is the whole change of shape: a look used to start when somebody wanted an answer, so the
        // answer was always as old as the question. With a watcher the registry has been filling
        // itself in since the process began, and the third rung of `locate` costs nothing.
        let radar = Arc::new(find::Radar::new(Arc::clone(&config.locator)));

        let known = find::known(&config.data_dir);
        let stale = known.as_ref().is_some_and(|known| {
            km_api::discover::known::is_stale(known, std::time::SystemTime::now())
        });

        let look_at_start = !config.look_at_open && config.machine.is_none() && known.is_none();
        let found = if look_at_start {
            None
        } else {
            let asked = config.machine.clone();
            let known = known.clone();
            let radar = Arc::clone(&radar);
            tokio::task::spawn_blocking(move || {
                find::locate(asked.as_deref(), known.as_ref(), &radar)
            })
            .await
            .context("looking for a machine")?
        };
        // **Pointed at, but not written down.** Remembering here is what made a dead address
        // permanent: `locate` had verified nothing, so an address that has not answered since August
        // was rewritten on every start, and because a remembered address short-circuits the browse
        // it could never be replaced by the machine actually on the network. The address is
        // remembered by [`Core::machine_watch`] once something answers at it instead.
        if let Some(found) = &found {
            machine.point_at(Api::new(&found.url));
            // The name it gave last, so that a screen can say which machine does not answer.
            if let Some(known) = known.as_ref().filter(|known| known.url == found.url) {
                machine.set_machine_name(known.name.clone());
            }
        }

        // **A record older than `STALE_AFTER` gets the network asked at once**, and that is the
        // whole of what age changes. The address above is still used immediately either way — the
        // trade `A remote looks again when its machine goes quiet` bought, that opening instantly
        // beats opening in a second and a half, is untouched. What being stale buys is that the
        // watch does not wait for the connection to fail before correcting the address.
        //
        // **Asked and not waited for.** For a locator that has to sweep, the asking takes the whole
        // sweep, and nothing is on the screen until this function returns.
        let tasks = Tasks::default();
        if stale {
            let radar = Arc::clone(&radar);
            tasks.spawn(async move { radar.poke().await });
        }

        let link = Arc::new(Link::new(
            machine.clone(),
            radar,
            config.data_dir.clone(),
            Arc::clone(&held),
            config.force_refresh,
            link::Origin {
                pinned: config.machine.is_some(),
                how: found.as_ref().map(|found| found.how),
                known,
            },
        ));

        let count = songs.count().await.map_err(|error| error.to_string());

        Ok(Self {
            songs,
            favorites,
            link,
            opened: Opened {
                data_dir: config.data_dir,
                machine: found,
                songs: count,
            },
            tasks,
            started: AtomicBool::new(false),
            look_at_start,
        })
    }

    /// What [`open`](Self::open) found.
    pub fn opened(&self) -> &Opened {
        &self.opened
    }

    /// The catalog, from this device's copy. It answers with the machine switched off.
    pub fn songs(&self) -> Arc<dyn Songs> {
        Arc::new(self.songs.clone())
    }

    /// The machine: its queue, its player, its singers, and whether it is reachable.
    ///
    /// [`Machine::subscribe`] is the raw stream of its events. [`follow`](Self::follow) is what an
    /// interface wants instead.
    pub fn machine(&self) -> Arc<dyn Machine> {
        Arc::new(self.client().clone())
    }

    /// This device's folders of songs.
    pub fn favorites(&self) -> Arc<dyn Favorites> {
        Arc::new(self.favorites.clone())
    }

    /// Which machine this device talks to, and the ways of changing that.
    ///
    /// [`Connect::connect_to`] takes an address somebody typed, [`Connect::rescan`] looks on the
    /// network, [`Connect::use_found`] takes what a look offered, and [`Connect::refresh`] copies the
    /// catalog again. [`copying`](Self::copying) says how far a copy is.
    pub fn connect(&self) -> Arc<dyn Connect> {
        Arc::clone(&self.link) as Arc<dyn Connect>
    }

    /// The client for the machine — **live**, unlike [`Opened::machine`].
    ///
    /// [`Opened`] is a report of what [`open`](Self::open) found, and it is right to be a snapshot: it
    /// is what a host prints at startup. This is the other question, and a host that shows a screen
    /// about the machine has to ask it instead: the watch that [`start`](Self::start) begins re-points
    /// this client every time it finds one, so `client().api()` is the only thing that answers "what
    /// are we talking to *now*".
    ///
    /// **Added because both mobile shells got that wrong in the same way**, which is what a shared
    /// `km-remote-web-host` made visible: each showed a "no machine found" screen, polled the snapshot
    /// waiting for it to change, and waited for ever while the log showed the remote finding a
    /// machine, mirroring the catalog and connecting. The screen was a dead end on a first run on
    /// a quiet network — the exact case the polling was written to rescue.
    pub fn client(&self) -> &MachineClient {
        self.link.machine()
    }

    /// The value behind [`connect`](Self::connect), for a host that wants more than the trait: what
    /// the network is saying, and the machine this device knows.
    pub fn link(&self) -> &Arc<Link> {
        &self.link
    }

    /// Whether the catalog is being copied, and how far that is.
    ///
    /// Every copy reports here, whoever asked for it: the one [`start`](Self::start) makes, the one
    /// that follows a change of machine, and the one somebody pressed a button for. Where two run at
    /// once, the one that began last is the one reported.
    pub fn copying(&self) -> watch::Receiver<Copying> {
        self.link.copying()
    }

    /// Follows the machine from here on: copies its catalog if that changed, holds its event stream,
    /// and looks for it again when it goes quiet.
    ///
    /// Returns at once. A second call does nothing.
    pub fn start(&self) {
        if self.started.swap(true, Ordering::Relaxed) {
            return;
        }
        self.spawn_warm_up();
        self.spawn_followers();
    }

    /// Tells `listener` everything, and then what changes, until [`shutdown`](Self::shutdown).
    ///
    /// See [`feed`] for what an update is and how often each kind arrives. It says nothing useful
    /// until [`start`](Self::start) has been called.
    pub fn follow(&self, mut listener: impl Listener + 'static) {
        let machine = self.client().clone();
        self.tasks
            .spawn(async move { feed::run(&machine, &mut listener).await });
    }

    /// Somebody is looking at the remote again, so try the machine now.
    ///
    /// Call it when the app comes back to the front. **On Android, take the multicast lock first**:
    /// this also asks the network again, and without the lock nothing answers. It does nothing while
    /// the machine is answering. The web pages say the same thing by opening their event stream.
    pub fn resume(&self) {
        feed::resume(self.client());
    }

    /// Ends every task this started, and returns when they have ended.
    ///
    /// The catalog copy and the favorites still answer afterwards, and nothing follows the machine
    /// any more. [`start`](Self::start) does not begin it again: open another `Core`. Dropping a
    /// `Core` ends the same tasks without waiting for them.
    ///
    /// **Two things outlive it, and neither is a task.** A search of the network that has begun runs
    /// to its own time limit on a blocking thread, and its answer goes nowhere. A
    /// [`Mdns`](crate::find::Mdns) keeps its daemon until the process ends, so a host that opens a
    /// second `Core` hands it the same locator.
    pub async fn shutdown(&self) {
        self.tasks.stop().await;
    }

    /// Brings the catalog copy up to date, and returns when that is done.
    ///
    /// [`start`](Self::start) does this in the background, which is what a host with a screen wants.
    pub async fn warm_up(&self) {
        self.warming().await;
    }

    /// [`warm_up`](Self::warm_up), in the background.
    fn spawn_warm_up(&self) {
        self.tasks.spawn(self.warming());
    }

    /// The watch for a machine and its event stream, in the background.
    fn spawn_followers(&self) {
        self.tasks.spawn(self.machine_watch());
        self.tasks
            .spawn(client::event_stream(self.client().clone()));
    }

    /// The body of the warm-up, holding only what it needs so that it can outlive the borrow.
    fn warming(&self) -> impl Future<Output = ()> + Send + 'static {
        let api = self.client().api();
        let link = Arc::clone(&self.link);
        async move {
            if let Some(api) = api {
                refresh_catalog(&api, &link).await;
            }
        }
    }

    /// Looks for a machine again when the one in hand stops answering, and writes down the one that
    /// does.
    ///
    /// **Two jobs, one loop, because they are the same question asked either way round.** A remote
    /// that cannot reach its machine should look for another; a remote that can should record where
    /// it is. Splitting them would mean two timers reading the same connection.
    ///
    /// Why this exists: [`find::locate`] runs **once**, at [`Core::open`], and prefers a
    /// remembered address over the network so that opening is instant. That is the right trade for
    /// the common case and it has no way back — a machine that moved, or a remembered address that
    /// was never reachable, could not be replaced by the one actually advertising itself, and the
    /// event stream would retry the dead address for as long as the process lived. Recovering here
    /// rather than at startup keeps the instant open and still ends up on the right machine.
    ///
    /// **Nothing is remembered until it answers.** The address is written down when the connection
    /// is *online*, not when it is chosen, which is what stops an address that has never worked
    /// being rewritten on every start and short-circuiting the browse for ever.
    fn machine_watch(&self) -> impl Future<Output = ()> + Send + 'static {
        let link = Arc::clone(&self.link);
        let mut at_once = self.look_at_start;
        async move {
            let machine = link.machine().clone();

            loop {
                // **Push where there is a push, and a tick underneath it.** The watcher wakes this
                // the moment a machine appears, disappears or changes address, so the case the whole
                // feature is about now fires in under a second instead of up to twenty. The tick
                // stays for three reasons that are easy to miss: `Sweep` has nothing to push and
                // must be polled, a watcher whose daemon would not open needs somebody to call
                // `poke` on it, and a poll is how a host with no watcher looks at all.
                // An app that opened without looking has nothing to wait for.
                if !std::mem::take(&mut at_once) {
                    let attention = machine.attention();
                    tokio::select! {
                        () = link.radar().changed() => {}
                        () = attention.notified() => {
                            // Somebody is looking at a page again. On Android that means the multicast
                            // lock has just been retaken, so this is the moment a query is worth
                            // sending; see `MachineClient::wake`.
                            link.radar().poke().await;
                        }
                        () = tokio::time::sleep(find::RECOVERY_INTERVAL) => {}
                    }
                }

                let online = machine.connection().online;
                let current = machine.api().map(|api| api.base().to_owned());

                // A machine somebody named is not one to wander away from; see [`Link::pinned`].
                //
                // **Read every tick rather than captured once**, because the pin is not only a
                // command-line fact: typing an address into the Now tab's card sets it and *Rescan*
                // clears it, and a loop holding the value from startup would go on obeying an
                // instruction somebody has since withdrawn.
                if link.pinned() {
                    continue;
                }

                // A host with no watcher learns nothing without being asked, and only while it is
                // worth asking: 1,021 TCP connects every twenty seconds from a phone in a pocket
                // that is happily connected would be a battery bug rather than a feature.
                if !online && link.radar().watches_by_itself() {
                    // Nothing to do: the registry is current by construction.
                } else if !online {
                    let _ = link.look().await;
                }

                let known = link.known();
                let answering = link.answering_id();
                let seen = link.radar().seen();
                let stale = known.as_ref().is_some_and(|known| {
                    km_api::discover::known::is_stale(known, std::time::SystemTime::now())
                });
                let situation = km_api::discover::known::Situation {
                    pinned: false,
                    online,
                    current: current.as_deref(),
                    known: known.as_ref(),
                    seen: &seen,
                    answering_id: answering.as_deref(),
                    stale,
                    // **The remote may adopt, and the two tools that write to a machine may not.**
                    // The worst thing that happens here is mirroring the wrong catalog, which
                    // `A remote looks again when its machine goes quiet` weighs against a remote
                    // that sits idle beside a working machine; the worst thing that happens to
                    // `km-package-builder` is a package installed on somebody else's box.
                    adopts: true,
                    default_port: km_api::discover::SERVICE.default_port,
                };
                let km_api::discover::known::Choice::Use { url, why } =
                    km_api::discover::known::choose(&situation)
                else {
                    continue;
                };

                tracing::info!(machine = %url, why = why.label(), "pointing at a machine");
                link.point_at(&url, why);

                // The catalog is fetched from whatever machine is in hand, so switching machines
                // means the copy is of the wrong one — or, after the migration that discards a
                // catalog written before song codes, of nothing at all. The event stream will
                // reconnect on its own; this is the half it does not do.
                let api = Api::new(&url);
                refresh_catalog(&api, &link).await;
            }
        }
    }
}

/// Brings the catalog copy up to date with one machine, saying what happened and swallowing what did
/// not.
///
/// Shared by the warm-up and by [`Core::machine_watch`], which needs exactly this after switching to
/// a machine found on the network: the copy in hand was of a different one.
async fn refresh_catalog(api: &Api, link: &Link) {
    match link.copy_from(api).await {
        Ok(sync::Outcome::AlreadyCurrent { songs }) => {
            tracing::info!(songs, "the song list is already up to date");
        }
        Ok(sync::Outcome::Imported { songs, version }) => {
            tracing::info!(songs, version, "copied the song list from the machine");
        }
        // Not fatal, and deliberately: a mirror from last week is a working remote, and refusing to
        // start because a television is off would defeat the point of the thing.
        Err(error) => {
            tracing::warn!(%error, "could not refresh the song list; using the copy already held");
        }
    }
}

/// What the tests need and the remote does not: a scratch folder and a stand-in for the network.
#[cfg(test)]
mod testing;

#[cfg(all(test, feature = "pages"))]
mod tests;
