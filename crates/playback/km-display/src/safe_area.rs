//! The part of the window that text and controls stay inside.
//!
//! A phone draws under its notch, its Dynamic Island and its home indicator: SDL's Android activity
//! asks for the cutout, and an iPhone's window is the whole glass. The system says which part is
//! clear of all three, and [`Room`] is that part in the backbuffer's pixels. The wallpaper and a
//! song's picture still fill the window; everything [`crate::draw::draw`] lays out goes in the room.
//!
//! **A computer and a television get the whole window**, because that is what SDL reports for them.
//! A television's overscan is not here; the screen's own 5% inset already answers for it.

use sdl3::rect::Rect;

/// A rectangle of the backbuffer, in whole pixels, that the screen lays itself out in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Room {
    /// Pixels from the window's left edge.
    pub x: u32,
    /// Pixels from the window's top edge.
    pub y: u32,
    /// Width in pixels, never zero.
    pub w: u32,
    /// Height in pixels, never zero.
    pub h: u32,
}

impl Room {
    /// The whole of a `width` by `height` backbuffer.
    #[must_use]
    pub fn whole(width: u32, height: u32) -> Self {
        Self {
            x: 0,
            y: 0,
            w: width.max(1),
            h: height.max(1),
        }
    }

    /// The room the system's safe area leaves in a backbuffer of `pixels`.
    ///
    /// `safe` is `(x, y, w, h)` as `SDL_GetWindowSafeArea` gives it, in **window points**, and
    /// `points` is the window's size in the same units. **Scaled by the backbuffer's pixels per
    /// point rather than by the display's scale**: the two agree on an iPhone, but on Android a
    /// window point is a pixel while the display's scale is the screen's density.
    ///
    /// Rounded inward, so a fractional edge never puts a pixel of text under the notch. A safe area
    /// that is empty, or that misses the window, is not a reason to draw nothing: it is the whole
    /// window, which is what this machine drew before it asked.
    #[must_use]
    pub fn from_safe_area(
        safe: (i32, i32, u32, u32),
        points: (u32, u32),
        pixels: (u32, u32),
    ) -> Self {
        let whole = Self::whole(pixels.0, pixels.1);
        let (x, y, w, h) = safe;
        if points.0 == 0 || points.1 == 0 || w == 0 || h == 0 {
            return whole;
        }
        let per_point_x = pixels.0 as f32 / points.0 as f32;
        let per_point_y = pixels.1 as f32 / points.1 as f32;
        let edge = |from: i64, scale: f32, limit: u32, round: fn(f32) -> f32| -> u32 {
            round(from as f32 * scale).clamp(0.0, limit as f32) as u32
        };
        let left = edge(i64::from(x), per_point_x, pixels.0, f32::ceil);
        let top = edge(i64::from(y), per_point_y, pixels.1, f32::ceil);
        let right = edge(
            i64::from(x) + i64::from(w),
            per_point_x,
            pixels.0,
            f32::floor,
        );
        let bottom = edge(
            i64::from(y) + i64::from(h),
            per_point_y,
            pixels.1,
            f32::floor,
        );
        if right <= left || bottom <= top {
            return whole;
        }
        Self {
            x: left,
            y: top,
            w: right - left,
            h: bottom - top,
        }
    }

    /// Whether this is the whole of a `width` by `height` backbuffer, which is every computer's and
    /// every television's answer.
    #[must_use]
    pub fn is_whole(self, width: u32, height: u32) -> bool {
        self == Self::whole(width, height)
    }

    /// A point in window pixels, as a click or a touch arrives, in the room's own pixels, which is
    /// what the keypad and the Menu were laid out in. A press outside the room comes back outside
    /// it, negative or past the far edge, and so hits nothing.
    #[must_use]
    pub fn to_room(self, x: f32, y: f32) -> (f32, f32) {
        (x - self.x as f32, y - self.y as f32)
    }

    /// The room as SDL's viewport, which moves everything drawn in it and clips it there.
    #[must_use]
    pub fn viewport(self) -> Rect {
        Rect::new(self.x as i32, self.y as i32, self.w, self.h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A computer: SDL's safe area is the window, so the room is too, at any density.
    #[test]
    fn a_safe_area_that_is_the_window_is_the_whole_room() {
        let room = Room::from_safe_area((0, 0, 1280, 720), (1280, 720), (2560, 1440));
        assert_eq!(room, Room::whole(2560, 1440));
        assert!(room.is_whole(2560, 1440));
    }

    /// An iPhone on its side: the island on the left, the home indicator along the bottom, three
    /// pixels to the point. The room starts past the island and stops above the indicator.
    #[test]
    fn an_iphone_in_landscape_keeps_clear_of_the_island_and_the_indicator() {
        let room = Room::from_safe_area((59, 0, 726, 369), (844, 390), (2532, 1170));
        assert_eq!(
            room,
            Room {
                x: 177,
                y: 0,
                w: 2178,
                h: 1107,
            }
        );
        assert!(!room.is_whole(2532, 1170));
    }

    /// Android: a window point is a pixel, so a cutout's inset passes through unscaled even on a
    /// screen whose density is three.
    #[test]
    fn android_points_are_pixels() {
        let room = Room::from_safe_area((88, 0, 2252, 1080), (2340, 1080), (2340, 1080));
        assert_eq!(
            room,
            Room {
                x: 88,
                y: 0,
                w: 2252,
                h: 1080,
            }
        );
    }

    /// A fractional edge rounds inward on both sides, never onto the notch.
    #[test]
    fn fractional_edges_round_inward() {
        // 1.5 pixels to the point: 47 points is 70.5 pixels in from the left, and the right edge
        // at 47 + 750 = 797 points is 1195.5.
        let room = Room::from_safe_area((47, 0, 750, 400), (844, 400), (1266, 600));
        assert_eq!(room.x, 71);
        assert_eq!(room.x + room.w, 1195);
    }

    /// Nothing SDL could say leaves the screen with nowhere to draw.
    #[test]
    fn an_empty_or_outside_safe_area_is_the_whole_window() {
        let whole = Room::whole(1920, 1080);
        assert_eq!(
            Room::from_safe_area((0, 0, 0, 0), (1920, 1080), (1920, 1080)),
            whole
        );
        assert_eq!(
            Room::from_safe_area((0, 0, 100, 100), (0, 0), (1920, 1080)),
            whole
        );
        assert_eq!(
            Room::from_safe_area((5000, 0, 100, 1080), (1920, 1080), (1920, 1080)),
            whole
        );
        assert_eq!(Room::whole(0, 0), Room::whole(1, 1));
    }

    /// A safe area reaching past the window is cut to it.
    #[test]
    fn a_safe_area_past_the_window_is_clamped() {
        let room = Room::from_safe_area((-10, -10, 2000, 1200), (1920, 1080), (1920, 1080));
        assert_eq!(room, Room::whole(1920, 1080));
    }

    /// A press is moved into the room's pixels, and one on the notch's strip lands outside it.
    #[test]
    fn a_press_is_moved_into_the_room() {
        let room = Room {
            x: 177,
            y: 0,
            w: 2178,
            h: 1107,
        };
        assert_eq!(room.to_room(177.0, 10.0), (0.0, 10.0));
        let (x, _) = room.to_room(50.0, 10.0);
        assert!(x < 0.0, "a press under the island must miss the room");
    }

    /// The viewport is the room, in SDL's own rectangle.
    #[test]
    fn the_viewport_is_the_room() {
        let room = Room {
            x: 88,
            y: 4,
            w: 2252,
            h: 1070,
        };
        let viewport = room.viewport();
        assert_eq!(
            (
                viewport.x(),
                viewport.y(),
                viewport.width(),
                viewport.height()
            ),
            (88, 4, 2252, 1070)
        );
    }
}
