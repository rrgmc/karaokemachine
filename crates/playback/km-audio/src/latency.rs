//! How far behind the reported position the room hears it.
//!
//! The position the audio thread publishes is where the *rendering* has reached. The device plays
//! that audio later: cpal's timestamps say how much later, as `playback - callback` for the first
//! sample of each block. A display drawing at the reported position runs ahead of the sound by that
//! much -- 194 ms on CoreAudio, and more over Bluetooth.
//!
//! [`LatencyMeter`] turns each callback's report into one steady number, allocation-free, for the
//! callback to publish beside the position. [`APPLIED`] says whether this platform publishes it.

use std::time::Duration;

/// The longest output latency believed from a device's timestamps, in milliseconds.
///
/// A report past it is **ignored** rather than clamped: a timestamp that has stalled or jumped says
/// nothing about the device, and clamping would draw it half a second late on the strength of it.
/// Bluetooth's real figures sit well under this. The display's shift is bounded by it, and so is
/// what `km-video`'s frame reader must hold: a second of pictures covers it at the fastest tempo.
pub const MAX_OUTPUT_LATENCY_MS: u32 = 500;

/// Whether the measured latency is published for the display to apply on this platform.
///
/// **Not on ALSA, deliberately.** The appliance's lyric timing was judged by ear with ALSA's delay
/// already in the sound path and nothing correcting it, and `display.lyric_offset_ms` there is 0 on
/// the strength of that. ALSA does report a delay -- 0 on the first callback, because cpal calls it
/// while the stream is still `PREPARED`, and a period or two once it runs -- so applying it would
/// move a timing somebody calibrated. It is measured and logged all the same.
///
/// cpal's only host on Linux and the BSDs is ALSA: neither its `pulseaudio` nor its `pipewire`
/// feature is built. Tizen's `audio_io` path reports no latency at all.
///
/// **Not on Android either, for now.** AAudio reports real timestamps, so applying them would move
/// the timing on the TV streamer and on phones, which nobody has judged against the sound yet. It
/// is measured and logged there too, ready for that.
pub const APPLIED: bool = !cfg!(any(
    target_os = "android",
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd"
));

/// Smooths the output latency a device reports on each callback.
///
/// The report jitters: WASAPI's is the audio still buffered plus a fixed stream latency, and the
/// buffered part moves by up to a period between callbacks. Drawn raw, that would shake the wipe and
/// the picture back and forth. An exponential average with a weight of 1/[`Self::WEIGHT`] settles
/// within a fraction of a second at the periods that report a real figure, and the first report is
/// taken whole so a stream does not start by ramping up from zero.
#[derive(Debug, Default, Clone)]
pub struct LatencyMeter {
    smoothed_us: Option<u32>,
}

impl LatencyMeter {
    /// Each report moves the average this fraction of the way: 1/16.
    const WEIGHT: i64 = 16;

    /// A meter with nothing measured, which reads 0.
    #[must_use]
    pub const fn new() -> Self {
        Self { smoothed_us: None }
    }

    /// Takes one callback's reported latency and answers the smoothed figure in milliseconds.
    pub fn observe(&mut self, reported: Duration) -> u32 {
        let us = reported.as_micros();
        if us <= u128::from(MAX_OUTPUT_LATENCY_MS) * 1_000 {
            let us = us as u32;
            self.smoothed_us = Some(match self.smoothed_us {
                None => us,
                Some(previous) => {
                    let moved = (i64::from(us) - i64::from(previous)) / Self::WEIGHT;
                    (i64::from(previous) + moved) as u32
                }
            });
        }
        self.ms()
    }

    /// The smoothed latency in milliseconds, rounded; 0 before any believable report.
    #[must_use]
    pub fn ms(&self) -> u32 {
        self.smoothed_us.map_or(0, |us| (us + 500) / 1_000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(value: u64) -> Duration {
        Duration::from_millis(value)
    }

    #[test]
    fn a_device_that_reports_nothing_reads_zero() {
        let mut meter = LatencyMeter::new();
        assert_eq!(meter.ms(), 0);
        for _ in 0..100 {
            assert_eq!(meter.observe(Duration::ZERO), 0);
        }
    }

    #[test]
    fn the_first_report_is_taken_whole() {
        let mut meter = LatencyMeter::new();
        assert_eq!(meter.observe(ms(194)), 194);
    }

    #[test]
    fn jitter_is_smoothed_and_the_mean_kept() {
        // WASAPI-shaped: a fixed latency plus a buffered part that alternates by a 10 ms period.
        let mut meter = LatencyMeter::new();
        meter.observe(ms(45));
        let mut seen = Vec::new();
        for i in 0..400 {
            seen.push(meter.observe(ms(if i % 2 == 0 { 40 } else { 50 })));
        }
        let tail = &seen[200..];
        let (low, high) = (tail.iter().min().unwrap(), tail.iter().max().unwrap());
        assert!(high - low <= 1, "the average still swings {low}..{high}");
        assert!((44..=46).contains(low), "settled at {low}, not near 45");
    }

    #[test]
    fn a_new_figure_is_reached_within_a_second_of_short_periods() {
        // A device whose latency genuinely changes, at 10 ms a callback.
        let mut meter = LatencyMeter::new();
        meter.observe(ms(20));
        let mut last = 0;
        for _ in 0..100 {
            last = meter.observe(ms(220));
        }
        assert!((218..=220).contains(&last), "reached only {last}");
    }

    #[test]
    fn an_implausible_report_is_ignored_rather_than_clamped() {
        let mut meter = LatencyMeter::new();
        assert_eq!(meter.observe(ms(5_000)), 0);
        meter.observe(ms(100));
        assert_eq!(meter.observe(ms(60_000)), 100);
        assert_eq!(meter.observe(ms(u64::from(MAX_OUTPUT_LATENCY_MS))), 125);
    }
}
