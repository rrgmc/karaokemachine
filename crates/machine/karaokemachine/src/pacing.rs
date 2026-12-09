//! When the frame loop draws.
//!
//! A song moves every frame, and so does a crossfade or a card fading. The idle screen otherwise
//! changes a few times a minute, and drawing it sixty times a second cost the appliance about 29% of
//! a core for a picture nobody could tell from the one before. So the loop draws every frame while
//! something moves and for [`LINGER`] after anything happens, and otherwise only when what it would
//! draw has changed, which [`km_display::Frame::fingerprint`] says without drawing.
//!
//! Pure, with the clock handed in, so the tests need no window and no sleeping.

use std::time::{Duration, Instant};

/// How long after the last thing that happened every frame is still drawn.
///
/// What follows from a press, such as an answer from another thread or a highlight it moves, is then
/// shown on the next frame rather than at the next look.
pub(crate) const LINGER: Duration = Duration::from_secs(1);

/// How long a quiet loop waits for an event before it looks at the machine again.
///
/// The bound on how late a deadline nobody wakes the loop for is seen: the strip going, a flash
/// ending, the greeting's eight seconds. An event ends the wait at once, and so does anything the
/// machine publishes (see `Waker` in `display.rs`). Looking costs a snapshot, not a draw.
pub(crate) const LOOK_EVERY: Duration = Duration::from_millis(250);

/// The shortest quiet wait: about a frame, so something due now is looked at on the next frame
/// rather than in a loop that never sleeps.
pub(crate) const SOONEST: Duration = Duration::from_millis(16);

/// How long a quiet loop waits, given how long until the wallpaper may next start to change.
///
/// **Everything else that ramps begins with an event, and the wallpaper's crossfade begins with a
/// timer.** Its fade is timed from the frame the loop takes the decoded image, and that frame's tick
/// carries the whole wait before it. So a wait that ran past the change would show the new picture
/// already a fifth of the way in rather than fading from nothing. The announcement card ramps too,
/// but it begins with a song, which the machine publishes, and its opacity is read off the clock.
pub(crate) fn quiet_wait(wallpaper_change: Duration) -> Duration {
    wallpaper_change.clamp(SOONEST, LOOK_EVERY)
}

/// The longest an unchanged screen goes without being drawn.
///
/// The fingerprint covers everything `draw` reads, so this should never be what shows a change. It is
/// there for what the loop cannot see: a compositor or a television that lost the last frame without
/// saying so. One frame a second is under 2% of drawing every one.
pub(crate) const REFRESH: Duration = Duration::from_secs(1);

/// Decides, each time round the loop, whether to draw.
#[derive(Debug, Default)]
pub(crate) struct Pacing {
    /// The fingerprint last drawn, or `None` when the next frame must be drawn whatever it shows.
    drawn: Option<u64>,
    drawn_at: Option<Instant>,
    busy_at: Option<Instant>,
}

impl Pacing {
    /// Whether to draw at `now`.
    ///
    /// `busy` is something moving or something having happened this time round: an input event, a
    /// song playing, a fade. `shown` is the fingerprint of what would be drawn.
    pub(crate) fn draw(&mut self, now: Instant, busy: bool, shown: u64) -> bool {
        if busy || self.drawn != Some(shown) {
            self.busy_at = Some(now);
        }
        let lingering = self
            .busy_at
            .is_some_and(|at| now.saturating_duration_since(at) < LINGER);
        let stale = self
            .drawn_at
            .is_none_or(|at| now.saturating_duration_since(at) >= REFRESH);
        let draw = lingering || stale;
        if draw {
            self.drawn = Some(shown);
            self.drawn_at = Some(now);
        }
        draw
    }

    /// Makes the next frame draw whatever it shows, for a change the fingerprint cannot see: the
    /// fonts being rebuilt under the same words.
    pub(crate) fn redraw(&mut self) {
        self.drawn = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(start: Instant, ms: u64) -> Instant {
        start + Duration::from_millis(ms)
    }

    #[test]
    fn an_unchanged_screen_is_drawn_once_a_second() {
        let start = Instant::now();
        let mut pacing = Pacing::default();
        // Looked at every 250 ms for three seconds after the first frame.
        assert!(pacing.draw(start, false, 7));
        let drawn: Vec<u64> = (5..=16)
            .map(|i| i * 250)
            .filter(|&ms| pacing.draw(at(start, ms), false, 7))
            .collect();
        assert_eq!(drawn, vec![1_250, 2_250, 3_250]);
    }

    #[test]
    fn a_change_is_drawn_at_once_and_then_every_frame_for_a_while() {
        let start = Instant::now();
        let mut pacing = Pacing::default();
        assert!(pacing.draw(start, false, 1));
        assert!(pacing.draw(at(start, 1_100), false, 1), "the refresh");
        assert!(!pacing.draw(at(start, 1_500), false, 1));
        assert!(pacing.draw(at(start, 1_750), false, 2), "the change");
        assert!(
            pacing.draw(at(start, 1_766), false, 2),
            "and the frame after"
        );
        assert!(pacing.draw(at(start, 2_740), false, 2));
        assert!(!pacing.draw(at(start, 2_760), false, 2));
    }

    #[test]
    fn something_moving_is_drawn_every_frame() {
        let start = Instant::now();
        let mut pacing = Pacing::default();
        for frame in 0..300 {
            assert!(pacing.draw(at(start, frame * 16), true, 1), "frame {frame}");
        }
    }

    #[test]
    fn an_event_keeps_every_frame_drawn_for_the_linger() {
        let start = Instant::now();
        let mut pacing = Pacing::default();
        assert!(pacing.draw(start, false, 1));
        assert!(pacing.draw(at(start, 1_100), false, 1), "the refresh");
        assert!(!pacing.draw(at(start, 1_250), false, 1));
        assert!(pacing.draw(at(start, 1_300), true, 1));
        assert!(pacing.draw(at(start, 2_290), false, 1));
        assert!(!pacing.draw(at(start, 2_310), false, 1));
    }

    #[test]
    fn a_quiet_wait_ends_when_the_wallpaper_is_due_and_never_spins() {
        let ms = Duration::from_millis;
        assert_eq!(
            quiet_wait(ms(30_000)),
            LOOK_EVERY,
            "far off: the usual look"
        );
        assert_eq!(quiet_wait(ms(90)), ms(90), "due before the next look");
        assert_eq!(
            quiet_wait(Duration::ZERO),
            SOONEST,
            "under way: every frame, not a spin"
        );
    }

    #[test]
    fn a_forced_redraw_draws_the_same_picture_again() {
        let start = Instant::now();
        let mut pacing = Pacing::default();
        assert!(pacing.draw(start, false, 1));
        assert!(pacing.draw(at(start, 1_100), false, 1), "the refresh");
        assert!(!pacing.draw(at(start, 1_250), false, 1));
        pacing.redraw();
        assert!(pacing.draw(at(start, 1_266), false, 1));
    }
}
