//! The command line and the entry point both binaries call.
//!
//! **Not `#[tokio::main]`, because of the window.** `tao`'s event loop must own the main thread and
//! its `run` never returns, so the runtime is built by hand and the server is *spawned* on it — the
//! same shape as `km-admin` and `km-package-builder`. A headless run then simply waits on the
//! server.
//!
//! | Run | What it shows |
//! |---|---|
//! | `km-library` with `desktop`, Windows and macOS | the icon in the bar, and the window unless `--background` |
//! | `km-library-console`, or any build without `desktop` | nothing: the console and the log |
//! | Linux, always | nothing: there is no `desktop` there |

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::PathBuf;
use std::time::Duration;

use anyhow::Context as _;
use clap::Parser;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::util::SubscriberInitExt as _;

use crate::autostart::{self, Launch, Switch};
use crate::{Dirs, Library, default_bind, resolve_bind};

/// Song library server that shares packages and wallpaper packs with every machine.
#[derive(Debug, Parser)]
#[command(name = "km-library", version)]
pub struct Cli {
    /// Folder for settings, the catalog and packages, instead of the default location.
    #[arg(long, value_name = "DIR")]
    pub data_dir: Option<PathBuf>,

    /// Address to listen on for this run: a port, or `ADDRESS:PORT`.
    ///
    /// A port alone listens on every network interface and changes only the port. Use
    /// `--data-dir` as well, or two libraries on two ports will share one catalog and one packages
    /// folder.
    #[arg(long, value_name = "ADDR")]
    pub api_bind: Option<String>,

    /// Serve on this port for this run. Same as `--api-bind <port>`.
    #[arg(long, value_name = "PORT", conflicts_with = "api_bind")]
    pub port: Option<u16>,

    /// Log filter, in `tracing` syntax. If omitted, `RUST_LOG` is used.
    #[arg(long, value_name = "FILTER")]
    pub log: Option<String>,

    /// Turn starting the library at sign-in on or off, then exit.
    ///
    /// On Windows this writes or removes a value under your `Run` key, and on macOS it adds or
    /// removes a login item. With `--data-dir`, a start at sign-in uses that folder too. On Linux
    /// the library starts with the computer instead, using
    /// `sudo systemctl enable --now km-library`; this option prints that and exits with an error.
    #[arg(long, value_name = "on|off", value_enum, conflicts_with_all = ["api_bind", "port", "background"])]
    pub autostart: Option<Switch>,

    /// Start with only the tray or menu bar icon, and no window. Used when starting at sign-in.
    #[arg(long)]
    pub background: bool,
}

impl Cli {
    /// Where to listen.
    ///
    /// # Errors
    ///
    /// An `--api-bind` that will not read.
    pub fn bind(&self) -> anyhow::Result<SocketAddr> {
        match (&self.api_bind, self.port) {
            (Some(value), _) => resolve_bind(value, default_bind()),
            (None, Some(port)) => Ok(SocketAddr::new(default_bind().ip(), port)),
            (None, None) => Ok(default_bind()),
        }
    }
}

/// Which of the two binaries is running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    /// `km-library`: the icon and the window, where the build has them.
    Windowed,
    /// `km-library-console`: never an icon or a window, and its console kept.
    Console,
}

/// Whether this run puts the icon in the bar and keeps a window behind it.
///
/// **The build decides, and the console twin never wants one.** `--background` does not decline
/// the desktop: it is a desktop run that starts with the window hidden.
pub fn wants_the_desktop(shell: Shell, desktop_built: bool) -> bool {
    matches!(shell, Shell::Windowed) && desktop_built
}

/// Whether the window shows when the library starts.
///
/// **Not at a start at sign-in**: the decision is that it *starts to its icon with no window*.
/// Windows says so with `--background` on the `Run` value; macOS cannot carry an argument on a login
/// item and says so in the launch's own Apple Event. And **always when there is no icon** to bring
/// it back from, or the library would be running unseen — exactly what the icon exists to prevent.
pub fn shows_the_window_at_start(background: bool, at_sign_in: bool, has_an_icon: bool) -> bool {
    !has_an_icon || !(background || at_sign_in)
}

/// The page the window loads and `Open in browser` opens: the library's own owner's page.
///
/// `/admin` itself, never `/` or `/admin/`, which redirect to it: a window's profile keeps an HTTP
/// cache, and a shell opens the page it exists to show rather than a door that redirects there.
///
/// **Loopback when the library listens everywhere**, because this is the page on this computer;
/// the address the library listens on when it was told one.
pub fn owner_page(listening: SocketAddr) -> String {
    let ip = match listening.ip() {
        IpAddr::V4(ip) if ip.is_unspecified() => IpAddr::V4(Ipv4Addr::LOCALHOST),
        IpAddr::V6(ip) if ip.is_unspecified() => IpAddr::V6(Ipv6Addr::LOCALHOST),
        ip => ip,
    };
    format!("http://{}/admin", SocketAddr::new(ip, listening.port()))
}

/// How long a headless library asked to stop gives the requests in flight to finish.
///
/// Longer than `Quit`'s three seconds, because nobody is watching an icon and an upload of a package
/// is worth letting land; well inside systemd's default `TimeoutStopSec` of ninety, so the service
/// manager never has to kill what is already stopping.
const HEADLESS_STOP_GRACE: Duration = Duration::from_secs(20);

/// The server, running, and how to stop it.
pub(crate) struct Running {
    runtime: tokio::runtime::Runtime,
    server: tokio::task::JoinHandle<std::io::Result<()>>,
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    /// Fires when the server task ends, however it ends.
    ended: Option<tokio::sync::oneshot::Receiver<()>>,
}

impl Running {
    /// Stops the server and waits for it a moment, so the network hears the library leave.
    ///
    /// Bounded: `Quit` that hung on a slow client would be a `Quit` that did not.
    #[cfg_attr(not(feature = "desktop"), allow(dead_code))]
    pub(crate) fn stop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
            let _ = self.runtime.block_on(tokio::time::timeout(
                Duration::from_secs(3),
                &mut self.server,
            ));
        }
    }

    /// Calls `then` once the server has ended, from a task on the runtime.
    ///
    /// **A loop that owns the main thread has to end when the server does**, or the icon sits in
    /// the bar in front of a library that is no longer serving.
    #[cfg_attr(not(feature = "desktop"), allow(dead_code))]
    pub(crate) fn when_ended(&mut self, then: impl FnOnce() + Send + 'static) {
        if let Some(ended) = self.ended.take() {
            self.runtime.spawn(async move {
                let _ = ended.await;
                then();
            });
        }
    }

    /// Serves until the server ends or the library is asked to stop, which is a headless run's
    /// whole life.
    ///
    /// **Asked to stop, it stops the way `Quit` does**: the server is told to shut down, the
    /// requests in flight get [`HEADLESS_STOP_GRACE`] to finish, and the advertisement is withdrawn
    /// as the server returns. This is what `systemctl stop` reaches, through SIGTERM.
    fn wait(self) -> anyhow::Result<()> {
        let Self {
            runtime,
            mut server,
            stop,
            ended: _ended,
        } = self;
        runtime.block_on(async move {
            tokio::select! {
                served = &mut server => {
                    served.context("the server task ended unexpectedly")??;
                    return Ok(());
                }
                () = crate::stop::requested() => {}
            }
            if let Some(stop) = stop {
                let _ = stop.send(());
            }
            match tokio::time::timeout(HEADLESS_STOP_GRACE, &mut server).await {
                Ok(served) => {
                    served.context("the server task ended unexpectedly")??;
                    tracing::info!("the song library has stopped");
                }
                Err(_) => tracing::warn!(
                    grace = ?HEADLESS_STOP_GRACE,
                    "requests were still running when the time to finish them ran out; stopping anyway"
                ),
            }
            Ok(())
        })
    }
}

/// The entry point, called by both binaries.
///
/// # Errors
///
/// A command line that will not read, a folder or port the library cannot have, and on Linux
/// `--autostart`, which has nothing to register there.
pub fn run(shell: Shell) -> anyhow::Result<()> {
    let cli = Cli::parse();

    // **Which executable this is decides whether the console matters**: the windowed one is
    // GUI-subsystem on Windows, where `println!` panics, and lets go of a console it was handed.
    km_console::decide_where_to_talk(match shell {
        Shell::Windowed => km_console::Console::NotWanted,
        Shell::Console => km_console::Console::Wanted,
    });

    if let Some(switch) = cli.autostart {
        return switch_autostart(switch, &cli);
    }

    let bind = cli.bind()?;
    let dirs = match &cli.data_dir {
        Some(dir) => Dirs::at(dir),
        None => Dirs::discover().ok_or_else(|| {
            anyhow::anyhow!("could not find a home directory on this platform: give --data-dir")
        })?,
    };
    init_logging(&cli, &dirs);

    // What the window's checkbox registers is this run: this executable and this data folder.
    match Launch::current(cli.data_dir.as_deref()) {
        Ok(launch) => autostart::remember(launch),
        Err(error) => tracing::warn!(%error, "the checkbox cannot find this program to register"),
    }

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("starting the async runtime")?;

    let library = runtime.block_on(async move {
        tokio::task::spawn_blocking(move || Library::open(dirs, bind)).await
    })??;
    let listening = runtime.block_on(library.bind())?;
    let address = listening.local_addr;
    tracing::info!(
        %address,
        name = %library.host().settings().name,
        read_protected = library.read_protected(),
        "the song library is serving"
    );
    if let Some(pin) = library.factory_pin() {
        // **Both, every start, until the owner sets their own.** Said for whoever is looking, and
        // logged for whoever looks later. Through `say`: a GUI-subsystem run has no stdout.
        km_console::say(format!(
            "km-library admin PIN: {pin}  (set your own password to stop this message)"
        ));
        tracing::warn!(pin = %pin, "the admin password is still the generated PIN");
    }

    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let (end, ended) = tokio::sync::oneshot::channel::<()>();
    let server = runtime.spawn(async move {
        let served = listening
            .serve_with_shutdown(async move {
                let _ = stopped.await;
            })
            .await;
        let _ = end.send(());
        served
    });
    let running = Running {
        runtime,
        server,
        stop: Some(stop),
        ended: Some(ended),
    };

    #[cfg(feature = "desktop")]
    if wants_the_desktop(shell, true) {
        return crate::desktop::run(running, library, &owner_page(address), cli.background);
    }
    running.wait()
}

/// `--autostart on|off`: the same code the window's checkbox calls.
fn switch_autostart(switch: Switch, cli: &Cli) -> anyhow::Result<()> {
    let launch = Launch::current(cli.data_dir.as_deref())
        .context("could not find this program to register")?;
    let now = autostart::set(switch.is_on(), &launch)?;
    km_console::say(match now {
        autostart::Registration::On => "km-library will start when you sign in.".to_owned(),
        autostart::Registration::Off => "km-library will not start when you sign in.".to_owned(),
        autostart::Registration::NeedsApproval => {
            "km-library will start when you sign in once you allow it in System Settings, under \
             General, Login Items."
                .to_owned()
        }
        autostart::Registration::Unavailable(instead) => instead,
    });
    Ok(())
}

/// Starts tracing: the console and, **always**, a log file.
///
/// A library runs in a cupboard with nobody at its console, and the PIN it gives at a first start
/// has to be findable afterwards.
fn init_logging(cli: &Cli, dirs: &Dirs) {
    let file = km_logfile::LogFile::open_keeping(dirs.logs_dir(), "km-library", km_logfile::KEEP);
    let filter = cli
        .log
        .clone()
        .or_else(|| std::env::var("RUST_LOG").ok())
        .unwrap_or_else(|| "info".to_owned());
    tracing_subscriber::registry()
        .with(EnvFilter::new(filter))
        .with(tracing_subscriber::fmt::layer())
        .with(file.as_ref().ok().map(km_logfile::LogFile::layer))
        .init();
    if let Err(error) = &file {
        tracing::warn!(%error, "no log file this run");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cli(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(std::iter::once("km-library").chain(args.iter().copied()))
    }

    #[test]
    fn autostart_takes_on_or_off_and_nothing_else() {
        assert_eq!(
            cli(&["--autostart", "on"]).expect("on").autostart,
            Some(Switch::On)
        );
        assert_eq!(
            cli(&["--autostart", "off"]).expect("off").autostart,
            Some(Switch::Off)
        );
        assert!(cli(&["--autostart", "yes"]).is_err());
        assert!(cli(&["--autostart"]).is_err(), "it needs a word");
        assert_eq!(cli(&[]).expect("nothing").autostart, None);
    }

    #[test]
    fn autostart_goes_with_a_data_folder_and_not_with_a_run() {
        let parsed = cli(&["--autostart", "on", "--data-dir", "/srv/km-library"]).expect("parses");
        assert_eq!(parsed.data_dir, Some(PathBuf::from("/srv/km-library")));
        assert!(cli(&["--autostart", "on", "--port", "8381"]).is_err());
        assert!(cli(&["--autostart", "on", "--background"]).is_err());
    }

    #[test]
    fn the_background_flag_is_the_one_the_run_value_passes() {
        let parsed = cli(&[autostart::BACKGROUND_FLAG]).expect("parses");
        assert!(parsed.background);
    }

    #[test]
    fn only_the_windowed_program_of_a_desktop_build_has_an_icon() {
        assert!(wants_the_desktop(Shell::Windowed, true));
        assert!(!wants_the_desktop(Shell::Windowed, false), "Linux");
        assert!(!wants_the_desktop(Shell::Console, true));
    }

    #[test]
    fn a_start_at_sign_in_shows_the_icon_and_no_window() {
        assert!(shows_the_window_at_start(false, false, true), "by hand");
        assert!(
            !shows_the_window_at_start(true, false, true),
            "Windows' Run value"
        );
        assert!(
            !shows_the_window_at_start(false, true, true),
            "a macOS login item"
        );
        assert!(
            shows_the_window_at_start(true, true, false),
            "with no icon to come back from, the window is the only sign it is running"
        );
    }

    #[test]
    fn the_window_loads_the_owner_page_on_this_computer() {
        let at = |address: &str| owner_page(address.parse().expect("an address"));
        assert_eq!(at("0.0.0.0:8183"), "http://127.0.0.1:8183/admin");
        assert_eq!(at("[::]:8381"), "http://[::1]:8381/admin");
        assert_eq!(at("127.0.0.1:8481"), "http://127.0.0.1:8481/admin");
        assert_eq!(at("192.168.1.20:8183"), "http://192.168.1.20:8183/admin");
    }
}
