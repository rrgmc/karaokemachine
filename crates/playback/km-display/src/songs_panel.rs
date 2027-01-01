//! The native Songs search panel, laid out into `sm-ui` [`Layer`]s and [`ScrollView`].
//!
//! **Pure layout, like [`crate::bar`], [`crate::menu`], and [`crate::keypad`].** Nothing here opens
//! a font or touches SDL, so every layout test runs on a machine with no display.
//!
//! **Band rule.** While a song is playing, the panel pulls down from the top and stops above
//! [`Theme::lyric_row_top`] so timed lyrics and video/MP3+G words underneath are never covered.
//! While idle, it expands to the full safe height of the screen.

use km_songcode::SongCode;
use sdl3::render::{Canvas, FRect, RenderTarget};
use sm_text::{Text, TextCache};
use sm_ui::{
    Align, Direction, Glyph, Grid, Kind, Layer, Mode, Picture, PopupItem, PopupPicker, Rgb, Scale,
    ScrollState, ScrollView, Shapes, Size, Style, TextInput, Theme as UiTheme, inside,
    scrollbar_hit_width,
};

use crate::theme::Theme;
use crate::words;

/// Picture set for [`SongsPanel`]: all standard `sm-ui` glyphs plus a queued checkmark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SongsGlyph {
    /// Any built-in `sm-ui` glyph.
    Base(Glyph),
    /// A checkmark indicating the song is already queued (or playing).
    Check,
}

impl From<Glyph> for SongsGlyph {
    fn from(glyph: Glyph) -> Self {
        Self::Base(glyph)
    }
}

impl Picture for SongsGlyph {
    fn draw(self, pen: &mut Shapes, r: FRect, color: Rgb) {
        match self {
            Self::Base(glyph) => glyph.draw(pen, r, color),
            Self::Check => {
                let g = Grid::new(r);
                pen.stroke(
                    &[g.p(4.0, 12.5), g.p(9.5, 18.0), g.p(20.0, 6.5)],
                    false,
                    g.line(),
                    color,
                );
            }
        }
    }
}

/// One song row shown in the Songs panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SongRow {
    /// Dialled song code.
    pub code: SongCode,
    /// Song title.
    pub title: String,
    /// Performer, if recorded.
    pub artist: Option<String>,
    /// Length in milliseconds (`0` when unknown).
    pub duration_ms: u32,
    /// Whether this song is already in the queue (or currently playing).
    pub queued: bool,
}

/// One choice inside a filter popup picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterOption {
    /// Stable filter value (search field id, language code, or single-char initial).
    pub value: String,
    /// Human-readable label shown in the picker.
    pub label: String,
    /// Optional song count shown dimmed on the right.
    pub count: Option<usize>,
}

/// Which filter chip on the Songs panel header a click or popup belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SongsFilterKind {
    /// Search scope filter (everything, song title, artist, or song code).
    Field,
    /// Language filter.
    Language,
    /// Folded title initial (`#`, `A`..`Z`).
    Initial,
}

/// What a press or hover on the Songs panel landed on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SongsHit {
    /// The search text field.
    SearchField,
    /// The clear `×` button inside the search field.
    ClearSearch,
    /// One of the filter chips on the header row.
    Filter(SongsFilterKind),
    /// Switch to the Queue panel.
    OpenQueue,
    /// The close button on the header row.
    Close,
    /// The results list scrollbar gutter.
    Scrollbar,
    /// Append row `usize` to the end of the queue.
    Queue(usize),
    /// Pick an option from an open filter popup (`None` = clear / default, `Some(i)` = option `i`).
    PopupOption(SongsFilterKind, Option<usize>),
    /// Click outside an open filter popup to dismiss it.
    PopupClose,
    /// Pick an initial from the vertical TV letter rail (`None` = All, `Some('#')` = 0–9, `Some('A')` = A).
    Letter(Option<char>),
    /// Click outside the Songs panel card to dismiss the panel.
    Outside,
}

/// Which interactive control in [`SongsPanel`] currently holds D-pad focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SongsFocus {
    /// Focused pressable control index on the header row.
    Header(usize),
    /// Focused letter button in the vertical TV letter rail (`0` = All, `1..` = catalog letters).
    Rail(usize),
    /// Focused Queue button on a results row (`0..rows.len()`).
    Row(usize),
    /// Focused option index inside the open filter [`PopupPicker`].
    Popup(usize),
}

/// Snapshot of Songs panel state laid out for one frame.
#[derive(Clone, PartialEq)]
pub struct SongsPanelState {
    /// Whether a song is currently playing (constrains the panel above `Theme::lyric_row_top`).
    pub playing: bool,
    /// Editable search input state (text, cursor, active, caret blink).
    pub input: TextInput,
    /// Current result rows (caller keeps the previous list while a new query is in flight).
    pub rows: Vec<SongRow>,
    /// Whether a background search is currently in flight.
    pub loading: bool,
    /// Label on the search-scope filter chip (or `None` to show the default Everything label).
    pub field_label: Option<String>,
    /// Label on the language filter chip (or `None` to show the default localized label).
    pub language_label: Option<String>,
    /// Label on the A–Z filter chip (or `None` to show the default localized label).
    pub initial_label: Option<String>,
    /// Which filter popup picker is currently open, if any.
    pub open_popup: Option<SongsFilterKind>,
    /// Options for [`Self::open_popup`].
    pub popup_options: Vec<FilterOption>,
    /// Currently selected value for [`Self::open_popup`], if any.
    pub popup_selected: Option<String>,
    /// Vertical scroll offset of the open popup picker, in pixels.
    pub popup_scroll: f32,
    /// Vertical scroll offset of the results list, in pixels.
    pub scroll: f32,
    /// Whether the user is actively dragging the results scrollbar thumb.
    pub dragging_thumb: bool,
    /// Available title initials for the TV vertical letter rail (`#`, `A`..`Z`).
    pub letters: Vec<FilterOption>,
    /// Currently selected initial filter (`None` = All), highlighted in the TV letter rail.
    pub active_initial: Option<char>,
    /// Vertical scroll offset of the TV letter rail, in pixels.
    pub rail_scroll: f32,
    /// Currently focused control for D-pad navigation, if any.
    pub focus: Option<SongsFocus>,
    /// The row whose Queue button was just pressed, and how much of the flash is left
    /// (`1.0` at the press, fading to `0.0`). Keyed by song code so it stays on its row
    /// when the list scrolls or is replaced.
    pub flash: Option<(SongCode, f32)>,
}

// Custom `Debug` so `Frame::fingerprint` hashes `caret_visible()` rather than the sub-period
// `blink_elapsed` timer inside `TextInput` — keeping on-demand rendering quiet between blinks.
impl std::fmt::Debug for SongsPanelState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SongsPanelState")
            .field("playing", &self.playing)
            .field("text", &self.input.text())
            .field("cursor", &self.input.cursor())
            .field("active", &self.input.is_active())
            .field("caret_visible", &self.input.caret_visible())
            .field("rows", &self.rows)
            .field("loading", &self.loading)
            .field("field_label", &self.field_label)
            .field("language_label", &self.language_label)
            .field("initial_label", &self.initial_label)
            .field("open_popup", &self.open_popup)
            .field("popup_options", &self.popup_options)
            .field("popup_selected", &self.popup_selected)
            .field("popup_scroll", &self.popup_scroll)
            .field("scroll", &self.scroll)
            .field("dragging_thumb", &self.dragging_thumb)
            .field("letters", &self.letters)
            .field("active_initial", &self.active_initial)
            .field("rail_scroll", &self.rail_scroll)
            .field("focus", &self.focus)
            .field("flash", &self.flash)
            .finish()
    }
}

/// The Songs panel as laid out for one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct SongsPanel {
    screen_w: f32,
    screen_h: f32,
    card: FRect,
    search_field: FRect,
    field_chip: FRect,
    language_chip: FRect,
    initial_chip: Option<FRect>,
    queue_btn: FRect,
    close_btn: FRect,
    col_header: FRect,
    rail_viewport: Option<FRect>,
    rail_btn_h: f32,
    rail_content_h: f32,
    viewport: FRect,
    row_h: f32,
    row_gap: f32,
    content_h: f32,
    state: SongsPanelState,
    pointer: Option<(f32, f32)>,
    scale: Scale,
}

impl SongsPanel {
    /// Lays the Songs panel out for a screen of `width` by `height` in backbuffer pixels at the
    /// default scale for `mode`.
    #[must_use]
    pub fn for_screen(
        width: f32,
        height: f32,
        state: SongsPanelState,
        pointer: Option<(f32, f32)>,
        mode: Mode,
    ) -> Self {
        // At a display scale of one: the height alone, as a television and a test lay it out.
        let scale = crate::scale::ui_scale(height, 1.0, mode);
        Self::with_scale(width, height, state, pointer, scale)
    }

    /// Lays the Songs panel out for a screen of `width` by `height` at an explicit `sm-ui`
    /// [`Scale`].
    #[must_use]
    pub fn with_scale(
        width: f32,
        height: f32,
        state: SongsPanelState,
        pointer: Option<(f32, f32)>,
        scale: Scale,
    ) -> Self {
        let theme = Theme::default();
        let margin_x = (width * theme.margin).round();
        let margin_y = (height * theme.margin).round();

        // The television's scale is the D-pad's layout, a letter rail instead of the A–Z chip, and
        // nothing bigger: its rows are the compact ones. At the television's own sizes a playing
        // song left room for two and a half rows on any screen, since the scale follows the
        // height; this is five, and a list that shows two songs is not a list.
        let letter_rail = scale.is_tv();
        let scale = if letter_rail {
            Scale::new(scale.px, Mode::Mouse)
        } else {
            scale
        };

        let target = scale.target();
        let gap = scale.gap();
        let pad_x = scale.pt(14.0).round();
        let pad_y = scale.pt(10.0).round();

        let max_w = scale.pt(1120.0);
        let avail_w = (width - 2.0 * margin_x).max(0.0);
        let card_w = avail_w.min(max_w);
        let card_x = ((width - card_w) / 2.0).round();
        let card_y = margin_y;

        let card_bottom = if state.playing {
            // Stop cleanly above the lyric band so lyrics underneath are never covered.
            let lyric_top = (height * theme.lyric_row_top).floor();
            let clearance = scale.pt(8.0).round();
            (lyric_top - clearance).min(lyric_top).max(card_y)
        } else {
            (height - margin_y).max(card_y)
        };
        let card_h = (card_bottom - card_y).max(0.0);
        let card = FRect::new(card_x, card_y, card_w, card_h);

        // Header row: search field (flexible) | Package | Language | A-Z | Queue | Close.
        let header_y = card.y + pad_y;
        let mut rx = card.x + card.w - pad_x;

        rx -= target;
        let close_btn = FRect::new(rx, header_y, target, target);
        rx -= gap;

        // Icon and word. Wide enough for the widest font that a build draws in, which is the one that
        // ships with the iPhone and iPad app.
        let queue_w = scale.pt(114.0);
        rx -= queue_w;
        let queue_btn = FRect::new(rx, header_y, queue_w, target);
        rx -= gap;

        let initial_chip = if letter_rail {
            // With the D-pad, the vertical letter rail replaces the A–Z header dropdown, leaving more
            // room for the search field.
            None
        } else {
            let initial_w = scale.pt(64.0);
            rx -= initial_w;
            let rect = FRect::new(rx, header_y, initial_w, target);
            rx -= gap;
            Some(rect)
        };

        let lang_w = scale.pt(110.0);
        rx -= lang_w;
        let language_chip = FRect::new(rx, header_y, lang_w, target);
        rx -= gap;

        let field_w = scale.pt(118.0);
        rx -= field_w;
        let field_chip = FRect::new(rx, header_y, field_w, target);
        rx -= gap;

        let search_x = card.x + pad_x;
        let search_w = (rx - search_x).max(scale.pt(120.0));
        let search_field = FRect::new(search_x, header_y, search_w, target);

        // Table column header + scrollable results viewport below the header row (plus a vertical
        // letter rail on TV).
        let col_header_y = header_y + target + (gap * 0.75).round();
        let col_header_h = scale.pt(if scale.is_touch() { 26.0 } else { 20.0 }).round();
        let list_y = col_header_y + col_header_h + scale.pt(4.0).round();
        let list_h = (card.y + card.h - pad_y - list_y).max(0.0);
        let row_gap = scale.pt(4.0).round();
        let rail_btn_h = target;
        let (rail_viewport, rail_content_h, viewport, col_header) = if letter_rail {
            let rail_w = scale.pt(64.0).round();
            let rail_rect = FRect::new(
                card.x + pad_x,
                col_header_y,
                rail_w,
                (card.y + card.h - pad_y - col_header_y).max(0.0),
            );
            let rail_items = 1 + state.letters.len();
            let rail_h =
                rail_items as f32 * rail_btn_h + rail_items.saturating_sub(1) as f32 * row_gap;
            let list_x = rail_rect.x + rail_rect.w + gap;
            let list_w = (card.x + card.w - pad_x - list_x).max(0.0);
            (
                Some(rail_rect),
                rail_h,
                FRect::new(list_x, list_y, list_w, list_h),
                FRect::new(list_x, col_header_y, list_w, col_header_h),
            )
        } else {
            let list_x = card.x + pad_x;
            let list_w = (card.w - 2.0 * pad_x).max(0.0);
            (
                None,
                0.0,
                FRect::new(list_x, list_y, list_w, list_h),
                FRect::new(list_x, col_header_y, list_w, col_header_h),
            )
        };

        let row_h = target;
        let content_h = if state.rows.is_empty() {
            0.0
        } else {
            state.rows.len() as f32 * row_h + (state.rows.len() - 1) as f32 * row_gap
        };

        Self {
            screen_w: width,
            screen_h: height,
            card,
            search_field,
            field_chip,
            language_chip,
            initial_chip,
            queue_btn,
            close_btn,
            col_header,
            rail_viewport,
            rail_btn_h,
            rail_content_h,
            viewport,
            row_h,
            row_gap,
            content_h,
            state,
            pointer,
            scale,
        }
    }

    /// Outer rectangle of the Songs panel card, in room pixels.
    #[must_use]
    pub fn bounds(&self) -> FRect {
        self.card
    }

    /// Rectangle of the search text field, in room pixels.
    #[must_use]
    pub fn search_field_rect(&self) -> FRect {
        self.search_field
    }

    /// Rectangle of the scrollable results viewport, in room pixels.
    #[must_use]
    pub fn viewport(&self) -> FRect {
        self.viewport
    }

    /// Total scrollable content height of the results list, in pixels.
    #[must_use]
    pub fn content_h(&self) -> f32 {
        self.content_h
    }

    /// The `sm-ui` scale this panel was laid out at.
    #[must_use]
    pub fn scale(&self) -> Scale {
        self.scale
    }

    /// The pointer position this panel was laid out with, if any.
    #[must_use]
    pub fn pointer(&self) -> Option<(f32, f32)> {
        self.pointer
    }

    /// Anchor rectangle for the given filter chip.
    #[must_use]
    pub fn filter_rect(&self, kind: SongsFilterKind) -> FRect {
        match kind {
            SongsFilterKind::Field => self.field_chip,
            SongsFilterKind::Language => self.language_chip,
            SongsFilterKind::Initial => self.initial_chip.unwrap_or(self.language_chip),
        }
    }

    /// Rectangle of the vertical TV letter rail, if shown at this scale.
    #[must_use]
    pub fn rail_viewport(&self) -> Option<FRect> {
        self.rail_viewport
    }

    /// Total scrollable content height of the TV letter rail, in pixels.
    #[must_use]
    pub fn rail_content_h(&self) -> f32 {
        self.rail_content_h
    }

    /// Builds the panel chrome and header [`Layer`].
    #[must_use]
    pub fn header_layer(&self, catalog: &sm_locale::Catalog, ui: UiTheme) -> Layer<SongsHit> {
        let s = self.scale;
        let radius = s.pt(12.0).round();
        let mut layer = Layer::new(s, ui);

        layer.fill(self.card, ui.panel, radius);
        layer.push(
            self.card,
            Kind::Outline {
                color: ui.line,
                radius,
            },
            None,
        );

        let placeholder = catalog.msg(words::SONGS_SEARCH_PLACEHOLDER);
        layer.text_field(
            self.search_field,
            &self.state.input,
            &placeholder,
            Some(Glyph::Magnifier),
            Size::Small,
            SongsHit::SearchField,
            Some(SongsHit::ClearSearch),
        );

        let field_default = catalog.msg(words::SONGS_FILTER_EVERYTHING);
        let field_label = self
            .state
            .field_label
            .as_deref()
            .unwrap_or(field_default.as_ref());
        layer.button(
            self.field_chip,
            (field_label, None),
            Style::Chip,
            self.state.field_label.is_some()
                || self.state.open_popup == Some(SongsFilterKind::Field),
            SongsHit::Filter(SongsFilterKind::Field),
        );

        let lang_default = catalog.msg(words::SONGS_FILTER_LANGUAGES);
        let lang_label = self
            .state
            .language_label
            .as_deref()
            .unwrap_or(lang_default.as_ref());
        layer.button(
            self.language_chip,
            (lang_label, None),
            Style::Chip,
            self.state.language_label.is_some()
                || self.state.open_popup == Some(SongsFilterKind::Language),
            SongsHit::Filter(SongsFilterKind::Language),
        );

        if let Some(initial_chip) = self.initial_chip {
            let init_default = catalog.msg(words::SONGS_FILTER_INITIAL);
            let init_label = self
                .state
                .initial_label
                .as_deref()
                .unwrap_or(init_default.as_ref());
            layer.button(
                initial_chip,
                (init_label, None),
                Style::Chip,
                self.state.initial_label.is_some()
                    || self.state.open_popup == Some(SongsFilterKind::Initial),
                SongsHit::Filter(SongsFilterKind::Initial),
            );
        }

        let queue_label = catalog.msg(words::QUEUE_HEADING);
        layer.button(
            self.queue_btn,
            (queue_label.as_ref(), Some(Glyph::List)),
            Style::Chip,
            false,
            SongsHit::OpenQueue,
        );

        layer.button(
            self.close_btn,
            ("", Some(Glyph::Cross)),
            Style::Plain,
            false,
            SongsHit::Close,
        );

        // Table column headings aligned with the row columns below.
        let cols = self.row_columns();
        let col_code = catalog.msg(words::SONGS_COL_CODE);
        let col_title = catalog.msg(words::SONGS_COL_TITLE);
        let col_artist = catalog.msg(words::SONGS_COL_ARTIST);
        // One step up from tiny on touch, as the rows below it are.
        let header_size = if self.scale.is_touch() {
            Size::Small
        } else {
            Size::Tiny
        };
        layer.label(
            FRect::new(
                cols.code_x,
                self.col_header.y,
                cols.code_w,
                self.col_header.h,
            ),
            &col_code,
            header_size,
            ui.dim,
            Align::Left,
        );
        layer.label(
            FRect::new(
                cols.title_x,
                self.col_header.y,
                cols.title_w,
                self.col_header.h,
            ),
            &col_title,
            header_size,
            ui.dim,
            Align::Left,
        );
        layer.label(
            FRect::new(
                cols.artist_x,
                self.col_header.y,
                cols.artist_w,
                self.col_header.h,
            ),
            &col_artist,
            header_size,
            ui.dim,
            Align::Left,
        );

        if let Some(SongsFocus::Header(index)) = self.state.focus {
            layer.restore_focus(Some(index));
        }

        layer
    }

    /// The face a result row's words are drawn in, and how much wider that is than
    /// [`Size::Small`].
    ///
    /// A touch row is the 44 pt finger target rather than the mouse's 30 pt, so on a phone the
    /// small face sat in rows half again its height and read as too small. Touch draws the row in
    /// the full face instead, which is `1 / 0.7` the small one in `sm-text` -- about the ratio the
    /// row itself grew by.
    fn row_text(&self) -> (Size, f32) {
        if self.scale.is_touch() {
            (Size::Large, 1.0 / 0.7)
        } else {
            (Size::Small, 1.0)
        }
    }

    /// Horizontal column layout shared by the table header and every result row.
    fn row_columns(&self) -> RowColumns {
        let s = self.scale;
        let sb_room = if self.content_h > self.viewport.h {
            scrollbar_hit_width(s)
        } else {
            0.0
        };
        let row_w = (self.viewport.w - sb_room).max(0.0);
        let gap = s.gap();
        let pad_x = s.pt(8.0).round();
        let (_, grow) = self.row_text();
        // Seven digits, which is how long the numbers of an installed package are.
        let code_w = s.pt(90.0 * grow);
        let len_w = s.pt(56.0 * grow);
        let check_w = s.pt(22.0);
        let btn_w = s.pt(88.0);

        let mut rx = self.viewport.x + row_w - pad_x;
        rx -= btn_w;
        let queue_x = rx;
        rx -= gap * 0.75;
        rx -= check_w;
        let check_x = rx;
        rx -= gap * 0.5;
        rx -= len_w;
        let len_x = rx;
        rx -= gap;

        let code_x = self.viewport.x + pad_x;
        let title_x = code_x + code_w + gap;
        let mid_w = (rx - title_x).max(0.0);
        let title_w = ((mid_w - gap).max(0.0) * 0.56).round();
        let artist_x = title_x + title_w + gap;
        let artist_w = (rx - artist_x).max(0.0);

        RowColumns {
            row_w,
            code_x,
            code_w,
            title_x,
            title_w,
            artist_x,
            artist_w,
            len_x,
            len_w,
            check_x,
            check_w,
            queue_x,
            btn_w,
        }
    }

    /// Builds the vertical A–Z letter rail [`ScrollView`] on TV scale, or `None` on pointer/touch.
    #[must_use]
    pub fn rail_view(
        &self,
        catalog: &sm_locale::Catalog,
        ui: UiTheme,
    ) -> Option<ScrollView<SongsHit>> {
        let vp = self.rail_viewport?;
        let s = self.scale;
        let mut content = Layer::new(s, ui);

        let max_scroll = (self.rail_content_h - vp.h).max(0.0);
        let scroll = if self.state.rail_scroll.is_finite() {
            self.state.rail_scroll.clamp(0.0, max_scroll)
        } else {
            0.0
        };

        let sb_room = if self.rail_content_h > vp.h {
            scrollbar_hit_width(s)
        } else {
            0.0
        };
        let btn_w = (vp.w - sb_room).max(0.0);

        let all_label = catalog.msg(words::SONGS_FILTER_ALL);
        let mut pressable_idx = 0usize;
        let mut focused_pressable: Option<usize> = None;

        let total = 1 + self.state.letters.len();
        for idx in 0..total {
            let ry = vp.y - scroll + idx as f32 * (self.rail_btn_h + self.row_gap);
            if ry + self.rail_btn_h < vp.y || ry > vp.y + vp.h {
                continue;
            }
            let rect = FRect::new(vp.x, ry, btn_w, self.rail_btn_h);
            let (label, hit, on) = if idx == 0 {
                (
                    all_label.as_ref(),
                    SongsHit::Letter(None),
                    self.state.active_initial.is_none(),
                )
            } else {
                let opt = &self.state.letters[idx - 1];
                let ch = opt.value.chars().next();
                (
                    opt.label.as_str(),
                    SongsHit::Letter(ch),
                    self.state.active_initial.is_some() && self.state.active_initial == ch,
                )
            };
            if self.state.focus == Some(SongsFocus::Rail(idx)) {
                focused_pressable = Some(pressable_idx);
            }
            pressable_idx += 1;
            content.button(rect, (label, None), Style::Chip, on, hit);
        }

        content.restore_focus(focused_pressable);
        Some(ScrollView::new(
            vp,
            content,
            self.rail_content_h,
            scroll,
            None,
        ))
    }

    /// Builds the clipped scrollable results [`ScrollView`].
    #[must_use]
    pub fn results_view(
        &self,
        catalog: &sm_locale::Catalog,
        ui: UiTheme,
    ) -> ScrollView<SongsHit, SongsGlyph> {
        let s = self.scale;
        let mut content = Layer::new(s, ui);

        if self.state.rows.is_empty() {
            let msg = if self.state.loading {
                catalog.msg(words::SONGS_LOADING)
            } else {
                catalog.msg(words::SONGS_EMPTY)
            };
            content.label(self.viewport, &msg, Size::Small, ui.dim, Align::Center);
            return ScrollView::new(self.viewport, content, 0.0, 0.0, Some(SongsHit::Scrollbar));
        }

        let cols = self.row_columns();
        let btn_h = (self.row_h - s.pt(6.0).round()).max(s.pt(24.0));
        let btn_inset = ((self.row_h - btn_h) / 2.0).round();

        let lbl_queue = catalog.msg(words::SONGS_ACTION_QUEUE);
        let (row_size, _) = self.row_text();

        let max_scroll = (self.content_h - self.viewport.h).max(0.0);
        let scroll = if self.state.scroll.is_finite() {
            self.state.scroll.clamp(0.0, max_scroll)
        } else {
            0.0
        };

        let mut pressable_idx = 0usize;
        let mut focused_pressable: Option<usize> = None;

        // With a mouse the whole row queues its song, not only the Queue button: the row is a
        // pressable fill under the button, so the button still wins where the two overlap. Touch
        // keeps the button alone, because a finger flicking the list lands on rows.
        let row_pressable = self.scale.mode == Mode::Mouse;
        let hover = self
            .pointer
            .filter(|&(x, y)| self.state.open_popup.is_none() && inside(self.viewport, x, y));

        for (i, song) in self.state.rows.iter().enumerate() {
            let ry = self.viewport.y - scroll + i as f32 * (self.row_h + self.row_gap);
            // Skip rows completely outside the visible viewport.
            if ry + self.row_h < self.viewport.y || ry > self.viewport.y + self.viewport.h {
                continue;
            }
            let row = FRect::new(self.viewport.x, ry, cols.row_w, self.row_h);
            let radius = s.pt(6.0).round();
            // The D-pad's row is lit and ringed whole. The ring `sm-ui` draws goes round the
            // Queue button, and the ring's color is the accent the button is filled with, so on
            // its own it marks nothing anybody can see.
            let focused_row = self.state.focus == Some(SongsFocus::Row(i));
            if row_pressable {
                let lit = focused_row || hover.is_some_and(|(x, y)| inside(row, x, y));
                content.push(
                    row,
                    Kind::Fill {
                        color: if lit { ui.line } else { ui.raised },
                        radius,
                    },
                    Some(SongsHit::Queue(i)),
                );
                pressable_idx += 1;
            } else {
                content.fill(row, if focused_row { ui.line } else { ui.raised }, radius);
            }
            if focused_row {
                // `Outline` strokes one point; stacked inward to the width of a focus ring.
                let width = s.pt(2.0).round().max(1.0);
                let step = s.pt(1.0).max(1.0);
                let mut inset = 0.0;
                while inset < width {
                    let r = FRect::new(
                        row.x + inset,
                        row.y + inset,
                        (row.w - 2.0 * inset).max(0.0),
                        (row.h - 2.0 * inset).max(0.0),
                    );
                    content.push(
                        r,
                        Kind::Outline {
                            color: ui.focus,
                            radius: (radius - inset).max(0.0),
                        },
                        None,
                    );
                    inset += step;
                }
            }

            let code_rect = FRect::new(cols.code_x, row.y, cols.code_w, row.h);
            let title_rect = FRect::new(cols.title_x, row.y, cols.title_w, row.h);
            let artist_rect = FRect::new(cols.artist_x, row.y, cols.artist_w, row.h);
            let len_rect = FRect::new(cols.len_x, row.y, cols.len_w, row.h);
            let check_rect = FRect::new(cols.check_x, row.y, cols.check_w, row.h);
            let queue_rect = FRect::new(cols.queue_x, row.y + btn_inset, cols.btn_w, btn_h);

            content.label(
                code_rect,
                &song.code.to_string(),
                row_size,
                ui.accent,
                Align::Left,
            );
            content.label(title_rect, &song.title, row_size, ui.ink, Align::Left);
            if let Some(artist) = song.artist.as_deref().filter(|a| !a.is_empty()) {
                content.label(artist_rect, artist, row_size, ui.dim, Align::Left);
            }
            if song.duration_ms > 0 {
                let dur = format_duration(song.duration_ms);
                content.label(len_rect, &dur, row_size, ui.dim, Align::Right);
            }
            if song.queued {
                content.push(
                    check_rect,
                    Kind::Picture {
                        glyph: SongsGlyph::Check,
                        color: ui.accent,
                    },
                    None,
                );
            }

            if self.state.focus == Some(SongsFocus::Row(i)) {
                focused_pressable = Some(pressable_idx);
            }
            pressable_idx += 1;
            content.button(
                queue_rect,
                (lbl_queue.as_ref(), None),
                Style::Primary,
                false,
                SongsHit::Queue(i),
            );
            // The press answers at once, before the queue does: the button lights to the ink
            // color and fades back to the accent, over the button and without a hit of its own.
            if let Some((code, left)) = self.state.flash
                && code == song.code
                && left > 0.0
            {
                let fill = sm_ui::color::mix(ui.accent, ui.ink, left.clamp(0.0, 1.0));
                // Inside a D-pad focus ring, so the flash does not hide where focus is.
                let ring = if self.state.focus == Some(SongsFocus::Row(i)) {
                    s.pt(2.0)
                } else {
                    0.0
                };
                let lit = FRect::new(
                    queue_rect.x + ring,
                    queue_rect.y + ring,
                    (queue_rect.w - 2.0 * ring).max(0.0),
                    (queue_rect.h - 2.0 * ring).max(0.0),
                );
                content.fill(lit, fill, lit.h.min(lit.w) / 2.0);
                content.label(
                    queue_rect,
                    &lbl_queue,
                    Size::Small,
                    sm_ui::color::text_on(fill),
                    Align::Center,
                );
            }
        }

        content.restore_focus(focused_pressable);
        ScrollView::new(
            self.viewport,
            content,
            self.content_h,
            scroll,
            Some(SongsHit::Scrollbar),
        )
    }

    /// Builds the open filter [`PopupPicker`], if one is open.
    #[must_use]
    pub fn popup(
        &self,
        text: &Text,
        catalog: &sm_locale::Catalog,
        ui: UiTheme,
    ) -> Option<PopupPicker<SongsHit>> {
        let kind = self.state.open_popup?;
        let anchor = self.filter_rect(kind);
        let within = FRect::new(0.0, 0.0, self.screen_w, self.screen_h);

        let default_label = match kind {
            SongsFilterKind::Field => catalog.msg(words::SONGS_FILTER_EVERYTHING).into_owned(),
            SongsFilterKind::Language | SongsFilterKind::Initial => {
                catalog.msg(words::SONGS_FILTER_ALL).into_owned()
            }
        };
        let mut items = Vec::with_capacity(self.state.popup_options.len() + 1);
        items.push(
            PopupItem::option(default_label, SongsHit::PopupOption(kind, None))
                .checked(self.state.popup_selected.is_none()),
        );
        for (i, opt) in self.state.popup_options.iter().enumerate() {
            let mut item =
                PopupItem::option(opt.label.clone(), SongsHit::PopupOption(kind, Some(i)))
                    .checked(self.state.popup_selected.as_deref() == Some(opt.value.as_str()));
            if let Some(count) = opt.count {
                item = item.detail(count.to_string());
            }
            items.push(item);
        }

        let mut picker = PopupPicker::new(
            text,
            self.scale,
            ui,
            anchor,
            within,
            &items,
            SongsHit::PopupClose,
            self.state.popup_scroll,
        );
        if let Some(SongsFocus::Popup(index)) = self.state.focus {
            picker.restore_focus(Some(index));
        }
        Some(picker)
    }

    /// Hit-tests `(x, y)` against the header, optional TV letter rail, and results list (without
    /// an open popup).
    ///
    /// Returns [`SongsHit::Outside`] when `(x, y)` lies outside [`Self::bounds`].
    #[must_use]
    pub fn hit(
        &self,
        x: f32,
        y: f32,
        catalog: &sm_locale::Catalog,
        ui: UiTheme,
    ) -> Option<SongsHit> {
        if !inside(self.card, x, y) {
            return Some(SongsHit::Outside);
        }
        if let Some(hit) = self.header_layer(catalog, ui).hit(x, y) {
            return Some(hit);
        }
        if let Some(rail) = self.rail_view(catalog, ui)
            && let Some(hit) = rail.hit(x, y)
        {
            return Some(hit);
        }
        self.results_view(catalog, ui).hit(x, y)
    }

    /// Hit-tests `(x, y)`, giving precedence to an open filter popup picker when present.
    #[must_use]
    pub fn hit_with_text(
        &self,
        x: f32,
        y: f32,
        text: &Text,
        catalog: &sm_locale::Catalog,
        ui: UiTheme,
    ) -> Option<SongsHit> {
        if let Some(popup) = self.popup(text, catalog, ui) {
            return popup.hit(x, y);
        }
        self.hit(x, y, catalog, ui)
    }

    /// Draws the panel header, clipped results list, and any open filter popup.
    pub fn draw_cached<T: RenderTarget, C>(
        &self,
        canvas: &mut Canvas<T>,
        cache: &mut TextCache<C>,
        text: &Text,
        catalog: &sm_locale::Catalog,
        ui: UiTheme,
    ) -> Result<(), sdl3::Error> {
        let popup = self.popup(text, catalog, ui);
        let underlying_pointer = if popup.is_some() { None } else { self.pointer };

        let header = self.header_layer(catalog, ui);
        header.draw_cached(canvas, cache, text, underlying_pointer)?;

        if let Some(rail) = self.rail_view(catalog, ui) {
            rail.draw_cached(canvas, cache, text, underlying_pointer, false)?;
        }

        let results = self.results_view(catalog, ui);
        results.draw_cached(
            canvas,
            cache,
            text,
            underlying_pointer,
            self.state.dragging_thumb,
        )?;

        if let Some(popup) = popup {
            popup.draw_cached(canvas, cache, text, self.pointer)?;
        }
        Ok(())
    }

    /// Ordered pressable header controls in exact left-to-right layout order.
    #[must_use]
    pub fn header_hits(&self) -> Vec<SongsHit> {
        let mut hits = Vec::with_capacity(7);
        hits.push(SongsHit::SearchField);
        if !self.state.input.is_empty() {
            hits.push(SongsHit::ClearSearch);
        }
        hits.push(SongsHit::Filter(SongsFilterKind::Field));
        hits.push(SongsHit::Filter(SongsFilterKind::Language));
        if self.initial_chip.is_some() {
            hits.push(SongsHit::Filter(SongsFilterKind::Initial));
        }
        hits.push(SongsHit::OpenQueue);
        hits.push(SongsHit::Close);
        hits
    }

    /// Index of `hit` in [`Self::header_hits`], if present.
    #[must_use]
    pub fn header_index_of(&self, hit: SongsHit) -> Option<usize> {
        self.header_hits().iter().position(|&h| h == hit)
    }

    /// Number of buttons in the TV letter rail (`0` when the rail is absent).
    fn rail_len(&self) -> usize {
        if self.rail_viewport.is_some() {
            1 + self.state.letters.len()
        } else {
            0
        }
    }

    /// Rail index corresponding to [`SongsPanelState::active_initial`] (`0` = All).
    fn active_rail_index(&self) -> usize {
        let Some(active) = self.state.active_initial else {
            return 0;
        };
        self.state
            .letters
            .iter()
            .position(|opt| opt.value.starts_with(active))
            .map_or(0, |i| i + 1)
    }

    /// Clamps `focus` to a valid control in the current layout.
    #[must_use]
    pub fn clamp_focus(&self, focus: Option<SongsFocus>) -> Option<SongsFocus> {
        let focus = focus?;
        let header_len = self.header_hits().len();
        let rail_len = self.rail_len();
        let rows_len = self.state.rows.len();
        Some(match focus {
            SongsFocus::Header(i) => SongsFocus::Header(i.min(header_len.saturating_sub(1))),
            SongsFocus::Rail(i) => {
                if rail_len > 0 {
                    SongsFocus::Rail(i.min(rail_len - 1))
                } else {
                    SongsFocus::Header(0)
                }
            }
            SongsFocus::Row(row) => {
                if rows_len > 0 {
                    SongsFocus::Row(row.min(rows_len - 1))
                } else if rail_len > 0 {
                    SongsFocus::Rail(self.active_rail_index())
                } else {
                    SongsFocus::Header(0)
                }
            }
            SongsFocus::Popup(i) => {
                if self.state.open_popup.is_some() {
                    let count = 1 + self.state.popup_options.len();
                    SongsFocus::Popup(i.min(count.saturating_sub(1)))
                } else {
                    SongsFocus::Header(0)
                }
            }
        })
    }

    /// Moves D-pad focus in `direction` strictly inside the Songs panel (header, TV letter rail,
    /// and results rows), auto-scrolling `scroll` or `rail_scroll` to keep the focused control in
    /// view.
    ///
    /// When a filter popup is open, focus stays inside the popup (Up/Down moves among options).
    #[must_use]
    pub fn move_focus(
        &self,
        direction: Direction,
        scroll: &mut ScrollState,
        rail_scroll: &mut ScrollState,
    ) -> SongsFocus {
        let header_len = self.header_hits().len();
        let rail_len = self.rail_len();
        let rows_len = self.state.rows.len();
        let current = self.clamp_focus(self.state.focus);

        if self.state.open_popup.is_some() {
            let count = 1 + self.state.popup_options.len();
            let cur = match current {
                Some(SongsFocus::Popup(i)) => i,
                _ => 0,
            };
            let next = match direction {
                Direction::Up => cur.saturating_sub(1),
                Direction::Down => (cur + 1).min(count.saturating_sub(1)),
                Direction::Left | Direction::Right => cur,
            };
            return SongsFocus::Popup(next);
        }

        let next = match current {
            None => SongsFocus::Header(0),
            Some(SongsFocus::Popup(_)) => SongsFocus::Header(0),
            Some(SongsFocus::Header(i)) => match direction {
                Direction::Left => SongsFocus::Header(i.saturating_sub(1)),
                Direction::Right => SongsFocus::Header((i + 1).min(header_len.saturating_sub(1))),
                Direction::Up => SongsFocus::Header(i),
                Direction::Down => {
                    if i == 0 && rail_len > 0 && rows_len == 0 {
                        SongsFocus::Rail(self.active_rail_index())
                    } else if rows_len > 0 {
                        SongsFocus::Row(0)
                    } else if rail_len > 0 {
                        SongsFocus::Rail(self.active_rail_index())
                    } else {
                        SongsFocus::Header(i)
                    }
                }
            },
            Some(SongsFocus::Rail(idx)) => match direction {
                Direction::Up => {
                    if idx > 0 {
                        SongsFocus::Rail(idx - 1)
                    } else {
                        SongsFocus::Header(0)
                    }
                }
                Direction::Down => {
                    if idx + 1 < rail_len {
                        SongsFocus::Rail(idx + 1)
                    } else {
                        SongsFocus::Rail(idx)
                    }
                }
                Direction::Right => {
                    if rows_len > 0 {
                        let step = self.row_h + self.row_gap;
                        let top_row = if step > 0.0 {
                            (self.state.scroll / step).floor().max(0.0) as usize
                        } else {
                            0
                        };
                        SongsFocus::Row(top_row.min(rows_len - 1))
                    } else {
                        SongsFocus::Rail(idx)
                    }
                }
                Direction::Left => SongsFocus::Rail(idx),
            },
            Some(SongsFocus::Row(row)) => match direction {
                Direction::Left => {
                    if rail_len > 0 {
                        SongsFocus::Rail(self.active_rail_index())
                    } else {
                        SongsFocus::Row(row)
                    }
                }
                Direction::Right => SongsFocus::Row(row),
                Direction::Up => {
                    if row > 0 {
                        SongsFocus::Row(row - 1)
                    } else {
                        SongsFocus::Header(0)
                    }
                }
                Direction::Down => {
                    if row + 1 < rows_len {
                        SongsFocus::Row(row + 1)
                    } else {
                        SongsFocus::Row(row)
                    }
                }
            },
        };

        match next {
            SongsFocus::Row(row) => {
                scroll.set_bounds(self.viewport.h, self.content_h);
                let top = row as f32 * (self.row_h + self.row_gap);
                scroll.ensure_visible(top, self.row_h, self.scale.gap());
            }
            SongsFocus::Rail(idx) => {
                if let Some(vp) = self.rail_viewport {
                    rail_scroll.set_bounds(vp.h, self.rail_content_h);
                    let top = idx as f32 * (self.rail_btn_h + self.row_gap);
                    rail_scroll.ensure_visible(top, self.rail_btn_h, self.scale.gap());
                }
            }
            SongsFocus::Header(_) | SongsFocus::Popup(_) => {}
        }

        next
    }

    /// The result row at the top of the list as it is scrolled, or `None` with no results.
    ///
    /// Where the D-pad lands when it jumps into the list rather than walking down to it, so the
    /// list does not scroll away from what somebody was looking at.
    #[must_use]
    pub fn top_row(&self) -> Option<usize> {
        let last = self.state.rows.len().checked_sub(1)?;
        let step = self.row_h + self.row_gap;
        let row = if step > 0.0 {
            (self.state.scroll / step).ceil().max(0.0) as usize
        } else {
            0
        };
        Some(row.min(last))
    }

    /// Moves a page through the results, for a Page Up or Page Down key.
    ///
    /// A page is the rows that fit, less one kept for context. A focused row moves by that many and
    /// stays in view, so the D-pad carries on from where the page landed; with no row focused, the
    /// list scrolls. Returns the new focus, or `None` where the focus is unchanged.
    pub fn page(&self, direction: Direction, scroll: &mut ScrollState) -> Option<SongsFocus> {
        let pitch = self.row_h + self.row_gap;
        let per_page = page_rows(self.viewport.h, pitch);
        let rows_len = self.state.rows.len();
        scroll.set_bounds(self.viewport.h, self.content_h);
        if self.state.open_popup.is_none()
            && rows_len > 0
            && let Some(SongsFocus::Row(row)) = self.clamp_focus(self.state.focus)
        {
            let next = page_step(row, per_page, rows_len, direction);
            scroll.ensure_visible(next as f32 * pitch, self.row_h, self.scale.gap());
            return Some(SongsFocus::Row(next));
        }
        scroll.scroll_by(page_sign(direction) * per_page as f32 * pitch);
        None
    }

    /// Resolves the currently focused control into its [`SongsHit`], for D-pad OK activation.
    #[must_use]
    pub fn focused_hit(&self) -> Option<SongsHit> {
        match self.clamp_focus(self.state.focus)? {
            SongsFocus::Header(i) => self.header_hits().get(i).copied(),
            SongsFocus::Rail(idx) => {
                if idx == 0 {
                    Some(SongsHit::Letter(None))
                } else {
                    self.state
                        .letters
                        .get(idx - 1)
                        .map(|opt| SongsHit::Letter(opt.value.chars().next()))
                }
            }
            SongsFocus::Row(row) => (row < self.state.rows.len()).then_some(SongsHit::Queue(row)),
            SongsFocus::Popup(idx) => {
                let kind = self.state.open_popup?;
                if idx == 0 {
                    Some(SongsHit::PopupOption(kind, None))
                } else if idx <= self.state.popup_options.len() {
                    Some(SongsHit::PopupOption(kind, Some(idx - 1)))
                } else {
                    None
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct RowColumns {
    row_w: f32,
    code_x: f32,
    code_w: f32,
    title_x: f32,
    title_w: f32,
    artist_x: f32,
    artist_w: f32,
    len_x: f32,
    len_w: f32,
    check_x: f32,
    check_w: f32,
    queue_x: f32,
    btn_w: f32,
}

/// How many rows a page key moves: the rows that fit in `viewport_h`, less one kept for context,
/// and never none.
pub(crate) fn page_rows(viewport_h: f32, pitch: f32) -> usize {
    if pitch <= 0.0 {
        return 1;
    }
    ((viewport_h / pitch).floor() as usize)
        .saturating_sub(1)
        .max(1)
}

/// `row` moved a page of `per_page` in `direction`, held inside `0..len`. `len` is never zero.
pub(crate) fn page_step(row: usize, per_page: usize, len: usize, direction: Direction) -> usize {
    match direction {
        Direction::Down => (row + per_page).min(len - 1),
        _ => row.saturating_sub(per_page).min(len - 1),
    }
}

/// `1.0` for a page down and `-1.0` for a page up.
pub(crate) fn page_sign(direction: Direction) -> f32 {
    if matches!(direction, Direction::Down) {
        1.0
    } else {
        -1.0
    }
}

fn format_duration(duration_ms: u32) -> String {
    let total_secs = duration_ms / 1000;
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    format!("{mins}:{secs:02}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use sm_locale::Locale;

    #[test]
    fn a_page_is_the_rows_that_fit_less_one_and_never_none() {
        assert_eq!(page_rows(400.0, 40.0), 9);
        assert_eq!(page_rows(399.0, 40.0), 8);
        assert_eq!(page_rows(30.0, 40.0), 1);
        assert_eq!(page_rows(400.0, 0.0), 1);
    }

    /// A list that shows two songs is not a list. While a song plays the panel stops above the
    /// lyrics, which leaves the least room it ever has; the D-pad's layout once fitted two and a
    /// half rows there on every screen.
    #[test]
    fn a_playing_song_leaves_room_for_five_results() {
        for (w, h) in [
            (1280.0, 720.0),
            (1920.0, 1080.0),
            (2560.0, 1080.0),
            (3840.0, 2160.0),
        ] {
            for mode in [Mode::Mouse, Mode::Tv] {
                let panel = SongsPanel::for_screen(w, h, base_state(true), None, mode);
                let rows = panel.viewport().h / (panel.row_h + panel.row_gap);
                assert!(rows >= 5.0, "{w}x{h} {mode:?}: {rows:.1} rows");
            }
        }
    }

    #[test]
    fn the_top_row_is_the_first_one_wholly_in_view() {
        let mut state = base_state(false);
        let panel = SongsPanel::for_screen(1280.0, 720.0, state.clone(), None, Mode::Mouse);
        assert_eq!(panel.top_row(), Some(0));
        let pitch = panel.row_h + panel.row_gap;
        state.scroll = pitch * 1.5;
        let panel = SongsPanel::for_screen(1280.0, 720.0, state.clone(), None, Mode::Mouse);
        assert_eq!(panel.top_row(), Some(2.min(state.rows.len() - 1)));
        state.rows.clear();
        let panel = SongsPanel::for_screen(1280.0, 720.0, state, None, Mode::Mouse);
        assert_eq!(panel.top_row(), None);
    }

    #[test]
    fn a_page_step_stops_at_either_end() {
        assert_eq!(page_step(0, 9, 30, Direction::Down), 9);
        assert_eq!(page_step(25, 9, 30, Direction::Down), 29);
        assert_eq!(page_step(12, 9, 30, Direction::Up), 3);
        assert_eq!(page_step(4, 9, 30, Direction::Up), 0);
    }

    fn sample_rows() -> Vec<SongRow> {
        vec![
            SongRow {
                code: SongCode::new(1001),
                title: "Bohemian Rhapsody".to_owned(),
                artist: Some("Queen".to_owned()),
                duration_ms: 355_000,
                queued: true,
            },
            SongRow {
                code: SongCode::new(1002),
                title: "Evidências".to_owned(),
                artist: Some("Chitãozinho & Xororó".to_owned()),
                duration_ms: 279_000,
                queued: false,
            },
            SongRow {
                code: SongCode::new(2001),
                title: "Garota de Ipanema".to_owned(),
                artist: Some("Tom Jobim".to_owned()),
                duration_ms: 192_000,
                queued: false,
            },
        ]
    }

    fn base_state(playing: bool) -> SongsPanelState {
        SongsPanelState {
            playing,
            input: TextInput::new(),
            rows: sample_rows(),
            loading: false,
            field_label: None,
            language_label: None,
            initial_label: None,
            open_popup: None,
            popup_options: Vec::new(),
            popup_selected: None,
            popup_scroll: 0.0,
            scroll: 0.0,
            dragging_thumb: false,
            letters: vec![
                FilterOption {
                    value: "#".to_owned(),
                    label: "0\u{2013}9".to_owned(),
                    count: Some(4),
                },
                FilterOption {
                    value: "B".to_owned(),
                    label: "B".to_owned(),
                    count: Some(12),
                },
                FilterOption {
                    value: "E".to_owned(),
                    label: "E".to_owned(),
                    count: Some(8),
                },
            ],
            active_initial: None,
            rail_scroll: 0.0,
            focus: None,
            flash: None,
        }
    }

    /// A pressed Queue button lights over its own row only, fades back to the accent, and never
    /// takes the press away from the button underneath it.
    #[test]
    fn a_pressed_queue_button_flashes_on_its_row() {
        let theme = Theme::default();
        let ui = theme.ui();
        let catalog = words::messages(Locale::English);
        let fills = |flash: Option<(SongCode, f32)>| {
            let state = SongsPanelState {
                flash,
                ..base_state(false)
            };
            let panel = SongsPanel::for_screen(1280.0, 720.0, state, None, Mode::Mouse);
            let results = panel.results_view(catalog, ui);
            let lit: Vec<(FRect, Rgb)> = results
                .content
                .widgets
                .iter()
                .filter_map(|w| match w.kind {
                    Kind::Fill { color, .. } if w.hit.is_none() && color != ui.raised => {
                        Some((w.rect, color))
                    }
                    _ => None,
                })
                .collect();
            let button = results
                .content
                .widgets
                .iter()
                // The button, not the row: with a mouse the row answers the same hit.
                .find(|w| {
                    w.hit == Some(SongsHit::Queue(1)) && matches!(w.kind, Kind::Button { .. })
                })
                .map(|w| w.rect)
                .expect("row 1 has a Queue button");
            (lit, button, results)
        };

        let (none, _, _) = fills(None);
        assert!(none.is_empty(), "no flash, no overlay");

        let second = sample_rows()[1].code;
        let (lit, button, results) = fills(Some((second, 1.0)));
        assert_eq!(lit.len(), 1, "one row lights");
        assert_eq!(lit[0].0, button, "over that row's own button");
        assert_eq!(lit[0].1, ui.ink, "a fresh press is the ink color");
        let centre = (button.x + button.w / 2.0, button.y + button.h / 2.0);
        assert_eq!(
            results.content.hit(centre.0, centre.1),
            Some(SongsHit::Queue(1)),
            "the overlay must not swallow a second press"
        );

        let (half, _, _) = fills(Some((second, 0.5)));
        assert_eq!(half[0].1, sm_ui::color::mix(ui.accent, ui.ink, 0.5));

        let (spent, _, _) = fills(Some((second, 0.0)));
        assert!(spent.is_empty(), "a spent flash draws nothing");
    }

    /// While a song is playing, the Songs panel must stop above `Theme::lyric_row_top` at every
    /// resolution and input scale so the lyrics underneath are never covered.
    #[test]
    fn playing_panel_stops_above_lyric_row_top() {
        let theme = Theme::default();
        for (w, h, mode) in [
            (1280.0, 720.0, Mode::Mouse),
            (1280.0, 720.0, Mode::Touch),
            (1920.0, 1080.0, Mode::Mouse),
            (1920.0, 1080.0, Mode::Tv),
        ] {
            let panel = SongsPanel::for_screen(w, h, base_state(true), None, mode);
            let bottom = panel.bounds().y + panel.bounds().h;
            let lyric_top = h * theme.lyric_row_top;
            assert!(
                bottom <= lyric_top,
                "{w}x{h} {mode:?}: panel bottom {bottom} intrudes into lyric_row_top {lyric_top}"
            );
            assert!(panel.bounds().h > 0.0);
        }
    }

    /// When idle, the panel expands to use the full safe height (tallest possible browsing area).
    #[test]
    fn idle_panel_uses_full_safe_height() {
        let playing = SongsPanel::for_screen(1280.0, 720.0, base_state(true), None, Mode::Mouse);
        let idle = SongsPanel::for_screen(1280.0, 720.0, base_state(false), None, Mode::Mouse);
        assert!(
            idle.bounds().h > playing.bounds().h * 2.0,
            "idle height {} should be much taller than playing height {}",
            idle.bounds().h,
            playing.bounds().h
        );
    }

    /// The highlight is drawn on the control it names at every scale, not only the television's: a
    /// remote's D-pad works in a desktop's window too.
    #[test]
    fn the_highlight_lands_on_its_control_at_every_scale() {
        let theme = Theme::default();
        let ui = theme.ui();
        let catalog = words::messages(Locale::English);
        for (w, h, mode) in [(1280.0, 720.0, Mode::Mouse), (1920.0, 1080.0, Mode::Tv)] {
            let mut state = base_state(false);
            state.focus = Some(SongsFocus::Header(0));
            let panel = SongsPanel::for_screen(w, h, state.clone(), None, mode);
            let header = panel.header_layer(catalog, ui);
            assert_eq!(
                header.focused().and_then(|w| w.hit),
                Some(SongsHit::SearchField),
                "{mode:?}"
            );
            state.focus = Some(SongsFocus::Row(1));
            let panel = SongsPanel::for_screen(w, h, state, None, mode);
            let results = panel.results_view(catalog, ui);
            assert_eq!(
                results.content.focused().and_then(|w| w.hit),
                Some(SongsHit::Queue(1)),
                "{mode:?}"
            );
        }
    }

    #[test]
    fn header_and_row_hits_resolve_cleanly() {
        let theme = Theme::default();
        let ui = theme.ui();
        let catalog = words::messages(Locale::English);
        let panel = SongsPanel::for_screen(1280.0, 720.0, base_state(false), None, Mode::Mouse);

        // Outside the card -> Outside.
        assert_eq!(panel.hit(2.0, 2.0, catalog, ui), Some(SongsHit::Outside));

        // Search field center -> SearchField.
        let sf = panel.search_field_rect();
        assert_eq!(
            panel.hit(sf.x + sf.w / 2.0, sf.y + sf.h / 2.0, catalog, ui),
            Some(SongsHit::SearchField)
        );

        // Filter chips -> Filter(kind).
        for kind in [
            SongsFilterKind::Field,
            SongsFilterKind::Language,
            SongsFilterKind::Initial,
        ] {
            let r = panel.filter_rect(kind);
            assert_eq!(
                panel.hit(r.x + r.w / 2.0, r.y + r.h / 2.0, catalog, ui),
                Some(SongsHit::Filter(kind))
            );
        }

        // Results have Queue action, separate title/artist labels, and a checkmark on queued rows.
        let results = panel.results_view(catalog, ui);
        assert!(
            results
                .content
                .widgets
                .iter()
                .any(|w| w.hit == Some(SongsHit::Queue(0)))
        );
        assert!(results.content.widgets.iter().any(|w| matches!(
            &w.kind,
            Kind::Label { text, .. } if text == "Bohemian Rhapsody"
        )));
        assert!(results.content.widgets.iter().any(|w| matches!(
            &w.kind,
            Kind::Label { text, .. } if text == "Queen"
        )));
        assert_eq!(
            results
                .content
                .widgets
                .iter()
                .filter(|w| matches!(
                    w.kind,
                    Kind::Picture {
                        glyph: SongsGlyph::Check,
                        ..
                    }
                ))
                .count(),
            1,
            "only the one queued row carries a checkmark"
        );
    }

    /// With a mouse, a click anywhere on a result row queues it; touch keeps the button alone.
    #[test]
    fn a_mouse_click_anywhere_on_a_row_queues_it() {
        let ui = Theme::default().ui();
        let catalog = words::messages(Locale::English);
        for (mode, expected) in [(Mode::Mouse, Some(SongsHit::Queue(1))), (Mode::Touch, None)] {
            let panel = SongsPanel::for_screen(1280.0, 720.0, base_state(false), None, mode);
            let cols = panel.row_columns();
            let vp = panel.viewport();
            let row_y = vp.y + panel.row_h + panel.row_gap + panel.row_h / 2.0;
            for x in [
                cols.code_x + 2.0,
                cols.title_x + cols.title_w / 2.0,
                cols.artist_x + 2.0,
            ] {
                assert_eq!(
                    panel.hit(x, row_y, catalog, ui),
                    expected,
                    "{mode:?} at x={x}"
                );
            }
            // The button itself queues in every mode.
            let bx = cols.queue_x + cols.btn_w / 2.0;
            assert_eq!(
                panel.hit(bx, row_y, catalog, ui),
                Some(SongsHit::Queue(1)),
                "{mode:?}: the Queue button"
            );
        }
    }

    /// A touch row is taller than a mouse row, so its words are drawn in the larger face.
    #[test]
    fn touch_rows_draw_their_words_in_the_full_face() {
        let ui = Theme::default().ui();
        let catalog = words::messages(Locale::English);
        for (mode, expected) in [(Mode::Mouse, Size::Small), (Mode::Touch, Size::Large)] {
            let panel = SongsPanel::for_screen(1280.0, 720.0, base_state(false), None, mode);
            let results = panel.results_view(catalog, ui);
            let title = results
                .content
                .widgets
                .iter()
                .find_map(|w| match &w.kind {
                    Kind::Label { text, size, .. } if text == "Bohemian Rhapsody" => Some(*size),
                    _ => None,
                })
                .expect("title label");
            assert_eq!(title, expected, "{mode:?}");
        }
    }

    #[test]
    fn tv_scale_shows_letter_rail_and_dpad_traverses_every_control_in_layout_order() {
        let mut state = base_state(false);
        let mut scroll = ScrollState::new();
        let mut rail_scroll = ScrollState::new();

        // TV scale lays out the vertical letter rail to the left of the results viewport.
        let panel = SongsPanel::for_screen(1920.0, 1080.0, state.clone(), None, Mode::Tv);
        let rail = panel.rail_viewport().expect("TV scale has letter rail");
        assert!(rail.x + rail.w <= panel.viewport().x);

        // Mouse scale has no letter rail.
        let mouse_panel = SongsPanel::for_screen(1280.0, 720.0, state.clone(), None, Mode::Mouse);
        assert!(mouse_panel.rail_viewport().is_none());

        let step = |state: &mut SongsPanelState,
                    scroll: &mut ScrollState,
                    rail_scroll: &mut ScrollState,
                    dir: Direction| {
            state.scroll = scroll.offset();
            state.rail_scroll = rail_scroll.offset();
            let panel = SongsPanel::for_screen(1920.0, 1080.0, state.clone(), None, Mode::Tv);
            let next = panel.move_focus(dir, scroll, rail_scroll);
            state.focus = Some(next);
            state.scroll = scroll.offset();
            state.rail_scroll = rail_scroll.offset();
            let panel = SongsPanel::for_screen(1920.0, 1080.0, state.clone(), None, Mode::Tv);
            panel.focused_hit()
        };

        // Header order on TV (no Initial chip because the letter rail replaces it):
        // SearchField -> Field -> Language -> OpenQueue -> Close.
        assert_eq!(
            step(&mut state, &mut scroll, &mut rail_scroll, Direction::Right),
            Some(SongsHit::SearchField)
        );
        assert_eq!(
            step(&mut state, &mut scroll, &mut rail_scroll, Direction::Right),
            Some(SongsHit::Filter(SongsFilterKind::Field))
        );
        assert_eq!(
            step(&mut state, &mut scroll, &mut rail_scroll, Direction::Right),
            Some(SongsHit::Filter(SongsFilterKind::Language))
        );
        assert_eq!(
            step(&mut state, &mut scroll, &mut rail_scroll, Direction::Right),
            Some(SongsHit::OpenQueue)
        );
        assert_eq!(
            step(&mut state, &mut scroll, &mut rail_scroll, Direction::Right),
            Some(SongsHit::Close)
        );

        // Down from header enters Row 0 (Queue); Down moves to Row 1; Left walks into the TV rail.
        assert_eq!(
            step(&mut state, &mut scroll, &mut rail_scroll, Direction::Down),
            Some(SongsHit::Queue(0))
        );
        assert_eq!(
            step(&mut state, &mut scroll, &mut rail_scroll, Direction::Down),
            Some(SongsHit::Queue(1))
        );
        assert_eq!(
            step(&mut state, &mut scroll, &mut rail_scroll, Direction::Left),
            Some(SongsHit::Letter(None))
        );

        // Down along the letter rail visits All -> # -> B -> E.
        assert_eq!(
            step(&mut state, &mut scroll, &mut rail_scroll, Direction::Down),
            Some(SongsHit::Letter(Some('#')))
        );
        assert_eq!(
            step(&mut state, &mut scroll, &mut rail_scroll, Direction::Down),
            Some(SongsHit::Letter(Some('B')))
        );
        assert_eq!(
            step(&mut state, &mut scroll, &mut rail_scroll, Direction::Down),
            Some(SongsHit::Letter(Some('E')))
        );
        // Right from the rail returns to the results rows.
        assert_eq!(
            step(&mut state, &mut scroll, &mut rail_scroll, Direction::Right),
            Some(SongsHit::Queue(0))
        );
    }
}
