//! Per-song corrections for defects in a song file's own MIDI events.
//!
//! Thin adapter over `songmachine-lib`'s `sm-fixes` crate, converting `km_song::Song` events
//! into `sm_fixes::FixEvent`s.

use km_song::{EventKind, Song};
pub use sm_fixes::{CHANNELS, ChannelFixes, DRUM_CHANNEL, Fix, describe, force_program, resolve};
use sm_fixes::{FixEvent, FixEventKind};

fn fix_events(song: &Song) -> Vec<FixEvent> {
    song.events
        .iter()
        .filter_map(|event| {
            let (channel, kind) = match event.kind {
                EventKind::NoteOn {
                    channel, velocity, ..
                } => (channel, FixEventKind::NoteOn { velocity }),
                EventKind::Controller {
                    channel,
                    controller,
                    value,
                } => (channel, FixEventKind::Controller { controller, value }),
                EventKind::PitchBend { channel, value } => {
                    (channel, FixEventKind::PitchBend { value })
                }
                _ => return None,
            };
            Some(FixEvent {
                time: u64::from(event.tick),
                channel,
                kind,
            })
        })
        .collect()
}

/// Bank-select fix detection on a [`Song`].
pub mod ignore_bank_select {
    use km_song::Song;

    pub use sm_fixes::ignore_bank_select::describe;
    pub use sm_fixes::{CC_BANK_SELECT_LSB, CC_BANK_SELECT_MSB, FIRST_KIT_BANK};

    use crate::{Fix, fix_events};

    /// Detects non-drum channels that send a kit Bank Select MSB and play notes.
    pub fn detect(song: &Song) -> Vec<Fix> {
        sm_fixes::ignore_bank_select::detect(&fix_events(song), song.drum_channels())
    }
}

/// Channel mute fix description.
pub mod mute_channel {
    pub use sm_fixes::mute_channel::describe;
}

/// Stranded pitch-bend detection and sequencer helper on a [`Song`].
pub mod recentre_bend {
    use km_song::Song;

    pub use sm_fixes::BEND_CENTER as BEND_CENTRE;
    pub use sm_fixes::recenter_bend::{MIN_CENTS, MIN_ONSETS, describe};

    use crate::{CHANNELS, Fix, fix_events};

    /// One note start on a bend a gesture left behind.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Stranded {
        /// The channel, 0-based.
        pub channel: u8,
        /// The tick the note starts on.
        pub tick: u32,
        /// The bend it starts on, centred on [`BEND_CENTRE`].
        pub bend: u16,
        /// How far that bend moves the note, in cents, at the channel's bend range.
        pub cents: f32,
        /// The tick of the channel's last bend event.
        pub last_bend_tick: u32,
    }

    /// Whether a note starting at `note_tick` plays on a bend left behind at least one beat earlier.
    pub fn is_stranded(
        note_tick: u32,
        bend: u16,
        last_bend_tick: Option<u32>,
        ticks_per_quarter: u16,
    ) -> bool {
        sm_fixes::recenter_bend::is_stranded(
            u64::from(note_tick),
            bend,
            last_bend_tick.map(u64::from),
            u64::from(ticks_per_quarter),
        )
    }

    /// Earliest tick at which a note would start on a stranded bend.
    pub fn stranded_from(
        bend: u16,
        last_bend_tick: Option<u32>,
        ticks_per_quarter: u16,
    ) -> Option<u32> {
        sm_fixes::recenter_bend::stranded_from(
            bend,
            last_bend_tick.map(u64::from),
            u64::from(ticks_per_quarter),
        )
        .map(|t| u32::try_from(t).unwrap_or(u32::MAX))
    }

    /// How many separate note starts each channel plays on a stranded bend of at least `min_cents`.
    pub fn stranded_onsets(song: &Song, min_cents: f32) -> [usize; CHANNELS] {
        sm_fixes::recenter_bend::stranded_onsets(
            &fix_events(song),
            song.drum_channels(),
            u64::from(song.ticks_per_quarter),
            min_cents,
        )
    }

    /// Every separate note start on a stranded bend of at least `min_cents`, in song order.
    pub fn stranded(song: &Song, min_cents: f32) -> Vec<Stranded> {
        sm_fixes::recenter_bend::stranded(
            &fix_events(song),
            song.drum_channels(),
            u64::from(song.ticks_per_quarter),
            min_cents,
        )
        .into_iter()
        .map(|s| Stranded {
            channel: s.channel,
            tick: u32::try_from(s.time).unwrap_or(u32::MAX),
            bend: s.bend,
            cents: s.cents,
            last_bend_tick: u32::try_from(s.last_bend_time).unwrap_or(u32::MAX),
        })
        .collect()
    }

    /// Detects channels with at least [`MIN_ONSETS`] stranded note onsets of at least [`MIN_CENTS`].
    pub fn detect(song: &Song) -> Vec<Fix> {
        sm_fixes::recenter_bend::detect(
            &fix_events(song),
            song.drum_channels(),
            u64::from(song.ticks_per_quarter),
        )
    }
}

/// Every fix the detectors are confident about, in channel order.
pub fn detect(song: &Song) -> Vec<Fix> {
    sm_fixes::detect(
        &fix_events(song),
        song.drum_channels(),
        u64::from(song.ticks_per_quarter),
    )
}

/// The fixes a song may be given without anybody being asked.
pub fn automatic(song: &Song) -> Vec<Fix> {
    sm_fixes::automatic(&fix_events(song), song.drum_channels())
}

/// The fixes detection proposes that wait for a person to agree.
pub fn suggested(song: &Song) -> Vec<Fix> {
    sm_fixes::suggested(
        &fix_events(song),
        song.drum_channels(),
        u64::from(song.ticks_per_quarter),
    )
}

/// Every channel the song addresses with at least one note-on.
pub fn channels_used(song: &Song) -> Vec<u8> {
    sm_fixes::channels_used(&fix_events(song))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_and_suggested_split_detection_by_whether_a_fix_applies_itself() {
        use km_song::{ParseOptions, testing};

        for bytes in [
            testing::kit_bank_on_a_melodic_channel(),
            testing::bend_left_off_centre(),
        ] {
            let song = Song::parse(&bytes, &ParseOptions::default()).expect("fixture parses");
            let detected = detect(&song);
            let (applies, waits): (Vec<Fix>, Vec<Fix>) =
                detected.iter().cloned().partition(Fix::applies_itself);
            assert!(!detected.is_empty());
            assert_eq!(automatic(&song), applies);
            assert_eq!(suggested(&song), waits);
        }
    }

    #[test]
    fn a_return_shuffled_into_one_tick_that_ends_off_centre_is_suggested() {
        use km_song::{ParseOptions, testing};

        let bytes = testing::bend_return_shuffled_into_one_tick();
        let song = Song::parse(&bytes, &ParseOptions::default()).expect("fixture parses");
        assert_eq!(suggested(&song), vec![Fix::RecenterBend { channel: 4 }]);
    }
}
