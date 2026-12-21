//! Karaoke display fonts built on [`sm_text`].
//!
//! Font discovery, fallback chains, outline composition, texture caching (`TextCache`), and
//! wiped-line drawing live in [`sm_text`]; this module holds KaraokeMachine's [`Fonts`] size
//! ladder derived from [`Theme`] and screen height.

use std::path::{Path, PathBuf};

use sdl3::pixels::Color;
use sdl3::ttf::{Font, Sdl3TtfContext};

pub use sm_text::{
    Align, LineMetrics, Text, TextCache, TextError, TextStyle, WipeStyle, WipedLine, argb8888,
    draw_text, draw_wiped_line, find_font, first_fitting, measure_line,
};

use crate::theme::Theme;

/// Cap on fallback font files opened per face size (see `sm_text::find_fallback_fonts`).
///
/// Two keeps the memory footprint bounded on Android TV boxes across the display's six+ sizes.
const MAX_FALLBACKS: usize = 2;

/// Finds up to two fallback font files for CJK/Thai scripts, or returns `configured` alone.
#[must_use]
pub fn find_cjk_fonts(configured: Option<&Path>) -> Vec<PathBuf> {
    sm_text::find_fallback_fonts(configured, MAX_FALLBACKS)
}

/// Builds an outlined [`TextStyle`] using `theme`'s outline color and scale.
#[must_use]
pub fn outlined(color: Color, theme: &Theme, align: Align) -> TextStyle {
    TextStyle::outlined(color, theme.lyric_outline, theme.outline, align)
}

/// Fonts at the sizes the display uses.
pub struct Fonts {
    /// Lyrics: the largest, read from across a room.
    pub lyric: Font<'static>,
    /// Narrower lyric faces, largest first, for a line too wide for [`Fonts::lyric`].
    pub lyric_narrow: Vec<Font<'static>>,
    /// The announcement card's title: larger than the lyrics, and drawn nowhere else.
    pub announce: Font<'static>,
    /// Narrower announcement faces, largest first, for a title too wide for [`Fonts::announce`].
    pub announce_narrow: Vec<Font<'static>>,
    /// Titles and ordinary interface text.
    pub text: Font<'static>,
    /// Secondary detail.
    pub small: Font<'static>,
    /// Three-size `sm-text` face (`Large` / `Small` / `Tiny`) for `sm-ui` interactive panels.
    pub ui: Text,
    /// Larger three-size `sm-text` face for `sm-ui` panels at 10-foot TV scale.
    pub ui_tv: Text,
    /// The `ui` face grown by [`crate::touch_growth`], for panels on a touch screen whose own point
    /// is larger than a 720th of its height -- a phone. `None` where touch needs no growth, so a
    /// television and a desktop open no extra face. See [`Fonts::with_touch_growth`].
    ui_touch: Option<Text>,
    /// What [`Fonts::with_touch_growth`] reopens the face from.
    ui_source: (PathBuf, Vec<PathBuf>, f32),
    /// The size [`Fonts::lyric`] was opened at, in pixels.
    lyric_px: u16,
    /// Fallback faces standing behind each of the above; declared last so they drop after the
    /// primaries.
    fallbacks: Vec<Font<'static>>,
}

impl Fonts {
    /// Loads every size from one font file, scaled to the screen height.
    pub fn load(
        ttf: &Sdl3TtfContext,
        path: &Path,
        cjk: &[PathBuf],
        theme: &Theme,
        screen_height: u32,
    ) -> Result<Self, TextError> {
        let mut fallbacks = Vec::new();
        let mut with_fallbacks = |size: u16| -> Result<Font<'static>, TextError> {
            let px = f32::from(size);
            let mut face = sm_text::open_font(ttf, path, px)?;
            let behind = sm_text::attach_fallbacks(ttf, &mut face, cjk, px);
            fallbacks.extend(behind);
            Ok(face)
        };

        let lyric_px = theme.lyric_px(screen_height);
        let lyric = with_fallbacks(lyric_px)?;
        let mut lyric_narrow = Vec::new();
        for size in theme.lyric_fallback_px(screen_height) {
            lyric_narrow.push(with_fallbacks(size)?);
        }
        let announce = with_fallbacks(theme.announce_px(screen_height))?;
        let mut announce_narrow = Vec::new();
        for size in theme.announce_fallback_px(screen_height) {
            announce_narrow.push(with_fallbacks(size)?);
        }
        let text = with_fallbacks(theme.text_px(screen_height))?;
        let small = with_fallbacks(theme.small_px(screen_height))?;
        let ui_px = f32::from(theme.text_px(screen_height));
        let ui = Text::load(ttf, path, cjk, ui_px)?;
        let ui_tv = Text::load(ttf, path, cjk, (ui_px * 1.25).min(400.0))?;

        Ok(Self {
            lyric,
            lyric_narrow,
            announce,
            announce_narrow,
            text,
            small,
            ui,
            ui_tv,
            ui_touch: None,
            ui_source: (path.to_path_buf(), cjk.to_vec(), ui_px),
            lyric_px,
            fallbacks,
        })
    }

    /// Loads from whichever font can be found.
    pub fn discover(
        ttf: &Sdl3TtfContext,
        configured: Option<&Path>,
        bundled: Option<&Path>,
        cjk_configured: Option<&Path>,
        with_cjk: bool,
        theme: &Theme,
        screen_height: u32,
    ) -> Result<Self, TextError> {
        let path = find_font(configured, bundled)
            .ok_or_else(|| TextError::NoFont(sm_text::font_candidates_summary()))?;
        let cjk = if with_cjk {
            find_cjk_fonts(cjk_configured)
        } else {
            Vec::new()
        };
        Self::load(ttf, &path, &cjk, theme, screen_height)
    }

    /// Whether fallback faces are standing behind these.
    #[must_use]
    pub fn has_cjk(&self) -> bool {
        !self.fallbacks.is_empty()
    }

    /// Returns the `sm-text` face sized for `scale`: the larger 10-foot face on TV, the grown face on
    /// a touch screen that has one, and [`Fonts::ui`] otherwise.
    #[must_use]
    pub fn ui_for(&self, scale: sm_ui::Scale) -> &Text {
        if scale.is_tv() {
            &self.ui_tv
        } else if scale.is_touch() {
            self.ui_touch.as_ref().unwrap_or(&self.ui)
        } else {
            &self.ui
        }
    }

    /// Opens the touch face at `growth` times [`Fonts::ui`], or drops it where `growth` is one.
    ///
    /// `growth` is [`crate::touch_growth`] for the screen, the same number [`crate::ui_scale`] grows
    /// a touch layout by, so the words keep their size against the targets they sit in.
    pub fn with_touch_growth(
        mut self,
        ttf: &Sdl3TtfContext,
        growth: f32,
    ) -> Result<Self, TextError> {
        let (path, cjk, ui_px) = &self.ui_source;
        self.ui_touch = if growth > 1.0 + 1e-3 {
            Some(Text::load(ttf, path, cjk, (ui_px * growth).min(400.0))?)
        } else {
            None
        };
        Ok(self)
    }

    /// The largest lyric face this line fits in, and its metrics.
    pub fn fit_lyric(&self, syllables: &[&str], available: f32) -> (&Font<'static>, LineMetrics) {
        let (font, metrics, _) = fit_ladder(&self.lyric, &self.lyric_narrow, syllables, available);
        (font, metrics)
    }

    /// The size [`Fonts::lyric`] was opened at, in pixels.
    #[must_use]
    pub fn lyric_px(&self) -> u16 {
        self.lyric_px
    }

    /// How wide these syllables are in the full-size lyric face.
    #[must_use]
    pub fn lyric_width(&self, syllables: &[&str]) -> f32 {
        measure_line(&self.lyric, syllables).width
    }

    /// Which lyric face these syllables fit in: 0 for [`Fonts::lyric`], then each of
    /// [`Fonts::lyric_narrow`], and one past the narrowest when none fits.
    ///
    /// The faces [`Fonts::fit_lyric`] chooses between, asked the same question, so a line
    /// [`crate::split`] breaks is drawn at the step it was broken for.
    #[must_use]
    pub fn lyric_step(&self, syllables: &[&str], available: f32) -> usize {
        std::iter::once(&self.lyric)
            .chain(&self.lyric_narrow)
            .position(|font| measure_line(font, syllables).width <= available)
            .unwrap_or(1 + self.lyric_narrow.len())
    }

    /// The largest announcement face this title fits in, its metrics, and which step it is.
    pub fn fit_announce(
        &self,
        title: &str,
        available: f32,
    ) -> (&Font<'static>, LineMetrics, usize) {
        fit_ladder(&self.announce, &self.announce_narrow, &[title], available)
    }
}

fn fit_ladder<'f>(
    widest: &'f Font<'static>,
    narrower: &'f [Font<'static>],
    syllables: &[&str],
    available: f32,
) -> (&'f Font<'static>, LineMetrics, usize) {
    let mut measured = vec![measure_line(widest, syllables)];
    for font in narrower {
        if measured
            .last()
            .is_some_and(|m: &LineMetrics| m.width <= available)
        {
            break;
        }
        measured.push(measure_line(font, syllables));
    }

    let widths: Vec<f32> = measured.iter().map(|m| m.width).collect();
    let chosen = first_fitting(&widths, available);
    let metrics = measured.swap_remove(chosen);
    let font = if chosen == 0 {
        widest
    } else {
        &narrower[chosen - 1]
    };
    (font, metrics, chosen)
}
