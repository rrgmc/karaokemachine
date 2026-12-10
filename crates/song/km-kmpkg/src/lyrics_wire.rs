//! Serde compatibility shim for `.kmpkg` lyric timeline JSON entries.
//!
//! `.kmpkg` packages persist UltraStar and LRC timelines with `start_tick` / `end_tick` fields
//! measured in whole milliseconds, whereas [`km_song::LyricTimeline`] uses `start_us` / `end_us`
//! in `u64` microseconds. Translating at the package boundary keeps existing packages readable and
//! newly built packages compatible with older readers.

use km_song::{LyricLine, LyricTimeline, Syllable, WordEnds};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct WireSyllable {
    text: String,
    start_tick: u32,
    end_tick: u32,
}

#[derive(Serialize, Deserialize)]
struct WireLyricLine {
    start_tick: u32,
    end_tick: u32,
    page: u16,
    syllables: Vec<WireSyllable>,
    #[serde(default)]
    contact_redacted: bool,
}

#[derive(Serialize, Deserialize)]
struct WireLyricTimeline {
    lines: Vec<WireLyricLine>,
    #[serde(default)]
    word_ends: WordEnds,
    #[serde(default)]
    lines_are_marked: bool,
}

fn us_to_ms(us: u64) -> u32 {
    u32::try_from(us / 1_000).unwrap_or(u32::MAX)
}

fn ms_to_us(ms: u32) -> u64 {
    u64::from(ms) * 1_000
}

pub(crate) fn to_vec(timeline: &LyricTimeline) -> serde_json::Result<Vec<u8>> {
    let wire = WireLyricTimeline {
        lines: timeline
            .lines
            .iter()
            .map(|line| WireLyricLine {
                start_tick: us_to_ms(line.start_us),
                end_tick: us_to_ms(line.end_us),
                page: line.page,
                syllables: line
                    .syllables
                    .iter()
                    .map(|s| WireSyllable {
                        text: s.text.clone(),
                        start_tick: us_to_ms(s.start_us),
                        end_tick: us_to_ms(s.end_us),
                    })
                    .collect(),
                contact_redacted: line.contact_redacted,
            })
            .collect(),
        word_ends: timeline.word_ends,
        lines_are_marked: timeline.lines_are_marked,
    };
    serde_json::to_vec(&wire)
}

pub(crate) fn from_slice(bytes: &[u8]) -> serde_json::Result<LyricTimeline> {
    let wire: WireLyricTimeline = serde_json::from_slice(bytes)?;
    Ok(LyricTimeline {
        lines: wire
            .lines
            .into_iter()
            .map(|line| LyricLine {
                start_us: ms_to_us(line.start_tick),
                end_us: ms_to_us(line.end_tick),
                page: line.page,
                syllables: line
                    .syllables
                    .into_iter()
                    .map(|s| Syllable {
                        text: s.text,
                        start_us: ms_to_us(s.start_tick),
                        end_us: ms_to_us(s.end_tick),
                    })
                    .collect(),
                contact_redacted: line.contact_redacted,
            })
            .collect(),
        word_ends: wire.word_ends,
        lines_are_marked: wire.lines_are_marked,
    })
}
