//! Deciding what lyrics to show, and how far the highlight has crossed them.
//!
//! Pure logic: it takes a tick and a [`LyricTimeline`] and says which lines belong on screen and
//! where the wipe has reached. No SDL, no fonts, no pixels — so the behavior that makes a karaoke
//! machine feel right is testable rather than something to squint at.
//!
//! Pixels come later: this reports *which syllable* is current and *how far through it* the
//! highlight is, and the renderer converts that to an x position using measured glyph widths. Doing
//! it the other way round -- interpolating position linearly across a line -- makes the highlight
//! drift away from the words, because syllables are not equal widths.

use km_song::{LyricGranularity, LyricLine, LyricTimeline, TempoMap};

/// Which of the two rows a line occupies.
///
/// Commercial machines do not scroll. They hold two fixed rows and alternate: while the singer is on
/// the line in row 0, the next line is already sitting in row 1 to be read ahead, and when row 0 is
/// finished it is replaced by the line after that. Alternating by line index reproduces that.
pub type Row = usize;

/// Rows the display holds.
pub const ROWS: usize = 2;

/// How far the lyric highlight may be shifted from the audio, either way, in milliseconds.
///
/// Wide enough to cover any real display latency -- realistic values are 0-60 -- and narrow enough
/// that a mistyped setting cannot put the highlight in a different part of the song. The clamp is
/// applied wherever the number is read, the way [`km_queue::MicChannel`]'s is, because a
/// hand-edited settings file can hold anything and must still boot.
pub const MAX_LYRIC_OFFSET_MS: i16 = 500;

/// How far [`shift_ticks`] moves a tick, either way, in milliseconds.
///
/// The offset's own range plus the longest output latency `km-audio` believes, because the machine
/// draws a MIDI song's words behind the engine's tick by that latency and folds it into the same
/// shift. Only a bound on the inputs before they are multiplied; the settings keep their own clamp.
pub const MAX_SHIFT_MS: i32 = 1_000;

/// A line placed on screen.
#[derive(Debug, Clone, PartialEq)]
pub struct VisibleLine {
    /// Index into the timeline's lines.
    pub index: usize,
    /// Which row it occupies.
    pub row: Row,
    /// Whether this is the line being sung now.
    pub is_current: bool,
    /// The syllable being sung, if this is the current line and singing has reached it.
    pub syllable: Option<usize>,
    /// How far through that syllable the highlight has traveled, 0.0 to 1.0.
    pub syllable_progress: f32,
    /// How strongly to draw the line, 0.0 to 1.0.
    ///
    /// Below 1 only for a line-timed song's line after its singing ends, before a long gap. See
    /// [`LyricView::hold_ticks`].
    pub opacity: f32,
    /// How far the lead-in cue has filled, 0.0 to 1.0, for a line about to start after a long gap.
    ///
    /// A line of any timed song has one. See [`LyricView::cue_ticks`].
    pub cue: Option<f32>,
    /// How far an upcoming line-timed line has brightened toward the pending color, 0.0 to 1.0.
    ///
    /// Only the line not yet current has one. See [`LyricView::brighten_ticks`].
    pub brightened: f32,
}

/// What to draw for one frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LyricFrame {
    /// Lines to draw, at most one per row.
    pub lines: Vec<VisibleLine>,
    /// The lines as they will be drawn at the next moments the rows change, soonest first: when the
    /// next line first appears, if it has not yet; when it becomes current; and when the line after
    /// it appears, if that is later still.
    ///
    /// **Nothing draws these.** They say which textures the screen is about to need, so it can
    /// build them over the frames before rather than on the frame that shows them. See
    /// `A lyric line is built before it is shown` in `docs/architecture/display.md`.
    pub ahead: Vec<VisibleLine>,
    /// Page the current line belongs to, for a page-change effect.
    pub page: u16,
    /// Whether the song has lyrics at all.
    pub has_lyrics: bool,
}

impl LyricFrame {
    /// The line occupying a row, if any.
    pub fn line_in_row(&self, row: Row) -> Option<&VisibleLine> {
        self.lines.iter().find(|line| line.row == row)
    }

    /// The line being sung.
    pub fn current(&self) -> Option<&VisibleLine> {
        self.lines.iter().find(|line| line.is_current)
    }
}

/// Turns a playback position into a frame to draw.
///
/// **A line-timed song is drawn a line at a time.** Its file says when each line starts and nothing
/// about the words inside it, so the whole line lights at its start rather than being wiped across
/// at a speed the file never gave. The hold, the fade and the brightening serve that mode only; a
/// song timed by the syllable keeps its wipe and ignores them. **The cue serves every song.** See
/// `A line-timed song lights a line at a time` in `docs/decisions/interface.md`.
#[derive(Debug, Clone, Copy)]
pub struct LyricView {
    /// How long before a line starts it appears, in microseconds.
    ///
    /// A line that appeared exactly as it began would be unreadable; a singer needs it in advance.
    pub lead_in_us: u64,
    /// How long a line-timed line counts as sung, in microseconds, when its file does not say.
    ///
    /// A line runs until the next one starts, and that includes any solo after it. A line still lit
    /// over a guitar break reads as words the singer has missed.
    pub hold_us: u64,
    /// How long a line-timed line takes to fade once its singing is over, in microseconds.
    pub fade_us: u64,
    /// How long the lead-in cue takes to fill before a line-timed line starts, in microseconds.
    pub cue_us: u64,
    /// How long the lead-in cue takes to fill before a syllable-timed line starts, in microseconds.
    pub syllable_cue_us: u64,
    /// How long a gap has to be before a line for it to cue in, in microseconds.
    ///
    /// The line-timed line before that gap fades out. Between two lines sung back to back a cue
    /// would flicker, and a line fading for a breath would read as a fault.
    pub cue_min_gap_us: u64,
    /// How long a gap has to be before a syllable-timed line for it to cue in, in microseconds.
    ///
    /// Longer than [`Self::cue_min_gap_us`], because this gap counts from the start of the last
    /// syllable sung. A held note and a breath fill a bar or two of it in an ordinary verse.
    pub syllable_cue_min_gap_us: u64,
    /// How long the upcoming line-timed line takes to brighten before it starts, in microseconds.
    ///
    /// The upcoming line is dim so the eye knows which line is live. Two lines sung back to back get
    /// no cue, so the next one brightens instead, and the singer sees it coming.
    pub brighten_us: u64,
}

/// Beats of lead-in: two bars of common time.
///
/// Generous on purpose. The whole point of the second row is reading ahead, so under normal singing
/// the next line should already be there. The threshold exists only to stop a line appearing during
/// a long instrumental break, minutes before anybody sings it.
const LEAD_IN_BEATS: u32 = 8;

/// Beats a line-timed line counts as sung when its file does not say: two bars.
const LINE_HOLD_BEATS: u32 = 8;

/// Beats a line-timed line takes to fade out.
const FADE_BEATS: u32 = 1;

/// Beats the lead-in cue takes to fill: one bar, which is how a count-in is felt.
const CUE_BEATS: u32 = 4;

/// Beats the lead-in cue takes to fill in a syllable-timed song: two bars.
const SYLLABLE_CUE_BEATS: u32 = 8;

/// Beats the upcoming line-timed line takes to brighten before it starts.
const BRIGHTEN_BEATS: u32 = 2;

/// Beats of gap before a line that earn a cue, and a fade for the line-timed line before it.
const CUE_MIN_GAP_BEATS: u32 = 6;

/// Beats between a syllable-timed line's last syllable and the next line that earn a cue: four
/// bars.
///
/// A break that long is a solo. A shorter one is a held note and a rest, and a cue on every one of
/// those is noise.
const SYLLABLE_CUE_MIN_GAP_BEATS: u32 = 16;

// A cued line has to be on screen already, or the cue fills under nothing.
const _: () = assert!(CUE_BEATS <= LEAD_IN_BEATS && SYLLABLE_CUE_BEATS <= LEAD_IN_BEATS);

impl Default for LyricView {
    fn default() -> Self {
        // At the common 120 BPM (500 ms per beat).
        Self::for_beat_us(500_000)
    }
}

impl LyricView {
    /// Thresholds scaled to a song's beat duration in microseconds.
    pub fn for_beat_us(beat_us: u64) -> Self {
        let beat = beat_us.max(1);
        Self {
            lead_in_us: beat * u64::from(LEAD_IN_BEATS),
            hold_us: beat * u64::from(LINE_HOLD_BEATS),
            fade_us: beat * u64::from(FADE_BEATS),
            cue_us: beat * u64::from(CUE_BEATS),
            syllable_cue_us: beat * u64::from(SYLLABLE_CUE_BEATS),
            cue_min_gap_us: beat * u64::from(CUE_MIN_GAP_BEATS),
            syllable_cue_min_gap_us: beat * u64::from(SYLLABLE_CUE_MIN_GAP_BEATS),
            brighten_us: beat * u64::from(BRIGHTEN_BEATS),
        }
    }

    /// Works out what to show at `now_us` microseconds from the start of the song.
    pub fn frame(&self, timeline: &LyricTimeline, now_us: u64) -> LyricFrame {
        if timeline.is_empty() {
            return LyricFrame::default();
        }

        let current_index = self.current_index(timeline, now_us);
        let lines = self.lines_at(timeline, now_us, current_index);
        let page = timeline
            .lines
            .get(current_index)
            .map_or(0, |line| line.page);

        LyricFrame {
            lines,
            ahead: self.ahead(timeline, now_us, current_index),
            page,
            has_lyrics: true,
        }
    }

    /// The lines as they will stand at the next moments the rows change.
    ///
    /// A row takes a line it did not hold only when a line appears at its lead-in or becomes
    /// current at its start, so these are the moments: the next line appearing, if it has not;
    /// the next line becoming current; and the one after it appearing, if that comes later.
    ///
    /// **The third is what a short line needs.** The line after next can only appear once the
    /// next is current, since two rows hold two lines. When its lead-in falls a frame or two after
    /// the next line's start, leaving it until the next line is current leaves no time to build
    /// it; measured on a real song, that was a whole build on the frame that showed it.
    ///
    /// Asked of [`Self::lines_at`] itself, so the cue, the brightening and the opacity are the ones
    /// that will be drawn then, not a guess at them.
    fn ahead(
        &self,
        timeline: &LyricTimeline,
        now_us: u64,
        current_index: usize,
    ) -> Vec<VisibleLine> {
        let Some(next) = timeline.lines.get(current_index + 1) else {
            return Vec::new();
        };
        let appears = |line: &LyricLine| line.start_us.saturating_sub(self.lead_in_us);
        let after = timeline
            .lines
            .get(current_index + 2)
            .map(appears)
            .filter(|&at| at > next.start_us);
        let moments = [
            Some(appears(next)).filter(|&at| at > now_us),
            Some(next.start_us),
            after,
        ];
        moments
            .into_iter()
            .flatten()
            .flat_map(|at| self.lines_at(timeline, at, self.current_index(timeline, at)))
            .collect()
    }

    /// The lines on screen at `now_us`, with `current_index` the line being sung.
    fn lines_at(
        &self,
        timeline: &LyricTimeline,
        now_us: u64,
        current_index: usize,
    ) -> Vec<VisibleLine> {
        let line_timed = timeline.granularity() == LyricGranularity::LineLevel;
        let mut lines = Vec::with_capacity(ROWS);

        for offset in 0..ROWS {
            let index = current_index + offset;
            let Some(line) = timeline.lines.get(index) else {
                break;
            };
            // A line further ahead than the lead-in is not shown yet, so the second row stays empty
            // through a long instrumental rather than showing a line minutes early.
            if offset > 0 && line.start_us > now_us.saturating_add(self.lead_in_us) {
                break;
            }
            let is_current = offset == 0;
            let (syllable, syllable_progress) = match (is_current, line_timed) {
                (false, _) => (None, 0.0),
                (true, false) => Self::progress_within(line, now_us),
                // **Lit whole at its start.** The last syllable at full progress is the whole line
                // in the sung color, which the renderer already draws.
                (true, true) if now_us >= line.start_us && !line.syllables.is_empty() => {
                    (Some(line.syllables.len() - 1), 1.0)
                }
                (true, true) => (None, 0.0),
            };
            // **Every song is cued in after a long gap.** The cue asks only when a line starts, and
            // a file timed by the syllable knows that as exactly as a line-timed one.
            let cue = self.cue(timeline, index, now_us, line_timed);
            let (opacity, brightened) = if line_timed {
                (
                    self.opacity(timeline, index, now_us),
                    if is_current {
                        0.0
                    } else {
                        self.brightened(line, now_us)
                    },
                )
            } else {
                (1.0, 0.0)
            };
            lines.push(VisibleLine {
                index,
                row: index % ROWS,
                is_current,
                syllable,
                syllable_progress,
                opacity,
                cue,
                brightened,
            });
        }
        lines
    }

    /// The microsecond a line's singing ends by.
    ///
    /// **The file's own end where it gave one**: a blank line in an LRC file, or the last line's hold.
    /// Otherwise the line ran to the next one's start, which says nothing about when the singing
    /// stopped. For a line-timed line [`Self::hold_us`] stands in for it.
    ///
    /// **A syllable-timed line ends where its last syllable starts.** That syllable runs to the next
    /// line's start too, and its own start is the last moment the file placed.
    fn sung_until(&self, timeline: &LyricTimeline, index: usize, line_timed: bool) -> u64 {
        let line = &timeline.lines[index];
        match timeline.lines.get(index + 1) {
            Some(next) if line.end_us >= next.start_us => {
                let stand_in = if line_timed {
                    line.start_us.saturating_add(self.hold_us)
                } else {
                    line.syllables
                        .last()
                        .map_or(line.start_us, |syllable| syllable.start_us)
                };
                line.end_us.min(stand_in)
            }
            _ => line.end_us,
        }
    }

    /// The silence before a line, in microseconds: from the song's start for the first line.
    fn gap_before(&self, timeline: &LyricTimeline, index: usize, line_timed: bool) -> u64 {
        let start = timeline.lines[index].start_us;
        match index.checked_sub(1) {
            Some(previous) => start.saturating_sub(self.sung_until(timeline, previous, line_timed)),
            None => start,
        }
    }

    /// How strongly a line-timed line is drawn at `now_us`.
    ///
    /// Full until its singing ends. **It fades only before a long gap**: a line followed at once by
    /// the next is replaced before a fade could be seen, and one fading over a breath looks broken.
    fn opacity(&self, timeline: &LyricTimeline, index: usize, now_us: u64) -> f32 {
        let sung_until = self.sung_until(timeline, index, true);
        let long_gap_follows = timeline
            .lines
            .get(index + 1)
            .is_none_or(|_| self.gap_before(timeline, index + 1, true) >= self.cue_min_gap_us);
        if now_us <= sung_until || !long_gap_follows {
            return 1.0;
        }
        let faded = (now_us - sung_until) as f32 / self.fade_us.max(1) as f32;
        (1.0 - faded).clamp(0.0, 1.0)
    }

    /// How far a line's lead-in cue has filled at `now_us`, if it has one.
    ///
    /// **The cue ends exactly on the line's start**, a moment every timed file knows. Only a line
    /// after a long gap has one, the song's first line included: coming back in after a break is what
    /// a singer misses.
    fn cue(
        &self,
        timeline: &LyricTimeline,
        index: usize,
        now_us: u64,
        line_timed: bool,
    ) -> Option<f32> {
        let start = timeline.lines[index].start_us;
        // **The first line's gap is the intro**, which no held note fills, so a syllable-timed
        // song's intro earns a cue as soon as it is long enough to hold the whole of one.
        let (cue_us, min_gap) = match (line_timed, index) {
            (true, _) => (self.cue_us, self.cue_min_gap_us),
            (false, 0) => (self.syllable_cue_us, self.syllable_cue_us),
            (false, _) => (self.syllable_cue_us, self.syllable_cue_min_gap_us),
        };
        let from = start.saturating_sub(cue_us);
        if now_us >= start
            || now_us < from
            || self.gap_before(timeline, index, line_timed) < min_gap
        {
            return None;
        }
        Some(((now_us - from) as f32 / cue_us.max(1) as f32).clamp(0.0, 1.0))
    }

    /// How far an upcoming line-timed line has brightened at `now_us`.
    ///
    /// **Full exactly at the line's start**, where it becomes the current line and lights. It reaches
    /// every line, back to back or after a gap, because it asks only when the line starts.
    fn brightened(&self, line: &LyricLine, now_us: u64) -> f32 {
        let from = line.start_us.saturating_sub(self.brighten_us);
        if now_us < from {
            return 0.0;
        }
        ((now_us - from) as f32 / self.brighten_us.max(1) as f32).clamp(0.0, 1.0)
    }

    /// The line the singer is on.
    ///
    /// During a gap between lines the previous line stays current, so it remains on screen fully
    /// highlighted instead of the display going blank between phrases.
    fn current_index(&self, timeline: &LyricTimeline, now_us: u64) -> usize {
        if let Some(index) = timeline.line_containing(now_us) {
            return index;
        }
        // Before the first line: hold at the start so the opening line is visible during the intro.
        if timeline.lines.first().is_some_and(|l| now_us < l.start_us) {
            return 0;
        }
        // Otherwise the last line that has started.
        timeline
            .lines
            .iter()
            .rposition(|line| line.start_us <= now_us)
            .unwrap_or(0)
    }

    /// Which syllable is being sung and how far through it, within one line.
    fn progress_within(line: &LyricLine, now_us: u64) -> (Option<usize>, f32) {
        if line.syllables.is_empty() || now_us < line.start_us {
            return (None, 0.0);
        }
        if now_us >= line.end_us {
            // Finished: the highlight sits at the end of the last syllable.
            return (Some(line.syllables.len() - 1), 1.0);
        }
        for (index, syllable) in line.syllables.iter().enumerate() {
            if now_us < syllable.start_us {
                // In a gap before this syllable; the previous one is complete and stays lit.
                return match index.checked_sub(1) {
                    Some(previous) => (Some(previous), 1.0),
                    None => (None, 0.0),
                };
            }
            if now_us < syllable.end_us {
                let span = syllable.end_us.saturating_sub(syllable.start_us);
                let progress = if span == 0 {
                    1.0
                } else {
                    (now_us - syllable.start_us) as f32 / span as f32
                };
                return (Some(index), progress.clamp(0.0, 1.0));
            }
        }
        (Some(line.syllables.len() - 1), 1.0)
    }
}

/// Shifts a song-time microsecond position by a display offset in wall-clock milliseconds.
///
/// Positive `offset_ms` moves the highlight ahead of the audio. `tempo_ratio` converts wall time
/// to song time, clamped to `0.0..=MAX_TEMPO_RATIO`.
pub fn shift_us(now_us: u64, offset_ms: i32, tempo_ratio: f32) -> u64 {
    if offset_ms == 0 {
        return now_us;
    }
    let offset_ms = offset_ms.clamp(-MAX_SHIFT_MS, MAX_SHIFT_MS);
    let tempo_ratio = tempo_ratio.clamp(0.0, km_queue::MAX_TEMPO_RATIO);
    let delta_us = (f64::from(offset_ms) * 1_000.0 * f64::from(tempo_ratio)) as i64;
    if delta_us >= 0 {
        now_us.saturating_add(delta_us as u64)
    } else {
        now_us.saturating_sub(delta_us.unsigned_abs())
    }
}

/// Shifts a playback tick by a display offset in wall-clock milliseconds.
pub fn shift_ticks(tempo_map: &TempoMap, tick: u32, offset_ms: i32, tempo_ratio: f32) -> u32 {
    if offset_ms == 0 {
        return tick;
    }
    tempo_map.us_to_tick(shift_us(tempo_map.tick_to_us(tick), offset_ms, tempo_ratio))
}

#[cfg(test)]
mod tests {
    use km_song::testing;

    use super::*;

    fn timeline(bytes: &[u8]) -> LyricTimeline {
        testing::parse(bytes).lyrics
    }

    fn view() -> LyricView {
        LyricView::default()
    }

    fn tempo_map(bytes: &[u8]) -> TempoMap {
        testing::parse(bytes).tempo_map
    }

    /// A plain 120 BPM map: one quarter note is 500 ms, so at `TPQN` 480 a tick is 1041.67 us.
    fn steady() -> TempoMap {
        tempo_map(&testing::soft_karaoke())
    }

    #[test]
    fn a_song_with_no_lyrics_produces_an_empty_frame() {
        let frame = view().frame(&timeline(&testing::instrumental()), 0);
        assert!(!frame.has_lyrics);
        assert!(frame.lines.is_empty());
        assert!(frame.current().is_none());
    }

    #[test]
    fn the_first_two_lines_are_shown_at_the_start() {
        let lyrics = timeline(&testing::soft_karaoke());
        let frame = view().frame(&lyrics, 0);
        assert_eq!(
            frame.lines.len(),
            2,
            "a singer needs the next line to read ahead"
        );
        assert_eq!(frame.lines[0].index, 0);
        assert!(frame.lines[0].is_current);
        assert_eq!(frame.lines[1].index, 1);
        assert!(!frame.lines[1].is_current);
    }

    #[test]
    fn lines_alternate_between_the_two_rows() {
        let lyrics = timeline(&testing::soft_karaoke());
        let frame = view().frame(&lyrics, 0);
        assert_eq!(frame.lines[0].row, 0);
        assert_eq!(frame.lines[1].row, 1);

        // On the second line, it holds row 1 and the line after it takes row 0 -- the alternation
        // that lets a real machine avoid scrolling.
        let second_start = lyrics.lines[1].start_us;
        let frame = view().frame(&lyrics, second_start);
        assert_eq!(frame.current().expect("a current line").row, 1);
    }

    #[test]
    fn the_current_line_follows_the_playback_position() {
        let lyrics = timeline(&testing::soft_karaoke());
        let second_start = lyrics.lines[1].start_us;

        let frame = view().frame(&lyrics, second_start);
        assert_eq!(frame.current().expect("current").index, 1);
    }

    #[test]
    fn the_highlight_advances_through_the_syllables_of_a_line() {
        let lyrics = timeline(&testing::soft_karaoke());
        let line = &lyrics.lines[0];
        assert!(line.syllables.len() > 3, "the fixture has syllable timing");

        let first = view().frame(&lyrics, line.syllables[0].start_us);
        assert_eq!(first.current().and_then(|l| l.syllable), Some(0));

        let third = view().frame(&lyrics, line.syllables[2].start_us);
        assert_eq!(third.current().and_then(|l| l.syllable), Some(2));
    }

    #[test]
    fn progress_within_a_syllable_is_proportional() {
        let lyrics = timeline(&testing::soft_karaoke());
        let syllable = &lyrics.lines[0].syllables[1];
        let span = syllable.end_us - syllable.start_us;

        let quarter = view().frame(&lyrics, syllable.start_us + span / 4);
        let progress = quarter.current().expect("current").syllable_progress;
        assert!(
            (0.15..=0.35).contains(&progress),
            "a quarter of the way in should read about 0.25, got {progress}"
        );

        let start = view().frame(&lyrics, syllable.start_us);
        assert!(start.current().expect("current").syllable_progress < 0.05);
    }

    #[test]
    fn a_finished_line_stays_fully_highlighted() {
        let lyrics = timeline(&testing::soft_karaoke());
        let line = &lyrics.lines[0];
        // One microsecond before the next line starts, the first line is done but still on screen.
        let frame = view().frame(&lyrics, line.end_us.saturating_sub(1));
        let current = frame.current().expect("current");
        assert!(current.syllable.is_some());
    }

    #[test]
    fn the_display_does_not_go_blank_in_the_gap_between_lines() {
        let lyrics = timeline(&testing::soft_karaoke());
        // Between the end of line 0 and the start of line 1.
        let gap = lyrics.lines[0].end_us + 1;
        if gap < lyrics.lines[1].start_us {
            let frame = view().frame(&lyrics, gap);
            assert!(
                frame.current().is_some(),
                "something must stay on screen during a gap"
            );
        }
    }

    #[test]
    fn a_line_far_in_the_future_is_not_shown_early() {
        let lyrics = timeline(&testing::unmarked_lyrics());
        assert_eq!(lyrics.line_count(), 2);
        // The fixture separates its two lines by two seconds, well beyond the lead-in.
        let frame = LyricView {
            lead_in_us: 10_000,
            ..view()
        }
        .frame(&lyrics, 0);
        assert_eq!(
            frame.lines.len(),
            1,
            "the second row should stay empty until the line is nearly due"
        );
    }

    #[test]
    fn a_line_just_ahead_is_shown_so_it_can_be_read() {
        let lyrics = timeline(&testing::unmarked_lyrics());
        let frame = LyricView {
            lead_in_us: 100_000_000,
            ..view()
        }
        .frame(&lyrics, 0);
        assert_eq!(
            frame.lines.len(),
            2,
            "with a long lead-in both lines appear"
        );
    }

    #[test]
    fn the_last_line_leaves_the_second_row_empty() {
        let lyrics = timeline(&testing::soft_karaoke());
        let last = lyrics.lines.last().expect("a line");
        let frame = view().frame(&lyrics, last.start_us);
        assert_eq!(frame.lines.len(), 1);
        assert_eq!(
            frame.current().expect("current").index,
            lyrics.line_count() - 1
        );
    }

    #[test]
    fn a_position_past_the_end_holds_the_final_line() {
        let lyrics = timeline(&testing::soft_karaoke());
        let frame = view().frame(&lyrics, u64::MAX / 2);
        assert_eq!(
            frame.current().expect("current").index,
            lyrics.line_count() - 1
        );
        assert_eq!(frame.current().expect("current").syllable_progress, 1.0);
    }

    #[test]
    fn the_page_number_of_the_current_line_is_reported() {
        let lyrics = timeline(&testing::soft_karaoke());
        let frame = view().frame(&lyrics, 0);
        assert_eq!(frame.page, lyrics.lines[0].page);
    }

    #[test]
    fn frames_are_monotonic_through_a_whole_song() {
        // Sweeping the whole song must never panic, never regress the current line, and never
        // report a syllable index outside its line.
        let lyrics = timeline(&testing::high_quality_song());
        let view = view();
        let mut last_index = 0usize;
        let end = lyrics.lines.last().expect("lines").end_us;

        for now_us in (0..=end).step_by(97_000) {
            let frame = view.frame(&lyrics, now_us);
            let current = frame.current().expect("always a current line");
            assert!(
                current.index >= last_index,
                "the current line went backwards at {now_us} us"
            );
            last_index = current.index;

            let line = &lyrics.lines[current.index];
            if let Some(syllable) = current.syllable {
                assert!(
                    syllable < line.syllables.len(),
                    "syllable {syllable} out of range at {now_us} us"
                );
            }
            assert!((0.0..=1.0).contains(&current.syllable_progress));
            assert!(frame.lines.len() <= ROWS);
            // No two lines may share a row.
            if frame.lines.len() == 2 {
                assert_ne!(frame.lines[0].row, frame.lines[1].row);
            }
        }
    }

    // -- the display offset ----------------------------------------------------------------------

    #[test]
    fn a_zero_offset_returns_the_tick_unchanged() {
        let map = steady();
        // Bit for bit, at every tick, and at a tempo where the round trip would not be exact. This
        // is the property the early return exists for.
        for tick in [0, 1, 479, 480, 961, 100_000] {
            assert_eq!(shift_ticks(&map, tick, 0, 1.0), tick);
            assert_eq!(shift_ticks(&map, tick, 0, 1.25), tick);
        }
    }

    /// `shift_ticks` on a steady 120 BPM map, stated as numbers so a change to the conversion has
    /// to be deliberate.
    ///
    /// 100 ms of a 500 ms quarter note is 96 of its 480 ticks.
    #[test]
    fn an_offset_moves_the_tick_by_its_song_time() {
        let map = steady();
        let tick = 4 * u32::from(testing::TPQN);
        let cases: [(&str, u32, i32, f32, u32); 7] = [
            ("a positive offset advances", tick, 100, 1.0, tick + 96),
            ("a negative offset retreats", tick, -100, 1.0, tick - 96),
            // Faster playback covers more song time per second, so a fixed real latency is more
            // song time. 1.25x and 0.75x are the ends of the range the engine allows.
            (
                "a faster tempo scales the offset up",
                tick,
                100,
                1.25,
                tick + 120,
            ),
            (
                "a slower tempo scales the offset down",
                tick,
                100,
                0.75,
                tick + 72,
            ),
            // Song time is not advancing, so no amount of real latency is any amount of song time.
            (
                "a zero tempo ratio leaves the tick where it is",
                tick,
                100,
                0.0,
                tick,
            ),
            // A u32 must not wrap and land at the end of the song.
            (
                "a negative offset at tick zero stays at zero",
                0,
                -500,
                1.0,
                0,
            ),
            (
                "a negative offset near the start stops at zero",
                10,
                -500,
                1.0,
                0,
            ),
        ];
        for (name, tick, offset_ms, ratio, want) in cases {
            assert_eq!(shift_ticks(&map, tick, offset_ms, ratio), want, "{name}");
        }
    }

    #[test]
    fn an_out_of_range_tempo_ratio_is_held_to_the_engines_ceiling() {
        // `Machine::new` seeds the live tempo from settings.json without validating it, so a
        // hand-edited file really can put a nonsense ratio here.
        let map = steady();
        let tick = 4 * u32::from(testing::TPQN);
        let ceiling = shift_ticks(&map, tick, 100, km_queue::MAX_TEMPO_RATIO);
        assert_eq!(shift_ticks(&map, tick, 100, 99.0), ceiling);
        assert_eq!(shift_ticks(&map, tick, 100, f32::MAX), ceiling);
        // Negative is not "backwards"; it is nonsense, and it stops at no shift at all.
        assert_eq!(shift_ticks(&map, tick, 100, -5.0), tick);
    }

    #[test]
    fn a_tempo_change_is_shifted_through_the_map_not_by_a_fixed_tick_count() {
        // The same 100 ms is worth 96 ticks at 120 BPM and 48 at 60 BPM. A correction added as a
        // constant number of ticks would be wrong on one side of the change; this is the test that
        // catches it.
        let map = tempo_map(&testing::tempo_change());
        let tpqn = u32::from(testing::TPQN);
        let before = 480;
        let after = 3 * tpqn;
        assert_eq!(shift_ticks(&map, before, 100, 1.0) - before, 96);
        assert_eq!(shift_ticks(&map, after, 100, 1.0) - after, 48);
    }

    #[test]
    fn extreme_offsets_and_ratios_do_not_panic() {
        // A hand-edited settings file can hold anything, and the clamp is what stands between it and
        // an arithmetic overflow here.
        let map = steady();
        let tick = 4 * u32::from(testing::TPQN);
        for offset in [
            i32::MIN,
            i32::MAX,
            -MAX_SHIFT_MS,
            MAX_SHIFT_MS,
            i32::from(MAX_LYRIC_OFFSET_MS),
        ] {
            for ratio in [0.0, 1.0, f32::MAX] {
                let _ = shift_ticks(&map, tick, offset, ratio);
                let _ = shift_ticks(&map, 0, offset, ratio);
                let _ = shift_ticks(&map, u32::MAX, offset, ratio);
            }
        }
    }

    /// **The invariant the wipe stands on.** `draw` measures the line from its syllables and renders
    /// it from `text()` — two traversals, and the highlight lands on the wrong glyph if they differ
    /// by one byte. A file whose word gaps are narrowed is where a separator would creep in.
    #[test]
    fn a_line_reads_the_same_whether_walked_by_syllable_or_joined() {
        for build in [
            testing::word_ends_unmarked as fn() -> Vec<u8>,
            testing::lyric_events,
            testing::soft_karaoke,
        ] {
            for line in &timeline(&build()).lines {
                let joined: String = line.syllables.iter().map(|s| s.text.as_str()).collect();
                assert_eq!(line.text(), joined);
            }
        }
    }

    /// A line-timed timeline in milliseconds, as an LRC file gives one: a line per timestamp.
    fn line_timed(text: &str) -> LyricTimeline {
        km_song::lrc::parse(text.as_bytes())
            .expect("parses")
            .timeline
    }

    /// The thresholds a recording timeline is drawn with: a nominal beat of half a second.
    fn ms_view() -> LyricView {
        LyricView::for_beat_us(500_000)
    }

    /// Three lines sung back to back, a solo, and a line after it.
    const WITH_A_SOLO: &str = "[00:10.00]First line\n[00:13.00]Second line\n[00:16.00]Last before the \
        solo\n[00:40.00]After the solo\n";

    #[test]
    fn a_line_timed_line_lights_whole_at_its_start_and_not_before() {
        let lyrics = line_timed(WITH_A_SOLO);
        let before = ms_view().frame(&lyrics, 9_990_000);
        assert_eq!(before.current().expect("current").syllable, None);

        let at_start = ms_view().frame(&lyrics, 10_000_000);
        let current = at_start.current().expect("current");
        assert_eq!(
            (current.syllable, current.syllable_progress),
            (Some(0), 1.0)
        );
        // Nothing crawls across it: a moment later it is exactly as lit.
        let later = ms_view().frame(&lyrics, 12_000_000);
        assert_eq!(later.current().expect("current").syllable_progress, 1.0);
    }

    #[test]
    fn a_syllable_timed_song_still_wipes() {
        let lyrics = timeline(&testing::soft_karaoke());
        let line = &lyrics.lines[0];
        let middle = line.syllables[1].start_us
            + (line.syllables[1].end_us - line.syllables[1].start_us) / 2;
        let current = view().frame(&lyrics, middle).lines[0].clone();
        assert_eq!(current.syllable, Some(1));
        assert!(current.syllable_progress < 1.0);
        assert_eq!((current.opacity, current.cue), (1.0, None));
    }

    #[test]
    fn a_line_followed_at_once_by_the_next_never_fades_and_the_next_has_no_cue() {
        let lyrics = line_timed(WITH_A_SOLO);
        let frame = ms_view().frame(&lyrics, 12_900_000);
        assert_eq!(frame.lines[0].opacity, 1.0);
        assert_eq!(frame.lines[1].cue, None);
    }

    #[test]
    fn a_line_before_a_solo_fades_once_its_hold_is_over() {
        let lyrics = line_timed(WITH_A_SOLO);
        let hold = ms_view().hold_us;
        let sung_until = 16_000_000 + hold;
        let frame = ms_view().frame(&lyrics, sung_until);
        assert_eq!(frame.current().expect("current").opacity, 1.0);

        let half = ms_view().frame(&lyrics, sung_until + ms_view().fade_us / 2);
        let opacity = half.current().expect("current").opacity;
        assert!(opacity > 0.0 && opacity < 1.0, "{opacity}");

        let gone = ms_view().frame(&lyrics, sung_until + ms_view().fade_us);
        let current = gone.current().expect("still the current line");
        assert_eq!((current.index, current.opacity), (2, 0.0));
    }

    #[test]
    fn a_blank_line_in_the_file_ends_the_singing_there() {
        let lyrics = line_timed("[00:10.00]Before\n[00:12.00]\n[00:40.00]After\n");
        let frame = ms_view().frame(&lyrics, 12_000_000 + ms_view().fade_us);
        assert_eq!(frame.current().expect("current").opacity, 0.0);
    }

    #[test]
    fn the_line_after_a_solo_is_cued_in_and_the_cue_ends_on_its_start() {
        let lyrics = line_timed(WITH_A_SOLO);
        let view = ms_view();
        let early = view.frame(&lyrics, 40_000_000 - view.cue_us - 1);
        assert!(early.lines.iter().all(|line| line.cue.is_none()));

        let halfway = view.frame(&lyrics, 40_000_000 - view.cue_us / 2);
        let next = halfway
            .lines
            .iter()
            .find(|line| line.index == 3)
            .expect("the line after the solo is on screen");
        let cue = next.cue.expect("cued");
        assert!((cue - 0.5).abs() < 0.01, "{cue}");

        let started = view.frame(&lyrics, 40_000_000);
        let current = started.current().expect("current");
        assert_eq!((current.index, current.cue), (3, None));
    }

    #[test]
    fn the_first_line_is_cued_in_after_the_intro() {
        let lyrics = line_timed(WITH_A_SOLO);
        let view = ms_view();
        let frame = view.frame(&lyrics, 10_000_000 - view.cue_us / 4);
        let first = frame
            .current()
            .expect("the first line waits in the top row");
        assert_eq!(first.index, 0);
        assert!(first.cue.is_some_and(|cue| cue > 0.7));
    }

    #[test]
    fn the_next_line_timed_line_brightens_before_it_starts_even_back_to_back() {
        let lyrics = line_timed(WITH_A_SOLO);
        let view = ms_view();
        let early = view.frame(&lyrics, 13_000_000 - view.brighten_us - 1);
        assert_eq!(early.lines[1].brightened, 0.0);

        let halfway = view.frame(&lyrics, 13_000_000 - view.brighten_us / 2);
        let next = &halfway.lines[1];
        assert_eq!(next.index, 1);
        assert!((next.brightened - 0.5).abs() < 0.01, "{}", next.brightened);
        assert_eq!(next.cue, None, "a line sung back to back has no cue");
        assert_eq!(
            halfway.lines[0].brightened, 0.0,
            "the current line has none"
        );
    }

    /// The start timestamps (in microseconds) of [`testing::words_around_a_solo`]'s four lines
    /// at 120 BPM (480 ticks = 500,000 us).
    const SOLO_LINE_STARTS_US: [u64; 4] = [4_000_000, 6_000_000, 19_500_000, 25_000_000];

    #[test]
    fn a_syllable_timed_line_after_a_solo_is_cued_in_and_the_cue_ends_on_its_start() {
        let lyrics = timeline(&testing::words_around_a_solo());
        assert_eq!(
            lyrics.lines.iter().map(|l| l.start_us).collect::<Vec<_>>(),
            SOLO_LINE_STARTS_US
        );
        let view = view();
        let after = SOLO_LINE_STARTS_US[2];
        let early = view.frame(&lyrics, after - view.syllable_cue_us - 1);
        assert!(early.lines.iter().all(|line| line.cue.is_none()));

        let halfway = view.frame(&lyrics, after - view.syllable_cue_us / 2);
        let next = halfway
            .lines
            .iter()
            .find(|line| line.index == 2)
            .expect("the line after the solo is on screen");
        let cue = next.cue.expect("cued");
        assert!((cue - 0.5).abs() < 0.01, "{cue}");
        // The cue is all it gains: the sung line stays lit and the next one does not brighten.
        let sung = halfway.current().expect("current");
        assert_eq!((sung.index, sung.opacity), (1, 1.0));
        assert!(halfway.lines.iter().all(|line| line.brightened == 0.0));

        let started = view.frame(&lyrics, after);
        let current = started.current().expect("current");
        assert_eq!((current.index, current.cue), (2, None));
    }

    #[test]
    fn a_syllable_timed_songs_first_line_is_cued_in_after_the_intro() {
        let lyrics = timeline(&testing::words_around_a_solo());
        let view = view();
        let frame = view.frame(&lyrics, SOLO_LINE_STARTS_US[0] - view.syllable_cue_us / 4);
        let first = frame.current().expect("the first line waits");
        assert_eq!(first.index, 0);
        assert!(first.cue.is_some_and(|cue| cue > 0.7));
    }

    #[test]
    fn a_syllable_timed_line_after_a_held_note_and_a_rest_has_no_cue() {
        let lyrics = timeline(&testing::words_around_a_solo());
        let view = view();
        // Two bars lie between the last syllable and this line, which is a pause and not a solo.
        let frame = view.frame(&lyrics, SOLO_LINE_STARTS_US[3] - view.syllable_cue_us / 2);
        assert!(frame.lines.iter().any(|line| line.index == 3));
        assert!(frame.lines.iter().all(|line| line.cue.is_none()));
    }

    #[test]
    fn a_syllable_timed_line_sung_back_to_back_has_no_cue() {
        let lyrics = timeline(&testing::words_around_a_solo());
        let frame = view().frame(&lyrics, SOLO_LINE_STARTS_US[1] - 1);
        assert_eq!(frame.lines[1].index, 1);
        assert!(frame.lines.iter().all(|line| line.cue.is_none()));
    }

    #[test]
    fn ahead_is_the_screen_at_the_next_lines_start_once_it_is_showing() {
        let lyrics = line_timed(WITH_A_SOLO);
        let view = ms_view();
        let frame = view.frame(&lyrics, 11_000_000);
        assert_eq!(frame.lines[1].index, 1, "the next line is already showing");
        assert_eq!(frame.ahead, view.frame(&lyrics, 13_000_000).lines);
    }

    #[test]
    fn ahead_also_holds_the_screen_at_the_next_lines_appearance() {
        let lyrics = line_timed(WITH_A_SOLO);
        let view = ms_view();
        let frame = view.frame(&lyrics, 20_000_000);
        assert!(
            frame.lines.iter().all(|line| line.index != 3),
            "the line after the solo is not showing yet"
        );
        let appears = 40_000_000 - view.lead_in_us;
        let mut expected = view.frame(&lyrics, appears).lines;
        expected.extend(view.frame(&lyrics, 40_000_000).lines);
        assert_eq!(frame.ahead, expected);
        assert!(
            frame
                .ahead
                .iter()
                .any(|line| line.index == 3 && line.is_current)
        );
    }

    #[test]
    fn ahead_holds_the_line_after_next_appearing_once_the_next_is_current() {
        let lyrics = line_timed(WITH_A_SOLO);
        let view = ms_view();
        // On the second line: the third is showing, and the one after the solo appears later.
        let frame = view.frame(&lyrics, 14_000_000);
        let mut expected = view.frame(&lyrics, 16_000_000).lines;
        expected.extend(view.frame(&lyrics, 40_000_000 - view.lead_in_us).lines);
        assert_eq!(frame.ahead, expected);
        assert!(
            frame
                .ahead
                .iter()
                .any(|line| line.index == 3 && !line.is_current)
        );
    }

    #[test]
    fn nothing_is_ahead_of_the_last_line() {
        let lyrics = line_timed(WITH_A_SOLO);
        assert!(ms_view().frame(&lyrics, 41_000_000).ahead.is_empty());
    }

    #[test]
    fn a_syllable_timed_songs_ahead_is_its_next_lines_start() {
        let lyrics = timeline(&testing::soft_karaoke());
        let start = lyrics.lines[1].start_us;
        let frame = view().frame(&lyrics, start - 1);
        let at_start = view().frame(&lyrics, start);
        let rows = at_start.lines.len();
        assert!(
            frame
                .ahead
                .windows(rows)
                .any(|moment| moment == at_start.lines)
        );
        assert!(
            frame
                .ahead
                .iter()
                .any(|line| line.index == 1 && line.is_current)
        );
    }

    #[test]
    fn a_syllable_timed_songs_next_line_does_not_brighten() {
        let lyrics = timeline(&testing::soft_karaoke());
        let start = lyrics.lines[1].start_us;
        let frame = view().frame(&lyrics, start - 1);
        assert!(frame.lines.iter().all(|line| line.brightened == 0.0));
    }
}
