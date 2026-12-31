use km_remote_flows::queue;
use km_remote_flows::singers::color_of;

use super::{Said, count, from_count, id};

/// A song that waits in the queue.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct QueueRow {
    /// The entry, for [`Session::change_queue`](crate::Session::change_queue).
    pub id: i64,
    /// Its place, counted from 1.
    pub place: i32,
    /// The song's title.
    pub title: String,
    /// Who made it famous.
    pub artist: Option<String>,
    /// Who sings it.
    pub singer: Option<String>,
    /// The singer's id, which [`MySongs::singers`](super::MySongs::singers) marks as this phone's.
    pub singer_id: Option<i64>,
    /// Which of the eight singer colors draws the name, `singer0` to `singer7`.
    pub singer_color: Option<i32>,
    /// How long until it starts, as a sentence.
    pub wait: Option<String>,
    /// Whether it can go one place earlier.
    pub can_move_up: bool,
    /// Whether it can go one place later.
    pub can_move_down: bool,
    /// Whether it can be removed.
    pub can_remove: bool,
}

impl QueueRow {
    pub(crate) fn all(view: queue::QueueList) -> Vec<Self> {
        view.rows
            .into_iter()
            .map(|row| Self {
                id: id(row.entry.id),
                place: count(row.position()),
                singer_id: row.seat().map(id),
                singer_color: row.seat().map(|seat| i32::from(color_of(seat))),
                title: row.entry.title,
                artist: row.entry.artist,
                singer: row.entry.singer,
                wait: row.wait,
                can_move_up: row.can_move_up,
                can_move_down: row.can_move_down,
                can_remove: row.can_remove,
            })
            .collect()
    }
}

/// A press on an entry of the queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum QueueMove {
    /// One place earlier.
    Up,
    /// One place later.
    Down,
    /// To this place, counted from 1 as [`QueueRow::place`] is. It is for a row that somebody drags.
    To {
        /// The place that the entry takes.
        place: i32,
    },
    /// Out of the queue.
    Remove,
}

impl From<QueueMove> for queue::QueueMove {
    fn from(change: QueueMove) -> Self {
        match change {
            QueueMove::Up => Self::Up,
            QueueMove::Down => Self::Down,
            QueueMove::To { place } => Self::To(from_count(place.saturating_sub(1))),
            QueueMove::Remove => Self::Remove,
        }
    }
}

/// What a press on the queue answers with.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct QueueAnswer {
    /// The queue the machine really has, read after the press.
    pub queue: Vec<QueueRow>,
    /// Why it did not happen.
    pub said: Option<Said>,
}

impl From<queue::QueueAnswer> for QueueAnswer {
    fn from(answer: queue::QueueAnswer) -> Self {
        Self {
            queue: QueueRow::all(answer.queue),
            said: answer.said.map(Into::into),
        }
    }
}

/// How a song is added from a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SongAction {
    /// The `+`: ask for it as this phone's singer. The machine queues it in that singer's turn.
    Ask,
    /// Add it at the end with no singer, which takes no turn.
    Plain,
    /// Add it with no singer and play it next.
    Next,
    /// Add it with no singer and play it now.
    Now,
}

impl From<SongAction> for queue::SongAction {
    fn from(action: SongAction) -> Self {
        match action {
            SongAction::Ask => Self::Ask,
            SongAction::Plain => Self::Plain,
            SongAction::Next => Self::Next,
            SongAction::Now => Self::Now,
        }
    }
}

/// Where a song that was just added stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SongMark {
    /// In the queue.
    Queued,
    /// Waiting for its singer's turn.
    Waiting,
    /// First in the queue.
    NextUp,
    /// Playing.
    Playing,
    /// Sent, and the machine never confirmed it.
    Sent,
}

/// What became of a song that somebody pressed.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum SongAnswer {
    /// It is in the queue already. Nothing was added. Ask the question, and on a yes call again
    /// with `sure`.
    AskAgain {
        /// The question.
        question: String,
    },
    /// It was added.
    Added {
        /// Where it stands.
        mark: SongMark,
        /// One or two words for the badge on the row.
        label: String,
        /// The sentence for the banner.
        said: Said,
    },
    /// It was not added.
    Refused {
        /// Why.
        said: Said,
    },
}

impl From<queue::SongOutcome> for SongAnswer {
    fn from(outcome: queue::SongOutcome) -> Self {
        match outcome {
            queue::SongOutcome::AskAgain { question } => Self::AskAgain { question },
            queue::SongOutcome::Added { mark, label, said } => Self::Added {
                mark: match mark {
                    queue::SongMark::Queued => SongMark::Queued,
                    queue::SongMark::Waiting => SongMark::Waiting,
                    queue::SongMark::NextUp => SongMark::NextUp,
                    queue::SongMark::Playing => SongMark::Playing,
                    queue::SongMark::Sent => SongMark::Sent,
                },
                label,
                said: said.into(),
            },
            queue::SongOutcome::Refused { said } => Self::Refused { said: said.into() },
        }
    }
}
