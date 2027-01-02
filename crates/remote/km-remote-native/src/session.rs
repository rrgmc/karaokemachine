//! The one object that an app holds.

use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use km_api::Access;
use km_remote_core::find::Locator;
use km_remote_core::{Config, Core};
use km_remote_flows::connecting::ConnectAnswer;
use km_remote_flows::feed::{self, Listener};
use km_remote_flows::machine::{self, RemoteError};
use km_remote_flows::model::PlayerView;
use km_remote_flows::queue::QueueList;
use km_remote_flows::sentences::song_count;
use km_remote_flows::singers::Naming;
use km_remote_flows::{Flows, browse, favorites, settings, sharing};
use km_songcode::SongCode;
use sm_locale::Locale;
use tokio::runtime::Runtime;
use tokio::sync::{Mutex as AsyncMutex, Notify};
use tokio::task::{AbortHandle, JoinSet};

use crate::error::SessionError;
use crate::preferences::{Place, Preferences, ToldLevel};
use crate::records::{
    AccessState, BackupContents, BackupFile, Browse, BrowseRequest, CodeAnswer, CodeReading,
    Connection, Control, ControlAnswer, CopyProgress, FilingAnswer, FolderAnswer, FolderCode,
    FolderPicker, FoundMachine, HostAnswer, HostLists, ListPlace, MachineAnswer, MachineCard,
    MergeAnswer, MySongs, NamingAnswer, NowCard, PhoneSingers, Position, QueueAnswer, QueueMove,
    QueueRow, RequestChange, RestoreAnswer, Said, SingerChange, SongAction, SongAnswer, SongRow,
    UpdatesCard, WaitingSong, WithdrawAnswer, from_count, from_id,
};
use crate::takeover::WebRemote;
use crate::updates::{Outbox, SessionListener, Update};
use crate::words::{Words, locale_for};

/// How long closing waits for work that cannot be interrupted. A look over the subnet is the
/// longest, and ends by itself after six seconds.
const CLOSING: Duration = Duration::from_secs(8);

/// How often a call looks whether a check for a newer release is over.
const CHECKING: Duration = Duration::from_millis(50);

/// What an app says when it opens the session.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SessionConfig {
    /// A folder of the app's own, for the copy of the song list, the favorites and the preferences.
    /// It is made when it is not there. Two sessions never share one.
    pub data_folder: String,
    /// The device's languages, best first, such as `["pt-BR", "en-US"]`.
    pub languages: Vec<String>,
    /// The address of a machine to use instead of looking for one. For a test, or for a developer
    /// whose machine is on this computer.
    #[uniffi(default = None)]
    pub machine: Option<String>,
    /// What the web-based remote left outside the folder, for the first start over its data. See
    /// [`web_remote_waits`](crate::web_remote_waits). It is ignored on every later start.
    #[uniffi(default = None)]
    pub web_remote: Option<WebRemote>,
    /// The name of the program that installed this app, as Android gives it. With a store that
    /// updates the app itself, the session never looks for a newer release.
    #[uniffi(default = None)]
    pub installer: Option<String>,
}

/// The remote: the song list, the favorites, the machine and this phone's preferences.
///
/// The crate's documentation says how an app uses it.
#[derive(uniffi::Object)]
pub struct Session {
    shared: Arc<Shared>,
    engine: Mutex<Option<Engine>>,
}

/// The runtime, which the session owns. Every task and every connection of the remote is on it, so
/// nothing outlives it.
struct Engine {
    /// `None` only while it is being taken apart.
    runtime: Option<Runtime>,
    /// The task that calls the listener, once there is one.
    delivery: Option<AbortHandle>,
}

impl Engine {
    fn new() -> std::io::Result<Self> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("km-remote")
            .enable_all()
            .build()?;
        Ok(Self {
            runtime: Some(runtime),
            delivery: None,
        })
    }

    fn runtime(&self) -> &Runtime {
        self.runtime
            .as_ref()
            .expect("the runtime is taken only by the engine's end")
    }

    /// Ends the runtime, and waits for the work that cannot be interrupted.
    fn end(mut self) {
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_timeout(CLOSING);
        }
    }
}

/// A session that an app dropped without closing it. Its work ends too, and nobody waits for it.
impl Drop for Engine {
    fn drop(&mut self) {
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

/// What the calls and the tasks share.
struct Shared {
    core: Core,
    flows: Flows,
    preferences: Preferences,
    outbox: Outbox,
    latest: Mutex<Latest>,
    /// Wakes the task that asks for the lists of singers and requests.
    people: Notify,
    /// Held while a step reads what this phone keeps and changes it. Two songs asked for at once
    /// would otherwise register two singers on a phone that has none.
    choosing: AsyncMutex<()>,
    /// Held during a press on the player or on the queue. Most presses count from what the machine
    /// has, such as one semitone up, and two of them at once would count from the same place.
    pressing: AsyncMutex<()>,
    /// The check for a newer release, which runs on a thread of its own.
    updates: km_updates::Checker,
}

/// What the screens were last told, without the words, so that another language can say it again.
#[derive(Default)]
struct Latest {
    player: Option<PlayerView>,
    queue: Option<feed::QueueView>,
    position: Option<Position>,
    people: People,
}

/// The lists that the session asks for, as they were last sent.
#[derive(Default)]
struct People {
    access: Option<AccessState>,
    singers: Option<PhoneSingers>,
    mine: Option<MySongs>,
    waiting: Option<Vec<WaitingSong>>,
    host: Option<HostLists>,
}

#[uniffi::export]
impl Session {
    /// Opens the remote. It answers from the copy on this device at once, and looks for no machine
    /// before [`Self::follow`].
    #[uniffi::constructor]
    pub async fn open(config: SessionConfig) -> Result<Arc<Self>, SessionError> {
        Self::open_with(config, crate::locator()).await
    }

    /// Starts to follow the machine, and tells `listener` everything, then each change.
    ///
    /// Call it once, right after [`Self::open`]. A second call replaces the listener, and the new
    /// one is told everything too.
    pub fn follow(&self, listener: Arc<dyn SessionListener>) -> Result<(), SessionError> {
        let mut engine = self.engine();
        let engine = engine
            .as_mut()
            .ok_or_else(|| SessionError::closed(self.locale()))?;
        let first = engine.delivery.is_none();
        if let Some(before) = engine.delivery.take() {
            before.abort();
        }
        let shared = Arc::clone(&self.shared);
        shared.outbox.clear();
        shared.tell_again();
        let runtime = engine.runtime();
        if first {
            // The core starts its tasks on the runtime that is entered.
            let _entered = runtime.enter();
            shared.core.follow(Follower(Arc::clone(&shared)));
            shared.core.start();
            shared.updates.start();
            runtime.spawn(Arc::clone(&shared).tell_people());
            runtime.spawn(Arc::clone(&shared).tell_copying());
        }
        engine.delivery = Some(runtime.spawn(shared.deliver(listener)).abort_handle());
        Ok(())
    }

    /// Tries the machine at once. Call it each time the app comes to the front.
    ///
    /// A phone freezes the whole app with its screen, so the wait between two attempts was measured
    /// before that. A machine that answers is left alone.
    pub fn resume(&self) {
        self.shared.core.resume();
        self.shared.people.notify_one();
    }

    /// Asks again what this phone may do, and who sings. Call it when a screen opens.
    ///
    /// The machine tells nobody when its owner changes the access level of the room. A web page asks each
    /// time it is drawn. An app draws once, so it asks here, and hears through the listener what differs.
    pub fn screen_opened(&self) {
        self.shared.people.notify_one();
    }

    /// Closes the session: ends everything it does, and lets go of the listener. Every later call that asks for
    /// something fails with [`FaultKind::Closed`](crate::FaultKind::Closed).
    ///
    /// It returns when nothing is left. That is at once, or in a few seconds while a search for
    /// machines runs. An app that is ending need not wait.
    ///
    /// It is not called `close`, because every object of the bindings has one in Kotlin already. That
    /// one only gives up the app's hold on the object.
    pub async fn shutdown(&self) {
        let Some(engine) = self.engine().take() else {
            return;
        };
        let shared = Arc::clone(&self.shared);
        let stopped = engine
            .runtime()
            .spawn(async move { shared.core.shutdown().await });
        let _ = stopped.await;
        // A runtime waits for its threads when it ends, so that is done on a thread of its own and
        // never on the one that called.
        let (told, ended) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            engine.end();
            let _ = told.send(());
        });
        let _ = ended.await;
        tracing::debug!("the session is closed");
    }

    // -- The machine ---------------------------------------------------------------------------

    /// The machine in hand, and whether it answers.
    pub fn connection(&self) -> Connection {
        Connection::of(self.shared.flows.machine.connection(), self.locale())
    }

    /// The machine in hand, for the screen that changes it.
    pub async fn machine(&self) -> Result<MachineCard, SessionError> {
        self.call(|shared| async move { shared.machine().await })
            .await
    }

    /// The machines that the session has seen on the network by itself. It asks nobody.
    ///
    /// A session that never met a machine uses the only one it sees. **It uses none of several**,
    /// because that is the person's choice, and nothing tells the listener. So a first start that has
    /// no address after a few seconds shows this list, and [`Self::use_machine`] takes the answer.
    pub fn machines_in_sight(&self) -> Vec<FoundMachine> {
        let seen = self.shared.core.link().in_sight();
        seen.into_iter().map(FoundMachine::of).collect()
    }

    /// Looks for machines on the network, and moves to one when the machine in hand does not
    /// answer. It takes seconds.
    pub async fn search(&self) -> Result<MachineAnswer, SessionError> {
        self.call(|shared| async move {
            let locale = shared.preferences.locale();
            shared.answered(shared.flows.rescan(locale).await).await
        })
        .await
    }

    /// Uses the machine at an address that somebody typed, and stays with it, also while it does
    /// not answer.
    pub async fn connect(&self, address: String) -> Result<MachineAnswer, SessionError> {
        self.call(|shared| async move {
            let locale = shared.preferences.locale();
            shared
                .answered(shared.flows.connect_to(&address, locale).await)
                .await
        })
        .await
    }

    /// Uses a machine that a search found.
    pub async fn use_machine(&self, address: String) -> Result<MachineAnswer, SessionError> {
        self.call(|shared| async move {
            let locale = shared.preferences.locale();
            shared
                .answered(shared.flows.use_offer(&address, locale).await)
                .await
        })
        .await
    }

    /// Asks the machine whether its song list changed, and copies it when it did. The progress
    /// arrives as [`Update::Copying`].
    pub async fn copy_songs(&self) -> Result<MachineAnswer, SessionError> {
        self.call(|shared| async move {
            let locale = shared.preferences.locale();
            shared
                .answered(shared.flows.refresh_catalog(locale).await)
                .await
        })
        .await
    }

    // -- What this phone shows and may do --------------------------------------------------------

    /// Whether this device has a copy of the song list, so that an app opens on its songs and not on the
    /// search for a machine.
    pub async fn has_songs(&self) -> Result<bool, SessionError> {
        self.call(|shared| async move {
            let phone = shared.preferences.phone();
            Ok(!shared.flows.packages(&phone).await.is_empty())
        })
        .await
    }

    /// Enters an access code, or forgets the one that was entered with an empty text.
    pub async fn enter_code(&self, code: String) -> Result<CodeAnswer, SessionError> {
        self.call(|shared| async move {
            let locale = shared.preferences.locale();
            // First, or a question that is asked meanwhile would take the code up again.
            if code.trim().is_empty() {
                shared.preferences.forget_access();
            }
            let refused = match shared.flows.enter_code(&code, None, locale).await {
                settings::CodeAnswer::Forget => None,
                settings::CodeAnswer::Granted {
                    token,
                    expires_in_secs,
                    ..
                } => {
                    let lasts = Duration::from_secs(expires_in_secs);
                    shared.preferences.keep_access(&token, lasts);
                    None
                }
                settings::CodeAnswer::Refused { said } => Some(said.into()),
            };
            shared.people.notify_one();
            Ok(CodeAnswer {
                access: shared.access().await,
                refused,
            })
        })
        .await
    }

    // -- Songs ---------------------------------------------------------------------------------

    /// One page of a list. It answers from this device, with the machine on or off.
    pub async fn browse(&self, request: BrowseRequest) -> Result<Browse, SessionError> {
        let request = browse::BrowseRequest::from(request);
        self.call(|shared| async move {
            let phone = shared.preferences.phone();
            shared.flows.browse(&phone, &request).await
        })
        .await
        .map(Into::into)
    }

    /// Keeps the place in the song list, for [`Self::place`]. Call it when the list goes out of
    /// sight. `row` is the first row on the screen, counted from the top of the list.
    pub async fn keep_place(&self, request: BrowseRequest, row: i32) -> Result<(), SessionError> {
        let place = Place {
            request: request.into(),
            row: from_count(row),
        };
        self.call(|shared| async move {
            shared.preferences.keep_place(&place);
            Ok(())
        })
        .await
    }

    /// Where somebody left the song list in the last two hours.
    pub fn place(&self) -> Option<ListPlace> {
        self.shared.preferences.place().map(Into::into)
    }

    /// Whether the rows of a song list show their extra buttons: play next, play now, add with no
    /// singer, add for a singer. This phone remembers it, and it is off at first.
    ///
    /// They are hidden so that a slip of a finger does not skip the line.
    /// [`Offers`](crate::Offers) still says which of them this phone may use.
    pub fn extra_actions(&self) -> bool {
        self.shared.preferences.extra_actions()
    }

    /// Shows or hides the extra buttons, on every row at once.
    pub async fn show_extra_actions(&self, shown: bool) -> Result<(), SessionError> {
        self.call(|shared| async move {
            shared.preferences.show_extra_actions(shown);
            Ok(())
        })
        .await
    }

    /// Adds a song, in one of the four ways.
    ///
    /// **`Ask` may answer with a question**, when the song is in the queue already. Send the same
    /// call with `sure` when the person says yes.
    pub async fn add_song(
        &self,
        number: i32,
        action: SongAction,
        sure: bool,
    ) -> Result<SongAnswer, SessionError> {
        let number = song(number);
        self.call(|shared| async move {
            let _choosing = shared.choosing.lock().await;
            let phone = shared.preferences.phone();
            let answer = shared
                .flows
                .add_song(&phone, number, action.into(), sure)
                .await;
            if let Some(kept) = &answer.kept {
                shared.preferences.keep(kept);
                shared.people.notify_one();
            }
            Ok(answer.outcome.into())
        })
        .await
    }

    // -- Favorites -----------------------------------------------------------------------------
    //
    // The folders themselves are a list of [`Self::browse`]. A star in a list is read again by its
    // screen.

    /// The folders, for filing one song.
    pub async fn folders_for(&self, number: i32) -> Result<FolderPicker, SessionError> {
        let number = song(number);
        self.call(move |shared| async move { shared.flows.folder_picker(number).await })
            .await
            .map(Into::into)
    }

    /// Puts a song in a folder, or takes it out.
    pub async fn toggle_favorite(
        &self,
        folder: i64,
        number: i32,
    ) -> Result<FilingAnswer, SessionError> {
        let (number, locale) = (song(number), self.locale());
        self.call(move |shared| async move {
            shared.flows.toggle_favorite(folder, number, locale).await
        })
        .await
        .map(Into::into)
    }

    /// Makes a folder and puts a song in it. A folder that has the name already gets the song.
    pub async fn file_in_new_folder(
        &self,
        name: String,
        number: i32,
    ) -> Result<FilingAnswer, SessionError> {
        let (number, locale) = (song(number), self.locale());
        self.call(move |shared| async move {
            shared.flows.file_in_new_folder(&name, number, locale).await
        })
        .await
        .map(Into::into)
    }

    /// Takes a song out of the folder that lists it. Ask first, with
    /// [`Self::remove_favorite_question`].
    pub async fn remove_favorite(
        &self,
        folder: i64,
        number: i32,
    ) -> Result<FolderAnswer, SessionError> {
        let (number, locale) = (song(number), self.locale());
        self.call(move |shared| async move {
            Ok(shared.flows.unfavorite(folder, number, locale).await.into())
        })
        .await
    }

    /// The question before a song leaves the folder that lists it.
    pub fn remove_favorite_question(&self, title: String) -> String {
        favorites::unfavorite_question(&title, self.locale())
    }

    /// Makes a folder. A name that is taken changes nothing and is no failure.
    pub async fn make_folder(&self, name: String) -> Result<FolderAnswer, SessionError> {
        let locale = self.locale();
        self.call(
            move |shared| async move { Ok(shared.flows.make_folder(&name, locale).await.into()) },
        )
        .await
    }

    /// Renames a folder.
    pub async fn rename_folder(
        &self,
        folder: i64,
        name: String,
    ) -> Result<FolderAnswer, SessionError> {
        let locale = self.locale();
        self.call(move |shared| async move {
            Ok(shared
                .flows
                .rename_folder(folder, &name, locale)
                .await
                .into())
        })
        .await
    }

    /// Deletes a folder. Its songs stay in the song list.
    pub async fn delete_folder(&self, folder: i64) -> Result<FolderAnswer, SessionError> {
        let locale = self.locale();
        self.call(move |shared| async move {
            Ok(shared.flows.delete_folder(folder, locale).await.into())
        })
        .await
    }

    /// The code that another phone reads to take in a folder.
    pub async fn folder_code(&self, folder: i64) -> Result<FolderCode, SessionError> {
        let locale = self.locale();
        self.call(move |shared| async move {
            let folder = shared.folder(folder).await?;
            let code = shared.flows.folder_code(&folder, locale).await?;
            let count = song_count(km_remote_flows::words::messages(locale), folder.songs);
            Ok(FolderCode::of(code, count))
        })
        .await
    }

    /// Reads a scanned or typed code for a folder, and writes nothing. Show what it holds, and call
    /// [`Self::merge_code`] when the person agrees.
    pub async fn read_code(&self, folder: i64, code: String) -> Result<CodeReading, SessionError> {
        let locale = self.locale();
        self.call(move |shared| async move {
            let folder = shared.folder(folder).await?;
            Ok(sharing::read_code(&folder, &code, locale).into())
        })
        .await
    }

    /// Adds the songs of a code to a folder. Doing it twice changes nothing.
    pub async fn merge_code(&self, folder: i64, code: String) -> Result<MergeAnswer, SessionError> {
        let locale = self.locale();
        self.call(move |shared| async move {
            let folder = shared.folder(folder).await?;
            shared.flows.merge_code(&folder, &code, locale).await
        })
        .await
        .map(Into::into)
    }

    /// What a backup file would hold now.
    pub async fn backup_contents(&self) -> Result<BackupContents, SessionError> {
        let locale = self.locale();
        self.call(move |shared| async move { shared.flows.backup_contents(locale).await })
            .await
            .map(Into::into)
    }

    /// The favorites as a file.
    pub async fn write_backup(&self) -> Result<BackupFile, SessionError> {
        self.call(|shared| async move { shared.flows.write_backup().await })
            .await
            .map(Into::into)
    }

    /// Adds what a backup file holds to the favorites. Doing it twice changes nothing.
    pub async fn restore_backup(&self, text: String) -> Result<RestoreAnswer, SessionError> {
        let locale = self.locale();
        self.call(move |shared| async move { shared.flows.restore_backup(&text, locale).await })
            .await
            .map(Into::into)
    }

    // -- Now and the queue ---------------------------------------------------------------------

    /// The player card.
    pub async fn now(&self) -> Result<NowCard, SessionError> {
        let locale = self.locale();
        self.call(move |shared| async move { Ok(NowCard::of(shared.flows.player().await, locale)) })
            .await
    }

    /// Presses a control. Presses are done one after the other, so quick ones add up.
    pub async fn control(&self, control: Control) -> Result<ControlAnswer, SessionError> {
        self.call(|shared| async move {
            let _pressing = shared.pressing.lock().await;
            let phone = shared.preferences.phone();
            let answer = shared.flows.control(&phone, control.into()).await;
            Ok(ControlAnswer::of(answer, phone.locale))
        })
        .await
    }

    /// The songs that wait, first to last.
    pub async fn queue(&self) -> Result<Vec<QueueRow>, SessionError> {
        let locale = self.locale();
        self.call(move |shared| async move {
            Ok(QueueRow::all(shared.flows.queue_screen(locale).await.queue))
        })
        .await
    }

    /// Moves an entry, or removes it.
    pub async fn change_queue(
        &self,
        entry: i64,
        change: QueueMove,
    ) -> Result<QueueAnswer, SessionError> {
        self.call(|shared| async move {
            let _pressing = shared.pressing.lock().await;
            let phone = shared.preferences.phone();
            Ok(shared
                .flows
                .change_queue(&phone, from_id(entry), change.into())
                .await
                .into())
        })
        .await
    }

    // -- Singers -------------------------------------------------------------------------------

    /// What this phone may do, or what the machine said last while it is away. It says which with
    /// [`AccessState::remembered`].
    pub async fn access(&self) -> Result<AccessState, SessionError> {
        self.call(|shared| async move { Ok(shared.access().await) })
            .await
    }

    /// The singers on this phone.
    pub async fn singers(&self) -> Result<PhoneSingers, SessionError> {
        self.call(|shared| async move { Ok(shared.singers().await) })
            .await
    }

    /// The songs that this phone's singers asked for.
    pub async fn my_songs(&self) -> Result<MySongs, SessionError> {
        self.call(|shared| async move { Ok(shared.my_songs().await) })
            .await
    }

    /// The songs that wait for their singer's turn.
    pub async fn waiting(&self) -> Result<Vec<WaitingSong>, SessionError> {
        let locale = self.locale();
        self.call(move |shared| async move { Ok(shared.waiting(locale).await) })
            .await
    }

    /// Takes back a song that a singer of this phone asked for.
    pub async fn withdraw(&self, request: i64) -> Result<WithdrawAnswer, SessionError> {
        self.call(|shared| async move {
            let phone = shared.preferences.phone();
            let answer = shared.flows.withdraw(&phone, from_id(request)).await;
            if let Some(known) = &answer.mine.changed {
                shared.preferences.keep_known(&phone.seats, known);
            }
            Ok(WithdrawAnswer {
                mine: answer.mine.into(),
                said: answer.said.map(Into::into),
            })
        })
        .await
    }

    /// Names the singer who is singing, from the "singing as" box. An empty name clears the box.
    pub async fn name_singer(&self, name: String) -> Result<NamingAnswer, SessionError> {
        self.call(|shared| async move {
            let _choosing = shared.choosing.lock().await;
            let phone = shared.preferences.phone();
            let answer = shared.flows.name_singer(&phone, &name).await;
            Ok(shared.named(answer).await)
        })
        .await
    }

    /// Adds another singer to this phone, who then is the one singing.
    pub async fn add_singer(&self, name: String) -> Result<NamingAnswer, SessionError> {
        self.call(|shared| async move {
            let _choosing = shared.choosing.lock().await;
            let phone = shared.preferences.phone();
            let answer = shared.flows.add_singer(&phone, &name).await;
            Ok(shared.named(answer).await)
        })
        .await
    }

    /// Makes one of this phone's singers the one who is singing.
    pub async fn choose_singer(&self, id: i64) -> Result<PhoneSingers, SessionError> {
        self.call(move |shared| async move {
            let _choosing = shared.choosing.lock().await;
            shared.preferences.choose_singer(from_id(id));
            shared.people.notify_one();
            Ok(shared.singers().await)
        })
        .await
    }

    // -- The host ------------------------------------------------------------------------------

    /// The Host tab.
    pub async fn host(&self) -> Result<HostAnswer, SessionError> {
        self.call(|shared| async move {
            let phone = shared.preferences.phone();
            Ok(shared.flows.host_lists(&phone).await.into())
        })
        .await
    }

    /// The first songs that match, for the box that adds one for a singer.
    pub async fn host_songs(&self, text: String) -> Result<Vec<SongRow>, SessionError> {
        self.call(|shared| async move {
            let phone = shared.preferences.phone();
            let songs = shared.flows.host_songs(&phone, &text).await;
            Ok(songs
                .into_iter()
                .map(|song| {
                    km_remote_flows::model::SongRow {
                        song,
                        starred: false,
                    }
                    .into()
                })
                .collect())
        })
        .await
    }

    /// Adds a song for a singer by name, who need not have a phone.
    pub async fn host_add(&self, number: i32, singer: String) -> Result<Said, SessionError> {
        let number = song(number);
        self.call(|shared| async move {
            let phone = shared.preferences.phone();
            Ok(shared.flows.host_add(&phone, number, &singer).await.into())
        })
        .await
    }

    /// Declines or accepts a request that waits.
    pub async fn change_request(
        &self,
        request: i64,
        change: RequestChange,
    ) -> Result<HostAnswer, SessionError> {
        self.call(|shared| async move {
            let phone = shared.preferences.phone();
            Ok(shared
                .flows
                .change_request(&phone, from_id(request), change.into())
                .await
                .into())
        })
        .await
    }

    /// Frees, removes or merges a singer.
    pub async fn change_singer(
        &self,
        singer: i64,
        change: SingerChange,
    ) -> Result<HostAnswer, SessionError> {
        self.call(|shared| async move {
            let phone = shared.preferences.phone();
            Ok(shared
                .flows
                .change_singer(&phone, from_id(singer), change.into())
                .await
                .into())
        })
        .await
    }

    /// Opens or closes the requests.
    pub async fn accept_requests(&self, accepting: bool) -> Result<HostAnswer, SessionError> {
        self.call(|shared| async move {
            let phone = shared.preferences.phone();
            Ok(shared.flows.accept_requests(&phone, accepting).await.into())
        })
        .await
    }

    /// Goes on with the evening that the machine kept.
    pub async fn continue_evening(&self) -> Result<HostAnswer, SessionError> {
        self.call(|shared| async move {
            let phone = shared.preferences.phone();
            Ok(shared.flows.continue_evening(&phone).await.into())
        })
        .await
    }

    /// Starts a new evening: every singer, request and waiting song goes.
    pub async fn new_evening(&self) -> Result<HostAnswer, SessionError> {
        self.call(|shared| async move {
            let phone = shared.preferences.phone();
            Ok(shared.flows.new_evening(&phone).await.into())
        })
        .await
    }

    // -- A newer release -------------------------------------------------------------------------

    /// What Setup says about newer releases of this app, or nothing to draw when a store updates it.
    /// It asks nobody. Call it when Setup opens.
    pub fn updates(&self) -> Option<UpdatesCard> {
        self.shared.updates_card()
    }

    /// Looks for a newer release now, whatever the switch says. It answers when that is over, which
    /// takes seconds without the internet.
    pub async fn check_for_updates(&self) -> Result<Option<UpdatesCard>, SessionError> {
        self.call(|shared| async move {
            // The daily check says nothing when it fails, so it is no answer to somebody who waits.
            shared.checked().await;
            match shared.updates.check_now() {
                Ok(()) => shared.checked().await,
                Err(why) => tracing::debug!(%why, "check now did not start"),
            }
            Ok(shared.updates_card())
        })
        .await
    }

    /// Turns the daily check on or off.
    pub async fn check_daily(&self, on: bool) -> Result<Option<UpdatesCard>, SessionError> {
        self.call(move |shared| async move {
            shared.updates.set_automatic(on);
            Ok(shared.updates_card())
        })
        .await
    }

    /// Says nothing more about a version, until a newer one is out.
    pub async fn skip_version(&self, version: String) -> Result<Option<UpdatesCard>, SessionError> {
        self.call(move |shared| async move {
            if let Err(why) = shared.updates.skip(&version) {
                tracing::debug!(%why, "not a version to skip");
            }
            Ok(shared.updates_card())
        })
        .await
    }

    // -- Words and choices ---------------------------------------------------------------------

    /// The words, in the session's language. Ask again after [`Self::set_language`].
    pub fn words(&self) -> Arc<Words> {
        Arc::new(Words::new(self.locale()))
    }

    /// The tag of the language chosen in the app, or `None` while it follows the device.
    pub fn chosen_language(&self) -> Option<String> {
        self.shared
            .preferences
            .chosen_language()
            .map(|locale| locale.tag().to_owned())
    }

    /// Chooses a language from [`languages`](crate::languages), or follows the device with `None`.
    ///
    /// Everything that holds a sentence is told again in it. A list of songs is read again by its
    /// screen.
    pub async fn set_language(&self, tag: Option<String>) -> Result<(), SessionError> {
        self.call(|shared| async move {
            shared.preferences.choose_language(tag.as_deref());
            shared.tell_again();
            Ok(())
        })
        .await
    }
}

impl Session {
    /// [`Self::open`] with another way of looking for machines, which is what a test needs.
    pub async fn open_with(
        config: SessionConfig,
        locator: Arc<dyn Locator>,
    ) -> Result<Arc<Self>, SessionError> {
        Self::open_from(config, locator, km_updates::manifest_url()).await
    }

    /// [`Self::open_with`], with the address of the file that names the newest release.
    pub async fn open_from(
        config: SessionConfig,
        locator: Arc<dyn Locator>,
        manifest_url: String,
    ) -> Result<Arc<Self>, SessionError> {
        crate::log::install();
        let locale = locale_for(None, &config.languages);
        let engine = Engine::new().map_err(|error| {
            tracing::error!(%error, "could not start the runtime");
            SessionError::broken(locale)
        })?;
        let updates = km_remote_core::updates::checker(
            config.data_folder.as_ref(),
            manifest_url,
            km_remote_core::updates::updated_by_store(config.installer.as_deref()),
        );
        let opening = engine.runtime().spawn(async move {
            std::fs::create_dir_all(&config.data_folder)?;
            // Before the core, which reads the machine's address that this may write down.
            let preferences = Preferences::open(
                config.data_folder.as_ref(),
                config.languages,
                config.web_remote.as_ref(),
            );
            let core = Core::open(
                Config::new(&config.data_folder)
                    .with_locator(locator)
                    .with_machine(config.machine)
                    .with_look_at_open(false),
            )
            .await?;
            anyhow::Ok((core, preferences))
        });
        let (core, preferences) = match opening.await {
            Ok(Ok(opened)) => opened,
            Ok(Err(error)) => {
                tracing::error!("could not open the remote: {error:#}");
                return Err(SessionError::broken(locale));
            }
            // The panic hook has logged where.
            Err(_) => return Err(SessionError::broken(locale)),
        };
        let flows = Flows {
            songs: core.songs(),
            machine: core.machine(),
            favorites: Some(core.favorites()),
            connect: Some(core.connect()),
        };
        Ok(Arc::new(Self {
            shared: Arc::new(Shared {
                core,
                flows,
                preferences,
                outbox: Outbox::default(),
                latest: Mutex::default(),
                people: Notify::new(),
                choosing: AsyncMutex::default(),
                pressing: AsyncMutex::default(),
                updates,
            }),
            engine: Mutex::new(Some(engine)),
        }))
    }

    fn engine(&self) -> MutexGuard<'_, Option<Engine>> {
        self.engine
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn locale(&self) -> Locale {
        self.shared.preferences.locale()
    }

    /// Does one piece of work on the session's own threads.
    ///
    /// **Work that began always finishes**, also when the screen that asked is gone. *Play now* is
    /// several calls to the machine, and half of them would leave the song at the wrong place. A
    /// panic is an error here, and never crosses into Swift or Kotlin.
    async fn call<T, F>(
        &self,
        work: impl FnOnce(Arc<Shared>) -> F + Send,
    ) -> Result<T, SessionError>
    where
        T: Send + 'static,
        F: Future<Output = Result<T, RemoteError>> + Send + 'static,
    {
        let working = match self.engine().as_ref() {
            Some(engine) => engine.runtime().spawn(work(Arc::clone(&self.shared))),
            None => return Err(SessionError::closed(self.locale())),
        };
        match working.await {
            Ok(answer) => answer.map_err(|error| SessionError::of(&error, self.locale())),
            // The panic hook has logged where.
            Err(ended) if ended.is_panic() => Err(SessionError::broken(self.locale())),
            Err(_) => Err(SessionError::closed(self.locale())),
        }
    }
}

impl Shared {
    fn updates_card(&self) -> Option<UpdatesCard> {
        let status = self.updates.status();
        status.supported.then(|| {
            let locale = self.preferences.locale();
            km_remote_flows::updates::UpdatesCard::of(status, locale).into()
        })
    }

    /// Waits until no check for a newer release runs.
    async fn checked(&self) {
        while self.updates.status().checking {
            tokio::time::sleep(CHECKING).await;
        }
    }

    fn latest(&self) -> MutexGuard<'_, Latest> {
        self.latest
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    async fn machine(&self) -> Result<MachineCard, RemoteError> {
        let locale = self.preferences.locale();
        // A remote of this kind always has a machine to choose.
        let card = self.flows.machine_card(locale).await;
        card.map(|card| MachineCard::of(card, locale))
            .ok_or(RemoteError::NotFound)
    }

    async fn answered(&self, answer: ConnectAnswer) -> Result<MachineAnswer, RemoteError> {
        // Another machine says for itself what this phone may do there.
        if let Some(address) = self.flows.machine.connection().address {
            self.preferences.drop_level_of_others(&address);
        }
        Ok(MachineAnswer {
            card: self.machine().await?,
            others: answer.offers.into_iter().map(FoundMachine::of).collect(),
            said: answer.said.into(),
        })
    }

    async fn folder(&self, id: i64) -> Result<machine::FolderRow, RemoteError> {
        self.flows.folder(id).await?.ok_or(RemoteError::NotFound)
    }

    /// What this phone may do, or what the machine said last while it cannot say.
    async fn access(&self) -> AccessState {
        let phone = self.preferences.phone();
        let asked = self.flows.machine.connection();
        if asked.online
            && let Ok(access) = self.flows.machine.access(phone.token.as_deref()).await
        {
            // Not when another machine, or another code, took its place meanwhile.
            if let Some(machine) = asked.address
                && self.flows.machine.connection().address.as_ref() == Some(&machine)
                && self.preferences.phone().token == phone.token
            {
                self.preferences.keep_level(ToldLevel {
                    machine,
                    level: access.access,
                    room: access.room,
                });
            }
            return AccessState::of(&access, phone.locale);
        }
        let machine = self.flows.machine.connection().address;
        let told = self.preferences.told_level(machine.as_deref());
        let (level, room) = told.map_or((Access::Request, Access::Request), |told| {
            (told.level, told.room)
        });
        AccessState::remembered(level, room, phone.locale)
    }

    async fn singers(&self) -> PhoneSingers {
        let phone = self.preferences.phone();
        let held = self.flows.phone_singers(&phone).await;
        if let Some(known) = &held.changed {
            self.preferences.keep_known(&phone.seats, known);
        }
        held.into()
    }

    async fn my_songs(&self) -> MySongs {
        let phone = self.preferences.phone();
        let mine = self.flows.my_songs(&phone).await;
        if let Some(known) = &mine.changed {
            self.preferences.keep_known(&phone.seats, known);
        }
        mine.into()
    }

    async fn waiting(&self, locale: Locale) -> Vec<WaitingSong> {
        let waiting = self.flows.waiting_songs(locale).await;
        waiting.into_iter().map(Into::into).collect()
    }

    /// Keeps what naming a singer changed.
    async fn named(&self, answer: km_remote_flows::singers::NamingAnswer) -> NamingAnswer {
        match answer.naming {
            Naming::Unchanged => {}
            Naming::Forget => self.preferences.keep_singer(None),
            Naming::Remember { name } => self.preferences.keep_singer(Some(name)),
            Naming::Named { name, kept } => {
                self.preferences.keep_singer(Some(name));
                self.preferences.keep(&kept);
            }
        }
        self.people.notify_one();
        NamingAnswer {
            singers: self.singers().await,
            said: answer.said.into(),
        }
    }

    // -- What the screens are told ---------------------------------------------------------------

    /// Puts everything that is known in the outbox, and asks for the rest.
    fn tell_again(&self) {
        let locale = self.preferences.locale();
        let connection = self.flows.machine.connection();
        self.outbox.put(Update::Connection {
            connection: Connection::of(connection, locale),
        });
        let mut latest = self.latest();
        latest.people = People::default();
        if let Some(view) = latest.player.clone() {
            self.outbox.put(Update::Now {
                now: NowCard::of(view, locale),
            });
        }
        if let Some(queue) = &latest.queue {
            self.outbox.put(queue_update(queue, locale));
        }
        drop(latest);
        let copying = self.core.copying();
        self.outbox.put(Update::Copying {
            progress: CopyProgress::of(&copying.borrow(), locale),
        });
        self.people.notify_one();
    }

    /// Hands the updates to the listener, one at a time.
    async fn deliver(self: Arc<Self>, listener: Arc<dyn SessionListener>) {
        loop {
            let update = self.outbox.next().await;
            // A task of its own for each, because an exception in Kotlin arrives as a panic, and
            // one that a screen threw must not end the updates. The set ends it with this task.
            let mut telling = JoinSet::new();
            let listener = Arc::clone(&listener);
            telling.spawn(async move { listener.changed(update).await });
            if let Some(Err(error)) = telling.join_next().await {
                tracing::error!(%error, "the listener failed on an update");
            }
        }
    }

    async fn tell_copying(self: Arc<Self>) {
        let mut copying = self.core.copying();
        while copying.changed().await.is_ok() {
            let progress =
                CopyProgress::of(&copying.borrow_and_update(), self.preferences.locale());
            self.outbox.put(Update::Copying { progress });
        }
    }

    /// Asks for this phone's level and the lists of singers and requests, whenever something that
    /// they hold may have changed.
    ///
    /// **A machine that is away is not asked, and the screens keep the lists they have.** A connection
    /// that drops for a second would otherwise empty them. They hear the level that it told last, and at
    /// the start the name that somebody sings under, because this phone keeps both.
    async fn tell_people(self: Arc<Self>) {
        loop {
            self.people.notified().await;
            let phone = self.preferences.phone();
            let locale = phone.locale;
            let access = self.access().await;
            if access.remembered {
                if replaced(&mut self.latest().people.access, &access) {
                    self.outbox.put(Update::Access { access });
                }
                if self.latest().people.singers.is_none() {
                    let singers = self.singers().await;
                    if replaced(&mut self.latest().people.singers, &singers) {
                        self.outbox.put(Update::Singers { singers });
                    }
                }
                continue;
            }
            let host = if access.offers.run_the_night {
                Some(self.flows.host_lists(&phone).await.lists.into())
            } else {
                None
            };
            let singers = self.singers().await;
            let mine = self.my_songs().await;
            let waiting = self.waiting(locale).await;
            // The machine went away, or somebody chose another language, while it was asked.
            if !self.flows.machine.connection().online || self.preferences.locale() != locale {
                continue;
            }

            let mut latest = self.latest();
            let sent = &mut latest.people;
            if replaced(&mut sent.access, &access) {
                self.outbox.put(Update::Access { access });
            }
            if replaced(&mut sent.singers, &singers) {
                self.outbox.put(Update::Singers { singers });
            }
            if replaced(&mut sent.mine, &mine) {
                self.outbox.put(Update::MySongs { mine });
            }
            if replaced(&mut sent.waiting, &waiting) {
                self.outbox.put(Update::Waiting { waiting });
            }
            if let Some(host) = host
                && replaced(&mut sent.host, &host)
            {
                self.outbox.put(Update::Host { host });
            }
        }
    }
}

/// Puts what the machine's events mean in the outbox.
struct Follower(Arc<Shared>);

impl Listener for Follower {
    async fn hear(&mut self, update: feed::Update) {
        let shared = &self.0;
        let locale = shared.preferences.locale();
        match update {
            feed::Update::Player { view, .. } => {
                let mut latest = shared.latest();
                // A song that started or ended changes what this phone's own songs say.
                let origin = |view: &PlayerView| view.now().map(|now| now.origin.clone());
                if latest.player.as_ref().map(origin) != Some(origin(&view)) {
                    shared.people.notify_one();
                }
                latest.position = Some(Position::of(&view));
                latest.player = Some(view.clone());
                drop(latest);
                shared.outbox.put(Update::Now {
                    now: NowCard::of(view, locale),
                });
            }
            feed::Update::Position { view, due } => {
                let mut latest = shared.latest();
                let position = Position::of(&view);
                latest.player = Some(view);
                if due && replaced(&mut latest.position, &position) {
                    drop(latest);
                    shared.outbox.put(Update::Position { position });
                }
            }
            feed::Update::Queue(queue) => {
                shared.outbox.put(queue_update(&queue, locale));
                shared.latest().queue = Some(queue);
                shared.people.notify_one();
            }
            feed::Update::Connection(connection) => {
                shared.outbox.put(Update::Connection {
                    connection: Connection::of(connection, locale),
                });
                // The feed sends no requests and no singers after a gap.
                shared.people.notify_one();
            }
            feed::Update::Requests(_) | feed::Update::Singers(_) => shared.people.notify_one(),
        }
    }
}

fn queue_update(queue: &feed::QueueView, locale: Locale) -> Update {
    Update::Queue {
        queue: QueueRow::all(QueueList::of(
            &queue.entries,
            queue.online,
            queue.remaining_ms,
            locale,
        )),
    }
}

/// Holds a value, and says whether it differs from the one held before.
fn replaced<T: Clone + PartialEq>(held: &mut Option<T>, now: &T) -> bool {
    let changed = held.as_ref() != Some(now);
    if changed {
        *held = Some(now.clone());
    }
    changed
}

/// A song's number, as an app sent it. A number that no song can have finds none.
fn song(number: i32) -> SongCode {
    SongCode::new(u32::try_from(number).unwrap_or(u32::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;
    use km_remote_core::find::NoLocator;
    use km_testkit::Scratch;

    use crate::FaultKind;

    #[tokio::test]
    async fn a_panic_is_an_error_and_the_session_goes_on() {
        let folder = Scratch::new("native-panic");
        let session = Session::open_with(
            SessionConfig {
                data_folder: folder.path().to_string_lossy().into_owned(),
                languages: Vec::new(),
                machine: None,
                web_remote: None,
                installer: None,
            },
            Arc::new(NoLocator),
        )
        .await
        .expect("opens");
        let answer = session
            .call(|_| async { if true { panic!("on purpose") } else { Ok(()) } })
            .await;
        assert!(matches!(
            answer,
            Err(SessionError::Failed {
                kind: FaultKind::Broken,
                ..
            })
        ));
        assert!(session.browse(BrowseRequest::default()).await.is_ok());
        // Dropped and not closed, as an app that the system ends does.
        drop(session);
    }
}
