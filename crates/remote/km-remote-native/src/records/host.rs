use km_remote_flows::host;

use super::{Said, WaitingSong, from_id, id};

/// A singer of the evening, as the host sees them.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct HostSinger {
    /// Who, for [`Session::change_singer`](crate::Session::change_singer).
    pub id: i64,
    /// The name, or `Guest 4`.
    pub label: String,
    /// Which of the eight singer colors draws the name.
    pub color: i32,
    /// Whether a phone holds this singer. The host added the others by hand.
    pub phone: bool,
    /// Whether the singer gave a name.
    pub named: bool,
    /// How many songs were sung, are queued and wait, as a sentence.
    pub counts: String,
}

/// The Host tab.
#[derive(Debug, Clone, Default, PartialEq, Eq, uniffi::Record)]
pub struct HostLists {
    /// Whether the machine kept an evening from before it was switched off, and waits for the host
    /// to go on with it or to start a new one.
    pub kept: bool,
    /// Whether the machine takes requests.
    pub accepting: bool,
    /// Everybody who sings tonight.
    pub singers: Vec<HostSinger>,
    /// The songs that wait for their singer's turn.
    pub waiting: Vec<WaitingSong>,
}

impl From<host::HostLists> for HostLists {
    fn from(lists: host::HostLists) -> Self {
        Self {
            kept: lists.kept,
            accepting: lists.accepting,
            singers: lists
                .singers
                .into_iter()
                .map(|singer| HostSinger {
                    id: id(singer.id),
                    color: i32::from(km_remote_flows::singers::color_of(singer.id)),
                    label: singer.label,
                    phone: singer.phone,
                    named: singer.named,
                    counts: singer.counts,
                })
                .collect(),
            waiting: lists.waiting.into_iter().map(Into::into).collect(),
        }
    }
}

/// What a press on the Host tab answers with.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct HostAnswer {
    /// The lists the machine really has, read after the press.
    pub lists: HostLists,
    /// Why it did not happen.
    pub said: Option<Said>,
}

impl From<host::HostAnswer> for HostAnswer {
    fn from(answer: host::HostAnswer) -> Self {
        Self {
            lists: answer.lists.into(),
            said: answer.said.map(Into::into),
        }
    }
}

/// What a host does with a request that waits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum RequestChange {
    /// Refuse it.
    Decline,
    /// Put it at the end of the queue, before its singer's turn.
    Accept,
    /// Play it next.
    AcceptNext,
}

impl From<RequestChange> for host::RequestChange {
    fn from(change: RequestChange) -> Self {
        match change {
            RequestChange::Decline => Self::Decline,
            RequestChange::Accept => Self::Accept,
            RequestChange::AcceptNext => Self::AcceptNext,
        }
    }
}

/// What a host does with a singer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SingerChange {
    /// Take the singer from its phone, so that another phone can take the name.
    Reissue,
    /// Remove the singer and their songs.
    Remove,
    /// Give the singer's songs to another one, who stays.
    Merge {
        /// The singer who stays.
        into: i64,
    },
}

impl From<SingerChange> for host::SingerChange {
    fn from(change: SingerChange) -> Self {
        match change {
            SingerChange::Reissue => Self::Reissue,
            SingerChange::Remove => Self::Remove,
            SingerChange::Merge { into } => Self::Merge {
                into: from_id(into),
            },
        }
    }
}
