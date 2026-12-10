//! Finding the melody channel, or declining to, delegated to `sm-melody`.

use km_song::Song;
pub use sm_melody::{Abstention, MelodyChannel, MelodyEvidence, MelodyOutcome, MelodySignal};
use sm_melody::{ChannelStats as SmChannelStats, MelodyLyrics, MelodyThresholds};

use crate::channel::ChannelStats;
use crate::thresholds::Thresholds;

fn to_sm_thresholds(t: &Thresholds) -> MelodyThresholds {
    MelodyThresholds {
        melody_min_monophony: t.melody_min_monophony,
        melody_min_monophony_aligned: t.melody_min_monophony_aligned,
        melody_min_notes_on_words: t.melody_min_notes_on_words,
        melody_min_lyric_alignment: t.melody_min_lyric_alignment,
        melody_margin: t.melody_margin,
        note_align_window_ms: t.note_align_window_ms,
        note_pairing_window_ms: t.note_pairing_window_ms,
        melody_min_note_pairing: t.melody_min_note_pairing,
        melody_presence_window_ms: t.melody_presence_window_ms,
        melody_min_lyric_presence: t.melody_min_lyric_presence,
        conventional_melody_channel: t.conventional_melody_channel,
        letter_typed_share: t.letter_typed_share,
        letter_typed_min_syllables: t.letter_typed_min_syllables,
        letter_typed_min_lines: t.letter_typed_min_lines,
        vocal_key_min: t.vocal_key_min,
        vocal_key_max: t.vocal_key_max,
        vocal_median_min: t.vocal_median_min,
        vocal_median_max: t.vocal_median_max,
        melody_min_vocal_fraction: t.melody_min_vocal_fraction,
    }
}

fn to_sm_channel(song: &Song, stats: &ChannelStats) -> SmChannelStats {
    SmChannelStats {
        channel: stats.channel,
        drums: stats.drums,
        note_count: stats.note_count,
        onset_ms: stats
            .onset_ticks
            .iter()
            .map(|&tick| song.tempo_map.tick_to_ms(tick))
            .collect(),
        min_key: stats.min_key,
        max_key: stats.max_key,
        median_key: stats.median_key,
        vocal_key_fraction: stats.vocal_key_fraction,
        monophony: stats.monophony,
        sounding_us: stats.sounding_ticks,
        track_names: stats.track_names.clone(),
        programs: stats.programs.clone(),
    }
}

fn lyrics_view(song: &Song, thresholds: &MelodyThresholds) -> (Vec<u32>, Vec<u32>, bool) {
    let syllable_ms: Vec<u32> = song
        .lyrics
        .syllable_ticks()
        .into_iter()
        .map(|tick| song.tempo_map.tick_to_ms(tick))
        .collect();
    let line_start_ms: Vec<u32> = song
        .lyrics
        .lines
        .iter()
        .map(|line| song.tempo_map.tick_to_ms(line.start_tick))
        .collect();
    let letter_typed = sm_melody::is_letter_typed(
        song.lyrics.lines_are_marked,
        song.lyrics.line_count(),
        song.lyrics
            .lines
            .iter()
            .flat_map(|line| &line.syllables)
            .map(|syllable| syllable.text.as_str()),
        thresholds,
    );
    (syllable_ms, line_start_ms, letter_typed)
}

/// Attempts to identify the melody channel.
pub fn detect(song: &Song, channels: &[ChannelStats], thresholds: &Thresholds) -> MelodyOutcome {
    let sm_thresholds = to_sm_thresholds(thresholds);
    let sm_channels: Vec<SmChannelStats> = channels
        .iter()
        .map(|stats| to_sm_channel(song, stats))
        .collect();
    let (syllable_ms, line_start_ms, letter_typed) = lyrics_view(song, &sm_thresholds);
    let lyrics = MelodyLyrics {
        syllable_ms: &syllable_ms,
        line_start_ms: &line_start_ms,
        letter_typed,
    };
    sm_melody::detect(&sm_channels, &lyrics, &sm_thresholds)
}

/// Every non-drum channel that sounds, weighed as a melody candidate, strongest first.
pub fn rank(
    song: &Song,
    channels: &[ChannelStats],
    thresholds: &Thresholds,
) -> Vec<MelodyEvidence> {
    let sm_thresholds = to_sm_thresholds(thresholds);
    let sm_channels: Vec<SmChannelStats> = channels
        .iter()
        .map(|stats| to_sm_channel(song, stats))
        .collect();
    let (syllable_ms, line_start_ms, letter_typed) = lyrics_view(song, &sm_thresholds);
    let lyrics = MelodyLyrics {
        syllable_ms: &syllable_ms,
        line_start_ms: &line_start_ms,
        letter_typed,
    };
    sm_melody::rank(&sm_channels, &lyrics, &sm_thresholds)
}

/// Fraction of a channel's notes, among those played while the words run, that start on a syllable.
pub fn notes_on_the_words(song: &Song, stats: &ChannelStats, thresholds: &Thresholds) -> f32 {
    let sm_thresholds = to_sm_thresholds(thresholds);
    let sm_stats = to_sm_channel(song, stats);
    let (syllable_ms, line_start_ms, letter_typed) = lyrics_view(song, &sm_thresholds);
    let lyrics = MelodyLyrics {
        syllable_ms: &syllable_ms,
        line_start_ms: &line_start_ms,
        letter_typed,
    };
    sm_melody::notes_on_the_words(&lyrics, &sm_stats, &sm_thresholds)
}
