//! Audio focus: asking Android or a Samsung television for the sound, and giving it back.
//!
//! Android's policy, codes and JNI plumbing live in [`sm_android::audiofocus`]; this module adds
//! Samsung Tizen's sound-manager mapping and adapts [`sm_android::audiofocus::Command`] to
//! [`TransportCommand`].

use km_api::machine::TransportCommand;

pub use sm_android::audiofocus::Change;

/// Samsung's sound manager constants, from `sound_manager.h`.
#[cfg_attr(
    not(feature = "tizen"),
    allow(dead_code, reason = "read by the Tizen half and by the tests below")
)]
pub mod tizen_code {
    /// `SOUND_STREAM_FOCUS_FOR_PLAYBACK`, a bit of the mask.
    pub const FOR_PLAYBACK: i32 = 0x01;
    /// `SOUND_STREAM_FOCUS_STATE_RELEASED` and `_ACQUIRED`.
    pub const RELEASED: i32 = 0;
    pub const ACQUIRED: i32 = 1;
    /// `SOUND_STREAM_FOCUS_CHANGED_BY_*`, in the header's order.
    pub const BY_MEDIA: i32 = 0;
    pub const BY_SYSTEM: i32 = 1;
    pub const BY_NOTIFICATION: i32 = 3;
    pub const BY_MEDIA_EXTERNAL_ONLY: i32 = 10;
    /// `SOUND_BEHAVIOR_NO_RESUME`, a bit of the behaviour the taker declared.
    pub const NO_RESUME: i32 = 0x01;
}

/// Reads what Samsung's sound manager hands the focus callback.
#[cfg_attr(
    not(feature = "tizen"),
    allow(dead_code, reason = "called by the Tizen half and by the tests below")
)]
pub fn from_tizen(mask: i32, state: i32, reason: i32, behavior: i32) -> Option<Change> {
    use tizen_code::*;
    if mask & FOR_PLAYBACK == 0 {
        return None;
    }
    match state {
        ACQUIRED => Some(Change::Regained),
        RELEASED => Some(match reason {
            BY_MEDIA | BY_SYSTEM | BY_MEDIA_EXTERNAL_ONLY => Change::Lost,
            BY_NOTIFICATION => Change::Ducked,
            _ if behavior & NO_RESUME != 0 => Change::Lost,
            _ => Change::LostForNow,
        }),
        _ => None,
    }
}

/// What the machine does about a focus change, and whether a song is still owed afterwards.
pub fn action(change: Change, owed: bool) -> (Option<TransportCommand>, bool) {
    let (command, now_owed) = sm_android::audiofocus::action(change, owed);
    let transport = command.map(|cmd| match cmd {
        sm_android::audiofocus::Command::Pause => TransportCommand::Pause,
        sm_android::audiofocus::Command::Play => TransportCommand::Play,
    });
    (transport, now_owed)
}

#[cfg(feature = "tizen")]
pub use crate::tizen::soundfocus::{abandon, request, take};

#[cfg(not(feature = "tizen"))]
pub use sm_android::audiofocus::{abandon, request, take};

/// Android's `OnAudioFocusChangeListener`, arriving on the main thread.
///
/// One atomic store and nothing else: runs on Android's main thread where blocking risks an ANR.
#[cfg(target_os = "android")]
#[expect(
    unsafe_code,
    reason = "exporting the C symbol the JVM looks up by name; the body stores one integer"
)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_rrgmc_karaokemachine_AudioFocus_onAudioFocusChange(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    change: i32,
) {
    sm_android::audiofocus::report(change);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Samsung's state and reason read as the four cases.
    #[test]
    fn samsung_reasons_are_the_four_cases() {
        use tizen_code::*;
        let released = |reason, behavior| from_tizen(FOR_PLAYBACK, RELEASED, reason, behavior);
        assert_eq!(released(BY_MEDIA, 0), Some(Change::Lost));
        assert_eq!(released(BY_SYSTEM, 0), Some(Change::Lost));
        assert_eq!(released(BY_MEDIA_EXTERNAL_ONLY, 0), Some(Change::Lost));
        assert_eq!(released(BY_NOTIFICATION, 0), Some(Change::Ducked));
        for reason in [2, 6, 9, 42] {
            assert_eq!(released(reason, 0), Some(Change::LostForNow), "{reason}");
            assert_eq!(released(reason, NO_RESUME), Some(Change::Lost), "{reason}");
        }
        assert_eq!(
            from_tizen(FOR_PLAYBACK | 0x02, ACQUIRED, BY_CALL_UNUSED, 0),
            Some(Change::Regained)
        );
        assert_eq!(
            from_tizen(0x02, RELEASED, BY_MEDIA, 0),
            None,
            "recording only"
        );
        assert_eq!(
            from_tizen(FOR_PLAYBACK, 7, BY_MEDIA, 0),
            None,
            "no such state"
        );
    }

    const BY_CALL_UNUSED: i32 = 9;

    #[test]
    fn action_maps_commands_to_transport_commands() {
        let (cmd, owed) = action(Change::LostForNow, false);
        assert_eq!(cmd, Some(TransportCommand::Pause));
        assert!(owed);
        let (cmd, owed) = action(Change::Regained, owed);
        assert_eq!(cmd, Some(TransportCommand::Play));
        assert!(!owed);
    }
}
