//! A pretend machine, catalog and collection, for the tests of every step.
//!
//! One set of fakes, shared by each module's tests. Each fake keeps real state, so a test reads
//! what a step did rather than which calls it made. Where the calls are the point, such as *play
//! now*, [`FakeMachine::commands`] lists them.

use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use km_api::Access;
use km_api::dto::{
    AccessDto, AccessGrantDto, AddedToQueueDto, NowPlayingDto, OriginDto, QueueDto, QueueEntryDto,
    RequestDto, RequestStateDto, RequestsDto, SettingsDto, SettingsPatchDto, SingerDto,
    SingerIssuedDto, SingersDto, SongDto, StateDto, TransportDto,
};
use km_api::events::Event;
use km_songcode::SongCode;
use tokio::sync::broadcast;

use crate::Flows;
use crate::machine::{
    ArtistFilter, ArtistRow, BrowseQuery, Connect, Connection, Copied, CopyOutcome, Favorites,
    Features, FolderRow, LanguageRow, Machine, MachineStatus, Miss, Offer, PackageRow,
    Reconciliation, RemoteError, Resolution, Scan, Scanned, SongPage, SongRef, Songs, TagRow,
    Transport, codes,
};

/// The machine's word for the evening.
pub const EVENING: &str = "e0e0";

/// A song in the package `vol1`, in Portuguese, three minutes long.
pub fn song(number: u32, title: &str, artist: Option<&str>) -> SongDto {
    SongDto {
        number: SongCode::new(number),
        title: title.to_owned(),
        artist: artist.map(str::to_owned),
        language: Some("pt".to_owned()),
        kind: km_kmpkg::SongKind::Midi,
        duration_ms: 180_000,
        suitability: Some(9),
        melody_available: true,
        default_transpose: 0,
        package_id: "vol1".to_owned(),
        content_hash: Some(format!("{number:032x}")),
        lyric_preview: Vec::new(),
        tags: Vec::new(),
    }
}

/// A song as the machine reports the one that plays. Only a MIDI file has every control.
pub fn on_the_deck(song: &SongDto) -> NowPlayingDto {
    let open = song.kind == km_kmpkg::SongKind::Midi;
    NowPlayingDto {
        origin: OriginDto::Catalog {
            number: song.number,
            entry_id: 0,
        },
        title: song.title.clone(),
        artist: song.artist.clone(),
        language: song.language.clone(),
        singer: None,
        kind: song.kind,
        duration_ms: song.duration_ms,
        melody_channel: open.then_some(4),
        melody_available: open,
        transpose_available: open,
        tempo_available: open,
        has_lyrics: true,
    }
}

/// The steps, over fakes a test can still reach.
pub struct Stage {
    pub flows: Flows,
    pub machine: Arc<FakeMachine>,
}

impl Stage {
    pub fn new(machine: FakeMachine, songs: FakeSongs) -> Self {
        let machine = Arc::new(machine);
        Self {
            flows: Flows {
                songs: Arc::new(songs),
                machine: Arc::clone(&machine) as Arc<dyn Machine>,
                favorites: None,
                connect: None,
            },
            machine,
        }
    }

    /// A machine, with nothing in the catalog.
    pub fn with(machine: FakeMachine) -> Self {
        Self::new(machine, FakeSongs::default())
    }

    pub fn connect(mut self, connect: FakeConnect) -> Self {
        self.flows.connect = Some(Arc::new(connect));
        self
    }

    pub fn favorites(mut self, favorites: FakeFavorites) -> Self {
        self.flows.favorites = Some(Arc::new(favorites));
        self
    }
}

fn lock<T>(held: &Mutex<T>) -> MutexGuard<'_, T> {
    held.lock().expect("a test never poisons a fake")
}

/// A catalog that holds what it was given.
#[derive(Default)]
pub struct FakeSongs {
    songs: Vec<SongDto>,
}

impl FakeSongs {
    pub fn holding(songs: Vec<SongDto>) -> Self {
        Self { songs }
    }

    fn shown<'a>(&'a self, hidden: &'a [String]) -> impl Iterator<Item = &'a SongDto> {
        self.songs
            .iter()
            .filter(|song| !hidden.contains(&song.package_id))
    }

    fn counted<'a>(keys: impl Iterator<Item = &'a String>) -> BTreeMap<String, usize> {
        let mut counted = BTreeMap::new();
        for key in keys {
            *counted.entry(key.clone()).or_default() += 1;
        }
        counted
    }
}

#[async_trait::async_trait]
impl Songs for FakeSongs {
    async fn search(&self, query: &BrowseQuery) -> Result<SongPage, RemoteError> {
        let text = query.text.clone().unwrap_or_default().to_lowercase();
        let matching: Vec<_> = self
            .shown(&query.hidden_packages)
            .filter(|song| song.title.to_lowercase().contains(&text))
            .filter(|song| match &query.artist {
                Some(ArtistFilter::Exactly(name)) => song.artist.as_ref() == Some(name),
                Some(ArtistFilter::Contains(part)) => {
                    song.artist.as_ref().is_some_and(|name| name.contains(part))
                }
                None => true,
            })
            .filter(|song| query.language.is_none() || song.language == query.language)
            .filter(|song| {
                query.tags.is_empty() || query.tags.iter().any(|tag| song.tags.contains(tag))
            })
            .cloned()
            .collect();
        let total = matching.len();
        let songs: Vec<_> = matching
            .into_iter()
            .skip(query.offset)
            .take(query.limit)
            .collect();
        Ok(SongPage {
            more: query.offset + songs.len() < total,
            songs,
            total: Some(total),
        })
    }

    async fn song(&self, number: SongCode) -> Result<Option<SongDto>, RemoteError> {
        Ok(self.songs.iter().find(|s| s.number == number).cloned())
    }

    async fn songs_by_number(&self, numbers: &[SongCode]) -> Result<Vec<SongDto>, RemoteError> {
        Ok(self
            .songs
            .iter()
            .filter(|song| numbers.contains(&song.number))
            .cloned()
            .collect())
    }

    async fn resolve(&self, refs: &[SongRef]) -> Result<Vec<Resolution>, RemoteError> {
        Ok(refs
            .iter()
            .map(|asked| Resolution {
                asked: asked.clone(),
                outcome: self
                    .songs
                    .iter()
                    .find(|song| match &asked.content_hash {
                        Some(hash) => song.content_hash.as_ref() == Some(hash),
                        None => song.number == asked.code,
                    })
                    .cloned()
                    .ok_or(match &asked.package_id {
                        Some(id) if self.songs.iter().all(|song| song.package_id != *id) => {
                            Miss::PackageAbsent
                        }
                        Some(_) => Miss::RecordingAbsent,
                        None => Miss::NumberAbsent,
                    }),
            })
            .collect())
    }

    async fn artists(
        &self,
        contains: Option<&str>,
        hidden: &[String],
    ) -> Result<Vec<ArtistRow>, RemoteError> {
        let part = contains.unwrap_or_default();
        Ok(
            Self::counted(self.shown(hidden).filter_map(|song| song.artist.as_ref()))
                .into_iter()
                .filter(|(name, _)| name.contains(part))
                .map(|(name, songs)| ArtistRow { name, songs })
                .collect(),
        )
    }

    async fn languages(&self, hidden: &[String]) -> Result<Vec<LanguageRow>, RemoteError> {
        Ok(
            Self::counted(self.shown(hidden).filter_map(|song| song.language.as_ref()))
                .into_iter()
                .map(|(code, songs)| LanguageRow::new(code, songs))
                .collect(),
        )
    }

    async fn tags(&self, hidden: &[String]) -> Result<Vec<TagRow>, RemoteError> {
        Ok(
            Self::counted(self.shown(hidden).flat_map(|song| song.tags.iter()))
                .into_iter()
                .map(|(tag, songs)| TagRow { tag, songs })
                .collect(),
        )
    }

    async fn packages(&self) -> Result<Vec<PackageRow>, RemoteError> {
        Ok(
            Self::counted(self.songs.iter().map(|song| &song.package_id))
                .into_iter()
                .map(|(id, songs)| PackageRow {
                    name: format!("Volume {id}"),
                    id,
                    songs,
                    flags: km_kmpkg::PackageFlags::NONE,
                })
                .collect(),
        )
    }

    async fn count(&self) -> Result<usize, RemoteError> {
        Ok(self.songs.len())
    }
}

/// Folders, in memory.
#[derive(Default)]
pub struct FakeFavorites {
    folders: Mutex<Vec<(String, Vec<SongRef>)>>,
}

impl FakeFavorites {
    /// Makes a folder that holds these songs, by number alone.
    pub fn file(&self, name: &str, numbers: &[u32]) -> i64 {
        let mut folders = lock(&self.folders);
        folders.push((
            name.to_owned(),
            numbers
                .iter()
                .map(|number| SongRef::code(SongCode::new(*number)))
                .collect(),
        ));
        folders.len() as i64
    }

    fn rows(&self) -> Vec<FolderRow> {
        lock(&self.folders)
            .iter()
            .enumerate()
            .map(|(index, (name, songs))| FolderRow {
                id: index as i64 + 1,
                name: name.clone(),
                songs: songs.len(),
            })
            .collect()
    }

    /// Does something to one folder's songs.
    fn within<T>(
        &self,
        id: i64,
        act: impl FnOnce(&mut Vec<SongRef>) -> T,
    ) -> Result<T, RemoteError> {
        lock(&self.folders)
            .get_mut(id as usize - 1)
            .map(|(_, songs)| act(songs))
            .ok_or(RemoteError::NotFound)
    }
}

#[async_trait::async_trait]
impl Favorites for FakeFavorites {
    async fn folders(&self) -> Result<Vec<FolderRow>, RemoteError> {
        Ok(self.rows())
    }

    async fn folder(&self, id: i64) -> Result<Option<FolderRow>, RemoteError> {
        Ok(self.rows().into_iter().find(|row| row.id == id))
    }

    async fn ensure_folder(&self, name: &str) -> Result<(FolderRow, bool), RemoteError> {
        let named = |rows: Vec<FolderRow>| rows.into_iter().find(|row| row.name == name);
        if let Some(row) = named(self.rows()) {
            return Ok((row, false));
        }
        self.file(name, &[]);
        Ok((named(self.rows()).expect("the folder just made"), true))
    }

    async fn rename_folder(&self, id: i64, name: &str) -> Result<(), RemoteError> {
        if self.rows().iter().any(|row| row.name == name) {
            return Err(RemoteError::Refused(codes::FOLDER_NAME_TAKEN));
        }
        name.clone_into(&mut lock(&self.folders)[id as usize - 1].0);
        Ok(())
    }

    async fn delete_folder(&self, id: i64) -> Result<(), RemoteError> {
        lock(&self.folders).remove(id as usize - 1);
        Ok(())
    }

    async fn song_ids(&self, folder: i64) -> Result<Vec<SongCode>, RemoteError> {
        self.within(folder, |songs| songs.iter().map(|song| song.code).collect())
    }

    async fn song_refs(&self, folder: i64) -> Result<Vec<SongRef>, RemoteError> {
        self.within(folder, |songs| songs.clone())
    }

    async fn reconcile(&self, rows: &[Reconciliation]) -> Result<(), RemoteError> {
        for (_, songs) in lock(&self.folders).iter_mut() {
            for song in songs.iter_mut() {
                if let Some(row) = rows.iter().find(|row| row.was == song.code) {
                    song.code = row.now;
                    song.package_id.clone_from(&row.package_id);
                    song.content_hash.clone_from(&row.content_hash);
                }
            }
        }
        Ok(())
    }

    async fn toggle(&self, folder: i64, song: SongCode) -> Result<bool, RemoteError> {
        self.within(folder, |songs| {
            let before = songs.len();
            songs.retain(|held| held.code != song);
            let added = songs.len() == before;
            if added {
                songs.push(SongRef::code(song));
            }
            added
        })
    }

    async fn add_songs(&self, folder: i64, new: &[SongCode]) -> Result<usize, RemoteError> {
        self.within(folder, |songs| {
            let before = songs.len();
            for code in new {
                if songs.iter().all(|held| held.code != *code) {
                    songs.push(SongRef::code(*code));
                }
            }
            songs.len() - before
        })
    }

    async fn remove(&self, folder: i64, song: SongCode) -> Result<(), RemoteError> {
        self.within(folder, |songs| songs.retain(|held| held.code != song))
    }

    async fn folders_for_song(&self, song: SongCode) -> Result<Vec<i64>, RemoteError> {
        Ok(lock(&self.folders)
            .iter()
            .enumerate()
            .filter(|(_, (_, songs))| songs.iter().any(|held| held.code == song))
            .map(|(index, _)| index as i64 + 1)
            .collect())
    }

    async fn favorited(&self, songs: &[SongCode]) -> Result<HashSet<SongCode>, RemoteError> {
        let folders = lock(&self.folders);
        let held: HashSet<_> = folders
            .iter()
            .flat_map(|(_, songs)| songs.iter().map(|song| song.code))
            .collect();
        Ok(songs.iter().copied().filter(|s| held.contains(s)).collect())
    }
}

/// A choice of machine that says yes to every address, and finds what a test told it to.
pub struct FakeConnect {
    held: Mutex<MachineStatus>,
    scan: Scan,
}

impl Default for FakeConnect {
    fn default() -> Self {
        Self::finding(Scanned::Nothing, &[])
    }
}

impl FakeConnect {
    pub fn finding(outcome: Scanned, others: &[&str]) -> Self {
        Self {
            held: Mutex::new(MachineStatus {
                connection: Connection {
                    online: true,
                    address: None,
                    name: None,
                    reason: None,
                    features: Features::default(),
                },
                how: Some("remembered".to_owned()),
                pinned: false,
                songs: 12,
                can_browse: true,
            }),
            scan: Scan {
                outcome,
                others: others
                    .iter()
                    .map(|url| Offer {
                        url: (*url).to_owned(),
                        name: None,
                    })
                    .collect(),
            },
        }
    }

    pub fn held(&self) -> MachineStatus {
        lock(&self.held).clone()
    }

    fn move_to(&self, address: &str, pinned: bool) -> Copied {
        let mut held = lock(&self.held);
        held.connection.address = Some(address.to_owned());
        held.pinned = pinned;
        Copied {
            moved_to: Some(address.to_owned()),
            outcome: CopyOutcome::Imported(held.songs),
        }
    }
}

#[async_trait::async_trait]
impl Connect for FakeConnect {
    async fn status(&self) -> MachineStatus {
        self.held()
    }

    async fn connect_to(&self, address: &str) -> Result<Copied, RemoteError> {
        Ok(self.move_to(address, true))
    }

    async fn rescan(&self) -> Result<Scan, RemoteError> {
        lock(&self.held).pinned = false;
        Ok(self.scan.clone())
    }

    async fn use_found(&self, url: &str) -> Result<Copied, RemoteError> {
        Ok(self.move_to(url, false))
    }

    async fn refresh(&self) -> Result<Copied, RemoteError> {
        Ok(Copied {
            moved_to: None,
            outcome: CopyOutcome::Imported(self.held().songs),
        })
    }
}

/// What a [`FakeMachine`] holds.
struct Held {
    playing: Option<NowPlayingDto>,
    settings: SettingsDto,
    queue: Vec<QueueEntryDto>,
    singers: Vec<(SingerDto, String)>,
    requests: Vec<RequestDto>,
    accepting: bool,
}

/// A machine that keeps its queue, its singers and its settings.
///
/// Every phone has the level of the room, which is [`Access::Host`] unless [`Self::room`] says
/// otherwise.
pub struct FakeMachine {
    held: Mutex<Held>,
    room: Access,
    online: bool,
    refusals: Mutex<Vec<(&'static str, RemoteError)>>,
    commands: Mutex<Vec<String>>,
    asked: AtomicUsize,
    ids: AtomicU64,
}

impl Default for FakeMachine {
    fn default() -> Self {
        Self {
            held: Mutex::new(Held {
                playing: None,
                settings: SettingsDto {
                    transpose: 0,
                    tempo_ratio: 1.0,
                    melody_enabled: false,
                    music_volume: 0.8,
                    lyric_offset_ms: 0,
                },
                queue: Vec::new(),
                singers: Vec::new(),
                requests: Vec::new(),
                accepting: true,
            }),
            room: Access::Host,
            online: true,
            refusals: Mutex::new(Vec::new()),
            commands: Mutex::new(Vec::new()),
            asked: AtomicUsize::new(0),
            ids: AtomicU64::new(1),
        }
    }
}

impl FakeMachine {
    /// A machine that is switched off.
    pub fn away() -> Self {
        Self {
            online: false,
            ..Self::default()
        }
    }

    pub fn room(mut self, room: Access) -> Self {
        self.room = room;
        self
    }

    pub fn playing(self, song: &SongDto) -> Self {
        lock(&self.held).playing = Some(on_the_deck(song));
        self
    }

    pub fn queueing(self, numbers: &[SongCode]) -> Self {
        for number in numbers {
            self.push(*number, None);
        }
        self
    }

    pub fn refusing(self, command: &'static str, error: RemoteError) -> Self {
        self.refuse(command, error);
        self
    }

    /// Refuses every command that starts with this from now on, such as `move_entry`, or
    /// `transport Skip`.
    pub fn refuse(&self, command: &'static str, error: RemoteError) {
        lock(&self.refusals).push((command, error));
    }

    /// The commands it was sent, refused ones included. A read is not a command.
    pub fn commands(&self) -> Vec<String> {
        lock(&self.commands).clone()
    }

    /// How many questions and commands reached it.
    pub fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }

    /// The songs in the queue, first to last.
    pub fn queued(&self) -> Vec<SongCode> {
        lock(&self.held).queue.iter().map(|e| e.number).collect()
    }

    /// The names of the singers, in the order each registered.
    pub fn singer_names(&self) -> Vec<String> {
        lock(&self.held)
            .singers
            .iter()
            .map(|(singer, _)| singer.name.clone().unwrap_or_default())
            .collect()
    }

    pub fn set_transpose(&self, semitones: i8) {
        lock(&self.held).settings.transpose = semitones;
    }

    fn next_id(&self) -> u64 {
        self.ids.fetch_add(1, Ordering::SeqCst)
    }

    /// A question: counted, and refused where a test said so.
    fn read(&self, question: &str) -> Result<(), RemoteError> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        if !self.online {
            return Err(RemoteError::Offline(codes::NOT_ANSWERING));
        }
        match lock(&self.refusals)
            .iter()
            .find(|(refused, _)| question.starts_with(refused))
        {
            Some((_, error)) => Err(error.clone()),
            None => Ok(()),
        }
    }

    /// A command: a question that is written down.
    fn told(&self, command: String) -> Result<(), RemoteError> {
        let answer = self.read(&command);
        lock(&self.commands).push(command);
        answer
    }

    fn push(&self, number: SongCode, singer: Option<&SingerDto>) -> QueueEntryDto {
        let id = self.next_id();
        let mut held = lock(&self.held);
        let position = held.queue.len();
        let entry = QueueEntryDto {
            id,
            position,
            number,
            title: format!("Song {number}"),
            artist: None,
            singer: singer.and_then(|singer| singer.name.clone()),
            duration_ms: 180_000,
            seat: singer.map(|singer| singer.id),
            ahead_ms: Some(180_000 * position as u64),
        };
        held.queue.push(entry.clone());
        entry
    }

    /// Takes a song for a singer: queued, or waiting while that singer has one in the queue.
    fn take(&self, singer: u64, number: SongCode) -> Result<RequestDto, RemoteError> {
        let (known, has_one) = {
            let held = lock(&self.held);
            let known = held.singers.iter().find(|(s, _)| s.id == singer);
            let known = known.map(|(singer, _)| singer.clone());
            let has_one = held.queue.iter().any(|entry| entry.seat == Some(singer));
            (known.ok_or(RemoteError::NotFound)?, has_one)
        };
        let entry = (!has_one).then(|| self.push(number, Some(&known)));
        let request = RequestDto {
            id: self.next_id(),
            singer,
            number,
            title: format!("Song {number}"),
            artist: None,
            duration_ms: 180_000,
            state: match entry {
                Some(_) => RequestStateDto::Queued,
                None => RequestStateDto::Waiting,
            },
            entry_id: entry.as_ref().map(|entry| entry.id),
            position: entry.as_ref().map(|entry| entry.position),
        };
        lock(&self.held).requests.push(request.clone());
        Ok(request)
    }

    /// Changes one request.
    fn settle(
        &self,
        request: u64,
        act: impl FnOnce(&mut RequestDto),
    ) -> Result<RequestDto, RemoteError> {
        let mut held = lock(&self.held);
        let found = held.requests.iter_mut().find(|held| held.id == request);
        let found = found.ok_or(RemoteError::NotFound)?;
        act(found);
        let settled = found.clone();
        if settled.entry_id.is_none() {
            return Ok(settled);
        }
        if !matches!(settled.state, RequestStateDto::Queued) {
            held.queue.retain(|e| Some(e.id) != settled.entry_id);
        }
        Ok(settled)
    }

    /// Changes one singer.
    fn seat(
        &self,
        id: u64,
        act: impl FnOnce(&mut SingerDto, &mut String) -> Result<(), RemoteError>,
    ) -> Result<SingerDto, RemoteError> {
        let mut held = lock(&self.held);
        let found = held.singers.iter_mut().find(|(singer, _)| singer.id == id);
        let (singer, token) = found.ok_or(RemoteError::NotFound)?;
        act(singer, token)?;
        Ok(singer.clone())
    }

    fn sit(&self, name: Option<&str>, phone: bool) -> Result<(SingerDto, String), RemoteError> {
        let id = self.next_id();
        let mut held = lock(&self.held);
        if name.is_some() && held.singers.iter().any(|(s, _)| s.name.as_deref() == name) {
            return Err(RemoteError::Unavailable {
                code: "name_taken".to_owned(),
                message: "another singer holds that name".to_owned(),
            });
        }
        let guest = name.is_none().then_some(held.singers.len() as u32 + 1);
        let singer = SingerDto {
            id,
            name: name.map(str::to_owned),
            guest,
            phone,
        };
        let token = if phone {
            format!("t0ken{id}")
        } else {
            String::new()
        };
        held.singers.push((singer.clone(), token.clone()));
        Ok((singer, token))
    }

    fn snapshot(&self) -> StateDto {
        let held = lock(&self.held);
        StateDto {
            transport: match held.playing {
                Some(_) => TransportDto::Playing,
                None => TransportDto::Idle,
            },
            now_playing: held.playing.clone(),
            position_ms: 0,
            queue_len: held.queue.len(),
            settings: held.settings,
            player_online: true,
        }
    }

    fn queue_dto(&self) -> QueueDto {
        let mut held = lock(&self.held);
        for (position, entry) in held.queue.iter_mut().enumerate() {
            entry.position = position;
        }
        QueueDto {
            len: held.queue.len(),
            capacity: 200,
            entries: held.queue.clone(),
        }
    }

    fn requests_dto(&self) -> RequestsDto {
        let held = lock(&self.held);
        RequestsDto {
            requests: held.requests.clone(),
            capacity: 1_000,
            accepting: held.accepting,
            sung: Vec::new(),
            waiting_for_host: false,
        }
    }
}

#[async_trait::async_trait]
impl Machine for FakeMachine {
    async fn state(&self) -> Result<StateDto, RemoteError> {
        self.read("state")?;
        Ok(self.snapshot())
    }

    async fn queue(&self) -> Result<QueueDto, RemoteError> {
        self.read("queue")?;
        Ok(self.queue_dto())
    }

    async fn access(&self, _token: Option<&str>) -> Result<AccessDto, RemoteError> {
        self.read("access")?;
        Ok(AccessDto {
            access: self.room,
            room: self.room,
            queue_code: false,
            control_code: false,
            host_code: false,
        })
    }

    async fn log_in(
        &self,
        code: &str,
        _from: Option<std::net::IpAddr>,
    ) -> Result<AccessGrantDto, RemoteError> {
        self.read("log_in")?;
        if code != "boss" {
            return Err(RemoteError::Unauthorized);
        }
        Ok(AccessGrantDto {
            token: "grant".to_owned(),
            expires_in_secs: 3_600,
            access: Access::Host,
        })
    }

    async fn enqueue(&self, number: SongCode) -> Result<AddedToQueueDto, RemoteError> {
        self.told(format!("enqueue {number}"))?;
        let entry = self.push(number, None);
        Ok(AddedToQueueDto {
            entry_id: entry.id,
            position: entry.position,
            title: entry.title,
            artist: None,
        })
    }

    async fn singers(&self) -> Result<SingersDto, RemoteError> {
        self.read("singers")?;
        Ok(SingersDto {
            singers: lock(&self.held)
                .singers
                .iter()
                .map(|(singer, _)| singer.clone())
                .collect(),
            capacity: 1_000,
            evening: EVENING.to_owned(),
        })
    }

    async fn register_singer(
        &self,
        _device: &str,
        name: Option<&str>,
    ) -> Result<SingerIssuedDto, RemoteError> {
        self.told("register_singer".to_owned())?;
        let (singer, token) = self.sit(name, true)?;
        Ok(SingerIssuedDto {
            singer,
            token,
            evening: EVENING.to_owned(),
        })
    }

    async fn rename_singer(
        &self,
        id: u64,
        token: &str,
        name: &str,
    ) -> Result<SingerDto, RemoteError> {
        self.told(format!("rename_singer {id}"))?;
        self.seat(id, |singer, issued| {
            if issued != token {
                return Err(RemoteError::Unauthorized);
            }
            singer.name = Some(name.to_owned());
            Ok(())
        })
    }

    async fn requests(&self) -> Result<RequestsDto, RemoteError> {
        self.read("requests")?;
        Ok(self.requests_dto())
    }

    async fn request(
        &self,
        singer: u64,
        token: &str,
        number: SongCode,
    ) -> Result<RequestDto, RemoteError> {
        self.told(format!("request {number}"))?;
        self.seat(singer, |_, issued| match issued == token {
            true => Ok(()),
            false => Err(RemoteError::Unauthorized),
        })?;
        self.take(singer, number)
    }

    async fn withdraw(&self, request: u64, _token: &str) -> Result<RequestDto, RemoteError> {
        self.told(format!("withdraw {request}"))?;
        self.settle(request, |held| held.state = RequestStateDto::Withdrawn)
    }

    async fn create_singer(&self, name: Option<&str>) -> Result<SingerDto, RemoteError> {
        self.told("create_singer".to_owned())?;
        self.sit(name, false).map(|(singer, _)| singer)
    }

    async fn request_for(&self, singer: u64, number: SongCode) -> Result<RequestDto, RemoteError> {
        self.told(format!("request_for {singer} {number}"))?;
        self.take(singer, number)
    }

    async fn decline(&self, request: u64) -> Result<RequestDto, RemoteError> {
        self.told(format!("decline {request}"))?;
        self.settle(request, |held| held.state = RequestStateDto::Declined)
    }

    async fn accept(&self, request: u64, next: bool) -> Result<RequestDto, RemoteError> {
        self.told(format!("accept {request} {next}"))?;
        self.settle(request, |held| held.state = RequestStateDto::Queued)
    }

    async fn merge_singers(&self, from: u64, into: u64) -> Result<SingerDto, RemoteError> {
        self.told(format!("merge_singers {from} {into}"))?;
        lock(&self.held).singers.retain(|(s, _)| s.id != from);
        self.seat(into, |_, _| Ok(()))
    }

    async fn reissue_singer(&self, id: u64) -> Result<SingerDto, RemoteError> {
        self.told(format!("reissue_singer {id}"))?;
        self.seat(id, |singer, token| {
            singer.phone = false;
            token.clear();
            Ok(())
        })
    }

    async fn remove_singer(&self, id: u64) -> Result<SingerDto, RemoteError> {
        self.told(format!("remove_singer {id}"))?;
        let gone = self.seat(id, |_, _| Ok(()))?;
        lock(&self.held).singers.retain(|(s, _)| s.id != id);
        Ok(gone)
    }

    async fn set_accepting(&self, accepting: bool) -> Result<RequestsDto, RemoteError> {
        self.told(format!("set_accepting {accepting}"))?;
        lock(&self.held).accepting = accepting;
        Ok(self.requests_dto())
    }

    async fn reset_evening(&self) -> Result<RequestsDto, RemoteError> {
        self.told("reset_evening".to_owned())?;
        let mut held = lock(&self.held);
        held.queue.clear();
        held.singers.clear();
        held.requests.clear();
        drop(held);
        Ok(self.requests_dto())
    }

    async fn dequeue(&self, entry_id: u64) -> Result<QueueDto, RemoteError> {
        self.told(format!("dequeue {entry_id}"))?;
        lock(&self.held).queue.retain(|entry| entry.id != entry_id);
        Ok(self.queue_dto())
    }

    async fn move_entry(&self, entry_id: u64, to_index: usize) -> Result<QueueDto, RemoteError> {
        self.told(format!("move_entry {entry_id} {to_index}"))?;
        {
            let mut held = lock(&self.held);
            let from = held.queue.iter().position(|entry| entry.id == entry_id);
            let entry = held.queue.remove(from.ok_or(RemoteError::NotFound)?);
            let to = to_index.min(held.queue.len());
            held.queue.insert(to, entry);
        }
        Ok(self.queue_dto())
    }

    async fn clear_queue(&self) -> Result<QueueDto, RemoteError> {
        self.told("clear_queue".to_owned())?;
        lock(&self.held).queue.clear();
        Ok(self.queue_dto())
    }

    async fn transport(&self, command: Transport) -> Result<StateDto, RemoteError> {
        self.told(format!("transport {command:?}"))?;
        Ok(self.snapshot())
    }

    async fn start_demo(&self) -> Result<(), RemoteError> {
        self.told("start_demo".to_owned())
    }

    async fn update_settings(&self, patch: &SettingsPatchDto) -> Result<StateDto, RemoteError> {
        self.told("update_settings".to_owned())?;
        {
            let settings = &mut lock(&self.held).settings;
            settings.transpose = patch.transpose.unwrap_or(settings.transpose);
            settings.tempo_ratio = patch.tempo_ratio.unwrap_or(settings.tempo_ratio);
            settings.melody_enabled = patch.melody_enabled.unwrap_or(settings.melody_enabled);
            settings.music_volume = patch.music_volume.unwrap_or(settings.music_volume);
        }
        Ok(self.snapshot())
    }

    fn subscribe(&self) -> broadcast::Receiver<Event> {
        broadcast::channel(1).1
    }

    fn connection(&self) -> Connection {
        Connection {
            online: self.online,
            address: None,
            name: None,
            reason: (!self.online).then_some(codes::NOT_ANSWERING),
            features: Features::default(),
        }
    }

    async fn answering(&self) -> bool {
        self.online
    }
}
