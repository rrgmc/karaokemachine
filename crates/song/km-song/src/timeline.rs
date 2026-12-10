//! The lyric timeline: what to show, and when, in microseconds from the start of the song.
//!
//! Backed directly by [`sm_lyrics::timeline`]; this module re-exports the shared types and
//! provides [`LineInference`] for configuring [`BuildOptions`] with KaraokeMachine's defaults.

pub use sm_lyrics::spacing::{SYLLABLE_DIVIDER, WordEnds};
pub use sm_lyrics::timeline::{
    BuildOptions, COMFORTABLE_LINE_CHARS, LineBreak, LyricGranularity, LyricLine, LyricTimeline,
    MAX_BANNER_LINES as PREVIEW_MAX_SKIP, PREVIEW_MAX_CHARS, RUNAWAY_LINE_CHARS, RawSyllable,
    Syllable, build_timeline, preview_of, preview_of_plain_text,
};

/// Default hold duration for a final syllable when nothing follows it: half a second (one beat at
/// 120 BPM).
pub const DEFAULT_HOLD_US: u64 = 500_000;

/// Thresholds for deciding where a lyric stream's lines are when the file does not say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineInference {
    /// A silence longer than this between syllables starts a new line.
    pub max_gap_ms: u32,
    /// A line is broken once it reaches roughly this many characters.
    pub max_line_chars: usize,
    /// A line the file placed itself is re-broken once it passes this many characters.
    pub runaway_line_chars: usize,
    /// Microseconds a final syllable is held for when nothing follows it to bound the highlight.
    pub default_hold_us: u64,
}

impl Default for LineInference {
    fn default() -> Self {
        Self {
            max_gap_ms: 1_200,
            max_line_chars: COMFORTABLE_LINE_CHARS,
            runaway_line_chars: RUNAWAY_LINE_CHARS,
            default_hold_us: DEFAULT_HOLD_US,
        }
    }
}

impl LineInference {
    /// Thresholds with a custom final-syllable hold duration in microseconds.
    #[must_use]
    pub fn with_default_hold_us(default_hold_us: u64) -> Self {
        Self {
            default_hold_us: default_hold_us.max(1),
            ..Self::default()
        }
    }

    /// Converts these thresholds into [`BuildOptions`] for [`build_timeline`].
    #[must_use]
    pub fn to_build_options(self) -> BuildOptions {
        BuildOptions {
            max_gap_us: u64::from(self.max_gap_ms) * 1_000,
            max_line_chars: self.max_line_chars,
            runaway_line_chars: self.runaway_line_chars,
            max_hold_us: None,
            default_hold_us: self.default_hold_us,
            trim_banners: false,
            drop_contact_only_lines: false,
            trim_line_whitespace: false,
            split_runaway_by_gap: true,
            break_unmarked_at_word_only: false,
        }
    }
}
