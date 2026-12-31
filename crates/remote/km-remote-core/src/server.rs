//! The web pages, served over HTTP by a [`Core`].
//!
//! Behind the `pages` feature. A remote with native screens opens a [`Core`] and compiles none of
//! this.

use std::future::Future;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use km_remote_pages::Remote;

use crate::client::MachineClient;
use crate::find::Found;
use crate::link::Link;
use crate::{Config, Core};

/// The port the remote serves on unless a host says otherwise.
///
/// One past `km-package-builder`'s 8178, which is one past the machine's own 8177. Named here
/// rather than in a `clap` attribute so the number is defined once and a second shell cannot pick a
/// different one by accident.
pub const DEFAULT_PORT: u16 = 8179;

/// Whether the store that installed this program updates it, for the host that decides
/// [`Config::update_check`].
pub use km_updates::updated_by_store;

/// The installed remote's update check, started.
///
/// **The release page, never a file.** `update.json` maps one download per platform, and that is
/// the machine's; the remote's own carrier sits beside it on the page. **The switch is kept in the
/// bookkeeping file**, because this remote's preferences are cookies, one set per browser, and a
/// daily check is a fact about the installation rather than about a browser. On until somebody turns
/// it off, as the decision `The machine and the remote say when a newer release is out` says.
fn update_checker(data_dir: &std::path::Path) -> km_updates::Checker {
    let checker = km_updates::Checker::new(km_updates::Config {
        app: "km-remote".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        data_dir: data_dir.to_path_buf(),
        automatic: true,
        keeps_switch: true,
        downloads: km_updates::Downloads::ReleasePage,
        manifest_url: km_updates::manifest_url(),
        // A copy that a store updates never gets this far: `Config::update_check` is off for it.
        from_store: false,
    });
    checker.start();
    checker
}

/// A shutdown somebody can ask for from elsewhere.
///
/// Clone it and hand one half to whatever can ask — a window's close button, an Activity's
/// `onDestroy`, a Ctrl-C handler. **`notify_one` rather than `notify_waiters`**, because it stores
/// a permit: asking before anybody is waiting still works, and that case is real rather than
/// theoretical, since a window can be closed while the first catalog import is still running.
#[derive(Clone, Default)]
pub struct Stop(Arc<tokio::sync::Notify>);

impl Stop {
    /// Asks the server to stop. Idempotent, and safe to call before anybody is listening.
    pub fn ask(&self) {
        self.0.notify_one();
    }

    /// The future to hand [`Server::serve`]. Resolves once [`ask`](Self::ask) has been called.
    pub async fn asked(self) {
        self.0.notified().await;
    }
}

/// What a run turned out to be, once there is something to say about it.
///
/// Handed back rather than pushed through a callback, so that a host prints it, stores it, or
/// ignores it entirely without this crate knowing which.
#[derive(Debug, Clone)]
pub struct Ready {
    /// What the socket actually bound to. Real even when [`Config::bind`] asked for port 0.
    pub address: SocketAddr,
    /// The loopback URL — see [`Bound::url`].
    pub url: String,
    /// Where the two databases went. Echoed back because a host that computed it wants it in a
    /// banner, and reading it off `Config` would mean keeping the whole struct alive to print one
    /// line.
    pub data_dir: PathBuf,
    /// The machine this run will talk to, if one was named, remembered or found.
    ///
    /// `None` is ordinary and is not a failure: browsing, searching and favorites all answer
    /// without one, which is the entire reason this program exists.
    pub machine: Option<Found>,
    /// How many songs the mirror already holds, or why it could not be counted. A `String` rather
    /// than an error type because the only thing anybody does with it is show it to a person.
    pub songs: Result<usize, String>,
}

/// A listening socket, and nothing else yet.
///
/// **The first phase is separate from the second on purpose.** The operating system accepts into
/// the backlog from the moment a socket is bound, so a browser or a WebView pointed here during a
/// cold first import waits on a tab that is loading rather than one that was refused. It is also
/// the only way to answer "which port?" before the answer is needed, which [`Config::bind`] with a
/// port of 0 makes compulsory.
pub struct Bound {
    listener: tokio::net::TcpListener,
    address: SocketAddr,
    url: String,
}

impl Bound {
    /// Binds, and does nothing else. Everything slow is in [`Server::open`].
    pub async fn bind(config: &Config) -> Result<Self> {
        let listener = tokio::net::TcpListener::bind(config.bind)
            .await
            .with_context(|| format!("binding {}", config.bind))?;
        let address = listener
            .local_addr()
            .context("asking the socket what it bound to")?;
        Ok(Self {
            url: format!("http://127.0.0.1:{}/", address.port()),
            listener,
            address,
        })
    }

    /// What the socket really got, port included.
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// `http://127.0.0.1:<port>/` — what a browser or a webview should be pointed at.
    ///
    /// **Deliberately not [`address`](Self::address) formatted.** Bound to every interface that
    /// reads `0.0.0.0:8179`, which is a valid thing to bind and not a thing anything can connect to.
    pub fn url(&self) -> &str {
        &self.url
    }
}

/// The remote with its pages, assembled and not yet answering.
///
/// A [`Core`], a socket, and the state the pages are drawn from.
pub struct Server {
    listener: tokio::net::TcpListener,
    remote: Remote,
    ready: Ready,
    core: Core,
}

impl Server {
    /// Opens the [`Core`] and builds the state the pages are served from.
    ///
    /// Everything between the bind and the banner. See [`Core::open`].
    pub async fn open(bound: Bound, config: Config) -> Result<Self> {
        let capabilities = config.capabilities;
        let icon_png = config.icon_png;
        let update_check = config.update_check;
        let core = Core::open(config).await?;

        let mut remote = Remote::new(
            core.songs(),
            core.machine(),
            Some(core.favorites()),
            capabilities,
        )
        .with_icon(icon_png)
        // What makes the Now tab's machine card appear. The online remote passes no such thing, and
        // `Capabilities::connection` is what its templates read to know that.
        .with_connect(core.connect());
        if update_check {
            remote = remote.with_updates(update_checker(&core.opened().data_dir));
        }

        let opened = core.opened().clone();
        Ok(Self {
            ready: Ready {
                address: bound.address,
                url: bound.url,
                data_dir: opened.data_dir,
                machine: opened.machine,
                songs: opened.songs,
            },
            listener: bound.listener,
            remote,
            core,
        })
    }

    /// What a host prints, stores, or ignores.
    pub fn ready(&self) -> &Ready {
        &self.ready
    }

    /// The state the pages are served from, for a host that wants to reach past this crate.
    pub fn remote(&self) -> &Remote {
        &self.remote
    }

    /// The client for the machine, which is live where [`Ready::machine`] is not. See
    /// [`Core::client`].
    pub fn machine(&self) -> &MachineClient {
        self.core.client()
    }

    /// Which machine, how it was found, and the three ways of changing that. See [`Core::link`].
    pub fn link(&self) -> &Arc<Link> {
        self.core.link()
    }

    /// Brings the catalog copy up to date.
    ///
    /// Awaitable for a host that wants to finish before serving; see
    /// [`spawn_warm_up`](Self::spawn_warm_up) for the usual case, which does not.
    pub async fn warm_up(&self) {
        self.core.warm_up().await;
    }

    /// The same work, detached, so that pages are answered while it runs.
    ///
    /// **This is what a first run needs and what the binary this came from did not do.** A cold
    /// import of a six-figure catalog is a minute, and it used to happen before `axum::serve` was
    /// called at all — so every request sat in the accept backlog until it finished. On a desktop
    /// that is a slow tab; on a phone it is a launch indistinguishable from a hang. The pages are
    /// served from whatever the mirror already holds, which is the offline app's whole premise.
    pub fn spawn_warm_up(&self) {
        self.core.spawn_warm_up();
    }

    /// Answers until `shutdown` resolves, then ends every task the remote was running.
    ///
    /// **No `tokio::signal` in here.** Ctrl-C is one host's idea of "stop"; a closed window and an
    /// Activity's `onDestroy` are two others, and neither is reachable from a signal handler. The
    /// future is the seam, and [`Stop`] is a ready-made one.
    pub async fn serve(self, shutdown: impl Future<Output = ()> + Send + 'static) -> Result<()> {
        self.core.spawn_followers();
        self.core
            .tasks
            .spawn(km_remote_pages::handlers::pump(self.remote.clone()));

        let served = axum::serve(
            self.listener,
            km_remote_pages::router(self.remote).into_make_service(),
        )
        .with_graceful_shutdown(shutdown)
        .await
        .context("serving the remote");
        self.core.shutdown().await;
        served
    }
}

/// All four phases, for a host with nothing to say in between.
///
/// The catalog refresh runs behind the pages; see [`Server::spawn_warm_up`].
pub async fn run(
    config: Config,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> Result<()> {
    let bound = Bound::bind(&config).await?;
    let server = Server::open(bound, config).await?;
    server.spawn_warm_up();
    server.serve(shutdown).await
}
