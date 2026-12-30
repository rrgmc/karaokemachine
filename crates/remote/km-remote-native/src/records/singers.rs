use km_remote_flows::singers;

use super::{Said, id};

/// One singer this phone holds.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PhoneSinger {
    /// Who, for [`Session::choose_singer`](crate::Session::choose_singer).
    pub id: i64,
    /// The name, or `Guest 4` for a singer who gave none.
    pub label: String,
    /// Whether this is the one singing now.
    pub current: bool,
    /// Which of the eight singer colors draws the name.
    pub color: i32,
}

/// The singers on this phone.
#[derive(Debug, Clone, Default, PartialEq, Eq, uniffi::Record)]
pub struct PhoneSingers {
    /// The singers, in the order they were added.
    pub singers: Vec<PhoneSinger>,
    /// The name in the "singing as" box.
    pub singing_as: String,
}

impl From<singers::PhoneSingers> for PhoneSingers {
    fn from(held: singers::PhoneSingers) -> Self {
        Self {
            singers: held
                .singers
                .into_iter()
                .map(|singer| PhoneSinger {
                    id: id(singer.id),
                    color: i32::from(singers::color_of(singer.id)),
                    label: singer.label,
                    current: singer.current,
                })
                .collect(),
            singing_as: held.singing_as,
        }
    }
}

/// One song that a singer of this phone asked for.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct MySong {
    /// The request, for [`Session::withdraw`](crate::Session::withdraw).
    pub id: i64,
    /// The song's title.
    pub title: String,
    /// The singer who asked. Draw it where [`MySongs::several`] says so.
    pub singer: String,
    /// Where it stands, as a sentence.
    pub state: String,
    /// Whether it can still be taken back.
    pub open: bool,
}

/// The songs this phone's singers asked for, from the asking to the singing.
#[derive(Debug, Clone, Default, PartialEq, Eq, uniffi::Record)]
pub struct MySongs {
    /// The songs, oldest first.
    pub songs: Vec<MySong>,
    /// Whether this phone holds several singers, which is when a row says whose song it is.
    pub several: bool,
    /// The singers this phone holds, which mark its own rows in the queue.
    pub singers: Vec<i64>,
}

impl From<singers::MySongs> for MySongs {
    fn from(mine: singers::MySongs) -> Self {
        Self {
            songs: mine
                .songs
                .into_iter()
                .map(|song| MySong {
                    id: id(song.id),
                    title: song.title,
                    singer: song.singer,
                    state: song.state,
                    open: song.open,
                })
                .collect(),
            several: mine.several,
            singers: mine.singers.into_iter().map(id).collect(),
        }
    }
}

/// What taking a song back answers with.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct WithdrawAnswer {
    /// The songs as they now stand.
    pub mine: MySongs,
    /// Why it did not happen.
    pub said: Option<Said>,
}

/// A song that waits for its singer's turn. Every phone sees these.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct WaitingSong {
    /// The request, for [`Session::change_request`](crate::Session::change_request).
    pub id: i64,
    /// The song's title.
    pub title: String,
    /// The singer who asked.
    pub singer: String,
    /// The singer's id.
    pub singer_id: i64,
    /// Which of the eight singer colors draws the name.
    pub singer_color: i32,
}

impl From<singers::WaitingSong> for WaitingSong {
    fn from(song: singers::WaitingSong) -> Self {
        Self {
            id: id(song.id),
            title: song.title,
            singer: song.singer,
            singer_id: id(song.singer_id),
            singer_color: i32::from(singers::color_of(song.singer_id)),
        }
    }
}

/// What naming a singer answers with.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct NamingAnswer {
    /// The singers on this phone, read after the change.
    pub singers: PhoneSingers,
    /// What to say about it.
    pub said: Said,
}
