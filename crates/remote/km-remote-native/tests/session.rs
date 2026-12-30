//! An app's evening, through the calls that Swift and Kotlin make.
//!
//! The machine is `km-api`'s double on a loopback port, and nothing is looked for on the network.

use std::sync::Arc;
use std::time::Duration;

use km_api::testing::{Television, TestMachine};
use km_remote_core::find::NoLocator;
use km_remote_native::{
    AccessLevel, BrowseRequest, Control, CopyProgress, FaultKind, QueueMove, Rows, Session,
    SessionConfig, SessionError, SessionListener, SongAction, SongAnswer, SongRow, Update,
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
    assert_eq!(
        kind(session.connect("127.0.0.1:1".to_owned()).await),
        FaultKind::Offline
    );

    let television = Television::on(TestMachine::with_catalog(120)).await;
    session.connect(television.url()).await.expect("connects");
    told.find("the copy", |update| match update {
        Update::Copying {
            progress:
                CopyProgress::Done {
                    songs: 120,
                    changed: true,
                },
        } => Some(()),
        _ => None,
    })
    .await;
    told.online(true).await;
    let access = told
        .find("the access level", |update| match update {
            Update::Access { access } => Some(access),
            _ => None,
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
    assert_eq!(kind(session.copy_songs().await), FaultKind::Offline);
    let television = Television::on_at(address, machine).await;
    session.resume();
    told.online(true).await;

    // The next evening of the app begins with the same singer on the phone.
    session.close().await;
    assert_eq!(kind(session.queue().await), FaultKind::Closed);
    let again = open(&folder).await;
    let told = Told::follow(&again);
    told.online(true).await;
    assert_eq!(again.singers().await.expect("singers").singing_as, "Ana");
    again.close().await;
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
    session.close().await;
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
    session.close().await;
    let place = open(&folder).await.place().expect("a place");
    assert_eq!((place.row, place.request.count), (70, 100));
    assert_eq!(place.request.text, "love");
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
    session.close().await;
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

    session.close().await;
    let mut second = second.0.into_inner();
    while second.try_recv().is_ok() {}
    assert!(second.is_closed(), "the listener is let go");
    assert_eq!(kind(session.now().await), FaultKind::Closed);
    let (again, _told) = mpsc::unbounded_channel();
    assert_eq!(
        kind(session.follow(Arc::new(Screen(again)))),
        FaultKind::Closed
    );
    session.close().await;
    session.resume();
    // Its files are free, so the app can open it again.
    open(&folder).await.close().await;
    television.off();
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
