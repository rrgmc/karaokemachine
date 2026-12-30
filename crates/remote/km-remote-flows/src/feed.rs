//! What a machine's events mean to somebody looking at the remote.
//!
//! A machine sends its state four times a second, and an event when something else changes. An
//! interface wants less: the player when something on it changed, the position about once a second,
//! the queue when it or a wait on it changed. [`run`] turns the first into the second. The web pages
//! render each [`Update`] into fragments, and a native app hands them to its screens, so both follow
//! the machine by the same rules.
//!
//! **An update holds what to draw, never a sentence.** One task feeds every page of a process, and
//! each viewer has a language of their own.

use std::future::Future;
use std::time::Duration;

use km_api::dto::{QueueEntryDto, RequestsDto, SingersDto};
use km_api::events::Event;
use km_queue::Wait;
use tokio::sync::broadcast::error::RecvError;
use tokio::time::Instant;

use crate::machine::{Connection, Machine};
use crate::model::{PlayerView, queue_waits};

/// How often a position is [due](Update::Position) while a song plays.
pub const POSITION_INTERVAL: Duration = Duration::from_millis(1000);

/// How often the connection is examined. No event says that a machine went away.
pub const CONNECTION_INTERVAL: Duration = Duration::from_millis(1000);

/// One thing that changed, with everything needed to draw it.
#[derive(Debug, Clone, PartialEq)]
pub enum Update {
    /// The song, a setting, or anything else about the player except how far the song is.
    Player {
        /// The player as it stands, the position included.
        view: PlayerView,
        /// Whether to draw it even when it looks the same as the last one.
        ///
        /// Set when a song started or ended, when a setting changed, and when everything is sent
        /// again. An interface that compares what it drew and skips an equal one must not skip this.
        redraw: bool,
    },
    /// How far the playing song is.
    Position {
        /// The player as it stands.
        view: PlayerView,
        /// Whether this is the one to draw. It is set once in [`POSITION_INTERVAL`] at most.
        ///
        /// The others arrive as often as the machine sends its state and the position moved. An
        /// interface that wants one position a second ignores them.
        due: bool,
    },
    /// The waiting songs changed, or the wait of one of them reads differently.
    Queue(QueueView),
    /// The machine came, went, or became another machine.
    ///
    /// Also sent with everything else after a gap in the events. **Requests and singers are not
    /// sent again then**, so an interface that shows them asks the machine for both when this
    /// arrives with the machine online.
    Connection(Connection),
    /// The requests changed.
    Requests(RequestsDto),
    /// The singers changed.
    Singers(SingersDto),
}

/// The waiting songs, and what their waits are counted from.
#[derive(Debug, Clone, PartialEq)]
pub struct QueueView {
    /// The waiting songs, as the machine last reported them.
    pub entries: Vec<QueueEntryDto>,
    /// Whether the machine is reachable, which decides whether the buttons on a row do anything.
    pub online: bool,
    /// The time left in the playing song. `None` while its length is not known.
    pub remaining_ms: Option<u32>,
}

impl QueueView {
    /// The wait each entry shows. See [`queue_waits`].
    #[must_use]
    pub fn waits(&self) -> Vec<Option<Wait>> {
        queue_waits(&self.entries, self.remaining_ms)
    }
}

/// Whoever draws the updates.
pub trait Listener: Send {
    /// Takes one update. The next one waits until this returns.
    fn hear(&mut self, update: Update) -> impl Future<Output = ()> + Send;
}

/// Tells `listener` everything, then follows the machine and tells it what changes.
///
/// Returns when the machine's event channel closes, which happens when the machine is dropped. To
/// stop earlier, drop the future.
///
/// It needs a tokio runtime with its clock on.
pub async fn run(machine: &dyn Machine, listener: &mut impl Listener) {
    let mut events = machine.subscribe();
    let mut ticker = tokio::time::interval(CONNECTION_INTERVAL);
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    let mut last_due: Option<Instant> = None;
    // The player as the last state gave it, or `None` when the next one is to be sent whatever it
    // holds.
    let mut last: Option<PlayerView> = None;
    let mut last_connection: Option<Connection> = None;
    // The queue is kept between two events, because a wait moves with the playing song and the
    // list must go out again when a figure on it changes.
    let mut queue = tell_everything(machine, listener).await;

    loop {
        tokio::select! {
            event = events.recv() => match event {
                Ok(Event::State { state }) => {
                    let connection = machine.connection();
                    let view = PlayerView {
                        state,
                        online: connection.online,
                        demo: connection.features.demo,
                    };
                    queue.remaining_ms = view.remaining_ms();
                    if !last.as_ref().is_some_and(|last| same_but_for_the_position(last, &view)) {
                        listener.hear(Update::Player { view: view.clone(), redraw: false }).await;
                    }
                    let moved = last
                        .as_ref()
                        .is_none_or(|last| last.state.position_ms != view.state.position_ms);
                    let due = last_due.is_none_or(|sent| sent.elapsed() >= POSITION_INTERVAL);
                    if due || moved {
                        listener.hear(Update::Position { view: view.clone(), due }).await;
                    }
                    if due {
                        last_due = Some(Instant::now());
                        // At the position's pace and no faster. The list holds the row buttons, so
                        // it goes out only when a wait on it reads differently.
                        if queue.waits() != queue.sent {
                            queue.tell(machine, listener).await;
                        }
                    }
                    last = Some(view);
                }
                Ok(Event::QueueChanged { queue: changed }) => {
                    queue.replace(changed.entries);
                    queue.tell(machine, listener).await;
                }
                Ok(Event::RequestsChanged { requests }) => {
                    listener.hear(Update::Requests(requests)).await;
                }
                Ok(Event::SingersChanged { singers }) => {
                    listener.hear(Update::Singers(singers)).await;
                }
                Ok(Event::SongStarted { .. })
                | Ok(Event::SongEnded { .. })
                | Ok(Event::SettingsChanged { .. }) => {
                    last = None;
                    tell_player(machine, listener).await;
                }
                // The stream admitted it dropped events. Re-fetch rather than carry on: a queue that
                // is believed current and is not shows the wrong person as next.
                Ok(Event::Desync { skipped }) => {
                    tracing::debug!(skipped, "resynchronizing after a gap in the event stream");
                    last = None;
                    queue = tell_everything(machine, listener).await;
                }
                Ok(_) => {}
                Err(RecvError::Lagged(skipped)) => {
                    tracing::debug!(skipped, "the feed fell behind the machine's events");
                    last = None;
                    queue = tell_everything(machine, listener).await;
                }
                Err(RecvError::Closed) => {
                    tracing::debug!("the machine's event stream closed; the feed is stopping");
                    return;
                }
            },
            _ = ticker.tick() => {
                let connection = machine.connection();
                if last_connection.as_ref() != Some(&connection) {
                    listener.hear(Update::Connection(connection.clone())).await;
                    // Coming back after an absence means everything on every screen is stale.
                    if connection.online {
                        last = None;
                        queue = tell_everything(machine, listener).await;
                    }
                    last_connection = Some(connection);
                }
            }
        }
    }
}

/// Asks a machine that is not answering to be tried now, and not when its next attempt is due.
///
/// Call it when somebody looks at the remote again: a page opened, or an app came back to the front.
/// A phone freezes the whole process with its screen, so the wait between two attempts was measured
/// before the interruption. A machine that is answering is left alone.
pub fn resume(machine: &dyn Machine) {
    if !machine.connection().online {
        machine.wake();
    }
}

/// What the machine says it is doing, or the placeholder for one that will not answer.
///
/// A machine that cannot be reached is not a failure here: it is an idle player and a banner. The
/// offline app spends most of its life in exactly this state.
pub async fn player_view(machine: &dyn Machine) -> PlayerView {
    if !machine.answering().await {
        return PlayerView::unreachable();
    }
    let connection = machine.connection();
    match machine.state().await {
        Ok(state) => PlayerView {
            state,
            online: connection.online,
            demo: connection.features.demo,
        },
        Err(_) => PlayerView::unreachable(),
    }
}

/// The waiting songs, or none from a machine that has not answered.
pub async fn queue_entries(machine: &dyn Machine) -> Vec<QueueEntryDto> {
    if !machine.answering().await {
        return Vec::new();
    }
    machine
        .queue()
        .await
        .map(|queue| queue.entries)
        .unwrap_or_default()
}

/// Whether two states of the player differ in nothing but how far the song is.
fn same_but_for_the_position(one: &PlayerView, other: &PlayerView) -> bool {
    let mut moved = one.clone();
    moved.state.position_ms = other.state.position_ms;
    moved == *other
}

async fn tell_player(machine: &dyn Machine, listener: &mut impl Listener) -> Option<u32> {
    let view = player_view(machine).await;
    let remaining_ms = view.remaining_ms();
    listener.hear(Update::Player { view, redraw: true }).await;
    remaining_ms
}

/// Sends the player, the queue and the connection, in that order, and hands the queue back.
async fn tell_everything(machine: &dyn Machine, listener: &mut impl Listener) -> Queue {
    let remaining_ms = tell_player(machine, listener).await;
    let mut queue = Queue {
        entries: queue_entries(machine).await,
        remaining_ms,
        sent: Vec::new(),
    };
    queue.tell(machine, listener).await;
    listener
        .hear(Update::Connection(machine.connection()))
        .await;
    queue
}

/// What the feed holds of the queue between two events.
///
/// A queued song's wait has two parts, and they arrive on two events. The lengths ahead come with
/// `queue_changed`, and the time left in the playing song comes with every `state`. Holding the
/// first lets the feed state the wait again as the second moves, without asking the machine.
struct Queue {
    /// The waiting songs, as the machine last reported them.
    entries: Vec<QueueEntryDto>,
    /// The time left in the playing song, as the last state gave it. `None` while its length is not
    /// known.
    remaining_ms: Option<u32>,
    /// The waits on the list that went out last.
    sent: Vec<Option<Wait>>,
}

impl Queue {
    /// Takes the queue as the machine now reports it.
    ///
    /// **An entry that left the head has started, so the time left is its whole length.**
    /// `queue_changed` arrives before the first `state` of the new song, and the time left this
    /// holds until then belongs to the song before. An entry that somebody removed from the head
    /// reads the same way here, and the next `state` corrects it. A head of length zero has a
    /// length not known, and so has no time left to count from.
    fn replace(&mut self, entries: Vec<QueueEntryDto>) {
        let started = self
            .entries
            .first()
            .filter(|head| entries.iter().all(|entry| entry.id != head.id));
        if let Some(head) = started {
            self.remaining_ms = Some(head.duration_ms).filter(|&ms| ms > 0);
        }
        self.entries = entries;
    }

    /// The wait each entry shows now.
    fn waits(&self) -> Vec<Option<Wait>> {
        queue_waits(&self.entries, self.remaining_ms)
    }

    /// Sends the queue, and remembers the waits that went out.
    async fn tell(&mut self, machine: &dyn Machine, listener: &mut impl Listener) {
        self.sent = self.waits();
        listener
            .hear(Update::Queue(QueueView {
                entries: self.entries.clone(),
                online: machine.connection().online,
                remaining_ms: self.remaining_ms,
            }))
            .await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use km_songcode::SongCode;

    fn entry(id: u64, duration_ms: u32, ahead_ms: u32) -> QueueEntryDto {
        QueueEntryDto {
            id,
            position: 0,
            number: SongCode::new(1001),
            title: "Song".to_owned(),
            artist: None,
            singer: None,
            duration_ms,
            seat: None,
            ahead_ms: Some(ahead_ms.into()),
        }
    }

    /// The list goes out again when a wait on it reads differently, and only then.
    ///
    /// The feed asks this once a second. An answer of *changed* every second would replace the row
    /// buttons under a finger, and an answer of *never* would leave every wait standing still.
    #[test]
    fn the_queue_is_sent_again_only_when_a_wait_changes() {
        let mut queue = Queue {
            entries: vec![entry(1, 180_000, 0), entry(2, 180_000, 200_000)],
            remaining_ms: Some(155_000),
            sent: Vec::new(),
        };
        queue.sent = queue.waits();
        assert_eq!(
            queue.sent,
            vec![Some(Wait::Minutes(3)), Some(Wait::Minutes(6))]
        );

        // A second later every wait reads the same.
        queue.remaining_ms = Some(154_000);
        assert_eq!(queue.waits(), queue.sent);

        // The first row crosses from three minutes to two, and the second stays at six.
        queue.remaining_ms = Some(149_000);
        assert_eq!(
            queue.waits(),
            vec![Some(Wait::Minutes(2)), Some(Wait::Minutes(6))]
        );
        assert_ne!(queue.waits(), queue.sent);
    }

    /// A song that starts takes the time left with it.
    ///
    /// `queue_changed` reaches the feed before the new song's first `state`. The waits it sends
    /// then must count the new song's whole length, and not what was left of the song before.
    #[test]
    fn a_song_leaving_the_head_of_the_queue_resets_the_time_left() {
        let mut queue = Queue {
            entries: vec![entry(1, 265_000, 0), entry(2, 298_000, 265_000)],
            // The song before has three seconds left.
            remaining_ms: Some(3_000),
            sent: Vec::new(),
        };

        // The first entry starts, and the second is the whole queue.
        queue.replace(vec![entry(2, 298_000, 0)]);
        assert_eq!(queue.remaining_ms, Some(265_000));
        assert_eq!(queue.waits(), vec![Some(Wait::Minutes(4))]);

        // A song added at the end leaves the time left alone.
        queue.remaining_ms = Some(200_000);
        queue.replace(vec![entry(2, 298_000, 0), entry(3, 180_000, 298_000)]);
        assert_eq!(queue.remaining_ms, Some(200_000));
    }

    /// A song of unknown length that starts leaves every wait unstated.
    ///
    /// A length of zero is a length not known. Counting from it read "under a minute" for every
    /// song in the queue, which is wrong for each of them.
    #[test]
    fn a_song_of_unknown_length_leaves_no_wait_to_state() {
        let mut queue = Queue {
            entries: vec![entry(1, 0, 0), entry(2, 180_000, 0)],
            remaining_ms: Some(3_000),
            sent: Vec::new(),
        };
        queue.replace(vec![entry(2, 180_000, 0)]);
        assert_eq!(queue.remaining_ms, None);
        assert_eq!(queue.waits(), vec![None]);
    }

    /// The position is the one thing that does not make a player worth sending again.
    #[test]
    fn only_the_position_may_move_without_a_new_player() {
        let one = PlayerView::unreachable();
        let mut other = one.clone();
        other.state.position_ms = 5_000;
        assert!(same_but_for_the_position(&one, &other));

        other.state.settings.transpose = 2;
        assert!(!same_but_for_the_position(&one, &other));

        let mut away = one.clone();
        away.online = true;
        assert!(!same_but_for_the_position(&one, &away));
    }
}
