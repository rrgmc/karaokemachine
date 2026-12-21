//! Breaking a lyric line too wide for the screen into two lines.
//!
//! **The break makes two lines, not a wrapped one.** A row is one line tall, and the row below
//! already holds the upcoming line. So the halves become two lines of the timeline, each with its own
//! syllables and their own timing, and [`crate::lyrics::LyricView`] alternates them through the two
//! rows like any other pair. The first half is wiped in one row while the second waits in the other.
//! See `A lyric line that will not fit` in `docs/decisions/interface.md`.
//!
//! **Only a syllable-timed line is broken**, and only between syllables. A line-timed line is one
//! syllable whose file says when it starts and nothing inside it, so its second half would need a
//! start time nobody wrote. Such a line keeps the size ladder.
//!
//! The logic here measures through the closures it is given, so it is tested without a font.
//! [`ShownLyrics`] is the font-aware side, and it runs this once per song and screen.

use std::sync::Arc;

use km_song::{LyricGranularity, LyricLine, LyricTimeline, Song, Syllable};

use crate::text::Fonts;

/// What a break after punctuation counts its wider half as, against a break elsewhere: such a break
/// wins while that half is up to about a sixth wider. A break after a comma is where a singer
/// breathes, so it reads as the file's own.
const PUNCTUATION_PREFERENCE: f32 = 0.85;

/// What ends a clause, and so makes a good place to break after.
const CLAUSE_ENDS: &[char] = &[
    ',', ';', ':', '.', '!', '?', '…', '、', '，', '。', '！', '？',
];

/// The timeline with every line too wide for the screen broken in two, or `None` when no line
/// needed it.
///
/// `width` measures syllables in the full-size lyric face. `step` says which face of the size ladder
/// they fit in: 0 for the full size, and one past the narrowest when none fits. A line is broken only
/// when both halves fit at a larger step than the whole line does, so a break never makes a line
/// smaller.
pub fn split_wide_lines(
    timeline: &LyricTimeline,
    width: impl Fn(&[&str]) -> f32,
    step: impl Fn(&[&str]) -> usize,
) -> Option<LyricTimeline> {
    if timeline.granularity() != LyricGranularity::SyllableLevel {
        return None;
    }
    let mut lines = Vec::with_capacity(timeline.lines.len());
    let mut changed = false;
    for line in &timeline.lines {
        match break_line(line, &width, &step) {
            Some((first, second)) => {
                lines.push(first);
                lines.push(second);
                changed = true;
            }
            None => lines.push(line.clone()),
        }
    }
    let split = LyricTimeline {
        lines,
        ..timeline.clone()
    };
    // Breaking lines lowers the syllables per line. A song whose lines were short already could
    // cross into the line-timed reading, which draws the words a different way altogether.
    (changed && split.granularity() == LyricGranularity::SyllableLevel).then_some(split)
}

/// The two halves of `line`, or `None` when it fits or no break helps.
fn break_line(
    line: &LyricLine,
    width: &impl Fn(&[&str]) -> f32,
    step: &impl Fn(&[&str]) -> usize,
) -> Option<(LyricLine, LyricLine)> {
    let whole: Vec<&str> = line.syllables.iter().map(|s| s.text.as_str()).collect();
    let whole_step = step(&whole);
    if whole_step == 0 {
        return None;
    }

    let mut best: Option<(f32, usize)> = None;
    for at in 1..line.syllables.len() {
        if !is_word_boundary(&line.syllables, at) {
            continue;
        }
        let (left, right) = halves(&line.syllables, at);
        let (left, right) = (texts(&left), texts(&right));
        if is_blank(&left) || is_blank(&right) {
            continue;
        }
        if step(&left).max(step(&right)) >= whole_step {
            continue;
        }
        let mut cost = width(&left).max(width(&right));
        if left
            .last()
            .is_some_and(|text| text.trim_end().ends_with(CLAUSE_ENDS))
        {
            cost *= PUNCTUATION_PREFERENCE;
        }
        if best.is_none_or(|(best_cost, _)| cost < best_cost) {
            best = Some((cost, at));
        }
    }

    let (_, at) = best?;
    let (left, right) = halves(&line.syllables, at);
    let second_start = right.first().map_or(line.end_us, |s| s.start_us);
    let first = LyricLine {
        start_us: line.start_us,
        // The halves meet, so the moment the first ends is the moment the second is current.
        end_us: second_start,
        page: line.page,
        syllables: left,
        contact_redacted: line.contact_redacted,
    };
    let second = LyricLine {
        start_us: second_start,
        end_us: line.end_us,
        page: line.page,
        syllables: right,
        contact_redacted: line.contact_redacted,
    };
    Some((first, second))
}

/// Whether a word ends between syllable `at - 1` and syllable `at`.
///
/// Read off the spaces the syllables carry. A timeline whose word ends were lost carries a
/// [`km_song::SYLLABLE_DIVIDER`] between every syllable instead, which is whitespace too: such a
/// file cannot say where a word ends, and a break between two of its syllables is the best guess
/// there is.
fn is_word_boundary(syllables: &[Syllable], at: usize) -> bool {
    syllables[at - 1].text.ends_with(char::is_whitespace)
        || syllables[at].text.starts_with(char::is_whitespace)
}

/// The syllables before and after `at`, with the space at the break taken off both sides so each
/// half centers on its words.
fn halves(syllables: &[Syllable], at: usize) -> (Vec<Syllable>, Vec<Syllable>) {
    let mut left = syllables[..at].to_vec();
    let mut right = syllables[at..].to_vec();
    if let Some(last) = left.last_mut() {
        last.text = last.text.trim_end().to_owned();
    }
    if let Some(first) = right.first_mut() {
        first.text = first.text.trim_start().to_owned();
    }
    (left, right)
}

fn texts(syllables: &[Syllable]) -> Vec<&str> {
    syllables.iter().map(|s| s.text.as_str()).collect()
}

fn is_blank(texts: &[&str]) -> bool {
    texts.iter().all(|text| text.trim().is_empty())
}

/// The timeline the screen draws: a song's own, or its lines broken to fit.
///
/// **Worked out once per song, font size and width**, not per frame. The screen's `Frame` and
/// [`crate::lyrics::LyricView::frame`] must both be given what this returns, because the view's line
/// indices point into it.
#[derive(Default)]
pub struct ShownLyrics {
    song: Option<Arc<Song>>,
    /// The full lyric size, whether CJK faces stand behind it, and the width, in pixels.
    key: (u16, bool, u32),
    split: Option<LyricTimeline>,
}

impl ShownLyrics {
    /// The timeline to draw `song` with, its lines fitted to `available` pixels in `fonts`.
    pub fn timeline(
        &mut self,
        song: Option<&Arc<Song>>,
        fonts: &Fonts,
        available: f32,
    ) -> Option<&LyricTimeline> {
        let Some(song) = song else {
            self.song = None;
            self.split = None;
            return None;
        };
        let key = (fonts.lyric_px(), fonts.has_cjk(), available.max(0.0) as u32);
        let same_song = self
            .song
            .as_ref()
            .is_some_and(|held| Arc::ptr_eq(held, song));
        if !same_song || key != self.key {
            self.split = split_wide_lines(
                &song.lyrics,
                |syllables| fonts.lyric_width(syllables),
                |syllables| fonts.lyric_step(syllables, available),
            );
            self.song = Some(Arc::clone(song));
            self.key = key;
        }
        self.split
            .as_ref()
            .or_else(|| self.song.as_deref().map(|song| &song.lyrics))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One unit a character, and a ladder of 0.8, 0.65 and 0.5 against 20 units of room.
    const ROOM: f32 = 20.0;
    const LADDER: [f32; 4] = [1.0, 0.8, 0.65, 0.5];

    fn width(syllables: &[&str]) -> f32 {
        syllables.iter().map(|s| s.chars().count()).sum::<usize>() as f32
    }

    fn step(syllables: &[&str]) -> usize {
        let full = width(syllables);
        LADDER
            .iter()
            .position(|scale| full * scale <= ROOM)
            .unwrap_or(LADDER.len())
    }

    /// A line of words, one syllable each, a second apart from `start_s`.
    fn line(start_s: u64, words: &[&str]) -> LyricLine {
        let syllables: Vec<Syllable> = words
            .iter()
            .enumerate()
            .map(|(i, word)| {
                let start_us = (start_s + i as u64) * 1_000_000;
                let space = if i + 1 < words.len() { " " } else { "" };
                Syllable {
                    text: format!("{word}{space}"),
                    start_us,
                    end_us: start_us + 900_000,
                }
            })
            .collect();
        LyricLine {
            start_us: syllables[0].start_us,
            end_us: syllables.last().map_or(0, |s| s.end_us),
            page: 0,
            syllables,
            contact_redacted: false,
        }
    }

    fn timeline(lines: Vec<LyricLine>) -> LyricTimeline {
        LyricTimeline {
            lines,
            ..LyricTimeline::default()
        }
    }

    fn split(timeline: &LyricTimeline) -> Option<LyricTimeline> {
        split_wide_lines(timeline, width, step)
    }

    #[test]
    fn a_line_that_fits_is_left_alone() {
        let song = timeline(vec![line(0, &["one", "two", "three"])]);
        assert_eq!(split(&song), None);
    }

    #[test]
    fn a_wide_line_becomes_two_lines_that_keep_their_timing() {
        let wide = line(0, &["aaaa", "bbbb", "cccc", "dddd", "eeee", "ffff"]);
        let song = timeline(vec![wide.clone(), line(10, &["after", "it"])]);
        let shown = split(&song).expect("the wide line is broken");

        assert_eq!(shown.lines.len(), 3);
        let (first, second) = (&shown.lines[0], &shown.lines[1]);
        assert_eq!(first.text(), "aaaa bbbb cccc");
        assert_eq!(second.text(), "dddd eeee ffff");
        assert_eq!(first.start_us, wide.start_us);
        assert_eq!(first.end_us, second.start_us, "the halves meet");
        assert_eq!(second.start_us, wide.syllables[3].start_us);
        assert_eq!(second.end_us, wide.end_us);
        assert_eq!(shown.lines[2], song.lines[1], "the line after is untouched");
    }

    /// What the break is for: the second half waits in the other row while the first is sung.
    #[test]
    fn the_halves_take_the_two_rows() {
        let song = timeline(vec![
            line(0, &["aaaa", "bbbb", "cccc", "dddd", "eeee", "ffff"]),
            line(10, &["after", "it"]),
        ]);
        let shown = split(&song).expect("broken");
        let view = crate::lyrics::LyricView::for_beat_us(500_000);

        let first = view.frame(&shown, 1_000_000);
        let current = first.current().expect("the first half is current");
        assert_eq!((current.index, current.row), (0, 0));
        let waiting = first.line_in_row(1).expect("the second half waits below");
        assert_eq!(waiting.index, 1);

        let second = view.frame(&shown, 4_000_000);
        let current = second.current().expect("the second half is current");
        assert_eq!((current.index, current.row), (1, 1));
    }

    #[test]
    fn a_break_after_a_comma_is_preferred_to_a_slightly_more_even_one() {
        // 24 characters. The most even break leaves 14 against 9, the one after the comma 8
        // against 15.
        let song = timeline(vec![line(0, &["one", "two,", "three", "four", "five"])]);
        let shown = split(&song).expect("broken");
        assert_eq!(shown.lines[0].text(), "one two,");
        assert_eq!(shown.lines[1].text(), "three four five");
    }

    #[test]
    fn a_break_is_only_made_between_words() {
        // Two syllables of one word, then a second word: the only word boundary is after "abcdefgh".
        let mut wide = line(0, &["abcdefgh", "ijklmnopqrstuvw"]);
        wide.syllables[0].text = "abcdefgh".into();
        wide.syllables.push(Syllable {
            text: " xyz".into(),
            start_us: 3_000_000,
            end_us: 3_500_000,
        });
        wide.end_us = 3_500_000;
        let short = line(10, &["a", "b", "c", "d"]);
        let shown = split(&timeline(vec![wide, short])).expect("broken");
        assert_eq!(shown.lines[0].text(), "abcdefghijklmnopqrstuvw");
        assert_eq!(shown.lines[1].text(), "xyz");
    }

    #[test]
    fn a_break_that_would_not_make_the_words_larger_is_not_made() {
        // One enormous word and one short one: the halves are no larger than the whole.
        let song = timeline(vec![line(0, &[&"x".repeat(60), "y"])]);
        assert_eq!(split(&song), None);
    }

    #[test]
    fn a_line_timed_song_is_never_broken() {
        let mut one = line(0, &[&"word ".repeat(10)]);
        one.syllables[0].text = "word ".repeat(10);
        let song = timeline(vec![one.clone(), one]);
        assert_eq!(song.granularity(), LyricGranularity::LineLevel);
        assert_eq!(split(&song), None);
    }

    #[test]
    fn a_split_that_would_make_the_song_read_as_line_timed_is_not_made() {
        // Two syllables a line: breaking every line leaves one a line.
        let wide = line(0, &[&"a".repeat(15), &"b".repeat(15)]);
        let song = timeline(vec![wide.clone(), wide]);
        assert_eq!(song.granularity(), LyricGranularity::SyllableLevel);
        assert_eq!(split(&song), None);
    }
}
