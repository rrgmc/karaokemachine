//! The *Add sample songs* button a phone shows while it has no songs, laid out into an
//! [`sm_ui::Layer`].
//!
//! **Pure layout, like [`crate::bank_question`].** The caller hands in the label and its width, so
//! the tests need no font and no display. [`SampleSongs::layer`] draws the rectangle that
//! [`SampleSongs::hit`] tests.
//!
//! One button on the idle screen, under the prompt, where a dialled song's name stands once there
//! are songs to dial. See `The phone apps carry sample songs` in `docs/decisions/repository.md`.

use sdl3::render::FRect;
use sm_ui::{Layer, Scale, Style, Theme as UiTheme, inside};

/// The middle of the button, as a fraction of the screen's height: halfway between the prompt and the
/// connect panel. A screen too short for that puts the button's top right under the prompt.
const MIDDLE: f32 = 0.58;

/// The button as it stands this frame.
#[derive(Debug, Clone, PartialEq)]
pub struct SampleSongs {
    rect: FRect,
    label: String,
    pointer: Option<(f32, f32)>,
    scale: Scale,
}

impl SampleSongs {
    /// Lays the button out as [`SampleSongs::new`] does, measured with the face it is drawn in.
    #[must_use]
    pub fn with_text(
        size: (f32, f32),
        scale: Scale,
        words: &sm_locale::Catalog,
        pointer: Option<(f32, f32)>,
        text: &sm_text::Text,
    ) -> Self {
        let label = words.msg(crate::words::SAMPLE_SONGS_ADD);
        let width = sm_ui::button_width(text, scale, &label, false);
        Self::new(size, scale, &label, width, pointer)
    }

    /// Lays a button of this width out on a screen of this size, both in pixels.
    #[must_use]
    pub fn new(
        (screen_w, screen_h): (f32, f32),
        scale: Scale,
        label: &str,
        width: f32,
        pointer: Option<(f32, f32)>,
    ) -> Self {
        let width = width.min(screen_w - 2.0 * scale.gap());
        Self {
            rect: FRect::new(
                (screen_w - width) / 2.0,
                (screen_h * MIDDLE - scale.target() / 2.0)
                    .max(screen_h * crate::draw::PREVIEW_TITLE_TOP),
                width,
                scale.target(),
            ),
            label: label.to_owned(),
            pointer,
            scale,
        }
    }

    /// Builds the [`Layer`] that draws the button, lit because it is the one thing to press.
    #[must_use]
    pub fn layer(&self, theme: UiTheme) -> Layer<()> {
        let mut layer = Layer::new(self.scale, theme);
        layer.button(self.rect, (&self.label, None), Style::Chip, true, ());
        layer
    }

    /// Whether a press at this point is on the button.
    #[must_use]
    pub fn hit(&self, x: f32, y: f32) -> bool {
        inside(self.rect, x, y)
    }

    /// Where the pointer is, which is drawn as the hover.
    #[must_use]
    pub fn pointer(&self) -> Option<(f32, f32)> {
        self.pointer
    }

    /// The scale the button was laid out at.
    #[must_use]
    pub fn scale(&self) -> Scale {
        self.scale
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A phone held either way and a tablet each get the whole button, centered.
    #[test]
    fn the_button_fits_and_is_centered_on_every_screen() {
        for (w, h, px) in [
            (2424.0, 1080.0, 2.75),
            (1080.0, 2424.0, 2.75),
            (2048.0, 1536.0, 2.0),
            (320.0, 568.0, 1.0),
        ] {
            let button = SampleSongs::new((w, h), Scale::touch(px), "Add", 400.0, None);
            let rect = button.rect;
            assert!(rect.x >= 0.0 && rect.x + rect.w <= w, "{w}x{h}: {rect:?}");
            assert!(rect.y >= 0.0 && rect.y + rect.h <= h, "{w}x{h}: {rect:?}");
            assert!((rect.x + rect.w / 2.0 - w / 2.0).abs() < 0.5, "{w}x{h}");
        }
    }

    #[test]
    fn a_press_counts_on_the_button_and_nowhere_else() {
        let button = SampleSongs::new((1280.0, 720.0), Scale::touch(1.0), "Add", 200.0, None);
        let rect = button.rect;
        assert!(button.hit(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0));
        assert!(!button.hit(rect.x - 1.0, rect.y + 1.0));
        assert!(!button.hit(640.0, 10.0));
    }
}
