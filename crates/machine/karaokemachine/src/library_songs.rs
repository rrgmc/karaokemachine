//! Where a song's bytes are: a package on this machine's disk, or a song library's, read through
//! the cache.
//!
//! The decisions are `A song's bytes are fetched when it is queued` and `A library that does not
//! answer leaves the copy in place`, in `docs/decisions/library.md`.
//!
//! **One question, asked by [`crate::machine::Machine::song_source`]**: the local package, the
//! cache, or the library. A library's package is opened over the network with
//! [`km_kmpkg::Package::open_source`], so the reader for manifests, graphics, timelines and media
//! windows is the one a local package is read with, and playback does not learn the difference.
//!
//! **The cache is `sm-range`'s**, in `library/<id>/cache/`: blocks of the library's package files,
//! bounded in bytes and evicted least recently used first. "Cached" therefore means every block of
//! the song's byte ranges is there, which is what [`km_kmpkg::Package::song_parts`] lists.
//!
//! * **Queueing fetches** ([`LibrarySongs::prepare`]): a MIDI file, a `.cdg`, a timeline and an
//!   MP3+G song's audio whole, a video's first [`OPENING_BYTES`]. A song wholly in the cache needs
//!   nothing more. Any other song needs the library to answer, and is refused with
//!   [`LIBRARY_OFFLINE`] when it does not.
//! * **A video plays through a [`LeadReader`]**: a background thread keeps [`LEAD_BYTES`] ahead
//!   of the decoder, and the decoder reads only what is already in the cache, so it never waits on
//!   the network itself. When the library stops answering and the lead runs out, the reader ends
//!   the file there, and the machine says "The song library stopped answering".
//! * **A library with a read password is read with the token** the owner's page kept in
//!   `library/<id>/token`, as `Authorization: Bearer`. The token is read again before each package
//!   is looked up, and a new one rebuilds the range client over the same cache folder, so a
//!   password given while the machine runs counts from the next song. A library that answers 401
//!   refuses the song in words that say the read password is missing or no longer taken.

use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use km_api::machine::Refusal;
use km_catalog::CatalogSong;
use km_kmpkg::{EntryWindow, Package, PackageError, PackageSource, SongPart, SourceReader};
use sm_range::{Client, RangeError, RemoteFile};

/// The refusal of a song that needs a library which is not answering.
///
/// A singer meets it by queueing, so it is coded, and the remote words it as "The song library is
/// not reachable."
pub const LIBRARY_OFFLINE: &str = "library_offline";

/// How much of a video is fetched when it is queued: about half a minute at a karaoke video's bit
/// rate. Bytes rather than seconds, because the cache and the range reads count bytes.
pub(crate) const OPENING_BYTES: u64 = 32 * 1024 * 1024;

/// How far a playing video's background reader keeps ahead of the decoder.
pub(crate) const LEAD_BYTES: u64 = 16 * 1024 * 1024;

/// The cache's bound when `library.cache_mib` does not say: 4 GiB, a few hundred MIDI-and-MP3+G
/// evenings or a hundred-odd videos, and small beside any disk a machine runs from.
pub(crate) const DEFAULT_CACHE_MIB: u64 = 4 * 1024;

/// How long a starved decoder waits between looks at the cache.
const STARVED_NAP: Duration = Duration::from_millis(50);

/// How long the background reader rests after a failed fetch before it tries again.
const RETRY_AFTER: Duration = Duration::from_millis(500);

/// How long the background reader waits for the decoder to move when it is far enough ahead.
const AHEAD_NAP: Duration = Duration::from_millis(200);

/// The amounts, in one place so a test can make them small.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Budget {
    /// See [`OPENING_BYTES`].
    pub opening: u64,
    /// See [`LEAD_BYTES`].
    pub lead: u64,
    /// The cache's bound in bytes.
    pub cache: u64,
    /// The cache's block, the unit it keeps and evicts.
    pub block: u64,
    /// Blocks fetched by one request.
    pub read_ahead: u32,
}

impl Budget {
    /// The amounts the decision gives, with a cache of `cache` bytes.
    pub(crate) fn standard(cache: u64) -> Self {
        let options = sm_range::Options::default();
        Self {
            opening: OPENING_BYTES,
            lead: LEAD_BYTES,
            cache,
            block: options.block_size,
            read_ahead: options.read_ahead,
        }
    }
}

/// Why a library cannot give a song's bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Unservable {
    /// The library did not answer.
    Offline(String),
    /// It answered, and cannot serve this song: a package it no longer has, a file it replaced,
    /// a read password this machine was not given or that the library no longer takes.
    Refused(String),
}

impl Unservable {
    /// What the phone that asked is told.
    pub(crate) fn refusal(&self) -> Refusal {
        match self {
            Self::Offline(_) => {
                Refusal::coded(LIBRARY_OFFLINE, "the song library is not reachable")
            }
            Self::Refused(why) => {
                Refusal::from(format!("the song library cannot serve this song: {why}"))
            }
        }
    }
}

impl std::fmt::Display for Unservable {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Offline(why) => write!(formatter, "the song library is not answering: {why}"),
            Self::Refused(why) => write!(formatter, "the song library cannot serve it: {why}"),
        }
    }
}

/// Why a library that answered 401 refused a song.
pub(crate) const NEEDS_READ_PASSWORD: &str = "it needs its read password, and this machine's is \
     missing or no longer taken; give it on this machine's owner's page, under This machine, Where \
     the songs come from";

/// Sorts a range read's failure.
fn from_range(error: &RangeError) -> Unservable {
    match error {
        RangeError::Status { status: 401, .. } => {
            Unservable::Refused(NEEDS_READ_PASSWORD.to_owned())
        }
        error if error.is_unreachable() => Unservable::Offline(error.to_string()),
        error => Unservable::Refused(error.to_string()),
    }
}

/// The read token the owner's page kept in `file`, when there is one.
fn read_token(file: &Path) -> Option<String> {
    let token = std::fs::read_to_string(file).ok()?;
    let token = token.trim();
    (!token.is_empty()).then(|| token.to_owned())
}

/// A range client over the cache folder, sending `token` on every request when there is one.
/// `None`, said in the log, when the folder cannot be used.
fn build_client(cache: &Path, budget: Budget, token: Option<&str>) -> Option<Client> {
    let options = sm_range::Options {
        block_size: budget.block,
        read_ahead: budget.read_ahead,
        headers: token
            .map(|token| ("authorization".to_owned(), format!("Bearer {token}")))
            .into_iter()
            .collect(),
        ..sm_range::Options::default()
    };
    match Client::with_options(cache, budget.cache, options) {
        Ok(client) => Some(client),
        Err(error) => {
            tracing::error!(
                %error,
                "the cache for the song library's songs cannot be used; no song can be fetched"
            );
            None
        }
    }
}

/// Sorts a package read's failure: a range read inside it, or the package itself.
fn from_package(error: &PackageError) -> Unservable {
    if let PackageError::Io { source, .. } = error
        && let Some(range) = RangeError::find(source)
    {
        return from_range(range);
    }
    Unservable::Refused(error.to_string())
}

/// One remote file, shared by every reader of it.
type Shared = Arc<Mutex<RemoteFile>>;

fn lock(file: &Shared) -> MutexGuard<'_, RemoteFile> {
    file.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A reader over a shared remote file, with a position of its own.
///
/// The package opens its file again for every read, as it opens a local one, and every open
/// would otherwise be a request. So one [`RemoteFile`] per file serves them all.
#[derive(Debug)]
struct Handle {
    file: Shared,
    len: u64,
    pos: u64,
}

impl Handle {
    fn new(file: Shared) -> Self {
        let len = lock(&file).len();
        Self { file, len, pos: 0 }
    }
}

impl Read for Handle {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let mut file = lock(&self.file);
        file.seek(SeekFrom::Start(self.pos))?;
        let read = file.read(buf)?;
        self.pos += read as u64;
        Ok(read)
    }
}

impl Seek for Handle {
    fn seek(&mut self, from: SeekFrom) -> std::io::Result<u64> {
        let target = match from {
            SeekFrom::Start(pos) => i128::from(pos),
            SeekFrom::End(offset) => i128::from(self.len) + i128::from(offset),
            SeekFrom::Current(offset) => i128::from(self.pos) + i128::from(offset),
        };
        self.pos = u64::try_from(target).map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "cannot seek before the start of a package",
            )
        })?;
        Ok(self.pos)
    }

    fn stream_position(&mut self) -> std::io::Result<u64> {
        Ok(self.pos)
    }
}

/// A library's package, as [`Package::open_source`] reads it.
#[derive(Debug)]
pub(crate) struct RemotePackage {
    client: Client,
    /// The library's base URL, such as `http://192.168.1.x:8183`.
    base: String,
    /// The package's id.
    id: String,
    /// The package file.
    file: Shared,
    /// A linked package's song files, opened as they are asked for.
    linked: Mutex<HashMap<String, Shared>>,
}

impl RemotePackage {
    /// The URL of the file a part is read from.
    fn url_for(&self, part: &SongPart) -> String {
        if part.linked {
            format!(
                "{}{}",
                self.base,
                km_api::library::linked_path(&self.id, &part.name)
            )
        } else {
            format!("{}{}", self.base, km_api::library::package_path(&self.id))
        }
    }

    /// The shared file a part is read from, opened if it is a linked file not asked for yet.
    fn shared_for(&self, part: &SongPart) -> Result<Shared, RangeError> {
        if !part.linked {
            return Ok(Arc::clone(&self.file));
        }
        self.linked_file(&part.name)
    }

    fn linked_file(&self, name: &str) -> Result<Shared, RangeError> {
        let mut linked = self.linked.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(file) = linked.get(name) {
            return Ok(Arc::clone(file));
        }
        let url = format!(
            "{}{}",
            self.base,
            km_api::library::linked_path(&self.id, name)
        );
        let file = Arc::new(Mutex::new(self.client.open(&url)?));
        linked.insert(name.to_owned(), Arc::clone(&file));
        Ok(file)
    }

    /// Whether every byte of every part is in the cache.
    fn holds(&self, parts: &[SongPart]) -> bool {
        parts.iter().all(|part| {
            self.shared_for(part)
                .is_ok_and(|file| lock(&file).is_cached(part.offset, part.len))
        })
    }
}

impl PackageSource for RemotePackage {
    fn describe(&self) -> String {
        format!("{}{}", self.base, km_api::library::package_path(&self.id))
    }

    fn open(&self) -> std::io::Result<Box<dyn SourceReader>> {
        Ok(Box::new(Handle::new(Arc::clone(&self.file))))
    }

    fn open_linked(&self, name: &str) -> std::io::Result<(Box<dyn SourceReader>, u64)> {
        let file = self.linked_file(name)?;
        let handle = Handle::new(file);
        let len = handle.len;
        Ok((Box::new(handle), len))
    }
}

/// A library's package, open.
#[derive(Debug, Clone)]
struct Opened {
    package: Arc<Package>,
    remote: Arc<RemotePackage>,
}

/// A song on a library, ready to be read.
#[derive(Debug, Clone)]
pub(crate) struct LibrarySong {
    package: Arc<Package>,
    remote: Arc<RemotePackage>,
    parts: Vec<SongPart>,
    budget: Budget,
    notice: Arc<AtomicBool>,
}

impl LibrarySong {
    /// The package, read through the cache.
    pub(crate) fn package(&self) -> &Arc<Package> {
        &self.package
    }

    /// A video's media, read through a [`LeadReader`], and the guard that stops its background
    /// reader. Drop the guard before the decoder, so a song skipped while it waits stops waiting.
    pub(crate) fn video_reader(&self, slot: u32) -> Result<(LeadReader, Streaming), PackageError> {
        let window = self.package.media_reader(slot)?;
        let part = self
            .parts
            .iter()
            .find(|part| part.media)
            .ok_or(PackageError::NoSuchSong(slot))?;
        let shared = self
            .remote
            .shared_for(part)
            .map_err(|error| PackageError::Io {
                path: self.remote.url_for(part),
                source: error.into(),
            })?;
        let lead = Arc::new(Lead::default());
        let reader = LeadReader {
            window,
            shared,
            start: part.offset,
            len: part.len,
            pos: 0,
            block: self.budget.block.max(1),
            lead: Arc::clone(&lead),
            notice: Arc::clone(&self.notice),
            ended: false,
        };
        reader.lead.set_at(part.offset);
        let ahead = Ahead {
            client: self.remote.client.clone(),
            url: self.remote.url_for(part),
            start: part.offset,
            end: part.offset + part.len,
            budget: self.budget,
            lead: Arc::clone(&lead),
        };
        let spawned = std::thread::Builder::new()
            .name("library-read-ahead".to_owned())
            .spawn(move || ahead.run());
        if let Err(error) = spawned {
            // Without the reader nothing fetches past what is cached, and the song ends there.
            tracing::error!(%error, "could not start reading ahead of a library video");
            lead.update(|state| state.failing = true);
        }
        Ok((reader, Streaming { lead }))
    }
}

/// The range client, and the read token it sends.
#[derive(Debug)]
struct Reader {
    token: Option<String>,
    /// `None` when the cache folder could not be opened, which leaves every song unservable.
    client: Option<Client>,
}

/// The songs of the one library a machine follows: its packages, opened, and the cache.
#[derive(Debug)]
pub(crate) struct LibrarySongs {
    /// The cache folder, which every client this run builds shares.
    cache: PathBuf,
    /// `library/<id>/token`, which the owner's page may write while the machine runs.
    token: PathBuf,
    reader: Mutex<Reader>,
    budget: Budget,
    packages: Mutex<HashMap<String, (String, Opened)>>,
    /// A notice owed to the screen: a song ended or was skipped because the library stopped
    /// answering.
    notice: Arc<AtomicBool>,
}

impl LibrarySongs {
    /// The songs of a library, cached in `cache`, read with the token in `token` when there is one.
    pub(crate) fn new(cache: &Path, token: &Path, budget: Budget) -> Self {
        let held = read_token(token);
        let client = build_client(cache, budget, held.as_deref());
        Self {
            cache: cache.to_owned(),
            token: token.to_owned(),
            reader: Mutex::new(Reader {
                token: held,
                client,
            }),
            budget,
            packages: Mutex::new(HashMap::new()),
            notice: Arc::new(AtomicBool::new(false)),
        }
    }

    /// The client for the token kept now, rebuilt when the token changed since the last ask.
    ///
    /// **The packages open with the old client are forgotten**, since each sends that client's
    /// token, and the new client opens the same cache folder, so every block already fetched is
    /// still there. A song playing through the old client keeps it until the song ends. Until
    /// then two clients count one folder, which costs at most a block fetched twice or a block
    /// counted against the bound twice, and never a wrong byte: a block is keyed by URL and ETag.
    fn client(&self) -> Option<Client> {
        let token = read_token(&self.token);
        let mut reader = self.reader.lock().unwrap_or_else(PoisonError::into_inner);
        if reader.token != token {
            tracing::info!(
                "the song library's read token changed; songs are read with the one kept now"
            );
            self.forget_all();
            reader.client = None;
            reader.client = build_client(&self.cache, self.budget, token.as_deref());
            reader.token = token;
        }
        reader.client.clone()
    }

    /// Bytes the cache holds now.
    #[cfg(test)]
    pub(crate) fn cached_bytes(&self) -> u64 {
        self.client().map_or(0, |client| client.cached_bytes())
    }

    /// Whether every byte of a song is in the cache, asking the library for nothing but the
    /// package when it is not open yet.
    #[cfg(test)]
    pub(crate) fn is_wholly_cached(&self, base: &str, row: &CatalogSong) -> bool {
        self.song(base, row)
            .is_ok_and(|song| song.remote.holds(&song.parts))
    }

    /// Takes the notice owed to the screen, if there is one.
    pub(crate) fn take_notice(&self) -> bool {
        self.notice.swap(false, Ordering::AcqRel)
    }

    /// Owes the screen the notice.
    pub(crate) fn owe_notice(&self) {
        self.notice.store(true, Ordering::Release);
    }

    /// A library package, from those already open or opened now at `base`.
    fn package(&self, base: &str, id: &str) -> Result<Opened, Unservable> {
        // Asked first: a new token forgets every open package, and takes `packages` to do it.
        let client = self.client();
        let mut packages = self.packages.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((at, opened)) = packages.get(id)
            && at == base
        {
            return Ok(opened.clone());
        }
        let client = client.ok_or_else(|| {
            Unservable::Refused("this machine's cache for library songs cannot be used".to_owned())
        })?;
        let url = format!("{base}{}", km_api::library::package_path(id));
        let file = client.open(&url).map_err(|error| from_range(&error))?;
        let remote = Arc::new(RemotePackage {
            client,
            base: base.to_owned(),
            id: id.to_owned(),
            file: Arc::new(Mutex::new(file)),
            linked: Mutex::new(HashMap::new()),
        });
        let package = Package::open_source(Arc::clone(&remote) as Arc<dyn PackageSource>)
            .map_err(|error| from_package(&error))?;
        let opened = Opened {
            package: Arc::new(package),
            remote,
        };
        packages.insert(id.to_owned(), (base.to_owned(), opened.clone()));
        Ok(opened)
    }

    /// Forgets an open package, so the next ask opens it again: it was replaced at the library,
    /// or went.
    fn forget(&self, id: &str) {
        self.packages
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(id);
    }

    /// Forgets every open package: the catalog copy was replaced, and a package may have been
    /// with it.
    pub(crate) fn forget_all(&self) {
        self.packages
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }

    /// Readies a song for the queue: fetches what is not cached, and says whether the library can
    /// serve the rest.
    ///
    /// **A song wholly in the cache is ready without the library.** Any other needs the library to
    /// answer now, so a video whose opening alone is cached is still refused while it does not:
    /// `A song counts as cached only when all of it is`.
    pub(crate) fn prepare(&self, base: &str, row: &CatalogSong) -> Result<LibrarySong, Unservable> {
        let song = self.song(base, row)?;
        if song.remote.holds(&song.parts) {
            return Ok(song);
        }
        let fetched = self.fetch(&song, row.kind.is_video());
        if let Err(Unservable::Refused(_)) = &fetched {
            self.forget(&row.package_id);
        }
        fetched.map(|()| song)
    }

    /// The song's package and parts, without fetching anything else.
    fn song(&self, base: &str, row: &CatalogSong) -> Result<LibrarySong, Unservable> {
        let opened = self.package(base, &row.package_id)?;
        let parts = match opened.package.song_parts(u32::from(row.number.slot())) {
            Ok(parts) => parts,
            Err(error) => {
                let sorted = from_package(&error);
                if matches!(sorted, Unservable::Refused(_)) {
                    self.forget(&row.package_id);
                }
                return Err(sorted);
            }
        };
        Ok(LibrarySong {
            package: opened.package,
            remote: opened.remote,
            parts,
            budget: self.budget,
            notice: Arc::clone(&self.notice),
        })
    }

    /// Fetches a song into the cache: a video's opening, everything else whole. Then, when that
    /// asked the library for nothing, one more block, so the answer is the library's now and not
    /// what an earlier run learned.
    fn fetch(&self, song: &LibrarySong, video: bool) -> Result<(), Unservable> {
        let client = &song.remote.client;
        // A file of their own, not the shared one: a video from the same package may be playing,
        // and its decoder must not wait behind this fetch.
        let mut files: HashMap<String, RemoteFile> = HashMap::new();
        let mut open = |part: &SongPart| -> Result<String, Unservable> {
            let url = song.remote.url_for(part);
            if !files.contains_key(&url) {
                let file = client.open(&url).map_err(|error| from_range(&error))?;
                files.insert(url.clone(), file);
            }
            Ok(url)
        };
        let mut urls = Vec::with_capacity(song.parts.len());
        for part in &song.parts {
            urls.push(open(part)?);
        }
        for (part, url) in song.parts.iter().zip(&urls) {
            let len = if video && part.media {
                part.len.min(self.budget.opening)
            } else {
                part.len
            };
            if let Some(file) = files.get_mut(url) {
                file.prefetch(part.offset, len)
                    .map_err(|error| from_range(&error))?;
            }
        }
        // The probe: the first block of the song the cache does not hold.
        for (part, url) in song.parts.iter().zip(&urls) {
            let Some(file) = files.get_mut(url) else {
                continue;
            };
            let block = self.budget.block.max(1);
            let mut at = part.offset / block * block;
            let end = part.offset + part.len;
            while at < end && file.is_cached(at.max(part.offset), 1) {
                at += block;
            }
            if at < end {
                return file
                    .prefetch(at.max(part.offset), 1)
                    .map_err(|error| from_range(&error));
            }
        }
        Ok(())
    }

    /// A song as its turn comes: ready, or the reason it is not, with the notice owed when it is
    /// the library's fault.
    pub(crate) fn for_its_turn(
        &self,
        base: Option<&str>,
        row: &CatalogSong,
    ) -> Result<LibrarySong, Unservable> {
        let ready = match base {
            Some(base) => self.prepare(base, row),
            None => Err(Unservable::Offline(
                "this machine has not found the song library yet".to_owned(),
            )),
        };
        if ready.is_err() {
            self.owe_notice();
        }
        ready
    }
}

/// What the decoder and the background reader share about one playing video.
#[derive(Debug, Default)]
struct Lead {
    state: Mutex<LeadState>,
    changed: Condvar,
}

#[derive(Debug, Default)]
struct LeadState {
    /// Where the decoder is reading, in the file.
    at: u64,
    /// Whether the background reader's last fetch failed.
    failing: bool,
    /// Whether the song is gone, so both sides stop.
    abandoned: bool,
}

impl Lead {
    fn lock(&self) -> MutexGuard<'_, LeadState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn update(&self, change: impl FnOnce(&mut LeadState)) {
        change(&mut self.lock());
        self.changed.notify_all();
    }

    fn set_at(&self, at: u64) {
        let mut state = self.lock();
        if state.at != at {
            state.at = at;
            drop(state);
            self.changed.notify_all();
        }
    }
}

/// Stops a playing video's background reader when the song goes. See
/// [`LibrarySong::video_reader`].
#[derive(Debug)]
pub(crate) struct Streaming {
    lead: Arc<Lead>,
}

impl Drop for Streaming {
    fn drop(&mut self) {
        self.lead.update(|state| state.abandoned = true);
    }
}

/// A video's bytes for the decoder: what the cache holds, and nothing it does not.
///
/// **The decoder never waits on the network.** A read of a block the cache does not hold waits for
/// the background reader to fetch it. When that reader's last fetch failed, the lead has run out
/// and the library is not answering, so the file ends there: the song stops as if it had reached its
/// last frame, and the machine owes the screen "The song library stopped answering".
#[derive(Debug)]
pub(crate) struct LeadReader {
    window: EntryWindow,
    /// The file the window reads, asked whether a range is cached.
    shared: Shared,
    /// Where the entry starts in that file, and how long it is.
    start: u64,
    len: u64,
    /// The position in the entry.
    pos: u64,
    block: u64,
    lead: Arc<Lead>,
    notice: Arc<AtomicBool>,
    /// Whether the reader gave up, so every read after is the end too.
    ended: bool,
}

impl LeadReader {
    /// The entry's name, the decoder's format hint.
    pub(crate) fn name(&self) -> &str {
        self.window.name()
    }

    /// Waits until `at..at + len` is cached. `false` when the song ends here instead.
    fn wait_for(&mut self, at: u64, len: u64) -> bool {
        loop {
            if lock(&self.shared).is_cached(at, len) {
                return true;
            }
            let state = self.lead.lock();
            if state.abandoned {
                return false;
            }
            if state.failing {
                drop(state);
                tracing::warn!(
                    video = %self.window.name(),
                    "the song library stopped answering and the video's lead ran out; ending it"
                );
                self.notice.store(true, Ordering::Release);
                self.ended = true;
                return false;
            }
            drop(
                self.lead
                    .changed
                    .wait_timeout(state, STARVED_NAP)
                    .unwrap_or_else(PoisonError::into_inner),
            );
        }
    }
}

impl Read for LeadReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.ended || buf.is_empty() || self.pos >= self.len {
            return Ok(0);
        }
        let at = self.start + self.pos;
        let in_block = self.block - at % self.block;
        let wanted = (buf.len() as u64).min(self.len - self.pos).min(in_block);
        self.lead.set_at(at);
        if !self.wait_for(at, wanted) {
            return Ok(0);
        }
        let wanted = usize::try_from(wanted).unwrap_or(buf.len());
        let read = self.window.read(&mut buf[..wanted])?;
        self.pos += read as u64;
        Ok(read)
    }
}

impl Seek for LeadReader {
    fn seek(&mut self, from: SeekFrom) -> std::io::Result<u64> {
        self.pos = self.window.seek(from)?;
        if self.pos < self.len {
            self.lead.set_at(self.start + self.pos);
        }
        Ok(self.pos)
    }

    fn stream_position(&mut self) -> std::io::Result<u64> {
        Ok(self.pos)
    }
}

/// The background reader: keeps the lead in the cache ahead of where the decoder reads.
struct Ahead {
    client: Client,
    url: String,
    start: u64,
    end: u64,
    budget: Budget,
    lead: Arc<Lead>,
}

impl Ahead {
    fn run(self) {
        let block = self.budget.block.max(1);
        let mut file: Option<RemoteFile> = None;
        loop {
            let at = {
                let state = self.lead.lock();
                if state.abandoned {
                    return;
                }
                state.at.clamp(self.start, self.end)
            };
            let file = match &mut file {
                Some(file) => file,
                None => match self.client.open(&self.url) {
                    Ok(opened) => file.insert(opened),
                    Err(error) => {
                        self.failed(&error);
                        continue;
                    }
                },
            };
            let until = self.end.min(at.saturating_add(self.budget.lead.max(1)));
            let mut next = at / block * block;
            while next < until && file.is_cached(next.max(self.start), 1) {
                next += block;
            }
            if next >= until {
                // Far enough ahead: wait for the decoder to move.
                let state = self.lead.lock();
                if state.abandoned {
                    return;
                }
                drop(
                    self.lead
                        .changed
                        .wait_timeout(state, AHEAD_NAP)
                        .unwrap_or_else(PoisonError::into_inner),
                );
                continue;
            }
            let from = next.max(self.start);
            let span = block.saturating_mul(u64::from(self.budget.read_ahead.max(1)));
            match file.prefetch(from, span.min(until - from)) {
                Ok(()) => self.lead.update(|state| state.failing = false),
                Err(error) => self.failed(&error),
            }
        }
    }

    /// A fetch failed: say so to the decoder, and rest before the next try.
    fn failed(&self, error: &RangeError) {
        let mut state = self.lead.lock();
        if !state.failing {
            tracing::warn!(url = %self.url, %error, "a library video could not be read ahead");
        }
        state.failing = true;
        self.lead.changed.notify_all();
        if state.abandoned {
            return;
        }
        drop(
            self.lead
                .changed
                .wait_timeout(state, RETRY_AFTER)
                .unwrap_or_else(PoisonError::into_inner),
        );
    }
}

#[cfg(test)]
mod tests;
