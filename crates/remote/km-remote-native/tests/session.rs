//! An app's evening, through the calls that Swift and Kotlin make.
//!
//! The machine is `km-api`'s double on a loopback port, and nothing is looked for on the network.

use std::cell::{Cell, RefCell};
use std::sync::Arc;
use std::time::Duration;

use km_api::discover::Sighting;
use km_api::testing::{Television, TestMachine};
use km_api::{Access, ApiConfig};
use km_remote_core::find::{Locator, NoLocator};
use km_remote_native::{
    AccessLevel, BrowseMode, BrowseRequest, CodeReading, Control, CopyProgress, FaultKind,
    FolderCode, FolderRow, MergeAnswer, QueueMove, RestoreAnswer, Rows, Session, SessionConfig,
    SessionError, SessionListener, SongAction, SongAnswer, SongRow, Tone, Update, WebCookie,
    WebRemote, web_remote_waits,
};
use km_testkit::Scratch;
use tokio::sync::{Mutex, mpsc};

/// Longer than anything here takes, so that a slow computer does not fail a test.
const PATIENCE: Duration = Duration::from_secs(30);

fn config(folder: &Scratch) -> SessionConfig {
    SessionConfig {
        data_folder: folder.path().to_string_lossy().into_owned(),
        languages: vec!["en-US".to_owned()],
        machine: None,
        web_remote: None,
        installer: None,
    }
}

async fn open(folder: &Scratch) -> Arc<Session> {
    Session::open_with(config(folder), Arc::new(NoLocator))
        .await
        .expect("opens")
}

/// A screen that passes on what it is told.
struct Screen(mpsc::UnboundedSender<Update>);

#[async_trait::async_trait]
impl SessionListener for Screen {
    async fn changed(&self, update: Update) {
        let _ = self.0.send(update);
    }
}

/// What a screen was told, to be waited for.
struct Told(Mutex<mpsc::UnboundedReceiver<Update>>);

impl Told {
    fn follow(session: &Session) -> Self {
        let (screen, told) = mpsc::unbounded_channel();
        session.follow(Arc::new(Screen(screen))).expect("follows");
        Self(Mutex::new(told))
    }

    /// Waits for the first update that `wanted` finds something in.
    async fn find<T>(&self, what: &str, wanted: impl Fn(Update) -> Option<T>) -> T {
        let mut told = self.0.lock().await;
        tokio::time::timeout(PATIENCE, async {
            loop {
                let update = told.recv().await.expect("the screen is still told");
                if let Some(found) = wanted(update) {
                    return found;
                }
            }
        })
        .await
        .unwrap_or_else(|_| panic!("never told: {what}"))
    }

    async fn online(&self, online: bool) {
        self.find("the connection", |update| match update {
            Update::Connection { connection } if connection.online == online => Some(()),
            _ => None,
        })
        .await;
    }
}

async fn songs(session: &Session) -> Vec<SongRow> {
    match session
        .browse(BrowseRequest::default())
        .await
        .expect("browses")
        .rows
    {
        Rows::Songs { songs } => songs,
        other => panic!("songs, and not {other:?}"),
    }
}

fn kind<T: std::fmt::Debug>(answer: Result<T, SessionError>) -> FaultKind {
    let SessionError::Failed { kind, said } = answer.expect_err("a failure");
    assert!(
        !said.text.is_empty() && !said.text.contains('⟦'),
        "{said:?}"
    );
    kind
}

/// Two machines on the network, at addresses of this computer where nobody listens.
struct TwoMachines;

impl Locator for TwoMachines {
    fn look(&self) -> Vec<Sighting> {
        [("Living Room", 1), ("Garage", 2)]
            .map(|(name, port)| Sighting {
                name: name.to_owned(),
                id: Some(format!("{port:032x}")),
                url: format!("http://127.0.0.1:{port}"),
            })
            .into()
    }
}

#[tokio::test]
async fn several_machines_are_the_persons_choice() {
    let folder = Scratch::new("native-several");
    let session = Session::open_with(config(&folder), Arc::new(TwoMachines))
        .await
        .expect("opens");
    assert!(session.machines_in_sight().is_empty(), "nobody has looked");

    let _told = Told::follow(&session);
    let seen = tokio::time::timeout(PATIENCE, async {
        loop {
            let seen = session.machines_in_sight();
            if !seen.is_empty() {
                return seen;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the session looks by itself");
    let names: Vec<_> = seen.iter().map(|seen| seen.name.as_deref()).collect();
    assert_eq!(names, [Some("Garage"), Some("Living Room")]);
    assert_eq!(session.connection().address, None, "neither is taken");

    let garage = seen[0].address.clone();
    let answer = session.use_machine(garage.clone()).await.expect("answers");
    assert_eq!(answer.card.connection.address, Some(garage));
    session.shutdown().await;
}

/// A first start with no machine, one whose address somebody types, a song asked for, that machine
/// lost and found again, and the end.
#[tokio::test]
async fn an_evening() {
    let folder = Scratch::new("native-evening");
    let session = open(&folder).await;
    assert!(
        songs(&session).await.is_empty(),
        "a first start has no songs"
    );

    let told = Told::follow(&session);
    told.online(false).await;
    let nobody = session.connect("127.0.0.1:1".to_owned()).await;
    let nobody = nobody.expect("an answer");
    assert!(!nobody.card.connection.online && nobody.card.stays);
    assert!(!nobody.said.text.is_empty());

    let television = Television::on(TestMachine::with_catalog(120)).await;
    let there = session.connect(television.url()).await.expect("connects");
    assert!(there.card.connection.online, "{there:?}");
    let page = there.card.web_page.expect("the machine's own remote");
    assert_eq!(there.card.connection.address.as_ref(), Some(&page));
    assert_eq!(
        there.card.song_book,
        Some(format!("{page}/api/v1/songs/book.pdf"))
    );
    // Both in one wait. The level may be told before the copy ends, and it is told once.
    let (copied, level) = (Cell::new(false), RefCell::new(None));
    let access = told
        .find("the copy and the access level", |update| {
            match update {
                Update::Copying {
                    progress:
                        CopyProgress::Done {
                            songs: 120,
                            changed: true,
                        },
                } => copied.set(true),
                Update::Access { access } if !access.remembered => {
                    *level.borrow_mut() = Some(access);
                }
                _ => {}
            }
            copied.get().then(|| level.take()).flatten()
        })
        .await;
    assert!(access.level >= AccessLevel::Control && access.offers.transport);

    // Pages follow each other.
    let first = session
        .browse(BrowseRequest::default())
        .await
        .expect("a page");
    assert!(first.more);
    assert_eq!(first.total, Some(120));
    let next = session
        .browse(BrowseRequest {
            offset: 100,
            ..BrowseRequest::default()
        })
        .await
        .expect("the last page");
    assert!(!next.more);
    assert!(matches!(next.rows, Rows::Songs { songs } if songs.len() == 20));

    // A phone that never sang registers a singer with its first song.
    let song = songs(&session).await[3].number;
    session
        .name_singer("Ana".to_owned())
        .await
        .expect("a name for the first song");
    let answer = session
        .add_song(song, SongAction::Ask, false)
        .await
        .expect("asks");
    assert!(matches!(answer, SongAnswer::Added { .. }), "{answer:?}");
    let mine = told
        .find("this phone's song", |update| match update {
            Update::MySongs { mine } if !mine.songs.is_empty() => Some(mine),
            _ => None,
        })
        .await;
    assert_eq!(mine.singers.len(), 1);
    assert_eq!(session.singers().await.expect("singers").singing_as, "Ana");

    // Lost and found again. The copy on the phone answers all the while.
    let (address, machine) = television.off();
    told.online(false).await;
    assert_eq!(songs(&session).await.len(), 50);
    let away = session.copy_songs().await.expect("an answer");
    assert!(!away.card.connection.online, "{away:?}");
    let television = Television::on_at(address, machine).await;
    session.resume();
    told.online(true).await;

    // The next evening of the app begins with the same singer on the phone.
    session.shutdown().await;
    assert_eq!(kind(session.queue().await), FaultKind::Closed);
    let again = open(&folder).await;
    let told = Told::follow(&again);
    told.online(true).await;
    assert_eq!(again.singers().await.expect("singers").singing_as, "Ana");
    again.shutdown().await;
    television.off();
}

/// The queue and the player answer with what the machine really has.
#[tokio::test]
async fn the_queue_and_the_player() {
    let folder = Scratch::new("native-queue");
    let television = Television::on(TestMachine::with_catalog(25)).await;
    let session = Session::open_with(
        SessionConfig {
            machine: Some(television.url()),
            ..config(&folder)
        },
        Arc::new(NoLocator),
    )
    .await
    .expect("opens");
    let told = Told::follow(&session);
    told.find("the copy", |update| match update {
        Update::Copying {
            progress: CopyProgress::Done { .. },
        } => Some(()),
        _ => None,
    })
    .await;

    let numbers: Vec<i32> = songs(&session)
        .await
        .iter()
        .map(|song| song.number)
        .collect();
    for number in &numbers[..3] {
        session
            .add_song(*number, SongAction::Plain, false)
            .await
            .expect("adds");
    }
    let queue = told
        .find("three songs", |update| match update {
            Update::Queue { queue } if queue.len() == 3 => Some(queue),
            _ => None,
        })
        .await;
    let moved = session
        .change_queue(queue[2].id, QueueMove::Up)
        .await
        .expect("moves");
    assert_eq!(moved.said, None);
    assert_eq!(moved.queue[1].id, queue[2].id);
    let dragged = session
        .change_queue(queue[2].id, QueueMove::To { place: 3 })
        .await
        .expect("moves");
    assert_eq!(dragged.queue[2].id, queue[2].id);
    assert_eq!(dragged.queue[2].place, 3);
    let gone = session
        .change_queue(-1, QueueMove::Remove)
        .await
        .expect("answers");
    assert!(gone.said.is_some(), "an entry that is not there says so");
    assert_eq!(gone.queue.len(), 3);

    let playing = session.control(Control::Play).await.expect("plays");
    assert!(playing.now.playing.is_some(), "{playing:?}");
    let louder = session
        .control(Control::Volume { percent: 40 })
        .await
        .expect("changes the volume");
    assert_eq!(louder.now.volume_percent, 40);

    // Three quick presses are three steps, although each counts from what the machine has.
    let up = || session.control(Control::KeyUp);
    let (one, two, three) = tokio::join!(up(), up(), up());
    let mut keys = [one, two, three].map(|answer| answer.expect("a step").now.key);
    keys.sort();
    assert_eq!(keys, ["+1", "+2", "+3"]);

    // Another language says everything again.
    session
        .set_language(Some("pt-BR".to_owned()))
        .await
        .expect("a language");
    assert_eq!(session.words().language(), "pt-BR");
    assert_eq!(session.chosen_language().as_deref(), Some("pt-BR"));
    told.find("the queue again", |update| match update {
        Update::Queue { .. } => Some(()),
        _ => None,
    })
    .await;
    session.shutdown().await;
    television.off();
}

/// A place in the list survives the app being closed.
#[tokio::test]
async fn the_song_list_opens_where_it_was_left() {
    let folder = Scratch::new("native-place");
    let session = open(&folder).await;
    assert_eq!(session.place(), None);
    let request = BrowseRequest {
        text: "love".to_owned(),
        ..BrowseRequest::default()
    };
    session.keep_place(request, 70).await.expect("kept");
    session.shutdown().await;
    let place = open(&folder).await.place().expect("a place");
    assert_eq!((place.row, place.request.count), (70, 100));
    assert_eq!(place.request.text, "love");
}

/// The extra buttons are off on a new phone, and as somebody left them after that.
#[tokio::test]
async fn the_extra_buttons_of_the_rows_are_remembered() {
    let folder = Scratch::new("native-extra-actions");
    let session = open(&folder).await;
    assert!(!session.extra_actions());
    session.show_extra_actions(true).await.expect("kept");
    assert!(session.extra_actions());
    session.shutdown().await;
    assert!(open(&folder).await.extra_actions());
}

/// A screen that is busy, as an app in the background is.
struct Busy {
    told: mpsc::UnboundedSender<Update>,
    ready: Arc<tokio::sync::Semaphore>,
}

#[async_trait::async_trait]
impl SessionListener for Busy {
    async fn changed(&self, update: Update) {
        self.ready.acquire().await.expect("open").forget();
        let _ = self.told.send(update);
    }
}

/// An app that was away hears the present once.
#[tokio::test]
async fn a_busy_screen_is_not_told_everything_it_missed() {
    let folder = Scratch::new("native-busy");
    let television = Television::on(TestMachine::with_catalog(25)).await;
    let session = open(&folder).await;
    let (screen, mut told) = mpsc::unbounded_channel();
    let ready = Arc::new(tokio::sync::Semaphore::new(0));
    session
        .follow(Arc::new(Busy {
            told: screen,
            ready: Arc::clone(&ready),
        }))
        .expect("follows");
    session.connect(television.url()).await.expect("connects");
    let numbers: Vec<i32> = songs(&session)
        .await
        .iter()
        .map(|song| song.number)
        .collect();
    for number in &numbers[..10] {
        session
            .add_song(*number, SongAction::Plain, false)
            .await
            .expect("adds");
    }
    assert_eq!(session.queue().await.expect("a queue").len(), 10);
    // The events of the last song have arrived when the machine has been asked twice more.
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert!(told.try_recv().is_err(), "the screen has taken nothing yet");

    ready.add_permits(1000);
    let mut queues = Vec::new();
    while let Ok(Some(update)) = tokio::time::timeout(Duration::from_millis(500), told.recv()).await
    {
        if let Update::Queue { queue } = update {
            queues.push(queue.len());
        }
    }
    assert_eq!(queues, [10], "the present once, and no backlog");
    session.shutdown().await;
    television.off();
}

/// A closed session leaves no task, no connection and no listener.
#[tokio::test]
async fn closing_leaves_nothing() {
    let folder = Scratch::new("native-closing");
    let television = Television::on(TestMachine::with_catalog(25)).await;
    let session = open(&folder).await;
    let (screen, mut told) = mpsc::unbounded_channel();
    let screen = Arc::new(Screen(screen));
    let held = Arc::downgrade(&screen);
    session.follow(screen).expect("follows");
    session.connect(television.url()).await.expect("connects");

    // A second listener takes the place of the first, and is told everything.
    let second = Told::follow(&session);
    second.online(true).await;
    tokio::time::timeout(PATIENCE, async {
        while held.upgrade().is_some() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the first listener is let go");
    while told.try_recv().is_ok() {}
    assert!(told.is_closed());

    session.shutdown().await;
    let mut second = second.0.into_inner();
    while second.try_recv().is_ok() {}
    assert!(second.is_closed(), "the listener is let go");
    assert_eq!(kind(session.now().await), FaultKind::Closed);
    let (again, _told) = mpsc::unbounded_channel();
    assert_eq!(
        kind(session.follow(Arc::new(Screen(again)))),
        FaultKind::Closed
    );
    session.shutdown().await;
    session.resume();
    // Its files are free, so the app can open it again.
    open(&folder).await.shutdown().await;
    television.off();
}

/// The first start of an app that replaces the web-based remote, in the folder that it left. The web-based
/// one was ended in the middle of its work, so the newest changes are still in SQLite's own log files.
#[tokio::test]
async fn a_first_start_over_the_web_based_remotes_data() {
    let television = Television::on(TestMachine::with_catalog(25)).await;
    let before = Scratch::new("native-before-update");
    let web = Session::open_with(
        SessionConfig {
            machine: Some(television.url()),
            ..config(&before)
        },
        Arc::new(NoLocator),
    )
    .await
    .expect("opens");
    let told = Told::follow(&web);
    told.find("the copy", |update| match update {
        Update::Copying {
            progress: CopyProgress::Done { .. },
        } => Some(()),
        _ => None,
    })
    .await;
    web.file_in_new_folder("Rock".to_owned(), 1001)
        .await
        .expect("files");

    let after = Scratch::new("native-after-update");
    for name in [
        "catalog.sqlite",
        "catalog.sqlite-wal",
        "favorites.sqlite",
        "favorites.sqlite-wal",
        "last-machine.json",
    ] {
        std::fs::copy(before.path().join(name), after.path().join(name)).expect(name);
    }
    let held = std::fs::metadata(after.path().join("favorites.sqlite-wal")).expect("a log");
    assert!(held.len() > 0, "the favorite is not in the database yet");
    web.shutdown().await;
    television.off();

    assert!(web_remote_waits(config(&after).data_folder));
    let cookie = |name: &str, value: &str| WebCookie {
        name: name.to_owned(),
        value: value.to_owned(),
        ends: None,
    };
    let old = WebRemote {
        cookies: vec![
            cookie("km_singer", "Lu%C3%ADsa"),
            cookie("km_locale", "pt-BR"),
            cookie("km_extra", "1"),
        ],
        // A machine that answered is in the folder, and this one never did.
        machine: Some("127.0.0.1:9".to_owned()),
    };
    let taking_over = SessionConfig {
        web_remote: Some(old),
        ..config(&after)
    };
    let session = Session::open_with(taking_over, Arc::new(NoLocator))
        .await
        .expect("opens");
    assert!(session.has_songs().await.expect("asks"), "straight to them");
    assert_eq!(songs(&session).await.len(), 25);
    let filed: Vec<_> = folders(&session)
        .await
        .into_iter()
        .map(|folder| folder.name)
        .collect();
    assert!(filed.contains(&"Rock".to_owned()), "{filed:?}");
    assert_eq!(
        session.singers().await.expect("singers").singing_as,
        "Luísa"
    );
    assert_eq!(session.words().language(), "pt-BR");
    assert!(session.extra_actions());
    assert_eq!(session.connection().address, web.connection().address);
    assert!(!web_remote_waits(config(&after).data_folder), "only once");
    // The machine is off, and the screens still hear who sings here.
    let told = Told::follow(&session);
    told.find("the name without a machine", |update| match update {
        Update::Singers { singers } if singers.singing_as == "Luísa" => Some(()),
        _ => None,
    })
    .await;
    session.shutdown().await;
}

/// A folder that cannot be made is a sentence and not a crash.
#[tokio::test]
async fn a_folder_that_cannot_be_used() {
    let folder = Scratch::new("native-folder");
    let file = folder.write("a-file", b"");
    let opened = Session::open_with(
        SessionConfig {
            data_folder: file.to_string_lossy().into_owned(),
            ..config(&folder)
        },
        Arc::new(NoLocator),
    )
    .await;
    assert_eq!(kind(opened.map(|_| ())), FaultKind::Broken);
}

async fn folders(session: &Session) -> Vec<FolderRow> {
    let request = BrowseRequest {
        mode: BrowseMode::Favorites,
        ..BrowseRequest::default()
    };
    match session.browse(request).await.expect("browses").rows {
        Rows::Folders { folders } => folders,
        other => panic!("folders, and not {other:?}"),
    }
}

/// Songs filed on one phone reach another as a code and as a file, with no machine for either.
#[tokio::test]
async fn favorites_travel_as_a_code_and_as_a_file() {
    let mine = Scratch::new("native-favorites");
    let theirs = Scratch::new("native-favorites-other");
    let session = open(&mine).await;

    let filed = session
        .file_in_new_folder("Rock".to_owned(), 1001)
        .await
        .expect("files");
    assert!(filed.done && filed.picker.starred, "{filed:?}");
    let nameless = session
        .file_in_new_folder("  ".to_owned(), 1002)
        .await
        .expect("answers");
    assert!(!nameless.done && !nameless.picker.starred);

    let rock = folders(&session)
        .await
        .into_iter()
        .find(|folder| folder.name == "Rock")
        .expect("the folder");
    let toggled = session.toggle_favorite(rock.id, 1002).await.expect("files");
    assert!(toggled.done && toggled.picker.starred);

    let held = toggled.picker.folders.iter().find(|row| row.id == rock.id);
    assert_eq!(held.expect("the folder").songs, 2);

    let FolderCode::Ready {
        code,
        picture,
        count,
    } = session.folder_code(rock.id).await.expect("a code")
    else {
        panic!("a folder of two songs has a code");
    };
    assert_eq!(count, "2 songs");
    let picture = picture.expect("a picture");
    assert_eq!(picture.modules.len() as i32, picture.side * picture.side);
    assert!(picture.modules.iter().all(|module| *module <= 1));
    let backup = session.write_backup().await.expect("a file");
    assert!(session.backup_contents().await.expect("contents").any);

    let other = open(&theirs).await;
    let made = other.make_folder("Party".to_owned()).await.expect("makes");
    assert!(made.done);
    let party = folders(&other)
        .await
        .into_iter()
        .find(|folder| folder.name == "Party")
        .expect("the folder");
    let reading = other.read_code(party.id, code.clone()).await;
    assert!(
        matches!(
            reading.expect("reads"),
            CodeReading::Folder { name: Some(name), mismatch: Some(_), .. } if name == "Rock"
        ),
        "the other name is told"
    );
    let merged = other.merge_code(party.id, code).await.expect("merges");
    assert!(matches!(merged, MergeAnswer::Merged { .. }));
    let holds = |picker: km_remote_native::FolderPicker, name: &str| {
        picker
            .folders
            .iter()
            .any(|folder| folder.name == name && folder.holds)
    };
    assert!(holds(
        other.folders_for(1002).await.expect("picks"),
        "Party"
    ));
    let restored = other.restore_backup(backup.text).await.expect("restores");
    assert!(matches!(restored, RestoreAnswer::Restored { .. }));
    assert!(holds(other.folders_for(1001).await.expect("picks"), "Rock"));

    let nonsense = other.read_code(party.id, "12".to_owned()).await;
    assert!(matches!(
        nonsense.expect("reads"),
        CodeReading::Refused { .. }
    ));
    assert_eq!(kind(other.folder_code(-1).await), FaultKind::NotFound);

    let question = session.remove_favorite_question("Song 1001".to_owned());
    assert!(question.contains("Song 1001"));
    let removed = session.remove_favorite(rock.id, 1001).await;
    assert!(removed.expect("answers").done);
    let renamed = session.rename_folder(rock.id, "Metal".to_owned()).await;
    assert!(renamed.expect("answers").done);
    assert!(session.delete_folder(rock.id).await.expect("answers").done);
    assert!(folders(&session).await.iter().all(|row| row.id != rock.id));
}

/// A code raises what this phone may do, and an empty one takes it back.
#[tokio::test]
async fn an_access_code_opens_more_of_the_app() {
    let folder = Scratch::new("native-code");
    let settings = ApiConfig::default()
        .with_password("an-admin-password")
        .and_then(|settings| settings.with_codes("a-queue-code", "a-control-code"))
        .expect("hashes")
        .with_room_access(Access::View);
    let television = Television::on_with(
        std::net::SocketAddr::from(([127, 0, 0, 1], 0)),
        TestMachine::with_catalog(25).shared(),
        settings,
    )
    .await;
    let session = open(&folder).await;
    let told = Told::follow(&session);
    session.connect(television.url()).await.expect("connects");
    let level = |wanted: AccessLevel| {
        move |update| match update {
            Update::Access { access } if access.level == wanted => Some(access),
            _ => None,
        }
    };
    let access = told.find("the room", level(AccessLevel::View)).await;
    assert!(access.takes_a_code && !access.offers.transport);

    let wrong = session.enter_code("wrong".to_owned()).await.expect("tries");
    assert_eq!(wrong.access.level, AccessLevel::View);
    assert_eq!(wrong.refused.expect("a reason").tone, Tone::Bad);

    let right = session.enter_code("a-control-code".to_owned()).await;
    let right = right.expect("tries");
    assert_eq!(right.refused, None);
    assert_eq!(right.access.level, AccessLevel::Control);
    let access = told.find("the code's", level(AccessLevel::Control)).await;
    assert!(access.offers.transport && access.offers.interrupt);
    assert!(!access.label.contains("above"), "{}", access.label);

    // An empty code takes it back, and the machine then refuses a command as well.
    let none = session.enter_code(String::new()).await.expect("forgets");
    assert_eq!(none.access.level, AccessLevel::View);
    let refused = session.control(Control::Play).await.expect("answers");
    assert!(refused.said.is_some(), "{refused:?}");
    let right = session.enter_code("a-control-code".to_owned()).await;
    assert_eq!(right.expect("tries").refused, None);

    // It lasts beyond the app, for a command too, and not beyond an empty code.
    session.shutdown().await;
    let session = open(&folder).await;
    let told = Told::follow(&session);
    told.online(true).await;
    told.find("the code again", level(AccessLevel::Control))
        .await;
    let louder = session.control(Control::Volume { percent: 40 }).await;
    let louder = louder.expect("answers");
    assert_eq!(louder.said, None);
    let none = session.enter_code(String::new()).await.expect("forgets");
    assert_eq!(none.access.level, AccessLevel::View);
    session.shutdown().await;
    television.off();
}

/// While the machine is away, the level that it told last decides which buttons are drawn.
#[tokio::test]
async fn the_level_is_remembered_while_the_machine_is_away() {
    let folder = Scratch::new("native-remembered");
    let room = |room| {
        ApiConfig::default()
            .with_password("an-admin-password")
            .and_then(|settings| settings.with_codes("a-queue-code", "a-control-code"))
            .expect("hashes")
            .with_room_access(room)
    };
    let nowhere = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
    let television = Television::on_with(
        nowhere,
        TestMachine::with_catalog(25).shared(),
        room(Access::View),
    )
    .await;
    let session = open(&folder).await;
    let first = session.access().await.expect("answers");
    assert!(first.remembered && first.offers.ask_for_songs);
    assert_eq!(
        first.level,
        AccessLevel::Request,
        "nobody said anything yet"
    );

    let told = Told::follow(&session);
    let level = |wanted: AccessLevel, remembered: bool| {
        move |update| match update {
            Update::Access { access } if access.level == wanted => {
                (access.remembered == remembered).then_some(access)
            }
            _ => None,
        }
    };
    told.find("the first start", level(AccessLevel::Request, true))
        .await;
    session.connect(television.url()).await.expect("connects");
    let view = told.find("the room", level(AccessLevel::View, false)).await;
    assert!(!view.offers.ask_for_songs, "this is an answer");
    let right = session.enter_code("a-control-code".to_owned()).await;
    assert!(!right.expect("tries").access.remembered);
    told.find("the code's", level(AccessLevel::Control, false))
        .await;

    television.off();
    told.online(false).await;
    let away = told
        .find("the level again", level(AccessLevel::Control, true))
        .await;
    assert!(away.offers.interrupt && !away.takes_a_code);
    assert_eq!(away.room, AccessLevel::View);
    session.shutdown().await;

    // It lasts beyond the app, for this machine alone.
    let session = open(&folder).await;
    let still = session.access().await.expect("answers");
    assert!(still.remembered);
    assert_eq!(still.level, AccessLevel::Control);
    let nobody = session.connect("127.0.0.1:1".to_owned()).await;
    assert!(!nobody.expect("an answer").card.connection.online);
    let other = session.access().await.expect("answers");
    assert_eq!(other.level, AccessLevel::Request);
    session.shutdown().await;
}

/// What the machine's owner does on the page of settings, with the answer's body.
async fn owner(machine: &str, request: &str, token: &str, body: &str) -> String {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let host = machine.trim_start_matches("http://");
    let mut line = tokio::net::TcpStream::connect(host)
        .await
        .expect("connects");
    let request = format!(
        "{request} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nAuthorization: Bearer {token}\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    line.write_all(request.as_bytes()).await.expect("asks");
    let mut answer = String::new();
    line.read_to_string(&mut answer).await.expect("answers");
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    answer
}

/// Nothing announces another level, so a screen that opens asks.
#[tokio::test]
async fn a_screen_that_opens_hears_of_another_access_level() {
    let folder = Scratch::new("native-level");
    let settings = ApiConfig::default()
        .with_password("an-admin-password")
        .expect("hashes")
        .with_room_access(Access::Control);
    let television = Television::on_with(
        std::net::SocketAddr::from(([127, 0, 0, 1], 0)),
        TestMachine::with_catalog(25).shared(),
        settings,
    )
    .await;
    let session = open(&folder).await;
    let told = Told::follow(&session);
    session.connect(television.url()).await.expect("connects");
    let level = |wanted: AccessLevel| {
        move |update| match update {
            Update::Access { access } if access.level == wanted => Some(()),
            _ => None,
        }
    };
    told.find("the room", level(AccessLevel::Control)).await;

    let answer = owner(
        &television.url(),
        "POST /api/v1/admin/login",
        "",
        r#"{"password":"an-admin-password"}"#,
    )
    .await;
    let token = answer
        .split_once(r#""token":""#)
        .and_then(|(_, rest)| rest.split_once('"'))
        .expect("a token")
        .0;
    owner(
        &television.url(),
        "PUT /api/v1/admin/access",
        token,
        r#"{"room":"request"}"#,
    )
    .await;
    session.screen_opened();
    told.find("the lower level", level(AccessLevel::Request))
        .await;
    session.shutdown().await;
    television.off();
}

/// A file that names the newest release, served once per connection on loopback. The count is how often
/// it was asked for.
async fn releases(version: &str) -> (String, Arc<std::sync::atomic::AtomicUsize>) {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt};

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a loopback port");
    let address = listener.local_addr().expect("its address");
    let manifest = format!(
        r#"{{"schema": 1, "version": "{version}", "tag": "v{version}", "prerelease": false,
            "notes": "", "url": "https://example.invalid/tag/v{version}", "assets": {{}}}}"#
    );
    let asked = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = Arc::clone(&asked);
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let mut stream = tokio::io::BufReader::new(stream);
            let mut line = String::new();
            while stream.read_line(&mut line).await.is_ok_and(|read| read > 2) {
                line.clear();
            }
            let answer = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\
                 Connection: close\r\n\r\n{manifest}",
                manifest.len()
            );
            let _ = stream.get_mut().write_all(answer.as_bytes()).await;
        }
    });
    (format!("http://{address}/update.json"), asked)
}

/// Setup offers a newer release, and the switch and a skipped version stay over a new start.
#[tokio::test]
async fn a_newer_release_is_found_skipped_and_the_switch_is_kept() {
    let folder = Scratch::new("native-updates");
    let (manifest, asked) = releases("99.0.0").await;
    let start = || Session::open_from(config(&folder), Arc::new(NoLocator), manifest.clone());
    let session = start().await.expect("opens");
    let card = session.updates().expect("this copy checks");
    assert!(card.automatic && card.newer.is_none() && card.outcome.is_none());
    assert_eq!(asked.load(std::sync::atomic::Ordering::SeqCst), 0);

    let card = session
        .check_for_updates()
        .await
        .expect("checks")
        .expect("a card");
    let newer = card.newer.expect("a newer version");
    assert_eq!(newer.version, "99.0.0");
    assert_eq!(newer.said, "Version 99.0.0 is out.");
    assert_eq!(newer.page, "https://example.invalid/tag/v99.0.0");
    assert!(card.checked_on.is_some() && card.outcome.is_none());
    assert_eq!(asked.load(std::sync::atomic::Ordering::SeqCst), 1);

    session
        .set_language(Some("pt-BR".to_owned()))
        .await
        .expect("is kept");
    let newer = session.updates().and_then(|card| card.newer);
    assert!(newer.is_some_and(|newer| newer.said != "Version 99.0.0 is out."));

    let card = session.check_daily(false).await.expect("is kept");
    assert!(card.is_some_and(|card| !card.automatic));
    let card = session
        .skip_version("99.0.0".to_owned())
        .await
        .expect("is kept");
    assert!(card.is_some_and(|card| card.newer.is_none()));
    session.shutdown().await;

    let again = start().await.expect("opens");
    let card = again.updates().expect("a card");
    assert!(!card.automatic && card.newer.is_none());
    again.shutdown().await;
}

/// No release to read is a sentence, and the newest one is another.
#[tokio::test]
async fn a_check_says_what_it_came_to() {
    let folder = Scratch::new("native-updates-said");
    let (manifest, _) = releases(env!("CARGO_PKG_VERSION")).await;
    for (manifest, outcome) in [
        (manifest, "This is the newest version"),
        (
            "http://127.0.0.1:1/update.json".to_owned(),
            "The release page could not",
        ),
    ] {
        let session = Session::open_from(config(&folder), Arc::new(NoLocator), manifest)
            .await
            .expect("opens");
        let card = session
            .check_for_updates()
            .await
            .expect("answers")
            .expect("a card");
        let said = card.outcome.expect("a sentence");
        assert!(said.starts_with(outcome), "{said}");
        session.shutdown().await;
    }
}

/// An app from a store that updates it has nothing to draw, and asks nobody, whatever is called.
#[tokio::test]
async fn a_copy_from_a_store_never_checks() {
    let folder = Scratch::new("native-updates-store");
    let (manifest, asked) = releases("99.0.0").await;
    let session = Session::open_from(
        SessionConfig {
            installer: Some("com.android.vending".to_owned()),
            ..config(&folder)
        },
        Arc::new(NoLocator),
        manifest,
    )
    .await
    .expect("opens");
    assert!(session.updates().is_none());
    assert!(
        session
            .check_for_updates()
            .await
            .expect("answers")
            .is_none()
    );
    assert!(session.check_daily(true).await.expect("answers").is_none());
    assert!(
        session
            .skip_version("99.0.0".to_owned())
            .await
            .expect("answers")
            .is_none()
    );
    assert_eq!(asked.load(std::sync::atomic::Ordering::SeqCst), 0);
    session.shutdown().await;
}

/// The Licenses page needs no session and no network.
#[test]
fn the_licenses_are_in_the_library() {
    let licenses = km_remote_native::licenses();
    assert_eq!(licenses[0].title, "KaraokeMachine (MIT)");
    assert!(licenses.len() > 100);
    assert!(licenses.iter().all(|license| !license.text.is_empty()));
}

/// Who sings on a phone is that phone's own.
#[tokio::test]
async fn a_phone_keeps_its_singers() {
    let folder = Scratch::new("native-phone");
    let television = Television::on(TestMachine::with_catalog(25)).await;
    let session = open(&folder).await;
    assert!(!session.has_songs().await.expect("answers"));
    let there = session.connect(television.url()).await.expect("connects");
    assert!(there.others.is_empty() && !there.card.can_search);
    session.copy_songs().await.expect("copies");
    assert!(session.has_songs().await.expect("answers"));

    session.add_singer("Ana".to_owned()).await.expect("adds");
    let two = session.add_singer("Bia".to_owned()).await.expect("adds");
    assert_eq!(two.singers.singing_as, "Bia");
    let ana = &two.singers.singers[0];
    let chosen = session.choose_singer(ana.id).await.expect("chooses");
    assert_eq!(chosen.singing_as, "Ana");
    let stranger = session.choose_singer(-1).await.expect("answers");
    assert_eq!(stranger.singing_as, "Ana", "nobody else is on this phone");
    session.shutdown().await;
    television.off();
}
