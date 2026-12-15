//! `km-library`: the song library server, headless.
//!
//! ```sh
//! km-library                                  # every interface, port 8181, the per-user folders
//! km-library --api-bind 127.0.0.1:8381 --data-dir ./local/km-library-claude
//! ```

use std::net::SocketAddr;
use std::path::PathBuf;

use clap::Parser;
use km_library::{Dirs, Library, default_bind, resolve_bind};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::util::SubscriberInitExt as _;

/// The song library server: the household's packages and wallpaper packs, for every machine.
#[derive(Debug, Parser)]
#[command(name = "km-library", version)]
struct Cli {
    /// Keep settings, the catalog and the packages here instead of in the platform's directories.
    #[arg(long, value_name = "DIR")]
    data_dir: Option<PathBuf>,

    /// Bind to this address for this run: a port alone, or `ADDRESS:PORT`.
    ///
    /// A port alone keeps every interface and changes only the port. Use `--data-dir` as well, or
    /// two libraries on two ports will share one catalog and one packages folder.
    #[arg(long, value_name = "ADDR")]
    api_bind: Option<String>,

    /// Serve on this port for this run. Same as `--api-bind <port>`.
    #[arg(long, value_name = "PORT", conflicts_with = "api_bind")]
    port: Option<u16>,

    /// What to log, as a `tracing` filter. `RUST_LOG` is read when this is not given.
    #[arg(long, value_name = "FILTER")]
    log: Option<String>,
}

impl Cli {
    fn bind(&self) -> anyhow::Result<SocketAddr> {
        match (&self.api_bind, self.port) {
            (Some(value), _) => resolve_bind(value, default_bind()),
            (None, Some(port)) => Ok(SocketAddr::new(default_bind().ip(), port)),
            (None, None) => Ok(default_bind()),
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let bind = cli.bind()?;
    let dirs = match &cli.data_dir {
        Some(dir) => Dirs::at(dir),
        None => Dirs::discover().ok_or_else(|| {
            anyhow::anyhow!("this platform names no home directory: give --data-dir")
        })?,
    };

    // **Always a log file.** A library runs in a cupboard with nobody at its console, and the PIN
    // it prints at a first start has to be findable afterwards.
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

    let library = tokio::task::spawn_blocking(move || Library::open(dirs, bind)).await??;
    let listening = library.bind().await?;
    tracing::info!(
        address = %listening.local_addr,
        name = %library.host().settings().name,
        read_password = library.read_protected(),
        "the song library is serving"
    );
    if let Some(pin) = library.factory_pin() {
        // **Both, every start, until the owner sets their own.** Printed to stdout for whoever is
        // looking, and logged for whoever looks later.
        println!("km-library admin PIN: {pin}  (set your own password to stop this message)");
        tracing::warn!(pin = %pin, "the admin password is still the generated PIN");
    }
    listening.serve().await?;
    Ok(())
}
