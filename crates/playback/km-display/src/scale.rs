//! The `sm-ui` [`Scale`] the transport bar and the panels are laid out at.
//!
//! **A point is a 720th of the screen's height, and on touch it is never smaller than the
//! display's own point.** Height alone is right for a television and a desktop window, whose
//! physical size grows with their pixels. A phone breaks it: a landscape phone 1080 pixels tall is
//! a 1080p television to that rule, so its 44 pt finger target came out near four millimetres. The
//! display scale SDL reports is how many pixels the platform itself spends on a point -- the
//! Android density, the iOS and macOS backing scale -- and on touch the larger of the two wins.

use sm_ui::{Mode, Scale};

/// The height a point is a 720th of.
const REFERENCE_HEIGHT: f32 = 720.0;

/// Pixels per point from the screen's height alone, never below one.
fn height_px(height: f32) -> f32 {
    (height / REFERENCE_HEIGHT).max(1.0)
}

/// How much larger touch is drawn than the screen's height alone would draw it: the display's own
/// pixels per point over the height's, and never below one.
///
/// `display_scale` is SDL's `SDL_GetWindowDisplayScale`. An implausible reading -- zero, negative,
/// NaN -- counts as one, which leaves the height's rule alone.
#[must_use]
pub fn touch_growth(height: f32, display_scale: f32) -> f32 {
    let display = if display_scale.is_finite() && display_scale > 0.0 {
        display_scale
    } else {
        1.0
    };
    (display / height_px(height)).max(1.0)
}

/// The scale for a screen `height` pixels tall, worked in `mode`.
///
/// Mouse and television keep the height's rule; see the module.
#[must_use]
pub fn ui_scale(height: f32, display_scale: f32, mode: Mode) -> Scale {
    let px = height_px(height);
    match mode {
        Mode::Touch => Scale::new(px * touch_growth(height, display_scale), mode),
        Mode::Mouse | Mode::Tv => Scale::new(px, mode),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_phone_in_touch_takes_its_own_density() {
        // A landscape phone: 1080 pixels tall at 2.75 pixels per point.
        let scale = ui_scale(1080.0, 2.75, Mode::Touch);
        assert!((scale.px - 2.75).abs() < 1e-4, "{}", scale.px);
    }

    #[test]
    fn mouse_and_tv_follow_the_height_whatever_the_density() {
        for mode in [Mode::Mouse, Mode::Tv] {
            let scale = ui_scale(1080.0, 2.75, mode);
            assert!((scale.px - 1.5).abs() < 1e-4, "{mode:?}: {}", scale.px);
        }
    }

    #[test]
    fn a_large_screen_in_touch_keeps_the_height_rule() {
        // A desktop touchscreen at 150 %, and a tablet whose height already outruns its density.
        assert!((ui_scale(1080.0, 1.5, Mode::Touch).px - 1.5).abs() < 1e-4);
        assert!((ui_scale(1600.0, 2.0, Mode::Touch).px - 1600.0 / 720.0).abs() < 1e-4);
    }

    #[test]
    fn an_implausible_density_changes_nothing() {
        for bad in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert!((touch_growth(1080.0, bad) - 1.0).abs() < 1e-6, "{bad}");
        }
    }
}
