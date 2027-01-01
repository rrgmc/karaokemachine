//! The native Queue panel and the shared queue row layout.
//!
//! **Pure layout, like [`crate::songs_panel`], [`crate::bar`], [`crate::menu`], and
//! [`crate::keypad`].** Nothing here opens a font or touches SDL, so every layout test runs on a
//! machine with no display.
//!
//! **One row layout.** Both the lightweight `Q` queue overlay in [`crate::draw`] and the
//! interactive [`QueuePanel`] here lay out place, song, singer, and wait through
//! [`layout_queue_rows`], so the two surfaces never drift apart.
//!
//! **Band rule.** While a song is playing, the panel pulls down from the top and stops above
//! [`Theme::lyric_row_top`] so timed lyrics and video/MP3+G words underneath are never covered.
//! While idle, it expands to the full safe height of the screen.

use km_queue::queue::QueueEntry;
use km_queue::wait::Wait;
use sdl3::render::{Canvas, FRect, RenderTarget};
use sm_text::{Text, TextCache};
use sm_ui::{
    Align, Direction, Glyph, Grid, Kind, Layer, Mode, Picture, Rgb, Scale, ScrollState, ScrollView,
    Shapes, Size, Style, Theme as UiTheme, inside, scrollbar_hit_width,
};
use unicode_width::UnicodeWidthStr;

use crate::draw::{ellipsize, fit_chars};
use crate::theme::Theme;
use crate::words;

/// The most of a queue row's text width that the singer's name may take.
///
/// The title and artist take whatever the singer and the wait leave.
pub(crate) const QUEUE_SINGER_SHARE: f32 = 0.3;

/// The gap between two columns of a queue row, in characters of the small face.
pub(crate) const QUEUE_COLUMN_GAP_CHARS: usize = 2;

/// How wide a character of the wait and singer columns is, as a part of its point size.
///
/// More than the half that the rest of the display counts with: these columns are as wide as their
/// longest text, so in a wide font a half cuts that text off.
const QUEUE_COLUMN_CHAR: f32 = 0.64;

/// One laid-out queue row: place, song, singer, and rough wait.
///
/// Produced by [`layout_queue_rows`] for both the `Q` queue overlay and [`QueuePanel`] so the two
/// surfaces share one column layout and text formatting.
#[derive(Debug, Clone, PartialEq)]
pub struct QueueRowLayout {
    /// Queue entry id (`QueueEntry::id`).
    pub id: u64,
    /// Zero-based index in the queue.
    pub index: usize,
    /// Formatted `"{place}.  {title} — {artist}"`, ellipsized to fit the song column.
    pub song: String,
    /// Where the title sits in [`Self::song`], in bytes, so it can be drawn in its own color. Runs
    /// to the end of [`Self::song`] when the ellipsis fell inside the title.
    pub title: std::ops::Range<usize>,
    /// Optional singer name, ellipsized to fit the singer column.
    pub singer: Option<String>,
    /// Formatted wait label (e.g. `"~5 min"` or `"< 1 min"`).
    pub wait: String,
    /// Left edge of the song column (left-aligned).
    pub song_x: f32,
    /// Width of the song column.
    pub song_w: f32,
    /// Left edge of the singer column.
    pub singer_x: f32,
    /// Width of the singer column (`0.0` when no row has a singer).
    pub singer_w: f32,
    /// Right edge of the singer column (singer is right-aligned here).
    pub singer_right_x: f32,
    /// Left edge of the wait column.
    pub wait_x: f32,
    /// Width of the wait column.
    pub wait_w: f32,
    /// Right edge of the wait column (wait is right-aligned here).
    pub wait_right_x: f32,
}

/// A queued song's wait, worded for the overlay and Queue panel.
#[must_use]
pub(crate) fn wait_label(catalog: &sm_locale::Catalog, wait: Wait) -> String {
    match wait {
        Wait::Soon => catalog.msg(words::QUEUE_WAIT_SOON).into_owned(),
        Wait::Minutes(minutes) => catalog
            .msg_with(
                words::QUEUE_WAIT_MINUTES,
                &[("minutes", i64::from(minutes).into())],
            )
            .into_owned(),
    }
}

/// The queue count header: songs waiting in the queue, plus requests waiting behind them when any.
///
/// The second half is left out where nothing waits, so a machine with no requests reads as it
/// always did.
#[must_use]
pub(crate) fn queue_count(
    catalog: &sm_locale::Catalog,
    queued: usize,
    requests_waiting: usize,
) -> String {
    let queued = catalog.msg_with(words::QUEUE_WAITING, &[("count", (queued as i64).into())]);
    if requests_waiting == 0 {
        return queued.into_owned();
    }
    let behind = catalog.msg_with(
        words::QUEUE_REQUESTS,
        &[("count", (requests_waiting as i64).into())],
    );
    format!("{queued}  ·  {behind}")
}

/// Lays out queue rows (place, song, singer, wait) into horizontal columns inside `[x, x + width]`.
///
/// Shared by both the `Q` queue overlay and the interactive [`QueuePanel`] so the two surfaces
/// never drift apart.
#[must_use]
pub fn layout_queue_rows(
    entries: &[QueueEntry],
    remaining_ms: u32,
    x: f32,
    width: f32,
    text_px: f32,
    small_px: f32,
    catalog: &sm_locale::Catalog,
) -> Vec<QueueRowLayout> {
    if entries.is_empty() {
        return Vec::new();
    }

    let right_x = x + width;

    // The wait column is as wide as the longest wait on show, so every wait ends on one edge and
    // every singer's name ends on another.
    let waits: Vec<String> = km_queue::wait::ahead_ms(entries)
        .map(|ahead_ms| wait_label(catalog, Wait::of(remaining_ms, ahead_ms)))
        .collect();
    let wait_chars = waits.iter().map(|wait| wait.width()).max().unwrap_or(0);
    let wait_w = (wait_chars + QUEUE_COLUMN_GAP_CHARS) as f32 * small_px * QUEUE_COLUMN_CHAR;
    let singer_right_x = right_x - wait_w;

    // The singer column is as wide as the longest name on show, up to a cap, and the title takes
    // the rest. A short name therefore leaves the title most of the row.
    let longest_singer = entries
        .iter()
        .filter_map(|entry| entry.singer.as_deref())
        .map(|singer| singer.width())
        .max()
        .unwrap_or(0);
    let singer_chars = longest_singer.min(fit_chars(width * QUEUE_SINGER_SHARE, small_px));
    let singer_w = if singer_chars == 0 {
        0.0
    } else {
        (singer_chars + QUEUE_COLUMN_GAP_CHARS) as f32 * small_px * QUEUE_COLUMN_CHAR
    };
    let song_w = (width - wait_w - singer_w).max(0.0);
    let left_chars = ((width - wait_w - singer_w) / (text_px * 0.5)).max(12.0) as usize;
    let singer_x = (singer_right_x - singer_w).max(x);
    let wait_x = (right_x - wait_w).max(x);

    entries
        .iter()
        .zip(waits)
        .enumerate()
        .map(|(index, (entry, wait))| {
            // The place and no song number. A singer looks for their turn, and a song number only
            // queues a song.
            let place = format!("{}.  ", index + 1);
            let mut left = format!("{place}{}", entry.title);
            if let Some(artist) = &entry.artist
                && !artist.is_empty()
            {
                left.push_str(" — ");
                left.push_str(artist);
            }
            let song = ellipsize(&left, left_chars);
            QueueRowLayout {
                id: entry.id,
                index,
                title: title_range(&song, &place, &entry.title),
                song,
                singer: entry
                    .singer
                    .as_deref()
                    .map(|singer| ellipsize(singer, singer_chars)),
                wait,
                song_x: x,
                song_w,
                singer_x,
                singer_w,
                singer_right_x,
                wait_x,
                wait_w,
                wait_right_x: right_x,
            }
        })
        .collect()
}

/// Where `title` sits in `song`, which opens with `place`: the whole title when it survived the
/// ellipsis, and everything after the place when the ellipsis fell inside it.
fn title_range(song: &str, place: &str, title: &str) -> std::ops::Range<usize> {
    if !song.starts_with(place) {
        return 0..0;
    }
    let start = place.len();
    if song[start..].starts_with(title) {
        start..start + title.len()
    } else {
        start..song.len()
    }
}

impl QueueRowLayout {
    /// The row's words as three runs: the place, the title, and the rest (` — artist`).
    ///
    /// The title is the one a person scans for, so both the overlay and the panel draw it in the
    /// highlight color and the other two around it.
    #[must_use]
    pub fn song_runs(&self) -> [&str; 3] {
        let title = self.title.clone();
        match (
            self.song.get(..title.start),
            self.song.get(title.clone()),
            self.song.get(title.end..),
        ) {
            (Some(place), Some(title), Some(rest)) => [place, title, rest],
            _ => ["", self.song.as_str(), ""],
        }
    }
}

/// Vector glyphs for [`QueuePanel`]: every built-in [`Glyph`] plus an upward chevron for moving a
/// queue entry earlier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueGlyph {
    /// Any built-in `sm-ui` glyph.
    Base(Glyph),
    /// A chevron pointing up: move earlier in the queue.
    ChevronUp,
    /// Two beamed eighth notes: open the Songs panel, as on the toolbar.
    Notes,
}

impl From<Glyph> for QueueGlyph {
    fn from(glyph: Glyph) -> Self {
        Self::Base(glyph)
    }
}

impl Picture for QueueGlyph {
    fn draw(self, pen: &mut Shapes, r: FRect, color: Rgb) {
        match self {
            Self::Base(glyph) => glyph.draw(pen, r, color),
            Self::ChevronUp => {
                let g = Grid::new(r);
                pen.stroke(
                    &[g.p(5.0, 15.0), g.p(12.0, 8.0), g.p(19.0, 15.0)],
                    false,
                    g.line(),
                    color,
                );
            }
            Self::Notes => crate::bar::draw_notes(pen, r, color),
        }
    }
}

/// One waiting singer request shown in [`QueuePanel`] while the room takes requests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestRow {
    /// Opaque request id passed to `km_api::ops::accept_request` / `decline_request`.
    pub id: u64,
    /// Song title.
    pub title: String,
    /// Performer, if recorded.
    pub artist: Option<String>,
    /// Singer name (or guest label), if known.
    pub singer: Option<String>,
}

/// What a press or hover on the Queue panel landed on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueHit {
    /// Switch to the Songs search panel.
    OpenSongs,
    /// The close button on the header row.
    Close,
    /// The list scrollbar gutter.
    Scrollbar,
    /// Move queue entry `entry_id` one place earlier (`index` -> `index - 1`).
    MoveUp {
        /// Queue entry id.
        entry_id: u64,
        /// Current zero-based index in the queue.
        index: usize,
    },
    /// Move queue entry `entry_id` one place later (`index` -> `index + 1`).
    MoveDown {
        /// Queue entry id.
        entry_id: u64,
        /// Current zero-based index in the queue.
        index: usize,
    },
    /// Remove queue entry `entry_id` from the queue.
    Remove(u64),
    /// Accept waiting request `request_id` into the queue.
    AcceptRequest(u64),
    /// Decline waiting request `request_id`.
    DeclineRequest(u64),
    /// Click outside the Queue panel card to dismiss the panel.
    Outside,
}

/// Which interactive control in [`QueuePanel`] currently holds D-pad focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueFocus {
    /// Header button (`0` = Songs, `1` = Close).
    Header(usize),
    /// Action button on a waiting queue row (`row` in `0..queue.len()`, `col` in that row's buttons).
    QueueRow {
        /// Zero-based index in the queue.
        row: usize,
        /// Zero-based button index on that row (left to right among present buttons).
        col: usize,
    },
    /// Action button on a waiting request row (`row` in `0..requests.len()`, `col` `0` = Accept, `1` = Decline).
    RequestRow {
        /// Zero-based index in the waiting requests list.
        row: usize,
        /// Zero-based button index (`0` = Accept, `1` = Decline).
        col: usize,
    },
}

/// Snapshot of Queue panel state laid out for one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct QueuePanelState {
    /// Whether a song is currently playing (constrains the panel above `Theme::lyric_row_top`).
    pub playing: bool,
    /// Remaining milliseconds in the currently playing song (for rough wait times).
    pub remaining_ms: u32,
    /// Waiting entries in the queue, in play order.
    pub queue: Vec<QueueEntry>,
    /// Whether the room is taking requests (hides the Requests section when `false`).
    pub accepting_requests: bool,
    /// Requests currently waiting for the host, oldest first.
    pub requests: Vec<RequestRow>,
    /// Vertical scroll offset of the list, in pixels.
    pub scroll: f32,
    /// Whether the user is actively dragging the scrollbar thumb.
    pub dragging_thumb: bool,
    /// Currently focused control for D-pad navigation, if any.
    pub focus: Option<QueueFocus>,
}

/// The Queue panel as laid out for one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct QueuePanel {
    screen_h: f32,
    card: FRect,
    heading: FRect,
    count: FRect,
    songs_btn: FRect,
    close_btn: FRect,
    viewport: FRect,
    row_h: f32,
    row_gap: f32,
    section_gap: f32,
    section_head_h: f32,
    content_h: f32,
    state: QueuePanelState,
    pointer: Option<(f32, f32)>,
    scale: Scale,
}

impl QueuePanel {
    /// Lays the Queue panel out for a screen of `width` by `height` in backbuffer pixels at the
    /// default scale for `mode`.
    #[must_use]
    pub fn for_screen(
        width: f32,
        height: f32,
        state: QueuePanelState,
        pointer: Option<(f32, f32)>,
        mode: Mode,
    ) -> Self {
        // At a display scale of one: the height alone, as a television and a test lay it out.
        let scale = crate::scale::ui_scale(height, 1.0, mode);
        Self::with_scale(width, height, state, pointer, scale)
    }

    /// Lays the Queue panel out for a screen of `width` by `height` at an explicit `sm-ui`
    /// [`Scale`].
    #[must_use]
    pub fn with_scale(
        width: f32,
        height: f32,
        state: QueuePanelState,
        pointer: Option<(f32, f32)>,
        scale: Scale,
    ) -> Self {
        let theme = Theme::default();
        let margin_x = (width * theme.margin).round();
        let margin_y = (height * theme.margin).round();

        let target = scale.target();
        let gap = scale.gap();
        let pad_x = scale.pt(14.0).round();
        let pad_y = scale.pt(10.0).round();

        let max_w = scale.pt(if scale.is_tv() { 1360.0 } else { 1120.0 });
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

        // Header row: heading | count summary | Songs chip | Close button.
        let header_y = card.y + pad_y;
        let mut rx = card.x + card.w - pad_x;

        rx -= target;
        let close_btn = FRect::new(rx, header_y, target, target);
        rx -= gap;

        let songs_w = scale.pt(if scale.is_tv() { 148.0 } else { 128.0 });
        rx -= songs_w;
        let songs_btn = FRect::new(rx, header_y, songs_w, target);
        rx -= gap;

        let heading_x = card.x + pad_x;
        let heading_w = scale.pt(if scale.is_tv() { 140.0 } else { 100.0 });
        let heading = FRect::new(heading_x, header_y, heading_w, target);

        let count_x = heading.x + heading.w + gap;
        let count_w = (rx - count_x).max(0.0);
        let count = FRect::new(count_x, header_y, count_w, target);

        // Scrollable viewport below the header row.
        let list_y = header_y + target + gap;
        let list_h = (card.y + card.h - pad_y - list_y).max(0.0);
        let viewport = FRect::new(
            card.x + pad_x,
            list_y,
            (card.w - 2.0 * pad_x).max(0.0),
            list_h,
        );

        let row_h = target;
        let row_gap = scale.pt(4.0).round();
        let section_gap = scale.pt(12.0).round();
        let section_head_h = scale.pt(26.0).round();

        let visible_requests = if state.accepting_requests {
            state.requests.len()
        } else {
            0
        };
        let mut content_h = 0.0_f32;
        if !state.queue.is_empty() {
            content_h +=
                state.queue.len() as f32 * row_h + (state.queue.len() - 1) as f32 * row_gap;
        }
        if visible_requests > 0 {
            if content_h > 0.0 {
                content_h += section_gap;
            }
            content_h += section_head_h
                + row_gap
                + visible_requests as f32 * row_h
                + (visible_requests - 1) as f32 * row_gap;
        }

        Self {
            screen_h: height,
            card,
            heading,
            count,
            songs_btn,
            close_btn,
            viewport,
            row_h,
            row_gap,
            section_gap,
            section_head_h,
            content_h,
            state,
            pointer,
            scale,
        }
    }

    /// Outer rectangle of the Queue panel card, in room pixels.
    #[must_use]
    pub fn bounds(&self) -> FRect {
        self.card
    }

    /// Rectangle of the Songs switch button on the header row, in room pixels.
    #[must_use]
    pub fn songs_button_rect(&self) -> FRect {
        self.songs_btn
    }

    /// Rectangle of the Close button on the header row, in room pixels.
    #[must_use]
    pub fn close_button_rect(&self) -> FRect {
        self.close_btn
    }

    /// Rectangle of the scrollable list viewport, in room pixels.
    #[must_use]
    pub fn viewport(&self) -> FRect {
        self.viewport
    }

    /// Total scrollable content height of the queue and requests list, in pixels.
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

    /// Builds the panel chrome and header [`Layer`].
    #[must_use]
    pub fn header_layer(
        &self,
        catalog: &sm_locale::Catalog,
        ui: UiTheme,
    ) -> Layer<QueueHit, QueueGlyph> {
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

        let title = catalog.msg(words::QUEUE_HEADING);
        layer.label(self.heading, &title, Size::Large, ui.ink, Align::Left);

        let visible_requests = if self.state.accepting_requests {
            self.state.requests.len()
        } else {
            0
        };
        if !self.state.queue.is_empty() || visible_requests > 0 {
            let summary = queue_count(catalog, self.state.queue.len(), visible_requests);
            layer.label(self.count, &summary, Size::Small, ui.dim, Align::Left);
        }

        let songs_label = catalog.msg(words::QUEUE_PANEL_SONGS_TAB);
        layer.button(
            self.songs_btn,
            (songs_label.as_ref(), Some(QueueGlyph::Notes)),
            Style::Chip,
            false,
            QueueHit::OpenSongs,
        );

        layer.button(
            self.close_btn,
            ("", Some(QueueGlyph::Base(Glyph::Cross))),
            Style::Plain,
            false,
            QueueHit::Close,
        );

        if let Some(QueueFocus::Header(index)) = self.state.focus {
            layer.restore_focus(Some(index));
        }

        layer
    }

    /// Builds the clipped scrollable queue + requests [`ScrollView`].
    ///
    /// Each song is one label here, which is all a hit needs; [`Self::draw_cached`] lays the list out
    /// again with its face, to draw the title in its own color.
    #[must_use]
    pub fn list_view(
        &self,
        catalog: &sm_locale::Catalog,
        ui: UiTheme,
    ) -> ScrollView<QueueHit, QueueGlyph> {
        self.list_view_measured(catalog, ui, None)
    }

    /// [`Self::list_view`], with each song split into runs measured in `text` when it is given.
    fn list_view_measured(
        &self,
        catalog: &sm_locale::Catalog,
        ui: UiTheme,
        text: Option<&Text>,
    ) -> ScrollView<QueueHit, QueueGlyph> {
        let s = self.scale;
        let mut content = Layer::new(s, ui);

        let visible_requests = if self.state.accepting_requests {
            self.state.requests.as_slice()
        } else {
            &[]
        };

        if self.state.queue.is_empty() && visible_requests.is_empty() {
            let msg = catalog.msg(words::QUEUE_EMPTY);
            content.label(self.viewport, &msg, Size::Small, ui.dim, Align::Center);
            return ScrollView::new(self.viewport, content, 0.0, 0.0, Some(QueueHit::Scrollbar));
        }

        let sb_room = if self.content_h > self.viewport.h {
            scrollbar_hit_width(s)
        } else {
            0.0
        };
        let row_w = (self.viewport.w - sb_room).max(0.0);
        let gap = s.gap();
        let pad_x = s.pt(8.0).round();
        let btn_h = (self.row_h - s.pt(6.0).round()).max(s.pt(24.0));
        let btn_inset = ((self.row_h - btn_h) / 2.0).round();
        let icon_btn_w = btn_h;
        let icon_gap = (gap * 0.5).round();

        let max_scroll = (self.content_h - self.viewport.h).max(0.0);
        let scroll = if self.state.scroll.is_finite() {
            self.state.scroll.clamp(0.0, max_scroll)
        } else {
            0.0
        };

        let mut cursor_y = self.viewport.y - scroll;
        let mut pressable_idx = 0usize;
        let mut focused_pressable: Option<usize> = None;

        // -- Queue rows (laid out by the shared `layout_queue_rows`) ------------------------------
        if !self.state.queue.is_empty() {
            // Reserve three aligned action slots on the right: Move Up, Move Down, Remove.
            let controls_w = icon_btn_w * 3.0 + icon_gap * 2.0;
            let text_x = self.viewport.x + pad_x;
            let text_w = (row_w - 2.0 * pad_x - controls_w - gap).max(0.0);
            let ui_px = f32::from(Theme::default().text_px(self.screen_h as u32));
            let rows = layout_queue_rows(
                &self.state.queue,
                self.state.remaining_ms,
                text_x,
                text_w,
                ui_px,
                ui_px,
                catalog,
            );
            let queue_len = rows.len();

            for row_layout in &rows {
                let ry = cursor_y;
                cursor_y += self.row_h + self.row_gap;
                if ry + self.row_h < self.viewport.y || ry > self.viewport.y + self.viewport.h {
                    continue;
                }

                let row_rect = FRect::new(self.viewport.x, ry, row_w, self.row_h);
                content.fill(row_rect, ui.raised, s.pt(6.0).round());

                // Song, singer, and wait from the shared row layout.
                let song_rect = FRect::new(row_layout.song_x, ry, row_layout.song_w, self.row_h);
                if let Some(text) = text {
                    // Place, title in the highlight, then the artist dimmed: the title is what a
                    // person scans the list for.
                    let right = song_rect.x + song_rect.w;
                    let mut x = song_rect.x;
                    let runs = row_layout.song_runs();
                    for (run, color) in runs.into_iter().zip([ui.ink, ui.accent, ui.dim]) {
                        let w = text.small().width(run).min(right - x).max(0.0);
                        if !run.is_empty() && w > 0.0 {
                            let rect = FRect::new(x, ry, w, self.row_h);
                            content.label(rect, run, Size::Small, color, Align::Left);
                        }
                        x += w;
                    }
                } else {
                    content.label(
                        song_rect,
                        &row_layout.song,
                        Size::Small,
                        ui.ink,
                        Align::Left,
                    );
                }

                if let Some(singer) = &row_layout.singer {
                    let singer_rect = FRect::new(
                        row_layout.singer_x,
                        ry,
                        (row_layout.singer_right_x - row_layout.singer_x).max(0.0),
                        self.row_h,
                    );
                    content.label(singer_rect, singer, Size::Small, ui.accent, Align::Right);
                }

                let wait_rect = FRect::new(
                    row_layout.wait_x,
                    ry,
                    (row_layout.wait_right_x - row_layout.wait_x).max(0.0),
                    self.row_h,
                );
                content.label(
                    wait_rect,
                    &row_layout.wait,
                    Size::Small,
                    ui.dim,
                    Align::Right,
                );

                // Action controls right to left: Remove, Move Down, Move Up.
                let mut rx = row_rect.x + row_rect.w - pad_x;
                rx -= icon_btn_w;
                let remove_rect = FRect::new(rx, ry + btn_inset, icon_btn_w, btn_h);
                rx -= icon_gap + icon_btn_w;
                let down_rect = FRect::new(rx, ry + btn_inset, icon_btn_w, btn_h);
                rx -= icon_gap + icon_btn_w;
                let up_rect = FRect::new(rx, ry + btn_inset, icon_btn_w, btn_h);

                let mut col = 0usize;
                if row_layout.index > 0 {
                    if self.state.focus
                        == Some(QueueFocus::QueueRow {
                            row: row_layout.index,
                            col,
                        })
                    {
                        focused_pressable = Some(pressable_idx);
                    }
                    pressable_idx += 1;
                    col += 1;
                    content.button(
                        up_rect,
                        ("", Some(QueueGlyph::ChevronUp)),
                        Style::Chip,
                        false,
                        QueueHit::MoveUp {
                            entry_id: row_layout.id,
                            index: row_layout.index,
                        },
                    );
                }
                if row_layout.index + 1 < queue_len {
                    if self.state.focus
                        == Some(QueueFocus::QueueRow {
                            row: row_layout.index,
                            col,
                        })
                    {
                        focused_pressable = Some(pressable_idx);
                    }
                    pressable_idx += 1;
                    col += 1;
                    content.button(
                        down_rect,
                        ("", Some(QueueGlyph::Base(Glyph::ChevronDown))),
                        Style::Chip,
                        false,
                        QueueHit::MoveDown {
                            entry_id: row_layout.id,
                            index: row_layout.index,
                        },
                    );
                }
                if self.state.focus
                    == Some(QueueFocus::QueueRow {
                        row: row_layout.index,
                        col,
                    })
                {
                    focused_pressable = Some(pressable_idx);
                }
                pressable_idx += 1;
                content.button(
                    remove_rect,
                    ("", Some(QueueGlyph::Base(Glyph::Cross))),
                    Style::Plain,
                    false,
                    QueueHit::Remove(row_layout.id),
                );
            }
            // Undo trailing `row_gap` before any requests section.
            cursor_y -= self.row_gap;
        }

        // -- Requests section (only while the room takes requests) --------------------------------
        if !visible_requests.is_empty() {
            if !self.state.queue.is_empty() {
                cursor_y += self.section_gap;
            }

            let head_y = cursor_y;
            cursor_y += self.section_head_h + self.row_gap;
            if head_y + self.section_head_h >= self.viewport.y
                && head_y <= self.viewport.y + self.viewport.h
            {
                let head_rect = FRect::new(
                    self.viewport.x + pad_x,
                    head_y,
                    (row_w - 2.0 * pad_x).max(0.0),
                    self.section_head_h,
                );
                let heading = catalog.msg(words::QUEUE_PANEL_REQUESTS_HEADING);
                let line = format!("{heading} ({})", visible_requests.len());
                content.label(head_rect, &line, Size::Small, ui.accent, Align::Left);
            }

            let lbl_accept = catalog.msg(words::QUEUE_PANEL_ACCEPT);
            let lbl_decline = catalog.msg(words::QUEUE_PANEL_DECLINE);
            let action_btn_w = s.pt(if s.is_tv() { 118.0 } else { 82.0 });
            let singer_w = s.pt(if s.is_tv() { 180.0 } else { 130.0 });

            for (req_idx, req) in visible_requests.iter().enumerate() {
                let ry = cursor_y;
                cursor_y += self.row_h + self.row_gap;
                if ry + self.row_h < self.viewport.y || ry > self.viewport.y + self.viewport.h {
                    continue;
                }

                let row_rect = FRect::new(self.viewport.x, ry, row_w, self.row_h);
                content.fill(row_rect, ui.raised, s.pt(6.0).round());

                let mut rx = row_rect.x + row_rect.w - pad_x;
                rx -= action_btn_w;
                let decline_rect = FRect::new(rx, ry + btn_inset, action_btn_w, btn_h);
                rx -= gap * 0.75 + action_btn_w;
                let accept_rect = FRect::new(rx, ry + btn_inset, action_btn_w, btn_h);
                rx -= gap;

                if let Some(singer) = &req.singer
                    && !singer.is_empty()
                {
                    let singer_rect = FRect::new(
                        (rx - singer_w).max(row_rect.x + pad_x),
                        ry,
                        singer_w,
                        self.row_h,
                    );
                    content.label(singer_rect, singer, Size::Small, ui.accent, Align::Right);
                    rx -= singer_w + gap;
                }

                let title_x = row_rect.x + pad_x;
                let title_w = (rx - title_x).max(0.0);
                let title_rect = FRect::new(title_x, ry, title_w, self.row_h);
                let line = match &req.artist {
                    Some(artist) if !artist.is_empty() => format!("{} — {artist}", req.title),
                    _ => req.title.clone(),
                };
                content.label(title_rect, &line, Size::Small, ui.ink, Align::Left);

                if self.state.focus
                    == Some(QueueFocus::RequestRow {
                        row: req_idx,
                        col: 0,
                    })
                {
                    focused_pressable = Some(pressable_idx);
                }
                pressable_idx += 1;
                content.button(
                    accept_rect,
                    (lbl_accept.as_ref(), None),
                    Style::Primary,
                    false,
                    QueueHit::AcceptRequest(req.id),
                );
                if self.state.focus
                    == Some(QueueFocus::RequestRow {
                        row: req_idx,
                        col: 1,
                    })
                {
                    focused_pressable = Some(pressable_idx);
                }
                pressable_idx += 1;
                content.button(
                    decline_rect,
                    (lbl_decline.as_ref(), None),
                    Style::Chip,
                    false,
                    QueueHit::DeclineRequest(req.id),
                );
            }
        }

        content.restore_focus(focused_pressable);
        ScrollView::new(
            self.viewport,
            content,
            self.content_h,
            scroll,
            Some(QueueHit::Scrollbar),
        )
    }

    /// Hit-tests `(x, y)` against the header and scrollable list.
    ///
    /// Returns [`QueueHit::Outside`] when `(x, y)` lies outside [`Self::bounds`].
    #[must_use]
    pub fn hit(
        &self,
        x: f32,
        y: f32,
        catalog: &sm_locale::Catalog,
        ui: UiTheme,
    ) -> Option<QueueHit> {
        if !inside(self.card, x, y) {
            return Some(QueueHit::Outside);
        }
        if let Some(hit) = self.header_layer(catalog, ui).hit(x, y) {
            return Some(hit);
        }
        self.list_view(catalog, ui).hit(x, y)
    }

    /// Draws the Queue panel header and clipped scrollable list.
    pub fn draw_cached<T: RenderTarget, C>(
        &self,
        canvas: &mut Canvas<T>,
        cache: &mut TextCache<C>,
        text: &Text,
        catalog: &sm_locale::Catalog,
        ui: UiTheme,
    ) -> Result<(), sdl3::Error> {
        let header = self.header_layer(catalog, ui);
        header.draw_cached(canvas, cache, text, self.pointer)?;

        let list = self.list_view_measured(catalog, ui, Some(text));
        list.draw_cached(canvas, cache, text, self.pointer, self.state.dragging_thumb)?;
        Ok(())
    }

    /// Number of visible waiting requests in this layout.
    fn visible_requests_len(&self) -> usize {
        if self.state.accepting_requests {
            self.state.requests.len()
        } else {
            0
        }
    }

    /// Number of action buttons on queue row `row` (MoveUp if `row > 0`, MoveDown if not last,
    /// Remove always).
    fn queue_row_cols(&self, row: usize) -> usize {
        let len = self.state.queue.len();
        usize::from(row > 0) + usize::from(row + 1 < len) + 1
    }

    /// Clamps `focus` to a valid control in the current queue/requests snapshot.
    #[must_use]
    pub fn clamp_focus(&self, focus: Option<QueueFocus>) -> Option<QueueFocus> {
        let focus = focus?;
        let q_len = self.state.queue.len();
        let r_len = self.visible_requests_len();
        Some(match focus {
            QueueFocus::Header(i) => QueueFocus::Header(i.min(1)),
            QueueFocus::QueueRow { row, col } => {
                if q_len > 0 {
                    let row = row.min(q_len - 1);
                    let cols = self.queue_row_cols(row);
                    QueueFocus::QueueRow {
                        row,
                        col: col.min(cols - 1),
                    }
                } else if r_len > 0 {
                    QueueFocus::RequestRow { row: 0, col: 0 }
                } else {
                    QueueFocus::Header(0)
                }
            }
            QueueFocus::RequestRow { row, col } => {
                if r_len > 0 {
                    QueueFocus::RequestRow {
                        row: row.min(r_len - 1),
                        col: col.min(1),
                    }
                } else if q_len > 0 {
                    let row = q_len - 1;
                    QueueFocus::QueueRow { row, col: 0 }
                } else {
                    QueueFocus::Header(0)
                }
            }
        })
    }

    /// Content-space `(top, height)` of `focus` inside the scrollable list, for auto-scrolling.
    #[must_use]
    fn row_y_span(&self, focus: QueueFocus) -> Option<(f32, f32)> {
        let q_len = self.state.queue.len();
        match focus {
            QueueFocus::Header(_) => None,
            QueueFocus::QueueRow { row, .. } => {
                if row >= q_len {
                    return None;
                }
                let top = row as f32 * (self.row_h + self.row_gap);
                Some((top, self.row_h))
            }
            QueueFocus::RequestRow { row, .. } => {
                if row >= self.visible_requests_len() {
                    return None;
                }
                let mut y = 0.0_f32;
                if q_len > 0 {
                    y += q_len as f32 * self.row_h
                        + (q_len - 1) as f32 * self.row_gap
                        + self.section_gap;
                }
                y += self.section_head_h + self.row_gap + row as f32 * (self.row_h + self.row_gap);
                Some((y, self.row_h))
            }
        }
    }

    /// Moves D-pad focus in `direction` strictly inside the Queue panel, auto-scrolling `scroll`
    /// so the newly focused row stays in view.
    #[must_use]
    pub fn move_focus(&self, direction: Direction, scroll: &mut ScrollState) -> QueueFocus {
        let q_len = self.state.queue.len();
        let r_len = self.visible_requests_len();
        let current = self.clamp_focus(self.state.focus);
        let next = match current {
            None => QueueFocus::Header(0),
            Some(QueueFocus::Header(i)) => match direction {
                Direction::Left => QueueFocus::Header(i.saturating_sub(1)),
                Direction::Right => QueueFocus::Header((i + 1).min(1)),
                Direction::Up => QueueFocus::Header(i),
                Direction::Down => {
                    if q_len > 0 {
                        QueueFocus::QueueRow { row: 0, col: 0 }
                    } else if r_len > 0 {
                        QueueFocus::RequestRow { row: 0, col: 0 }
                    } else {
                        QueueFocus::Header(i)
                    }
                }
            },
            Some(QueueFocus::QueueRow { row, col }) => match direction {
                Direction::Left => QueueFocus::QueueRow {
                    row,
                    col: col.saturating_sub(1),
                },
                Direction::Right => {
                    let max_col = self.queue_row_cols(row).saturating_sub(1);
                    QueueFocus::QueueRow {
                        row,
                        col: (col + 1).min(max_col),
                    }
                }
                Direction::Up => {
                    if row > 0 {
                        let prev_row = row - 1;
                        let max_col = self.queue_row_cols(prev_row).saturating_sub(1);
                        QueueFocus::QueueRow {
                            row: prev_row,
                            col: col.min(max_col),
                        }
                    } else {
                        QueueFocus::Header(0)
                    }
                }
                Direction::Down => {
                    if row + 1 < q_len {
                        let next_row = row + 1;
                        let max_col = self.queue_row_cols(next_row).saturating_sub(1);
                        QueueFocus::QueueRow {
                            row: next_row,
                            col: col.min(max_col),
                        }
                    } else if r_len > 0 {
                        QueueFocus::RequestRow {
                            row: 0,
                            col: col.min(1),
                        }
                    } else {
                        QueueFocus::QueueRow { row, col }
                    }
                }
            },
            Some(QueueFocus::RequestRow { row, col }) => match direction {
                Direction::Left => QueueFocus::RequestRow {
                    row,
                    col: col.saturating_sub(1),
                },
                Direction::Right => QueueFocus::RequestRow {
                    row,
                    col: (col + 1).min(1),
                },
                Direction::Up => {
                    if row > 0 {
                        QueueFocus::RequestRow { row: row - 1, col }
                    } else if q_len > 0 {
                        let last = q_len - 1;
                        let max_col = self.queue_row_cols(last).saturating_sub(1);
                        QueueFocus::QueueRow {
                            row: last,
                            col: col.min(max_col),
                        }
                    } else {
                        QueueFocus::Header(0)
                    }
                }
                Direction::Down => {
                    if row + 1 < r_len {
                        QueueFocus::RequestRow { row: row + 1, col }
                    } else {
                        QueueFocus::RequestRow { row, col }
                    }
                }
            },
        };

        scroll.set_bounds(self.viewport.h, self.content_h);
        if let Some((top, h)) = self.row_y_span(next) {
            scroll.ensure_visible(top, h, self.scale.gap());
        }
        next
    }

    /// Moves a page through the list, for a Page Up or Page Down key, as
    /// [`crate::SongsPanel::page`] does. A focused row stays in its own section, queue or requests,
    /// and keeps its button where the new row has one. Returns the new focus, or `None` where the
    /// focus is unchanged.
    pub fn page(&self, direction: Direction, scroll: &mut ScrollState) -> Option<QueueFocus> {
        use crate::songs_panel::{page_rows, page_sign, page_step};
        let gap = self.scale.gap();
        let pitch = self
            .row_y_span(QueueFocus::QueueRow { row: 0, col: 0 })
            .or_else(|| self.row_y_span(QueueFocus::RequestRow { row: 0, col: 0 }))
            .map_or(self.scale.target(), |(_, h)| h + gap);
        let per_page = page_rows(self.viewport.h, pitch);
        scroll.set_bounds(self.viewport.h, self.content_h);
        let next = match self.clamp_focus(self.state.focus) {
            Some(QueueFocus::QueueRow { row, col }) if !self.state.queue.is_empty() => {
                let row = page_step(row, per_page, self.state.queue.len(), direction);
                QueueFocus::QueueRow {
                    row,
                    col: col.min(self.queue_row_cols(row).saturating_sub(1)),
                }
            }
            Some(QueueFocus::RequestRow { row, col }) if self.visible_requests_len() > 0 => {
                QueueFocus::RequestRow {
                    row: page_step(row, per_page, self.visible_requests_len(), direction),
                    col,
                }
            }
            _ => {
                scroll.scroll_by(page_sign(direction) * per_page as f32 * pitch);
                return None;
            }
        };
        if let Some((top, h)) = self.row_y_span(next) {
            scroll.ensure_visible(top, h, gap);
        }
        Some(next)
    }

    /// Resolves the currently focused control into its [`QueueHit`], for D-pad OK activation.
    #[must_use]
    pub fn focused_hit(&self) -> Option<QueueHit> {
        match self.clamp_focus(self.state.focus)? {
            QueueFocus::Header(0) => Some(QueueHit::OpenSongs),
            QueueFocus::Header(_) => Some(QueueHit::Close),
            QueueFocus::QueueRow { row, col } => {
                let entry = self.state.queue.get(row)?;
                let len = self.state.queue.len();
                let mut buttons = Vec::with_capacity(3);
                if row > 0 {
                    buttons.push(QueueHit::MoveUp {
                        entry_id: entry.id,
                        index: row,
                    });
                }
                if row + 1 < len {
                    buttons.push(QueueHit::MoveDown {
                        entry_id: entry.id,
                        index: row,
                    });
                }
                buttons.push(QueueHit::Remove(entry.id));
                buttons.get(col).copied()
            }
            QueueFocus::RequestRow { row, col } => {
                if !self.state.accepting_requests {
                    return None;
                }
                let req = self.state.requests.get(row)?;
                Some(if col == 0 {
                    QueueHit::AcceptRequest(req.id)
                } else {
                    QueueHit::DeclineRequest(req.id)
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use km_songcode::SongCode;
    use sm_locale::Locale;

    fn sample_queue() -> Vec<QueueEntry> {
        vec![
            QueueEntry {
                id: 10,
                number: SongCode::new(1042),
                title: "Bohemian Rhapsody".to_owned(),
                artist: Some("Queen".to_owned()),
                singer: Some("Ana".to_owned()),
                duration_ms: 355_000,
                seat: Some(1),
            },
            QueueEntry {
                id: 11,
                number: SongCode::new(2015),
                title: "Evidências".to_owned(),
                artist: Some("Chitãozinho & Xororó".to_owned()),
                singer: Some("Bruno".to_owned()),
                duration_ms: 279_000,
                seat: Some(2),
            },
            QueueEntry {
                id: 12,
                number: SongCode::new(3410),
                title: "Hotel California".to_owned(),
                artist: Some("Eagles".to_owned()),
                singer: None,
                duration_ms: 390_000,
                seat: None,
            },
        ]
    }

    fn sample_requests() -> Vec<RequestRow> {
        vec![RequestRow {
            id: 42,
            title: "Garota de Ipanema".to_owned(),
            artist: Some("Tom Jobim".to_owned()),
            singer: Some("Clara".to_owned()),
        }]
    }

    fn base_state(playing: bool, accepting_requests: bool) -> QueuePanelState {
        QueuePanelState {
            playing,
            remaining_ms: 90_000,
            queue: sample_queue(),
            accepting_requests,
            requests: sample_requests(),
            scroll: 0.0,
            dragging_thumb: false,
            focus: None,
        }
    }

    /// While a song is playing, the Queue panel must stop above `Theme::lyric_row_top` at every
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
            let panel = QueuePanel::for_screen(w, h, base_state(true, true), None, mode);
            let bottom = panel.bounds().y + panel.bounds().h;
            let lyric_top = h * theme.lyric_row_top;
            assert!(
                bottom <= lyric_top,
                "{w}x{h} {mode:?}: panel bottom {bottom} intrudes into lyric_row_top {lyric_top}"
            );
            assert!(panel.bounds().h > 0.0);
        }
    }

    /// When idle, the Queue panel expands to the full safe height.
    #[test]
    fn idle_panel_uses_full_safe_height() {
        let playing =
            QueuePanel::for_screen(1280.0, 720.0, base_state(true, true), None, Mode::Mouse);
        let idle =
            QueuePanel::for_screen(1280.0, 720.0, base_state(false, true), None, Mode::Mouse);
        assert!(
            idle.bounds().h > playing.bounds().h * 2.0,
            "idle height {} should be much taller than playing height {}",
            idle.bounds().h,
            playing.bounds().h
        );
    }

    /// A row splits into place, title and the rest, so the title can take the highlight color.
    #[test]
    fn a_row_splits_its_title_out_for_the_highlight() {
        let catalog = words::messages(Locale::English);
        let rows = layout_queue_rows(&sample_queue(), 90_000, 100.0, 700.0, 20.0, 14.0, catalog);
        assert_eq!(
            rows[1].song_runs(),
            ["2.  ", "Evidências", " — Chitãozinho & Xororó"]
        );

        // Narrow enough that the ellipsis lands inside the title: the title runs to the end.
        let narrow = layout_queue_rows(&sample_queue(), 90_000, 0.0, 60.0, 20.0, 14.0, catalog);
        let [place, title, rest] = narrow[0].song_runs();
        assert_eq!(place, "1.  ");
        assert!(
            title.starts_with("Bohemia") && title.ends_with('…'),
            "{title}"
        );
        assert_eq!(rest, "");
    }

    /// The shared row layout computes place, title + artist, singer, wait, and aligned columns.
    #[test]
    fn shared_row_layout_places_columns_cleanly() {
        let catalog = words::messages(Locale::English);
        let rows = layout_queue_rows(&sample_queue(), 90_000, 100.0, 700.0, 20.0, 14.0, catalog);
        assert_eq!(rows.len(), 3);
        assert!(rows[0].song.starts_with("1.  Bohemian Rhapsody — Queen"));
        assert_eq!(rows[0].singer.as_deref(), Some("Ana"));
        assert_eq!(rows[0].wait, "~2 min");
        assert!(rows[1].song.starts_with("2.  Evidências"));
        assert_eq!(rows[1].singer.as_deref(), Some("Bruno"));
        assert_eq!(rows[2].singer, None);
        // Columns stay within [100, 800] and do not invert.
        for row in &rows {
            assert_eq!(row.song_x, 100.0);
            assert_eq!(row.wait_right_x, 800.0);
            assert!(row.song_x + row.song_w <= row.singer_right_x + 0.5);
            assert!(row.singer_right_x <= row.wait_right_x);
        }
    }

    /// Move Up is omitted on the first row and Move Down is omitted on the last row; every row has
    /// Remove.
    #[test]
    fn queue_controls_omit_impossible_moves() {
        let ui = Theme::default().ui();
        let catalog = words::messages(Locale::English);
        let panel =
            QueuePanel::for_screen(1280.0, 720.0, base_state(false, false), None, Mode::Mouse);
        let list = panel.list_view(catalog, ui);
        let hits: Vec<QueueHit> = list.content.widgets.iter().filter_map(|w| w.hit).collect();

        // First row (id 10): no MoveUp, has MoveDown and Remove.
        assert!(!hits.contains(&QueueHit::MoveUp {
            entry_id: 10,
            index: 0
        }));
        assert!(hits.contains(&QueueHit::MoveDown {
            entry_id: 10,
            index: 0
        }));
        assert!(hits.contains(&QueueHit::Remove(10)));

        // Middle row (id 11): has both MoveUp and MoveDown.
        assert!(hits.contains(&QueueHit::MoveUp {
            entry_id: 11,
            index: 1
        }));
        assert!(hits.contains(&QueueHit::MoveDown {
            entry_id: 11,
            index: 1
        }));

        // Last row (id 12): has MoveUp, no MoveDown.
        assert!(hits.contains(&QueueHit::MoveUp {
            entry_id: 12,
            index: 2
        }));
        assert!(!hits.contains(&QueueHit::MoveDown {
            entry_id: 12,
            index: 2
        }));
        assert!(hits.contains(&QueueHit::Remove(12)));
    }

    /// Requests with Accept and Decline appear only while `accepting_requests` is true.
    #[test]
    fn requests_shown_only_while_accepting_requests() {
        let ui = Theme::default().ui();
        let catalog = words::messages(Locale::English);

        let open =
            QueuePanel::for_screen(1280.0, 720.0, base_state(false, true), None, Mode::Mouse);
        let open_hits: Vec<QueueHit> = open
            .list_view(catalog, ui)
            .content
            .widgets
            .iter()
            .filter_map(|w| w.hit)
            .collect();
        assert!(open_hits.contains(&QueueHit::AcceptRequest(42)));
        assert!(open_hits.contains(&QueueHit::DeclineRequest(42)));

        let closed =
            QueuePanel::for_screen(1280.0, 720.0, base_state(false, false), None, Mode::Mouse);
        let closed_hits: Vec<QueueHit> = closed
            .list_view(catalog, ui)
            .content
            .widgets
            .iter()
            .filter_map(|w| w.hit)
            .collect();
        assert!(!closed_hits.contains(&QueueHit::AcceptRequest(42)));
        assert!(!closed_hits.contains(&QueueHit::DeclineRequest(42)));
        assert!(open.content_h() > closed.content_h());
    }

    #[test]
    fn header_and_outside_hits_resolve_cleanly() {
        let ui = Theme::default().ui();
        let catalog = words::messages(Locale::English);
        let panel =
            QueuePanel::for_screen(1280.0, 720.0, base_state(false, true), None, Mode::Mouse);

        assert_eq!(panel.hit(2.0, 2.0, catalog, ui), Some(QueueHit::Outside));

        let sb = panel.songs_button_rect();
        assert_eq!(
            panel.hit(sb.x + sb.w / 2.0, sb.y + sb.h / 2.0, catalog, ui),
            Some(QueueHit::OpenSongs)
        );

        let cb = panel.close_button_rect();
        assert_eq!(
            panel.hit(cb.x + cb.w / 2.0, cb.y + cb.h / 2.0, catalog, ui),
            Some(QueueHit::Close)
        );
    }

    #[test]
    fn dpad_focus_traverses_header_queue_and_requests_in_layout_order() {
        let mut state = base_state(false, true);
        let mut scroll = ScrollState::new();
        let step = |state: &mut QueuePanelState, scroll: &mut ScrollState, dir: Direction| {
            state.scroll = scroll.offset();
            let panel = QueuePanel::for_screen(1920.0, 1080.0, state.clone(), None, Mode::Tv);
            let next = panel.move_focus(dir, scroll);
            state.focus = Some(next);
            state.scroll = scroll.offset();
            let panel = QueuePanel::for_screen(1920.0, 1080.0, state.clone(), None, Mode::Tv);
            panel.focused_hit()
        };

        // First press enters Header(0) = OpenSongs, Right reaches Close.
        assert_eq!(
            step(&mut state, &mut scroll, Direction::Down),
            Some(QueueHit::OpenSongs)
        );
        assert_eq!(
            step(&mut state, &mut scroll, Direction::Right),
            Some(QueueHit::Close)
        );
        assert_eq!(
            step(&mut state, &mut scroll, Direction::Left),
            Some(QueueHit::OpenSongs)
        );

        // Down enters row 0 (MoveDown, Remove).
        assert_eq!(
            step(&mut state, &mut scroll, Direction::Down),
            Some(QueueHit::MoveDown {
                entry_id: 10,
                index: 0
            })
        );
        assert_eq!(
            step(&mut state, &mut scroll, Direction::Right),
            Some(QueueHit::Remove(10))
        );

        // Down to row 1 (middle row: MoveUp, MoveDown, Remove).
        assert_eq!(
            step(&mut state, &mut scroll, Direction::Down),
            Some(QueueHit::MoveDown {
                entry_id: 11,
                index: 1
            })
        );
        assert_eq!(
            step(&mut state, &mut scroll, Direction::Left),
            Some(QueueHit::MoveUp {
                entry_id: 11,
                index: 1
            })
        );
        assert_eq!(
            step(&mut state, &mut scroll, Direction::Right),
            Some(QueueHit::MoveDown {
                entry_id: 11,
                index: 1
            })
        );
        assert_eq!(
            step(&mut state, &mut scroll, Direction::Right),
            Some(QueueHit::Remove(11))
        );

        // Down to row 2 (last row: MoveUp, Remove).
        assert_eq!(
            step(&mut state, &mut scroll, Direction::Down),
            Some(QueueHit::Remove(12))
        );
        assert_eq!(
            step(&mut state, &mut scroll, Direction::Left),
            Some(QueueHit::MoveUp {
                entry_id: 12,
                index: 2
            })
        );

        // Down crosses into waiting requests (Accept, Decline).
        assert_eq!(
            step(&mut state, &mut scroll, Direction::Down),
            Some(QueueHit::AcceptRequest(42))
        );
        assert_eq!(
            step(&mut state, &mut scroll, Direction::Right),
            Some(QueueHit::DeclineRequest(42))
        );
        // Further Down stays put (focus does not leave the panel).
        assert_eq!(
            step(&mut state, &mut scroll, Direction::Down),
            Some(QueueHit::DeclineRequest(42))
        );
    }
}
