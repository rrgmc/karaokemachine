//! The copies a machine on a library keeps: the library's catalog, and its wallpaper packs.
//!
//! The decisions are in `docs/decisions/library.md`: `Each machine keeps a copy of the library's
//! catalog, and searches the copy`, `A library that does not answer leaves the copy in place`,
//! `Wallpapers are copied to each machine`, `The library advertises under a name of its own` and
//! `A library's password is optional for reading and never for changing it`.
//!
//! **One thread, one round every [`CHECK_EVERY`].** A round finds the library, signs in when the
//! owner typed a read password, and then brings each copy into step:
//!
//! * **The catalog** follows `catalog_version`. `GET /api/v1/discover` is public, cheap and carries
//!   the library's id and version, so a round where nothing changed costs one request. When the
//!   version moved, the whole catalog is gathered page by page through `export_after` into
//!   `catalog.incoming.sqlite` and swapped into `catalog.sqlite` in one transaction
//!   ([`km_catalog::Library::replace_with_copy`]). Replaced, never edited: the export says what the
//!   library has, not what it gained.
//! * **The wallpaper packs** follow the library's manifest through `sm_mirror`, into
//!   `library/<id>/wallpapers/`. The manifest is fetched each round and compared with the last one
//!   that synced, so the copy's files are hashed only when the library's list changed.
//!
//! **Absence is never evidence.** A library that does not answer, answers with another id, or fails
//! part-way leaves both copies exactly as they were; the next round tries again. Nothing here writes
//! outside `library/<id>/` except `library.address` and `library.read_password` in the settings.
//!
//! **Found by its id.** `library.address` is a cache. When it does not answer with the id this
//! machine follows, `_kmlibrary._tcp` is browsed for that id (which `KM_NO_MDNS` declines), and a
//! library found elsewhere is followed and its address remembered. A different library at the old
//! address is not adopted.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Weak;
use std::time::{Duration, Instant};

use km_api::discover::Discovery;
use km_api::library::{
    CATALOG_PATH, CATALOG_VERSION_HEADER, CopiedSongDto, LOGIN_PATH, ReadToken,
    WALLPAPERS_MANIFEST_PATH,
};
use km_catalog::{CatalogSong, CopyOf, InstalledPackage, Library, SongCode};
use km_dirs::LibraryFiles;

use crate::machine::Machine;

/// How often a round runs.
///
/// A round where nothing changed is one public `GET /api/v1/discover` and one small manifest, so
/// this is cheap enough to catch a package installed at the library within the half-minute.
pub(crate) const CHECK_EVERY: Duration = Duration::from_secs(30);

/// Songs asked for per page. Below the export's cap of 5,000, for the offline remote's reason: a
/// page is held whole in memory on both sides, and a television has little to spare.
const PAGE: usize = 1_000;

/// A bound on paging, against a library that never ends a page.
const MAX_PAGES: usize = 10_000;

/// How many times a round gathers again when the library's catalog moved under it.
const GATHER_ATTEMPTS: usize = 3;

/// How long to wait for the library to accept a connection.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);

/// How long to wait for an answer once connected.
const RESPONSE_TIMEOUT: Duration = Duration::from_secs(30);

/// How long to browse for the library when its address did not answer.
const BROWSE_FOR: Duration = Duration::from_secs(3);

/// Finds a library on the network by its id: its base URL, or `None`.
pub(crate) type Finder = Box<dyn Fn(&str) -> Option<String> + Send>;

/// Starts the thread. It ends when the machine does.
pub(crate) fn start(machine: Weak<Machine>, id: String, files: LibraryFiles) {
    let spawned = std::thread::Builder::new()
        .name("library-copy".to_owned())
        .spawn(move || {
            let mut follower = Follower::new(id, files, Box::new(find_on_the_network));
            loop {
                let Some(strong) = machine.upgrade() else {
                    return;
                };
                follower.round(&strong);
                drop(strong);
                // In steps, so a machine that is shutting down is not kept for half a minute.
                let until = Instant::now() + CHECK_EVERY;
                while Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(500));
                    if machine.strong_count() == 0 {
                        return;
                    }
                }
            }
        });
    if let Err(error) = spawned {
        tracing::error!(%error, "could not start keeping the copy of the library");
    }
}

/// Browses `_kmlibrary._tcp` for the library with this id. Empty when `KM_NO_MDNS` declines.
fn find_on_the_network(id: &str) -> Option<String> {
    km_api::discover::browse(&km_api::LIBRARY_SERVICE, BROWSE_FOR)
        .into_iter()
        .find(|sighting| sighting.id.as_deref() == Some(id))
        .map(|sighting| sighting.url)
}

/// What one round did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Round {
    /// Whether the library this machine follows answered.
    pub reached: bool,
    /// The version of the catalog copied this round, when a new copy replaced the old one.
    pub catalog: Option<u64>,
    /// Whether the copy of the wallpaper packs changed.
    pub wallpapers: bool,
    /// Whether the library wants a read password this machine has no token for.
    pub locked: bool,
}

/// Why a step of a round stopped. None of them touches a copy.
#[derive(Debug)]
enum Problem {
    /// Nothing answered, or the answer stopped part-way.
    Unreachable(String),
    /// The library wants its read password.
    Locked,
    /// The catalog changed while it was being read.
    Moved,
    /// The library answered something this machine cannot use, or a file here would not write.
    Failed(String),
}

impl std::fmt::Display for Problem {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreachable(why) | Self::Failed(why) => formatter.write_str(why),
            Self::Locked => formatter.write_str("the library needs its read password"),
            Self::Moved => formatter.write_str("the library's catalog changed while it was read"),
        }
    }
}

/// Keeps a machine's copies of one library.
pub(crate) struct Follower {
    id: String,
    files: LibraryFiles,
    agent: ureq::Agent,
    find: Finder,
    /// The base URL the library last answered on.
    base: Option<String>,
    /// A read password the library refused, not tried again this run.
    refused_password: Option<String>,
    /// The wallpaper manifest the copy was last brought into step with.
    wallpapers_seen: Option<sm_mirror::Manifest>,
    /// The last problem logged, so a library that is off for the evening is said once.
    last_said: Option<String>,
}

impl Follower {
    /// A follower of the library `id`, keeping `files`, finding it on the network with `find`.
    pub(crate) fn new(id: String, files: LibraryFiles, find: Finder) -> Self {
        let agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_connect(Some(CONNECT_TIMEOUT))
            .timeout_recv_response(Some(RESPONSE_TIMEOUT))
            .build()
            .new_agent();
        Self {
            id,
            files,
            agent,
            find,
            base: None,
            refused_password: None,
            wallpapers_seen: None,
            last_said: None,
        }
    }

    /// One round: find the library, sign in, and bring both copies into step.
    pub(crate) fn round(&mut self, machine: &Machine) -> Round {
        let mut round = Round::default();
        let Some(discovery) = self.reach(machine) else {
            self.say(format!(
                "the song library {} is not answering; this machine keeps its copy and tries again",
                self.id
            ));
            return round;
        };
        round.reached = true;
        self.sign_in(machine);

        let mut problems = Vec::new();
        match self.copy_catalog(machine, &discovery) {
            Ok(copied) => round.catalog = copied,
            Err(Problem::Locked) => round.locked = true,
            Err(problem) => problems.push(format!("the catalog was not copied: {problem}")),
        }
        match self.copy_wallpapers() {
            Ok(changed) => {
                if changed {
                    machine.library_wallpapers_changed();
                }
                round.wallpapers = changed;
            }
            Err(Problem::Locked) => round.locked = true,
            Err(problem) => {
                problems.push(format!("the wallpaper packs were not copied: {problem}"))
            }
        }
        if round.locked {
            problems.push(format!(
                "the song library {} needs its read password; put it in library.read_password",
                self.id
            ));
        }
        if problems.is_empty() {
            // Said again the next time something goes wrong, whatever it was the last time.
            self.last_said = None;
        } else {
            self.say(problems.join("; "));
        }
        round
    }

    /// Logs a problem, once until it changes.
    fn say(&mut self, said: String) {
        if self.last_said.as_deref() != Some(&said) {
            tracing::warn!(library = %self.id, "{said}");
            self.last_said = Some(said);
        }
    }

    /// Finds the library: at the address it last answered on, then on the network by its id.
    fn reach(&mut self, machine: &Machine) -> Option<Discovery> {
        // Where it answered last this run, then where the settings say, which the owner may have
        // changed by hand since.
        let mut cached: Vec<String> = self.base.iter().cloned().collect();
        if let Some(address) = machine.library_address().map(|address| base_url(&address))
            && !cached.contains(&address)
        {
            cached.push(address);
        }
        for base in cached {
            match self.discover(&base) {
                Some(discovery) if discovery.id == self.id => {
                    machine.set_library_address(&address_of(&base));
                    self.base = Some(base);
                    return Some(discovery);
                }
                Some(discovery) => {
                    self.say(format!(
                        "{base} answers as the library {}, not this machine's; not adopting it",
                        discovery.id
                    ));
                }
                None => {}
            }
        }
        self.base = None;
        let found = (self.find)(&self.id)?;
        let discovery = self.discover(&found).filter(|d| d.id == self.id)?;
        tracing::info!(library = %self.id, url = %found, "found the song library on the network");
        machine.set_library_address(&address_of(&found));
        self.base = Some(found);
        Some(discovery)
    }

    /// `GET /api/v1/discover` at `base`.
    fn discover(&self, base: &str) -> Option<Discovery> {
        let url = format!("{base}/api/v1/discover");
        let mut response = self.agent.get(&url).call().ok()?;
        if response.status() != 200 {
            return None;
        }
        let body = response.body_mut().read_to_string().ok()?;
        serde_json::from_str(&body).ok()
    }

    /// The token the library issued, when there is one.
    fn token(&self) -> Option<String> {
        let token = std::fs::read_to_string(&self.files.token).ok()?;
        let token = token.trim();
        (!token.is_empty()).then(|| token.to_owned())
    }

    /// `GET`, with the token when there is one. A `200` or the reason there was none.
    fn get(&self, url: &str) -> Result<ureq::http::Response<ureq::Body>, Problem> {
        let mut request = self.agent.get(url);
        if let Some(token) = self.token() {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        let response = request
            .call()
            .map_err(|error| Problem::Unreachable(format!("{url}: {error}")))?;
        match response.status().as_u16() {
            200 => Ok(response),
            401 => Err(Problem::Locked),
            status => Err(Problem::Failed(format!("{url} answered {status}"))),
        }
    }

    /// Exchanges the read password the owner typed for a token, once.
    ///
    /// The password leaves the settings file as soon as it has been used, whichever way: a token
    /// replaces it, and a library with no read password needs none. A password the library refuses
    /// stays where the owner can see it, and is not tried again this run.
    fn sign_in(&mut self, machine: &Machine) {
        let Some(password) = machine.library_read_password() else {
            return;
        };
        if self.refused_password.as_deref() == Some(password.as_str()) {
            return;
        }
        let Some(base) = self.base.clone() else {
            return;
        };
        let url = format!("{base}{LOGIN_PATH}");
        let body = serde_json::json!({ "password": password }).to_string();
        let answered = self
            .agent
            .post(&url)
            .header("content-type", "application/json")
            .send(&body);
        let Ok(mut response) = answered else {
            return;
        };
        match response.status().as_u16() {
            200 => {
                let token = response
                    .body_mut()
                    .read_to_string()
                    .ok()
                    .and_then(|body| serde_json::from_str::<ReadToken>(&body).ok());
                let Some(token) = token else {
                    self.say("the library's sign-in answered something unreadable".to_owned());
                    return;
                };
                let written = std::fs::create_dir_all(&self.files.root).and_then(|()| {
                    km_api::files::replace(&self.files.token, token.token.as_bytes())
                });
                if let Err(error) = written {
                    self.say(format!(
                        "the library's read token could not be kept: {error}"
                    ));
                    return;
                }
                tracing::info!(library = %self.id, "signed in to the song library");
                machine.forget_library_read_password();
            }
            404 => {
                tracing::info!(library = %self.id, "the song library has no read password; reading is open");
                machine.forget_library_read_password();
            }
            401 => {
                tracing::error!(
                    library = %self.id,
                    "the song library refused the password in library.read_password"
                );
                self.refused_password = Some(password);
            }
            // Rate-limited, or something else that may pass: the next round tries again.
            _ => {}
        }
    }

    /// Brings the catalog's copy into step, when the library's version moved. The version copied,
    /// or `None` when the copy was already current.
    fn copy_catalog(
        &mut self,
        machine: &Machine,
        discovery: &Discovery,
    ) -> Result<Option<u64>, Problem> {
        let held = machine.catalog_copy_of();
        if let (Some(held), Some(version)) = (&held, discovery.catalog_version)
            && held.source == self.id
            && held.version == version
        {
            return Ok(None);
        }
        let mut attempts = 0;
        let (version, songs) = loop {
            attempts += 1;
            match self.gather(discovery.catalog_version.filter(|_| attempts == 1)) {
                Err(Problem::Moved) if attempts < GATHER_ATTEMPTS => {}
                other => break other?,
            }
        };
        let replaced = machine.replace_catalog_with_copy(
            &self.files.catalog_incoming,
            &CopyOf {
                source: self.id.clone(),
                version,
            },
        );
        remove_incoming(&self.files.catalog_incoming);
        replaced
            .map_err(|error| Problem::Failed(format!("the copy would not replace: {error}")))?;
        tracing::info!(library = %self.id, songs, version, "copied the song library's catalog");
        Ok(Some(version))
    }

    /// Gathers the library's whole catalog into the incoming file: its version and song count.
    ///
    /// `expected` is the version discovery reported, when it did. Every page carries the version it
    /// was read at, and a page at any other version means the catalog moved part-way: the packages
    /// listed first and the songs paged after could then disagree, so the gathering is thrown away.
    fn gather(&self, expected: Option<u64>) -> Result<(u64, usize), Problem> {
        let base = self
            .base
            .clone()
            .ok_or_else(|| Problem::Unreachable("no address".to_owned()))?;
        remove_incoming(&self.files.catalog_incoming);
        std::fs::create_dir_all(&self.files.root)
            .map_err(|error| Problem::Failed(format!("{}: {error}", self.files.root.display())))?;

        let packages = self.packages(&base)?;
        let mut incoming = Library::open(&self.files.catalog_incoming)
            .map_err(|error| Problem::Failed(error.to_string()))?;
        incoming
            .add_copied_packages(&packages)
            .map_err(|error| Problem::Failed(error.to_string()))?;

        let mut version = expected;
        let mut after: Option<SongCode> = None;
        let mut count = 0;
        for _ in 0..MAX_PAGES {
            let mut url = format!("{base}{CATALOG_PATH}?limit={PAGE}");
            if let Some(after) = after {
                url.push_str(&format!("&after={}", after.number()));
            }
            let mut response = self.get(&url)?;
            let page_version = response
                .headers()
                .get(CATALOG_VERSION_HEADER)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse::<u64>().ok())
                .ok_or_else(|| Problem::Failed(format!("{url} carried no catalog version")))?;
            match version {
                None => version = Some(page_version),
                Some(version) if version != page_version => return Err(Problem::Moved),
                Some(_) => {}
            }
            let body = response
                .body_mut()
                .read_to_string()
                .map_err(|error| Problem::Unreachable(format!("{url}: {error}")))?;
            let songs = body
                .lines()
                .filter(|line| !line.trim().is_empty())
                .map(|line| serde_json::from_str::<CopiedSongDto>(line).map(CatalogSong::from))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| Problem::Failed(format!("{url}: {error}")))?;
            let Some(last) = songs.last() else {
                break;
            };
            after = Some(last.number);
            count += songs.len();
            incoming
                .add_copied_songs(&songs)
                .map_err(|error| Problem::Failed(error.to_string()))?;
        }
        Ok((version.unwrap_or(0), count))
    }

    /// The library's packages, banks and all, as the copy holds them.
    ///
    /// **No path**: the library's file is not on this machine, and where a song's bytes come from
    /// is the queue-time fetch's question, asked by package id.
    fn packages(&self, base: &str) -> Result<Vec<InstalledPackage>, Problem> {
        let url = format!("{base}/api/v1/packages");
        let body = self
            .get(&url)?
            .body_mut()
            .read_to_string()
            .map_err(|error| Problem::Unreachable(format!("{url}: {error}")))?;
        let listed: km_api::dto::PackagesDto = serde_json::from_str(&body)
            .map_err(|error| Problem::Failed(format!("{url}: {error}")))?;
        Ok(listed
            .packages
            .into_iter()
            .map(|package| InstalledPackage {
                id: package.id,
                name: package.name,
                version: package.version,
                path: String::new(),
                song_count: package.song_count,
                installed_at: package.installed_at,
                bank: package.bank,
                flags: km_kmpkg::PackageFlags::from_bits(package.flags),
                linked_root: package.linked_root,
            })
            .collect())
    }

    /// Brings the copy of the wallpaper packs into step, when the library's list changed. Whether
    /// any file of the copy changed.
    fn copy_wallpapers(&mut self) -> Result<bool, Problem> {
        let base = self
            .base
            .clone()
            .ok_or_else(|| Problem::Unreachable("no address".to_owned()))?;
        let url = format!("{base}{WALLPAPERS_MANIFEST_PATH}");
        let body = self
            .get(&url)?
            .body_mut()
            .read_to_string()
            .map_err(|error| Problem::Unreachable(format!("{url}: {error}")))?;
        let manifest: sm_mirror::Manifest = serde_json::from_str(&body)
            .map_err(|error| Problem::Failed(format!("{url}: {error}")))?;
        if self.wallpapers_seen.as_ref() == Some(&manifest) {
            return Ok(false);
        }
        let mirror = sm_mirror::Mirror::with_options(sm_mirror::Options {
            connect_timeout: CONNECT_TIMEOUT,
            response_timeout: RESPONSE_TIMEOUT,
            headers: self
                .token()
                .map(|token| ("authorization".to_owned(), format!("Bearer {token}")))
                .into_iter()
                .collect(),
        });
        let report = mirror
            .sync(&url, &self.files.wallpapers)
            .map_err(|error| match error {
                sm_mirror::Error::Status { status: 401, .. } => Problem::Locked,
                error if error.is_unreachable() => Problem::Unreachable(error.to_string()),
                error => Problem::Failed(error.to_string()),
            })?;
        self.wallpapers_seen = Some(manifest);
        if !report.is_unchanged() {
            tracing::info!(
                library = %self.id,
                added = report.added.len(),
                replaced = report.replaced.len(),
                removed = report.removed.len(),
                "copied the song library's wallpaper packs"
            );
        }
        Ok(!report.is_unchanged())
    }
}

/// The base URL for an address as `library.address` holds it.
pub(crate) fn base_url(address: &str) -> String {
    km_api::discover::known::normalize(address, km_api::LIBRARY_DEFAULT_PORT)
}

/// The address `library.address` holds for a base URL: host and port, as the settings spell it.
fn address_of(base: &str) -> String {
    base.trim_end_matches('/')
        .trim_start_matches("http://")
        .to_owned()
}

/// Removes the incoming file and SQLite's files beside it, left by this round or a killed run.
fn remove_incoming(incoming: &Path) {
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let mut name = OsString::from(incoming.as_os_str());
        name.push(suffix);
        let _ = std::fs::remove_file(PathBuf::from(name));
    }
}

#[cfg(test)]
pub(crate) mod tests;
