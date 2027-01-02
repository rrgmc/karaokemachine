//! What crosses to Swift and Kotlin.
//!
//! Each record holds what a screen draws, already formatted and in the session's language. They are
//! types of their own, and not the ones in `km-remote-flows`, so that the crate the web pages use
//! knows nothing about bindings.
//!
//! **Every number is signed.** Kotlin's unsigned types and Swift's `UInt32` do not mix with the
//! numbers that the two platforms' own lists and layouts use. A count or a place is 32 bits wide,
//! and an id is 64.

mod access;
mod browse;
mod favorites;
mod host;
mod machine;
mod player;
mod queue;
mod said;
mod singers;
mod updates;

pub use access::{AccessLevel, AccessState, CodeAnswer, Offers};
pub use browse::{
    ArtistRow, Browse, BrowseMode, BrowseRequest, FolderRow, LanguageChoice, ListPlace, Rows,
    SongRow, TagChoice,
};
pub use favorites::{
    BackupContents, BackupFile, CodePicture, CodeReading, FilingAnswer, FolderAnswer, FolderChoice,
    FolderCode, FolderPicker, MergeAnswer, RestoreAnswer,
};
pub use host::{HostAnswer, HostLists, HostSinger, RequestChange, SingerChange};
pub use machine::{Connection, CopyProgress, FoundMachine, MachineAnswer, MachineCard};
pub use player::{Control, ControlAnswer, NowCard, Playing, Position};
pub use queue::{QueueAnswer, QueueMove, QueueRow, SongAction, SongAnswer, SongMark};
pub use said::{Said, Tone};
pub use singers::{
    MySong, MySongs, NamingAnswer, PhoneSinger, PhoneSingers, WaitingSong, WithdrawAnswer,
};
pub use updates::{NewerVersion, UpdatesCard};

/// A count or a place, as the apps read it.
pub(crate) fn count(count: usize) -> i32 {
    i32::try_from(count).unwrap_or(i32::MAX)
}

/// A count or a place that an app sent. A negative one is none.
pub(crate) fn from_count(count: i32) -> usize {
    usize::try_from(count).unwrap_or(0)
}

/// An id of the machine's, as the apps read it. The machine counts them from zero.
pub(crate) fn id(id: u64) -> i64 {
    i64::try_from(id).unwrap_or(i64::MAX)
}

/// An id that an app sent. A negative one names nothing, and the machine then says so.
pub(crate) fn from_id(id: i64) -> u64 {
    u64::try_from(id).unwrap_or(u64::MAX)
}

/// A length in milliseconds.
pub(crate) fn millis(millis: u32) -> i32 {
    i32::try_from(millis).unwrap_or(i32::MAX)
}
