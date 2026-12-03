//! Which channels are drum parts, and the SysEx that moves them.
//!
//! **General MIDI has one drum channel, 10, and Roland GS lets a file have others.** GS's "Use for
//! Rhythm Part" SysEx (`F0 41 dev 42 12 40 1x 15 vv sum F7`) makes part `x` a drum part when `vv`
//! is 1 or 2 (drum map 1 or 2) and a melodic one when it is 0, and a GS Reset or a GM System On puts
//! the parts back as General MIDI has them. A file that moves its drums off channel 10 and is
//! played as if it had not sounds its kit as a melodic instrument: a piano note for every hit.
//!
//! [`crate::Song`] carries the SysEx as [`EventKind::DrumPart`] events, and only the ones that
//! change something: a reset expands into one event for each channel it moves, and a file naming
//! channel 10 drums again leaves nothing behind. So a song with no such event is a General MIDI
//! song, and everything downstream can ask [`crate::Song::drum_channels`] rather than reading the
//! SysEx itself.

use crate::{EventKind, TimedEvent};

/// The General MIDI percussion channel (channel 10, zero-based 9).
pub const DRUM_CHANNEL: u8 = 9;

/// The drum parts General MIDI starts with, one bit per channel: [`DRUM_CHANNEL`] alone.
pub const GM_DRUM_CHANNELS: u16 = 1 << DRUM_CHANNEL;

/// Whether `channel` has its bit in `drums`, a mask such as [`crate::Song::drum_channels`].
pub fn is_drums(drums: u16, channel: u8) -> bool {
    channel < 16 && drums & (1 << channel) != 0
}

/// Roland's manufacturer ID, the byte after a SysEx's `F0`.
const ROLAND: u8 = 0x41;

/// What a SysEx does to the drum parts ([`drum_part_change`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrumPartChange {
    /// GS "Use for Rhythm Part": a channel becomes a drum part, or a melodic one.
    Part {
        /// The channel, 0–15.
        channel: u8,
        /// Whether it is now a drum part (drum map 1 or 2) rather than a melodic one.
        drums: bool,
    },
    /// GS Reset, GM System On or GM2 System On: drums on [`DRUM_CHANNEL`] alone.
    Reset,
}

impl DrumPartChange {
    /// `drums`, a mask such as [`crate::Song::drum_channels`], after this change.
    pub fn apply(self, drums: u16) -> u16 {
        match self {
            Self::Part { channel, drums: on } => {
                let bit = 1 << (channel & 0x0F);
                if on { drums | bit } else { drums & !bit }
            }
            Self::Reset => GM_DRUM_CHANNELS,
        }
    }
}

/// What a SysEx, from its `F0` or from the byte after it (as `midly` gives a file's), does to the
/// drum parts, if anything. Any device ID, and the checksum is not checked: a file whose checksum
/// is wrong was still written to say this, and a module that refused it is the exception.
pub fn drum_part_change(sysex: &[u8]) -> Option<DrumPartChange> {
    let data = sysex.strip_prefix(&[0xF0]).unwrap_or(sysex);
    match *data {
        // GS DT1 to address 40 1x 15: part x's rhythm mode.
        [ROLAND, _, 0x42, 0x12, 0x40, part, 0x15, map, ..] if part & 0xF0 == 0x10 => {
            Some(DrumPartChange::Part {
                channel: gs_part_channel(part & 0x0F),
                drums: map != 0,
            })
        }
        // GS Reset: 40 00 7F 00.
        [ROLAND, _, 0x42, 0x12, 0x40, 0x00, 0x7F, 0x00, ..] => Some(DrumPartChange::Reset),
        // GM System On (09 01) and GM2 System On (09 03), universal non-real-time.
        [0x7E, _, 0x09, 0x01 | 0x03, ..] => Some(DrumPartChange::Reset),
        _ => None,
    }
}

/// The zero-based channel of zero-based GS part block `part`: the block GS numbers 0 is part 10,
/// channel 10; blocks 1 to 9 are channels 1 to 9; blocks 10 to 15 are channels 11 to 16.
fn gs_part_channel(part: u8) -> u8 {
    match part {
        0 => DRUM_CHANNEL,
        1..=9 => part - 1,
        _ => part,
    }
}

/// The [`EventKind::DrumPart`] events a change is written as before [`keep_changes`] has seen it:
/// a part's one, and a reset's sixteen, one for each channel as General MIDI has it.
pub(crate) fn events_of(change: DrumPartChange) -> impl Iterator<Item = EventKind> {
    let (first, last) = match change {
        DrumPartChange::Part { channel, .. } => (channel & 0x0F, channel & 0x0F),
        DrumPartChange::Reset => (0, 15),
    };
    // Every channel's state after the change, wherever it started: only the ones named are read.
    let next = change.apply(GM_DRUM_CHANNELS);
    (first..=last).map(move |channel| EventKind::DrumPart {
        channel,
        drums: is_drums(next, channel),
    })
}

/// Drops the [`EventKind::DrumPart`] events that change nothing, in an event list already in tick
/// order. Two tracks can each set the same part, and only the first of them moves it.
pub(crate) fn keep_changes(events: &mut Vec<TimedEvent>) {
    let mut drums = GM_DRUM_CHANNELS;
    events.retain(|event| {
        let EventKind::DrumPart { channel, drums: on } = event.kind else {
            return true;
        };
        let was = is_drums(drums, channel);
        drums = DrumPartChange::Part { channel, drums: on }.apply(drums);
        was != on
    });
}

/// [`crate::Song::drum_channels`] of `events`.
///
/// A channel that changes during the song is what it is for most of its notes, and with none, what
/// it is at the end.
pub(crate) fn drum_channels(events: &[TimedEvent]) -> u16 {
    let mut now = GM_DRUM_CHANNELS;
    let mut any = false;
    // Note-ons per channel while it is drums, and while it is not.
    let mut counts = [(0u32, 0u32); 16];
    for event in events {
        match event.kind {
            EventKind::DrumPart { channel, drums } => {
                any = true;
                now = DrumPartChange::Part { channel, drums }.apply(now);
            }
            EventKind::NoteOn { channel, .. } if channel < 16 => {
                let slot = &mut counts[usize::from(channel)];
                if is_drums(now, channel) {
                    slot.0 += 1;
                } else {
                    slot.1 += 1;
                }
            }
            _ => {}
        }
    }
    if !any {
        return GM_DRUM_CHANNELS;
    }
    (0..16u8).fold(0, |mask, channel| {
        let (as_drums, as_melodic) = counts[usize::from(channel)];
        let drums = if as_drums + as_melodic == 0 {
            is_drums(now, channel)
        } else {
            as_drums > as_melodic
        };
        if drums { mask | 1 << channel } else { mask }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_rhythm_part_message_for_each_part_block() {
        // Block 0 is part 10, channel 10; block 2 is channel 2; block 0x1B is channel 12.
        let at = |block: u8, map: u8| {
            [
                0x41,
                0x10,
                0x42,
                0x12,
                0x40,
                0x10 | block,
                0x15,
                map,
                0x00,
                0xF7,
            ]
        };
        assert_eq!(
            drum_part_change(&at(0x0, 0)),
            Some(DrumPartChange::Part {
                channel: 9,
                drums: false
            })
        );
        assert_eq!(
            drum_part_change(&at(0x2, 1)),
            Some(DrumPartChange::Part {
                channel: 1,
                drums: true
            })
        );
        assert_eq!(
            drum_part_change(&at(0xB, 2)),
            Some(DrumPartChange::Part {
                channel: 11,
                drums: true
            })
        );
    }

    #[test]
    fn reads_the_resets_with_or_without_their_f0() {
        let gs = [
            0xF0, 0x41, 0x10, 0x42, 0x12, 0x40, 0x00, 0x7F, 0x00, 0x41, 0xF7,
        ];
        assert_eq!(drum_part_change(&gs), Some(DrumPartChange::Reset));
        assert_eq!(drum_part_change(&gs[1..]), Some(DrumPartChange::Reset));
        assert_eq!(
            drum_part_change(&[0x7E, 0x7F, 0x09, 0x01, 0xF7]),
            Some(DrumPartChange::Reset)
        );
        assert_eq!(
            drum_part_change(&[0x7E, 0x7F, 0x09, 0x03, 0xF7]),
            Some(DrumPartChange::Reset)
        );
        // GM System Off, and a GS message to some other parameter.
        assert_eq!(drum_part_change(&[0x7E, 0x7F, 0x09, 0x02, 0xF7]), None);
        assert_eq!(
            drum_part_change(&[0x41, 0x10, 0x42, 0x12, 0x40, 0x11, 0x02, 0x00, 0x00, 0xF7]),
            None
        );
    }

    #[test]
    fn a_reset_survives_only_where_it_moves_a_channel() {
        let at = |tick, change| {
            events_of(change).map(move |kind| TimedEvent {
                tick,
                track: 0,
                kind,
            })
        };
        let mut events: Vec<TimedEvent> = at(0, DrumPartChange::Reset)
            .chain(at(
                10,
                DrumPartChange::Part {
                    channel: 3,
                    drums: true,
                },
            ))
            .chain(at(
                10,
                DrumPartChange::Part {
                    channel: 3,
                    drums: true,
                },
            ))
            .chain(at(20, DrumPartChange::Reset))
            .collect();
        keep_changes(&mut events);
        let kinds: Vec<_> = events.iter().map(|e| (e.tick, e.kind)).collect();
        assert_eq!(
            kinds,
            [
                (
                    10,
                    EventKind::DrumPart {
                        channel: 3,
                        drums: true
                    }
                ),
                (
                    20,
                    EventKind::DrumPart {
                        channel: 3,
                        drums: false
                    }
                ),
            ]
        );
    }
}
