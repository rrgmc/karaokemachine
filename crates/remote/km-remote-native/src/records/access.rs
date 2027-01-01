use km_api::Access;
use km_api::dto::AccessDto;
use km_remote_flows::access::{self, sentence_key};
use km_remote_flows::said::say;
use sm_locale::Locale;

use super::Said;

/// What a phone may do on the machine, from the least to the most.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, uniffi::Enum)]
pub enum AccessLevel {
    /// Sees everything and changes nothing.
    View,
    /// Asks for songs, as a singer.
    Request,
    /// Adds songs and adjusts the one that plays.
    Queue,
    /// Everything about the queue and the song that plays.
    Control,
    /// Runs the evening.
    Host,
    /// The machine's owner.
    Admin,
}

impl From<Access> for AccessLevel {
    fn from(access: Access) -> Self {
        match access {
            Access::View => Self::View,
            Access::Request => Self::Request,
            Access::Queue => Self::Queue,
            Access::Control => Self::Control,
            Access::Host => Self::Host,
            Access::Admin => Self::Admin,
        }
    }
}

/// Which controls a screen shows. The machine checks each step again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct Offers {
    /// Ask for a song for this phone's singer, take one back, and name a singer.
    pub ask_for_songs: bool,
    /// Add a song with no singer.
    pub add_without_a_singer: bool,
    /// The key, the tempo, the volume and the guide melody.
    pub adjust_the_song: bool,
    /// Play a song next, or now.
    pub interrupt: bool,
    /// Move or remove an entry of the queue.
    pub change_the_queue: bool,
    /// Play, pause, skip, restart, stop, and the demo song.
    pub transport: bool,
    /// The Host tab.
    pub run_the_night: bool,
}

/// What this phone may do, and what a code would add.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AccessState {
    /// This phone's level.
    pub level: AccessLevel,
    /// The level as a sentence that needs no other level beside it, for the line above the code box.
    pub label: String,
    /// The level of a phone with no code.
    pub room: AccessLevel,
    /// Which controls to show.
    pub offers: Offers,
    /// Whether some code would raise the level of the room, which is when a code box is worth
    /// drawing.
    pub takes_a_code: bool,
    /// Whether the machine is away, so that this is the last level it told and not what the phone may do
    /// now. **It only decides which controls are drawn**, gray and disabled, so that none vanishes from
    /// under a finger. A screen says no level then, and offers no code box.
    ///
    /// With nothing told yet, it is the level that asks for songs. A connection that drops for a second
    /// has this too, so an app shows the change together with its strip about the machine.
    #[uniffi(default = false)]
    pub remembered: bool,
}

impl AccessState {
    pub(crate) fn of(access: &AccessDto, locale: Locale) -> Self {
        Self {
            takes_a_code: access.queue_code || access.control_code || access.host_code,
            remembered: false,
            ..Self::remembered(access.access, access.room, locale)
        }
    }

    /// What a machine that is away said last.
    pub(crate) fn remembered(level: Access, room: Access, locale: Locale) -> Self {
        let offers = access::Offers::at(level);
        Self {
            level: level.into(),
            label: say(locale, sentence_key(level)),
            room: room.into(),
            offers: Offers {
                ask_for_songs: offers.ask_for_songs,
                add_without_a_singer: offers.add_without_a_singer,
                adjust_the_song: offers.adjust_the_song,
                interrupt: offers.interrupt,
                change_the_queue: offers.change_the_queue,
                transport: offers.transport,
                run_the_night: offers.run_the_night,
            },
            takes_a_code: false,
            remembered: true,
        }
    }
}

/// What entering an access code answers with.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CodeAnswer {
    /// What this phone may do now.
    pub access: AccessState,
    /// Why the code was not taken. `None` where it was, and where an empty one forgot the code.
    pub refused: Option<Said>,
}
