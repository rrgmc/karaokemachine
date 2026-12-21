//! The bottom transport bar, laid out into an [`sm_ui::Layer`].
//!
//! **Pure layout, like [`crate::menu`] and [`crate::keypad`].** Nothing here opens a font or
//! touches SDL, so every test runs on a machine with no display. [`TransportBar::layer`] builds an
//! [`sm_ui::Layer`] from the same rectangles [`TransportBar::hit`] tests against, and every
//! command's label and keyboard shortcut comes from [`crate::input::TRANSPORT_COMMANDS`], so the
//! bar, the keys, and the tooltips stay one table.

use sdl3::render::FRect;
use sm_text::Text;
use sm_ui::{
    Align, Glyph, Grid, Kind, Layer, Mode, Picture, PopupItem, PopupPicker, Rgb, Scale, Shapes,
    Size, Style, Theme as UiTheme, inside, slider_value_at,
};

use crate::input::{DisplayAction, transport_command};
use crate::theme::Theme;

/// Picture set for [`TransportBar`]: every `sm-ui` glyph plus the Songs button's notes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarGlyph {
    /// Any built-in `sm-ui` glyph.
    Base(Glyph),
    /// Two beamed eighth notes: pick a song. A magnifier read as "search" rather than "songs".
    Notes,
    /// One eighth note sounding: the guide melody. A single note, so it does not read as Songs.
    Melody,
}

impl From<Glyph> for BarGlyph {
    fn from(glyph: Glyph) -> Self {
        Self::Base(glyph)
    }
}

impl Picture for BarGlyph {
    fn draw(self, pen: &mut Shapes, r: FRect, color: Rgb) {
        match self {
            Self::Base(glyph) => glyph.draw(pen, r, color),
            Self::Notes => draw_notes(pen, r, color),
            Self::Melody => draw_melody(pen, r, color),
        }
    }
}

/// One eighth note with two sound arcs in the square `r`: the guide melody's toggle.
fn draw_melody(pen: &mut Shapes, r: FRect, color: Rgb) {
    let g = Grid::new(r);
    let (sin, cos) = (-20.0_f32).to_radians().sin_cos();
    let head: Vec<_> = (0..24)
        .map(|i| {
            let a = (i as f32 * 15.0).to_radians();
            let (x, y) = (3.2 * a.cos(), 2.4 * a.sin());
            g.p(6.5 + x * cos - y * sin, 18.0 + x * sin + y * cos)
        })
        .collect();
    pen.convex(&head, color);
    let line = g.line();
    pen.stroke(&[g.p(9.4, 17.0), g.p(9.4, 4.0)], false, line * 0.75, color);
    // The flag, curling down and away from the stem.
    pen.stroke(
        &[
            g.p(9.4, 4.0),
            g.p(11.6, 5.4),
            g.p(12.4, 7.4),
            g.p(11.8, 9.2),
        ],
        false,
        line * 0.75,
        color,
    );
    // Sounding, as `Glyph::Speaker` does, and clear of the flag.
    pen.stroke(&g.arc(10.5, 14.0, 5.0, -40.0, 40.0), false, line, color);
    pen.stroke(&g.arc(10.5, 14.0, 9.0, -45.0, 45.0), false, line, color);
}

/// Two beamed eighth notes in the square `r`: the picture for "Songs" wherever it is a button.
pub(crate) fn draw_notes(pen: &mut Shapes, r: FRect, color: Rgb) {
    let g = Grid::new(r);
    // A note head: an ellipse tilted up to the right, in grid units.
    let head = |cx: f32, cy: f32| -> Vec<_> {
        let (sin, cos) = (-20.0_f32).to_radians().sin_cos();
        (0..24)
            .map(|i| {
                let a = (i as f32 * 15.0).to_radians();
                let (x, y) = (3.2 * a.cos(), 2.4 * a.sin());
                g.p(cx + x * cos - y * sin, cy + x * sin + y * cos)
            })
            .collect()
    };
    pen.convex(&head(6.5, 18.0), color);
    pen.convex(&head(17.0, 16.0), color);
    let stem = g.line() * 0.75;
    pen.stroke(&[g.p(9.4, 17.0), g.p(9.4, 6.0)], false, stem, color);
    pen.stroke(&[g.p(19.9, 15.0), g.p(19.9, 4.0)], false, stem, color);
    pen.convex(
        &[
            g.p(8.65, 4.0),
            g.p(20.65, 1.8),
            g.p(20.65, 5.0),
            g.p(8.65, 7.2),
        ],
        color,
    );
}

/// What a press or hover on the transport bar landed on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarHit {
    /// A transport or adjustment command from [`crate::input::TRANSPORT_COMMANDS`].
    Command(DisplayAction),
    /// The draggable seek bar.
    Seek,
    /// Lower the playback tempo by one step.
    TempoDown,
    /// Raise the playback tempo by one step.
    TempoUp,
    /// Open or toggle the native Songs search panel.
    Songs,
    /// Open or close the Settings popup menu.
    Settings,
    /// Install packages (item inside the Settings popup menu).
    InstallPackage,
    /// Set up the machine (item inside the Settings popup menu).
    SetUp,
    /// Click outside the open Settings popup menu to dismiss it.
    SettingsClose,
}

/// Snapshot of playback state the transport bar draws from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransportBarState {
    /// Whether a song is currently on the deck (`false` on the idle screen -> compact toolbar).
    pub has_song: bool,
    /// Whether playback is currently advancing (`false` while paused).
    pub playing: bool,
    /// Current playback position in milliseconds (or the preview position while dragging).
    pub position_ms: u32,
    /// Total song length in milliseconds, or `0` when unknown.
    pub duration_ms: u32,
    /// Whether the user is actively dragging the seek bar.
    pub seeking: bool,
    /// Whether key and tempo can be adjusted on this song.
    pub adjustable: bool,
    /// Current key transposition in semitones.
    pub transpose: i8,
    /// Current tempo multiplier (e.g. `1.0`).
    pub tempo_ratio: f32,
    /// Guide melody state: `None` when the song declares no melody channel.
    pub melody: Option<bool>,
    /// Whether the queue overlay is open.
    pub queue_open: bool,
    /// Whether the Songs panel is currently open.
    pub songs_open: bool,
    /// Whether the Songs button is shown (when interactive panels are enabled).
    pub show_songs: bool,
    /// Whether the Settings cog button is shown (desktop, Android, iOS).
    pub show_settings: bool,
    /// Whether the Settings popup menu is currently open.
    pub settings_open: bool,
    /// Whether desktop key hints (`F1`, `F4`, ...) appear in hover tooltips.
    pub key_hints: bool,
    /// Locale for formatting decimals and labels.
    pub locale: sm_locale::Locale,
    /// Focused pressable control index for D-pad navigation, if any.
    pub focus: Option<usize>,
}

/// A stepper group (minus button, value readout, plus button) laid out horizontally.
#[derive(Debug, Clone, Copy, PartialEq)]
struct StepperRects {
    minus: FRect,
    value: FRect,
    plus: FRect,
}

/// The transport bar as laid out for one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct TransportBar {
    screen_w: f32,
    screen_h: f32,
    card: FRect,
    restart: Option<FRect>,
    play_pause: Option<FRect>,
    next: Option<FRect>,
    elapsed: Option<FRect>,
    seek: Option<FRect>,
    total: Option<FRect>,
    key: Option<StepperRects>,
    tempo: Option<StepperRects>,
    melody: Option<FRect>,
    queue: FRect,
    songs: Option<FRect>,
    settings: Option<FRect>,
    state: TransportBarState,
    pointer: Option<(f32, f32)>,
    tooltip_hit: Option<BarHit>,
    scale: Scale,
}

impl TransportBar {
    /// Lays the transport bar out for a screen of `width` by `height` in backbuffer pixels at the
    /// default scale for `mode`.
    #[must_use]
    pub fn for_screen(
        width: f32,
        height: f32,
        state: TransportBarState,
        pointer: Option<(f32, f32)>,
        tooltip_hit: Option<BarHit>,
        mode: Mode,
    ) -> Self {
        // At a display scale of one: the height alone, as a television and a test lay it out.
        let scale = crate::scale::ui_scale(height, 1.0, mode);
        Self::with_scale(width, height, state, pointer, tooltip_hit, scale)
    }

    /// Lays the transport bar out for a screen of `width` by `height` at an explicit `sm-ui`
    /// [`Scale`].
    #[must_use]
    pub fn with_scale(
        width: f32,
        height: f32,
        state: TransportBarState,
        pointer: Option<(f32, f32)>,
        tooltip_hit: Option<BarHit>,
        scale: Scale,
    ) -> Self {
        let margin_share = Theme::default().margin;
        let margin_x = (width * margin_share).round();
        let margin_y = (height * margin_share).round();

        let target = scale.target();
        // Play/Pause is the largest control on the bar.
        let play_size = (target * 1.25).round();
        let gap = scale.gap();
        let group_gap = (gap * 1.75).round();
        let pad_x = scale.pt(14.0).round();
        let pad_y = scale.pt(10.0).round();

        if !state.has_song {
            // Compact idle toolbar: centered pill with Songs, Queue, and Settings cog.
            let btn_count = 1 + usize::from(state.show_songs) + usize::from(state.show_settings);
            let card_w = (2.0 * pad_x
                + btn_count as f32 * target
                + btn_count.saturating_sub(1) as f32 * gap)
                .min((width - 2.0 * margin_x).max(0.0));
            let card_h = target + 2.0 * pad_y;
            let card_x = ((width - card_w) / 2.0).round();
            let card_y = (height - margin_y - card_h).max(margin_y).round();
            let card = FRect::new(card_x, card_y, card_w, card_h);
            let btn_y = (card.y + pad_y).round();

            let mut x = card.x + pad_x;
            let songs = if state.show_songs {
                let r = FRect::new(x, btn_y, target, target);
                x += target + gap;
                Some(r)
            } else {
                None
            };
            let queue = FRect::new(x, btn_y, target, target);
            x += target + gap;
            let settings = state
                .show_settings
                .then(|| FRect::new(x, btn_y, target, target));

            return Self {
                screen_w: width,
                screen_h: height,
                card,
                restart: None,
                play_pause: None,
                next: None,
                elapsed: None,
                seek: None,
                total: None,
                key: None,
                tempo: None,
                melody: None,
                queue,
                songs,
                settings,
                state,
                pointer,
                tooltip_hit,
                scale,
            };
        }

        let card_h = play_size + 2.0 * pad_y;
        let max_w = scale.pt(if scale.is_tv() { 1320.0 } else { 1140.0 });
        let avail_w = (width - 2.0 * margin_x).max(0.0);
        let card_w = avail_w.min(max_w);
        let card_x = ((width - card_w) / 2.0).round();
        let card_y = (height - margin_y - card_h).max(margin_y).round();
        let card = FRect::new(card_x, card_y, card_w, card_h);

        let center_y = card.y + card.h / 2.0;
        let btn_y = (center_y - target / 2.0).round();
        let play_y = (center_y - play_size / 2.0).round();

        // Left group: Restart, Play/Pause (largest), Next.
        let mut lx = card.x + pad_x;
        let restart = FRect::new(lx, btn_y, target, target);
        lx += target + gap;
        let play_pause = FRect::new(lx, play_y, play_size, play_size);
        lx += play_size + gap;
        let next = FRect::new(lx, btn_y, target, target);
        let left_end = next.x + next.w + group_gap;

        // Right group: Settings, Queue, Songs, optional Melody, optional Tempo, optional Key.
        // Allocated from right to left while keeping at least `min_seek_w` for the seek bar, so
        // on screen Songs reads before Queue, as it does on the idle toolbar.
        let mut rx = card.x + card.w - pad_x;
        let min_seek_w = scale.pt(if scale.is_tv() { 160.0 } else { 96.0 });

        let settings = if state.show_settings {
            rx -= target;
            let r = FRect::new(rx, btn_y, target, target);
            rx -= gap;
            Some(r)
        } else {
            None
        };

        rx -= target;
        let queue = FRect::new(rx, btn_y, target, target);
        rx -= gap;

        let songs = if state.show_songs {
            rx -= target;
            let r = FRect::new(rx, btn_y, target, target);
            rx -= gap;
            Some(r)
        } else {
            None
        };

        let melody = if state.melody.is_some() {
            if rx - target - group_gap >= left_end + min_seek_w {
                rx -= target;
                let rect = FRect::new(rx, btn_y, target, target);
                rx -= group_gap;
                Some(rect)
            } else {
                None
            }
        } else {
            None
        };

        let step_btn = (target * 0.85).round();
        let step_y = (center_y - step_btn / 2.0).round();
        let step_gap = scale.pt(4.0).round();

        let tempo = if state.adjustable {
            let val_w = scale.pt(if scale.is_tv() { 64.0 } else { 46.0 });
            let total_w = step_btn * 2.0 + val_w + step_gap * 2.0;
            if rx - total_w - group_gap >= left_end + min_seek_w {
                let plus = FRect::new(rx - step_btn, step_y, step_btn, step_btn);
                let value = FRect::new(plus.x - step_gap - val_w, btn_y, val_w, target);
                let minus = FRect::new(value.x - step_gap - step_btn, step_y, step_btn, step_btn);
                rx = minus.x - group_gap;
                Some(StepperRects { minus, value, plus })
            } else {
                None
            }
        } else {
            None
        };

        let key = if state.adjustable {
            let val_w = scale.pt(if scale.is_tv() { 44.0 } else { 32.0 });
            let total_w = step_btn * 2.0 + val_w + step_gap * 2.0;
            if rx - total_w - group_gap >= left_end + min_seek_w {
                let plus = FRect::new(rx - step_btn, step_y, step_btn, step_btn);
                let value = FRect::new(plus.x - step_gap - val_w, btn_y, val_w, target);
                let minus = FRect::new(value.x - step_gap - step_btn, step_y, step_btn, step_btn);
                rx = minus.x - group_gap;
                Some(StepperRects { minus, value, plus })
            } else {
                None
            }
        } else {
            None
        };

        // Center: optional elapsed/total timestamps flanking the seek slider.
        let right_start = rx;
        let center_w = (right_start - left_end).max(0.0);
        let time_w = scale.pt(if scale.is_tv() { 66.0 } else { 44.0 });
        let time_gap = scale.pt(6.0).round();
        let (elapsed, seek, total) = if center_w >= time_w * 2.0 + time_gap * 2.0 + scale.pt(64.0) {
            let el = FRect::new(left_end, btn_y, time_w, target);
            let tot = FRect::new(right_start - time_w, btn_y, time_w, target);
            let sx = el.x + el.w + time_gap;
            let sw = (tot.x - time_gap - sx).max(0.0);
            (Some(el), FRect::new(sx, btn_y, sw, target), Some(tot))
        } else {
            (None, FRect::new(left_end, btn_y, center_w, target), None)
        };

        Self {
            screen_w: width,
            screen_h: height,
            card,
            restart: Some(restart),
            play_pause: Some(play_pause),
            next: Some(next),
            elapsed,
            seek: Some(seek),
            total,
            key,
            tempo,
            melody,
            queue,
            songs,
            settings,
            state,
            pointer,
            tooltip_hit,
            scale,
        }
    }

    /// Builds the `sm-ui` [`Layer`] that draws this bar and answers hits and D-pad focus from the
    /// same rectangles.
    #[must_use]
    pub fn layer(&self, words: &sm_locale::Catalog, theme: UiTheme) -> Layer<BarHit, BarGlyph> {
        let mut layer = Layer::new(self.scale, theme);
        let radius = self.scale.pt(14.0);
        layer.fill(self.card, theme.panel, radius);
        layer.push(
            self.card,
            Kind::Outline {
                color: theme.line,
                radius,
            },
            None,
        );

        // Left transport buttons (present while a song is on the deck).
        if let Some(restart) = self.restart {
            layer.button(
                restart,
                ("", Some(Glyph::Undo.into())),
                Style::Round,
                false,
                BarHit::Command(DisplayAction::Restart),
            );
        }
        if let Some(play_pause) = self.play_pause {
            layer.button(
                play_pause,
                (
                    "",
                    Some(
                        if self.state.playing {
                            Glyph::Pause
                        } else {
                            Glyph::Play
                        }
                        .into(),
                    ),
                ),
                Style::Primary,
                true,
                BarHit::Command(DisplayAction::TogglePause),
            );
        }
        if let Some(next) = self.next {
            layer.button(
                next,
                ("", Some(Glyph::DoubleChevronRight.into())),
                Style::Round,
                false,
                BarHit::Command(DisplayAction::Skip),
            );
        }

        // Center seek slider and timestamps.
        if let Some(el) = self.elapsed {
            layer.label(
                el,
                &format_time(self.state.position_ms),
                Size::Tiny,
                theme.ink,
                Align::Right,
            );
        }
        if let Some(seek) = self.seek {
            let progress = if self.state.duration_ms > 0 {
                (self.state.position_ms as f32 / self.state.duration_ms as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            layer.slider(seek, progress, self.state.seeking, BarHit::Seek);
        }
        if let Some(tot) = self.total {
            let total_text = if self.state.duration_ms > 0 {
                format_time(self.state.duration_ms)
            } else {
                "--:--".to_owned()
            };
            layer.label(tot, &total_text, Size::Tiny, theme.dim, Align::Left);
        }

        // Right controls: Key, Tempo, Melody, Queue.
        if let Some(key) = self.key {
            layer.button(
                key.minus,
                ("", Some(Glyph::Minus.into())),
                Style::Mini,
                false,
                BarHit::Command(DisplayAction::TransposeDown),
            );
            layer.label(
                key.value,
                &format_transpose(self.state.transpose),
                Size::Small,
                if self.state.transpose != 0 {
                    theme.accent
                } else {
                    theme.ink
                },
                Align::Center,
            );
            layer.button(
                key.plus,
                ("", Some(Glyph::Plus.into())),
                Style::Mini,
                false,
                BarHit::Command(DisplayAction::TransposeUp),
            );
        }

        if let Some(tempo) = self.tempo {
            layer.button(
                tempo.minus,
                ("", Some(Glyph::Minus.into())),
                Style::Mini,
                false,
                BarHit::TempoDown,
            );
            let tempo_text = format_tempo(words, self.state.tempo_ratio);
            let tempo_changed = (self.state.tempo_ratio - 1.0).abs() >= 0.005;
            layer.label(
                tempo.value,
                &tempo_text,
                Size::Tiny,
                if tempo_changed {
                    theme.accent
                } else {
                    theme.ink
                },
                Align::Center,
            );
            layer.button(
                tempo.plus,
                ("", Some(Glyph::Plus.into())),
                Style::Mini,
                false,
                BarHit::TempoUp,
            );
        }

        if let Some(melody_rect) = self.melody {
            // An icon like its neighbours; the word is in the tooltip, from the same table.
            let on = self.state.melody == Some(true);
            layer.button(
                melody_rect,
                ("", Some(BarGlyph::Melody)),
                if on { Style::Chip } else { Style::Round },
                on,
                BarHit::Command(DisplayAction::ToggleMelody),
            );
        }

        // Songs before Queue, left to right: pick a song, then see where it went.
        if let Some(songs) = self.songs {
            layer.button(
                songs,
                ("", Some(BarGlyph::Notes)),
                if self.state.songs_open {
                    Style::Chip
                } else {
                    Style::Round
                },
                self.state.songs_open,
                BarHit::Songs,
            );
        }

        layer.button(
            self.queue,
            ("", Some(Glyph::List.into())),
            if self.state.queue_open {
                Style::Chip
            } else {
                Style::Round
            },
            self.state.queue_open,
            BarHit::Command(DisplayAction::ToggleQueue),
        );

        if let Some(settings) = self.settings {
            layer.button(
                settings,
                ("", Some(Glyph::Gear.into())),
                if self.state.settings_open {
                    Style::Chip
                } else {
                    Style::Round
                },
                self.state.settings_open,
                BarHit::Settings,
            );
        }

        layer.restore_focus(self.state.focus);
        layer
    }

    /// Builds the Settings popup menu anchored to the Settings cog button, when open.
    #[must_use]
    pub fn settings_popup(
        &self,
        text: &Text,
        words: &sm_locale::Catalog,
        theme: UiTheme,
    ) -> Option<PopupPicker<BarHit>> {
        if !self.state.settings_open {
            return None;
        }
        let anchor = self.settings?;
        let within = FRect::new(0.0, 0.0, self.screen_w, self.screen_h);
        let items = [
            PopupItem::option(
                words.msg(crate::words::MENU_INSTALL_PACKAGE).into_owned(),
                BarHit::InstallPackage,
            ),
            PopupItem::option(
                words.msg(crate::words::MENU_SET_UP).into_owned(),
                BarHit::SetUp,
            ),
        ];
        Some(PopupPicker::new(
            text,
            self.scale,
            theme,
            anchor,
            within,
            &items,
            BarHit::SettingsClose,
            0.0,
        ))
    }

    /// Hit-tests `(x, y)`, giving precedence to the open Settings popup menu when present.
    #[must_use]
    pub fn hit_with_text(
        &self,
        x: f32,
        y: f32,
        text: &Text,
        words: &sm_locale::Catalog,
        theme: UiTheme,
    ) -> Option<BarHit> {
        if let Some(popup) = self.settings_popup(text, words, theme) {
            return popup.hit(x, y);
        }
        self.hit(x, y)
    }

    /// Focus index of the Play/Pause button (always index `1`, between Restart and Next).
    #[must_use]
    pub const fn play_pause_focus_index(&self) -> usize {
        1
    }

    /// Moves D-pad focus in `direction` across the bar's controls, returning the new focus index.
    #[must_use]
    pub fn move_focus(
        &self,
        direction: sm_ui::Direction,
        words: &sm_locale::Catalog,
        theme: UiTheme,
    ) -> Option<usize> {
        let mut layer = self.layer(words, theme);
        layer.move_focus(direction);
        layer.focus()
    }

    /// The control currently focused by the D-pad, if any.
    #[must_use]
    pub fn focused_hit(&self, words: &sm_locale::Catalog, theme: UiTheme) -> Option<BarHit> {
        self.layer(words, theme).activate()
    }

    /// What a press or hover at `(x, y)` lands on, or `None` outside every control.
    #[must_use]
    pub fn hit(&self, x: f32, y: f32) -> Option<BarHit> {
        if let Some(restart) = self.restart
            && inside(restart, x, y)
        {
            return Some(BarHit::Command(DisplayAction::Restart));
        }
        if let Some(play_pause) = self.play_pause
            && inside(play_pause, x, y)
        {
            return Some(BarHit::Command(DisplayAction::TogglePause));
        }
        if let Some(next) = self.next
            && inside(next, x, y)
        {
            return Some(BarHit::Command(DisplayAction::Skip));
        }
        if let Some(seek) = self.seek
            && inside(seek, x, y)
        {
            return Some(BarHit::Seek);
        }
        if let Some(key) = self.key {
            if inside(key.minus, x, y) {
                return Some(BarHit::Command(DisplayAction::TransposeDown));
            }
            if inside(key.plus, x, y) {
                return Some(BarHit::Command(DisplayAction::TransposeUp));
            }
        }
        if let Some(tempo) = self.tempo {
            if inside(tempo.minus, x, y) {
                return Some(BarHit::TempoDown);
            }
            if inside(tempo.plus, x, y) {
                return Some(BarHit::TempoUp);
            }
        }
        if let Some(melody) = self.melody
            && inside(melody, x, y)
        {
            return Some(BarHit::Command(DisplayAction::ToggleMelody));
        }
        if inside(self.queue, x, y) {
            return Some(BarHit::Command(DisplayAction::ToggleQueue));
        }
        if let Some(songs) = self.songs
            && inside(songs, x, y)
        {
            return Some(BarHit::Songs);
        }
        if let Some(settings) = self.settings
            && inside(settings, x, y)
        {
            return Some(BarHit::Settings);
        }
        None
    }

    /// Whether `(x, y)` is anywhere inside the bar's outer card.
    #[must_use]
    pub fn contains(&self, x: f32, y: f32) -> bool {
        inside(self.card, x, y)
    }

    /// The bar's outer card rectangle, in backbuffer pixels.
    #[must_use]
    pub fn bounds(&self) -> FRect {
        self.card
    }

    /// The seek slider's rectangle, in backbuffer pixels (`None` on the compact idle toolbar).
    #[must_use]
    pub fn seek_rect(&self) -> Option<FRect> {
        self.seek
    }

    /// Maps a pointer `x` coordinate onto the seek bar's normalized `0.0..=1.0` range.
    #[must_use]
    pub fn seek_value_at(&self, x: f32) -> f32 {
        self.seek.map_or(0.0, |seek| slider_value_at(seek, x))
    }

    /// The Play/Pause button's rectangle (the largest button on the bar while playing).
    #[must_use]
    pub fn play_pause_rect(&self) -> Option<FRect> {
        self.play_pause
    }

    /// The bounding rectangle of `hit`, used to anchor a hover tooltip above the control.
    #[must_use]
    pub fn anchor_for(&self, hit: BarHit) -> Option<FRect> {
        match hit {
            BarHit::Command(DisplayAction::Restart) => self.restart,
            BarHit::Command(DisplayAction::TogglePause) => self.play_pause,
            BarHit::Command(DisplayAction::Skip) => self.next,
            BarHit::Command(DisplayAction::TransposeDown) => self.key.map(|k| k.minus),
            BarHit::Command(DisplayAction::TransposeUp) => self.key.map(|k| k.plus),
            BarHit::Command(DisplayAction::ToggleMelody) => self.melody,
            BarHit::Command(DisplayAction::ToggleQueue) => Some(self.queue),
            BarHit::Command(_) => None,
            BarHit::Seek => self.seek,
            BarHit::TempoDown => self.tempo.map(|t| t.minus),
            BarHit::TempoUp => self.tempo.map(|t| t.plus),
            BarHit::Songs => self.songs,
            BarHit::Settings => self.settings,
            BarHit::InstallPackage | BarHit::SetUp | BarHit::SettingsClose => None,
        }
    }

    /// The tooltip text and optional desktop key hint for `hit`.
    ///
    /// Commands read their label and key hint directly from [`crate::input::TRANSPORT_COMMANDS`].
    #[must_use]
    pub fn tooltip_for(
        &self,
        hit: BarHit,
        words: &sm_locale::Catalog,
    ) -> Option<(String, Option<&'static str>)> {
        match hit {
            BarHit::Command(action) => {
                let cmd = transport_command(action)?;
                let label = if action == DisplayAction::TogglePause && !self.state.playing {
                    words.msg(crate::words::TRANSPORT_PLAY).into_owned()
                } else {
                    words.msg(cmd.label_id).into_owned()
                };
                let hint = self.state.key_hints.then_some(cmd.hint);
                Some((label, hint))
            }
            BarHit::TempoDown => Some((
                words.msg(crate::words::TRANSPORT_TEMPO_DOWN).into_owned(),
                None,
            )),
            BarHit::TempoUp => Some((
                words.msg(crate::words::TRANSPORT_TEMPO_UP).into_owned(),
                None,
            )),
            BarHit::Songs => Some((
                words.msg(crate::words::TRANSPORT_SONGS).into_owned(),
                self.state.key_hints.then_some("/"),
            )),
            BarHit::Settings => Some((
                words.msg(crate::words::TRANSPORT_SETTINGS).into_owned(),
                None,
            )),
            BarHit::Seek | BarHit::InstallPackage | BarHit::SetUp | BarHit::SettingsClose => None,
        }
    }

    /// Which control currently shows a hover tooltip, if any.
    #[must_use]
    pub fn tooltip_hit(&self) -> Option<BarHit> {
        self.tooltip_hit
    }

    /// The pointer position in backbuffer pixels, if any.
    #[must_use]
    pub fn pointer(&self) -> Option<(f32, f32)> {
        self.pointer
    }

    /// The `sm-ui` [`Scale`] this bar was laid out at.
    #[must_use]
    pub fn scale(&self) -> Scale {
        self.scale
    }
}

/// Formats milliseconds as `m:ss`.
fn format_time(ms: u32) -> String {
    let total_secs = ms / 1_000;
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    format!("{mins}:{secs:02}")
}

/// Formats a semitone offset as `+2`, `0`, or `-1`.
fn format_transpose(semitones: i8) -> String {
    if semitones > 0 {
        format!("+{semitones}")
    } else {
        format!("{semitones}")
    }
}

/// Formats a tempo multiplier using the locale's decimal separator (`1.00x` or `1,00x`).
fn format_tempo(words: &sm_locale::Catalog, ratio: f32) -> String {
    let raw = format!("{ratio:.2}x");
    crate::words::decimal(words, &raw)
}

#[cfg(test)]
mod tests {
    use sm_locale::Locale;
    use sm_ui::Direction;

    use super::*;

    fn sample_state() -> TransportBarState {
        TransportBarState {
            has_song: true,
            playing: true,
            position_ms: 92_000,
            duration_ms: 240_000,
            seeking: false,
            adjustable: true,
            transpose: 2,
            tempo_ratio: 1.0,
            melody: Some(true),
            queue_open: false,
            songs_open: false,
            show_songs: true,
            show_settings: true,
            settings_open: false,
            key_hints: true,
            locale: Locale::English,
            focus: None,
        }
    }

    fn center(r: FRect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    #[test]
    fn play_pause_is_the_largest_button_and_bar_stays_inside_safe_area() {
        for (w, h, mode) in [
            (1280.0, 720.0, Mode::Mouse),
            (1280.0, 720.0, Mode::Touch),
            (1920.0, 1080.0, Mode::Tv),
        ] {
            let bar = TransportBar::for_screen(w, h, sample_state(), None, None, mode);
            let card = bar.bounds();
            let margin_x = (w * Theme::default().margin).round();
            let margin_y = (h * Theme::default().margin).round();
            assert!(card.x >= margin_x - 1.0, "{mode:?}: left margin");
            assert!(
                card.x + card.w <= w - margin_x + 1.0,
                "{mode:?}: right margin"
            );
            assert!(
                card.y + card.h <= h - margin_y + 1.0,
                "{mode:?}: bottom margin"
            );

            let play = bar.play_pause_rect().expect("play/pause while playing");
            let restart = bar
                .anchor_for(BarHit::Command(DisplayAction::Restart))
                .expect("restart");
            let next = bar
                .anchor_for(BarHit::Command(DisplayAction::Skip))
                .expect("next");
            assert!(play.w > restart.w && play.h > restart.h);
            assert!(play.w > next.w && play.h > next.h);
        }
    }

    #[test]
    fn bar_hits_agree_with_layer_hits_and_dpad_focus_traverses_controls() {
        let words = crate::words::messages(Locale::English);
        let theme = Theme::default().ui();
        let bar = TransportBar::for_screen(1280.0, 720.0, sample_state(), None, None, Mode::Mouse);
        let mut layer = bar.layer(words, theme);

        let expected = [
            BarHit::Command(DisplayAction::Restart),
            BarHit::Command(DisplayAction::TogglePause),
            BarHit::Command(DisplayAction::Skip),
            BarHit::Seek,
            BarHit::Command(DisplayAction::TransposeDown),
            BarHit::Command(DisplayAction::TransposeUp),
            BarHit::TempoDown,
            BarHit::TempoUp,
            BarHit::Command(DisplayAction::ToggleMelody),
            BarHit::Songs,
            BarHit::Command(DisplayAction::ToggleQueue),
            BarHit::Settings,
        ];
        for hit in expected {
            let rect = bar.anchor_for(hit).expect("control present at 1280x720");
            let (x, y) = center(rect);
            assert_eq!(bar.hit(x, y), Some(hit), "bar.hit for {hit:?}");
            assert_eq!(layer.hit(x, y), Some(hit), "layer.hit for {hit:?}");
        }
        assert_eq!(bar.hit(5.0, 5.0), None);
        assert_eq!(layer.hit(5.0, 5.0), None);

        assert!(layer.move_focus(Direction::Right));
        assert_eq!(
            layer.activate(),
            Some(BarHit::Command(DisplayAction::Restart))
        );
        assert!(layer.move_focus(Direction::Right));
        assert_eq!(
            layer.activate(),
            Some(BarHit::Command(DisplayAction::TogglePause))
        );
    }

    #[test]
    fn dpad_focus_traverses_every_bar_control_in_layout_order() {
        let words = crate::words::messages(Locale::English);
        let theme = Theme::default().ui();
        let expected = [
            BarHit::Command(DisplayAction::Restart),
            BarHit::Command(DisplayAction::TogglePause),
            BarHit::Command(DisplayAction::Skip),
            BarHit::Seek,
            BarHit::Command(DisplayAction::TransposeDown),
            BarHit::Command(DisplayAction::TransposeUp),
            BarHit::TempoDown,
            BarHit::TempoUp,
            BarHit::Command(DisplayAction::ToggleMelody),
            BarHit::Songs,
            BarHit::Command(DisplayAction::ToggleQueue),
            BarHit::Settings,
        ];

        for (w, h, mode) in [(1280.0, 720.0, Mode::Mouse), (1920.0, 1080.0, Mode::Tv)] {
            let mut state = sample_state();
            state.focus = Some(0);
            let mut visited = Vec::new();
            loop {
                let bar = TransportBar::for_screen(w, h, state, None, None, mode);
                let hit = bar.focused_hit(words, theme).expect("focused hit");
                visited.push(hit);
                let next = bar.move_focus(Direction::Right, words, theme);
                if next == state.focus {
                    break;
                }
                state.focus = next;
            }
            assert_eq!(visited, expected, "{mode:?}: left-to-right focus order");

            // Reverse back to Restart with Left.
            let mut reversed = Vec::new();
            loop {
                let bar = TransportBar::for_screen(w, h, state, None, None, mode);
                let hit = bar.focused_hit(words, theme).expect("focused hit");
                reversed.push(hit);
                let prev = bar.move_focus(Direction::Left, words, theme);
                if prev == state.focus {
                    break;
                }
                state.focus = prev;
            }
            reversed.reverse();
            assert_eq!(reversed, expected, "{mode:?}: right-to-left focus order");
        }
    }

    #[test]
    fn tooltips_read_labels_and_hints_from_transport_commands_table() {
        let words = crate::words::messages(Locale::English);
        let bar = TransportBar::for_screen(1280.0, 720.0, sample_state(), None, None, Mode::Mouse);
        for action in [
            DisplayAction::TogglePause,
            DisplayAction::Skip,
            DisplayAction::Restart,
            DisplayAction::ToggleQueue,
            DisplayAction::TransposeDown,
            DisplayAction::TransposeUp,
            DisplayAction::ToggleMelody,
        ] {
            let cmd = transport_command(action).expect("in TRANSPORT_COMMANDS");
            let (label, hint) = bar
                .tooltip_for(BarHit::Command(action), words)
                .expect("tooltip");
            assert_eq!(label, words.msg(cmd.label_id));
            assert_eq!(hint, Some(cmd.hint));
        }

        // With key_hints off (touch), hints are omitted while labels remain.
        let mut touch_state = sample_state();
        touch_state.key_hints = false;
        touch_state.playing = false;
        let touch_bar =
            TransportBar::for_screen(1280.0, 720.0, touch_state, None, None, Mode::Touch);
        let (label, hint) = touch_bar
            .tooltip_for(BarHit::Command(DisplayAction::TogglePause), words)
            .expect("play tooltip");
        assert_eq!(label, words.msg(crate::words::TRANSPORT_PLAY));
        assert_eq!(hint, None);
    }

    #[test]
    fn non_adjustable_and_no_melody_songs_omit_those_controls() {
        let mut state = sample_state();
        state.adjustable = false;
        state.melody = None;
        let bar = TransportBar::for_screen(1280.0, 720.0, state, None, None, Mode::Mouse);
        assert!(
            bar.anchor_for(BarHit::Command(DisplayAction::TransposeDown))
                .is_none()
        );
        assert!(bar.anchor_for(BarHit::TempoDown).is_none());
        assert!(
            bar.anchor_for(BarHit::Command(DisplayAction::ToggleMelody))
                .is_none()
        );
        assert!(bar.anchor_for(BarHit::Seek).is_some());
        assert!(
            bar.anchor_for(BarHit::Command(DisplayAction::ToggleQueue))
                .is_some()
        );
    }

    #[test]
    fn seek_value_clamps_across_slider_bounds() {
        let bar = TransportBar::for_screen(1280.0, 720.0, sample_state(), None, None, Mode::Mouse);
        let s = bar.seek_rect().expect("seek bar while playing");
        assert_eq!(bar.seek_value_at(s.x - 50.0), 0.0);
        assert_eq!(bar.seek_value_at(s.x + s.w + 50.0), 1.0);
        assert!((bar.seek_value_at(s.x + s.w * 0.5) - 0.5).abs() < 0.01);
    }

    #[test]
    fn idle_toolbar_shows_only_songs_queue_and_settings() {
        let mut state = sample_state();
        state.has_song = false;
        let bar = TransportBar::for_screen(1280.0, 720.0, state, None, None, Mode::Touch);
        assert!(bar.play_pause_rect().is_none());
        assert!(bar.seek_rect().is_none());
        for hit in [
            BarHit::Songs,
            BarHit::Command(DisplayAction::ToggleQueue),
            BarHit::Settings,
        ] {
            let rect = bar.anchor_for(hit).expect("idle utility button");
            let (x, y) = center(rect);
            assert_eq!(bar.hit(x, y), Some(hit));
        }
    }
}
