//! Display-loop controller for the native Songs search panel.
//!
//! Owns the search text, active filters, scroll state, and background query channel so
//! `display.rs` only feeds SDL events in and pulls a laid-out [`km_display::SongsPanel`] out.
//! Every catalog query and queue action runs through [`km_api::ops`] off the frame thread via
//! [`km_api::ops::off_runtime`], and the previous result list stays on screen until the new one
//! arrives so the panel never flashes empty between keystrokes.

use std::collections::HashSet;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use km_api::ApiState;
use km_catalog::{SearchField, SearchQuery, SortOrder};
use km_display::{
    FilterOption, ScrollState, SongRow, SongsFilterKind, SongsFocus, SongsHit, SongsPanel,
    SongsPanelState, TextInput, TextInputEvent, UiDirection,
};
use km_songcode::SongCode;
use sdl3::keyboard::{Keycode, Mod};

/// How long without interaction before the Songs panel auto-hides itself.
const AUTO_HIDE: Duration = Duration::from_secs(20);

/// How long a pressed Queue button takes to fade from the flash back to its own color.
const FLASH: Duration = Duration::from_millis(450);

/// The frame interval a fading flash asks for.
const FLASH_FRAME: Duration = Duration::from_millis(16);

/// A clipboard shortcut in the search field.
///
/// The field has no selection, so copy and cut take the whole of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardKey {
    /// Put the field's words on the clipboard.
    Copy,
    /// Put them there and empty the field.
    Cut,
    /// Insert the clipboard's first line at the caret.
    Paste,
}

/// Which clipboard shortcut `key` under `keymod` is, if any.
///
/// The platform's own modifier with C, X or V -- Command on macOS, Ctrl elsewhere -- and the older
/// Ctrl+Insert, Shift+Delete and Shift+Insert that Windows and Linux fields still answer.
#[must_use]
pub fn clipboard_key(key: Keycode, keymod: Mod) -> Option<ClipboardKey> {
    let primary = if cfg!(target_os = "macos") {
        Mod::LGUIMOD | Mod::RGUIMOD
    } else {
        Mod::LCTRLMOD | Mod::RCTRLMOD
    };
    let shift = keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD);
    let ctrl = keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD);
    if keymod.intersects(primary) {
        match key {
            Keycode::C => return Some(ClipboardKey::Copy),
            Keycode::X => return Some(ClipboardKey::Cut),
            Keycode::V => return Some(ClipboardKey::Paste),
            _ => {}
        }
    }
    match key {
        Keycode::Insert if ctrl => Some(ClipboardKey::Copy),
        Keycode::Insert if shift => Some(ClipboardKey::Paste),
        Keycode::Delete if shift => Some(ClipboardKey::Cut),
        Keycode::Paste => Some(ClipboardKey::Paste),
        Keycode::Copy => Some(ClipboardKey::Copy),
        Keycode::Cut => Some(ClipboardKey::Cut),
        _ => None,
    }
}

/// The letter `key` types under `keymod`, where a remote's keyboard starts a search with it.
///
/// `A` to `Z` alone, and none with Control, Alt or the platform key held: those are shortcuts, and
/// `Ctrl+Q` must still quit. Digits are not letters here, because a digit is a song number. Shift
/// and Caps Lock give the capital, which the search folds away but the field shows as typed.
///
/// Read from the key press rather than from SDL's text event, because text input is not on yet
/// when the first letter arrives: it is this letter that turns it on.
#[must_use]
pub fn search_letter(key: Keycode, keymod: Mod) -> Option<char> {
    let held =
        Mod::LCTRLMOD | Mod::RCTRLMOD | Mod::LALTMOD | Mod::RALTMOD | Mod::LGUIMOD | Mod::RGUIMOD;
    if keymod.intersects(held) {
        return None;
    }
    let letter = char::from_u32(key as u32).filter(char::is_ascii_lowercase)?;
    let shift = keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD);
    let caps = keymod.intersects(Mod::CAPSMOD);
    Some(if shift != caps {
        letter.to_ascii_uppercase()
    } else {
        letter
    })
}

/// Which way a Page Up or Page Down key moves a panel's list, or `None` for any other key.
///
/// Inside the Songs and Queue panels only. Outside them there is no list, so the keys stay unbound
/// rather than borrowing a meaning that would differ from the panel's.
#[must_use]
pub fn page_direction(key: Keycode) -> Option<UiDirection> {
    match key {
        Keycode::PageUp => Some(UiDirection::Up),
        Keycode::PageDown => Some(UiDirection::Down),
        _ => None,
    }
}

/// What a key press on [`SongsController`] asks the display loop to do next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SongsKeyOutcome {
    /// Key was not handled by the Songs panel.
    Ignored,
    /// Key was consumed inside the Songs panel.
    Consumed,
    /// User asked to switch to the Queue panel (with D-pad focus if `dpad` is true).
    OpenQueue { dpad: bool },
}

/// Maximum rows fetched per Songs panel query.
const PAGE_LIMIT: usize = 200;

/// What a background task finished computing for [`SongsController`].
enum Reply {
    Search {
        generation: u64,
        rows: Vec<SongRow>,
    },
    Filters {
        languages: Vec<FilterOption>,
        letters: Vec<FilterOption>,
    },
    ActionError(String),
}

/// Application state for the native Songs search panel.
pub struct SongsController {
    open: bool,
    last_activity: Instant,
    input: TextInput,
    scroll: ScrollState,
    rail_scroll: ScrollState,
    popup_scroll: ScrollState,
    focus: Option<SongsFocus>,
    search_field: SearchField,
    language: Option<String>,
    initial: Option<char>,
    open_popup: Option<SongsFilterKind>,
    rows: Vec<SongRow>,
    languages: Vec<FilterOption>,
    letters: Vec<FilterOption>,
    loading: bool,
    generation: u64,
    tx: mpsc::Sender<Reply>,
    rx: mpsc::Receiver<Reply>,
    last_error: Option<String>,
    /// The song whose Queue button was last pressed, and when.
    flash: Option<(SongCode, Instant)>,
}

impl Default for SongsController {
    fn default() -> Self {
        Self::new()
    }
}

impl SongsController {
    /// Creates a closed Songs panel controller.
    #[must_use]
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            open: false,
            last_activity: Instant::now(),
            input: TextInput::new(),
            scroll: ScrollState::new(),
            rail_scroll: ScrollState::new(),
            popup_scroll: ScrollState::new(),
            focus: None,
            search_field: SearchField::Everything,
            language: None,
            initial: None,
            open_popup: None,
            rows: Vec::new(),
            languages: Vec::new(),
            letters: Vec::new(),
            loading: false,
            generation: 0,
            tx,
            rx,
            last_error: None,
            flash: None,
        }
    }

    /// How much of the Queue button's flash is left at `now`: `1.0` at the press, `0.0` once spent.
    fn flash_left(&self, now: Instant) -> Option<(SongCode, f32)> {
        let (code, at) = self.flash?;
        let gone = now.saturating_duration_since(at);
        (gone < FLASH).then(|| (code, 1.0 - gone.as_secs_f32() / FLASH.as_secs_f32()))
    }

    /// Whether the Songs panel is currently open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Synchronizes SDL's text input with the search field.
    pub fn sync_text_input(
        &mut self,
        host: &mut km_display::TextInputHost,
        util: &sdl3::keyboard::TextInputUtil,
        window: &sdl3::video::Window,
    ) {
        if !self.open {
            self.input.deactivate();
        }
        host.sync_sdl(util, window, &mut self.input);
    }

    /// Whether the results scrollbar thumb is currently being dragged.
    #[must_use]
    pub fn is_thumb_dragging(&self) -> bool {
        self.scroll.is_thumb_dragging()
    }

    /// Takes the most recent action error message, if any, for display in the status/flash line.
    pub fn take_error(&mut self) -> Option<String> {
        self.last_error.take()
    }

    /// Opens the Songs panel, optionally focusing the search field immediately (true on desktop
    /// `/` or `Ctrl+F`, false on touch so the on-screen keyboard waits for a tap on the field).
    pub fn open(&mut self, api: &ApiState, rt: &tokio::runtime::Handle, focus_input: bool) {
        self.open = true;
        self.last_activity = Instant::now();
        self.open_popup = None;
        self.focus = None;
        if focus_input {
            self.input.activate();
        } else {
            self.input.deactivate();
        }
        self.fetch_filters(api, rt);
        self.trigger_search(api, rt);
    }

    /// Starts or continues a search with `letter`, opening the panel if it is closed.
    ///
    /// What a remote's keyboard does with a letter. An open panel whose field has lost the
    /// typing (D-pad focus in the rows, say) takes it back, so the letter lands in the search
    /// rather than falling through to a shortcut.
    pub fn type_letter(&mut self, letter: char, api: &ApiState, rt: &tokio::runtime::Handle) {
        if self.open {
            self.open_popup = None;
            self.focus = None;
            self.input.activate();
        } else {
            self.open(api, rt, true);
        }
        let mut text = [0; 4];
        self.handle_text_input(letter.encode_utf8(&mut text), api, rt);
    }

    /// Resets the inactivity auto-hide timer (called on pointer movement or interaction inside
    /// the Songs panel).
    pub fn note_activity(&mut self) {
        if self.open {
            self.last_activity = Instant::now();
        }
    }

    /// Closes the Songs panel if it has been idle for [`AUTO_HIDE`]. Returns `true` if it closed.
    ///
    /// Paused while the search text input is active so typing with a TV remote on-screen keyboard
    /// cannot auto-hide the panel mid-word.
    pub fn check_auto_hide(&mut self, now: Instant) -> bool {
        if self.open && self.input.is_active() {
            self.last_activity = now;
            return false;
        }
        if self.open && now.saturating_duration_since(self.last_activity) >= AUTO_HIDE {
            self.close();
            return true;
        }
        false
    }

    /// Opens the Songs panel for D-pad navigation: highlights the search field without raising
    /// the system keyboard until OK is pressed on it.
    pub fn open_dpad(&mut self, api: &ApiState, rt: &tokio::runtime::Handle) {
        self.open(api, rt, false);
        self.focus = Some(SongsFocus::Header(0));
    }

    /// Clears D-pad focus (e.g. when a mouse or touch interaction arrives).
    pub fn clear_focus(&mut self) {
        self.focus = None;
    }

    /// Closes the Songs panel and releases any active text input or scroll drag.
    ///
    /// **The search goes with it.** The next person to open the list is usually somebody else,
    /// looking for something else, and a remote has no quick way to empty a field it finds full.
    /// The filters stay: a language or a package is a choice about the evening, not one song.
    /// [`Self::open`] searches again, so the rows follow the empty field.
    pub fn close(&mut self) {
        self.open = false;
        self.open_popup = None;
        self.focus = None;
        self.input.clear();
        self.input.deactivate();
        self.scroll.end_thumb_drag();
        self.scroll.end_touch();
    }

    /// Advances the search caret blink timer; returns `true` if caret visibility flipped.
    pub fn advance_blink(&mut self, dt: Duration) -> bool {
        self.open && self.input.advance_blink(dt)
    }

    /// Soonest wake-up needed by the Songs panel (caret blink, in-flight query, or auto-hide).
    #[must_use]
    pub fn next_wake_in(&self, now: Instant) -> Option<Duration> {
        if !self.open {
            return None;
        }
        let mut wake = self.input.next_blink_in();
        if !self.input.is_active() {
            let hide_in =
                AUTO_HIDE.saturating_sub(now.saturating_duration_since(self.last_activity));
            wake = Some(wake.map_or(hide_in, |d| d.min(hide_in)));
        }
        if self.loading {
            let poll = Duration::from_millis(16);
            wake = Some(wake.map_or(poll, |d| d.min(poll)));
        }
        // A fading flash wants frames until it is spent, and one more to draw it gone.
        if let Some((_, at)) = self.flash {
            let left = FLASH.saturating_sub(now.saturating_duration_since(at));
            if !left.is_zero() {
                let next = left.min(FLASH_FRAME);
                wake = Some(wake.map_or(next, |d| d.min(next)));
            }
        }
        wake
    }

    /// Drains completed background replies without blocking. Returns `true` if anything visible
    /// changed.
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        while let Ok(reply) = self.rx.try_recv() {
            match reply {
                Reply::Search { generation, rows } => {
                    if generation == self.generation {
                        self.rows = rows;
                        self.loading = false;
                        changed = true;
                    }
                }
                Reply::Filters { languages, letters } => {
                    self.languages = languages;
                    self.letters = letters;
                    changed = true;
                }
                Reply::ActionError(message) => {
                    self.last_error = Some(message);
                    changed = true;
                }
            }
        }
        changed
    }

    /// Inserts typed text from an `SDL_EVENT_TEXT_INPUT` event when the search field is active.
    pub fn handle_text_input(
        &mut self,
        text: &str,
        api: &ApiState,
        rt: &tokio::runtime::Handle,
    ) -> bool {
        if !self.open || !self.input.is_active() {
            return false;
        }
        if self.input.insert(text) {
            self.last_activity = Instant::now();
            self.trigger_search(api, rt);
            return true;
        }
        false
    }

    /// The search field's words while it is taking typing, for a clipboard shortcut to act on.
    #[must_use]
    pub fn active_search_text(&self) -> Option<&str> {
        (self.open && self.input.is_active()).then(|| self.input.text())
    }

    /// Pastes `clipboard` at the caret: its first line with words on it, so a copied list does not
    /// run together into one search. Returns whether the search changed.
    pub fn paste(&mut self, clipboard: &str, api: &ApiState, rt: &tokio::runtime::Handle) -> bool {
        let line = clipboard
            .lines()
            .find(|line| !line.trim().is_empty())
            .unwrap_or_default();
        self.handle_text_input(line, api, rt)
    }

    /// Empties the search field after a cut, and searches again for everything.
    pub fn clear_search(&mut self, api: &ApiState, rt: &tokio::runtime::Handle) {
        self.last_activity = Instant::now();
        if self.input.clear() {
            self.trigger_search(api, rt);
        }
    }

    /// Handles a key press while the Songs panel is open.
    pub fn handle_key_down(
        &mut self,
        key: Keycode,
        keymod: Mod,
        panel: Option<&SongsPanel>,
        api: &ApiState,
        rt: &tokio::runtime::Handle,
    ) -> SongsKeyOutcome {
        if !self.open {
            return SongsKeyOutcome::Ignored;
        }
        self.last_activity = Instant::now();
        // Back and Escape take one thing away at a time: an open filter list, then the words being
        // typed, then the field, then the panel. Emptying the words is its own press so a remote
        // can start a search over without walking the caret back one letter at a time.
        if matches!(key, Keycode::Escape | Keycode::AcBack) {
            if let Some(kind) = self.open_popup.take() {
                if self.focus.is_some()
                    && let Some(p) = panel
                {
                    self.focus = p
                        .header_index_of(SongsHit::Filter(kind))
                        .map(SongsFocus::Header);
                }
            } else if self.input.is_active() && !self.input.text().is_empty() {
                self.clear_search(api, rt);
            } else if self.input.is_active() {
                self.input.deactivate();
            } else {
                self.close();
            }
            return SongsKeyOutcome::Consumed;
        }
        // Delete empties the search in one press, wherever the caret is and whether or not the
        // field has the typing: the number pad's Delete clears the number the same way. The field's
        // own forward delete is the price, and a search is a few words, not a document.
        if key == Keycode::Delete && !keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD) {
            self.clear_search(api, rt);
            return SongsKeyOutcome::Consumed;
        }
        // A remote's Home opened the panel and closes it, and so does a keyboard's, except while the
        // field is typing: there it takes the caret to the start, as Home does in any text box.
        if key == Keycode::AcHome || (key == Keycode::Home && !self.input.is_active()) {
            self.close();
            return SongsKeyOutcome::Consumed;
        }
        // A remote's search key, and a keyboard's Find, hop between the two places a search is
        // used from: the field, and the results at the row on top of the list. Not `/` or `Ctrl+F`,
        // which only ever take the cursor back to the field.
        if matches!(key, Keycode::AcSearch | Keycode::Find) {
            let in_list = !self.input.is_active()
                && matches!(self.focus, Some(SongsFocus::Row(_) | SongsFocus::Rail(_)));
            self.open_popup = None;
            if in_list {
                self.focus = None;
                self.input.activate();
            } else if let Some(row) = panel.and_then(SongsPanel::top_row) {
                self.input.deactivate();
                self.focus = Some(SongsFocus::Row(row));
            }
            return SongsKeyOutcome::Consumed;
        }
        // A remote's queue key goes to the queue from here as the header's Queue button does.
        // Before the field, which would otherwise take it as a key it does not use.
        if matches!(key, Keycode::Application | Keycode::Menu) {
            self.close();
            return SongsKeyOutcome::OpenQueue { dpad: true };
        }
        // Before the field, so a page key scrolls the results while somebody is still typing.
        if let Some(direction) = page_direction(key) {
            if let Some(p) = panel
                && let Some(next) = p.page(direction, &mut self.scroll)
            {
                self.input.deactivate();
                self.focus = Some(next);
            }
            return SongsKeyOutcome::Consumed;
        }
        if self.input.is_active() {
            if key == Keycode::Down {
                self.input.deactivate();
                if let Some(p) = panel {
                    self.focus = Some(SongsFocus::Header(0));
                    self.focus = Some(p.move_focus(
                        UiDirection::Down,
                        &mut self.scroll,
                        &mut self.rail_scroll,
                    ));
                }
                return SongsKeyOutcome::Consumed;
            }
            match self.input.handle_key(key, keymod) {
                TextInputEvent::Changed => {
                    self.trigger_search(api, rt);
                    return SongsKeyOutcome::Consumed;
                }
                TextInputEvent::Moved => return SongsKeyOutcome::Consumed,
                TextInputEvent::Submitted => {
                    self.input.deactivate();
                    return SongsKeyOutcome::Consumed;
                }
                TextInputEvent::Cancelled => {
                    self.input.deactivate();
                    return SongsKeyOutcome::Consumed;
                }
                TextInputEvent::Ignored => {
                    // Consume printable / editing keys while the search box is focused so bare
                    // letter hotkeys (`Q`, `N`, `W`, etc.) never fire while typing.
                    return SongsKeyOutcome::Consumed;
                }
            }
        }
        // D-pad / arrow navigation inside the open Songs panel (focus stays inside the panel).
        let dir = match key {
            Keycode::Up => Some(UiDirection::Up),
            Keycode::Down => Some(UiDirection::Down),
            Keycode::Left => Some(UiDirection::Left),
            Keycode::Right => Some(UiDirection::Right),
            _ => None,
        };
        if let Some(dir) = dir {
            if let Some(p) = panel {
                let next = p.move_focus(dir, &mut self.scroll, &mut self.rail_scroll);
                if let SongsFocus::Popup(idx) = next {
                    let row_h = p.scale().target();
                    self.popup_scroll
                        .ensure_visible(idx as f32 * row_h, row_h, 0.0);
                }
                self.focus = Some(next);
            }
            return SongsKeyOutcome::Consumed;
        }
        if matches!(key, Keycode::Return | Keycode::Return2 | Keycode::KpEnter)
            && let Some(p) = panel
            && let Some(hit) = p.focused_hit()
        {
            match hit {
                SongsHit::Filter(kind) => {
                    let was_open = self.open_popup == Some(kind);
                    self.handle_hit(hit, 0.0, p, api, rt);
                    self.focus = if was_open {
                        p.header_index_of(SongsHit::Filter(kind))
                            .map(SongsFocus::Header)
                    } else {
                        Some(SongsFocus::Popup(0))
                    };
                }
                SongsHit::PopupOption(kind, _) => {
                    self.handle_hit(hit, 0.0, p, api, rt);
                    self.focus = p
                        .header_index_of(SongsHit::Filter(kind))
                        .map(SongsFocus::Header);
                }
                _ => {
                    if self.handle_hit(hit, 0.0, p, api, rt) {
                        return SongsKeyOutcome::OpenQueue { dpad: true };
                    }
                }
            }
            return SongsKeyOutcome::Consumed;
        }
        // When the search box is not active, `/` or `Ctrl+F` focuses it again.
        let ctrl = keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD);
        if (key == Keycode::Slash && !ctrl) || (key == Keycode::F && ctrl) {
            self.input.activate();
            self.open_popup = None;
            return SongsKeyOutcome::Consumed;
        }
        SongsKeyOutcome::Ignored
    }

    /// Scrolls the open popup or the results list on a mouse wheel event.
    pub fn handle_wheel(
        &mut self,
        wheel_y: f32,
        panel: &SongsPanel,
        popup_max_scroll: Option<f32>,
    ) {
        self.last_activity = Instant::now();
        let step = panel.scale().target() * 1.5;
        if let Some(max_scroll) = popup_max_scroll {
            self.popup_scroll.set_bounds(1.0, 1.0 + max_scroll);
            self.popup_scroll.wheel(wheel_y, step);
        } else {
            self.scroll
                .set_bounds(panel.viewport().h, panel.content_h());
            self.scroll.wheel(wheel_y, step);
        }
    }

    /// Begins a touch gesture inside the results viewport.
    pub fn begin_touch(&mut self, y: f32, panel: &SongsPanel) {
        self.last_activity = Instant::now();
        self.scroll
            .set_bounds(panel.viewport().h, panel.content_h());
        self.scroll.begin_touch(y);
    }

    /// Updates a touch gesture; returns `true` while actively dragging to scroll.
    pub fn move_touch(&mut self, y: f32, panel: &SongsPanel) -> bool {
        self.last_activity = Instant::now();
        let slop = panel.scale().pt(10.0);
        self.scroll.move_touch(y, slop)
    }

    /// Ends a touch gesture; returns `true` if it was a scroll drag rather than a tap.
    pub fn end_touch(&mut self) -> bool {
        self.scroll.end_touch()
    }

    /// Updates scrollbar thumb drag position.
    pub fn drag_thumb(&mut self, y: f32, panel: &SongsPanel) {
        self.last_activity = Instant::now();
        self.scroll
            .set_bounds(panel.viewport().h, panel.content_h());
        let pad = panel.scale().pt(3.0);
        let vp = panel.viewport();
        let track = sdl3::render::FRect::new(vp.x, vp.y + pad, 6.0, (vp.h - 2.0 * pad).max(0.0));
        self.scroll
            .scroll_to_thumb_y(track, y, panel.scale().pt(24.0));
    }

    /// Stops dragging the scrollbar thumb.
    pub fn end_thumb_drag(&mut self) {
        self.scroll.end_thumb_drag();
    }

    /// Acts on a click or tap hit on the Songs panel. Returns `true` if the user asked to switch
    /// to the Queue panel.
    pub fn handle_hit(
        &mut self,
        hit: SongsHit,
        y: f32,
        panel: &SongsPanel,
        api: &ApiState,
        rt: &tokio::runtime::Handle,
    ) -> bool {
        self.last_activity = Instant::now();
        match hit {
            SongsHit::SearchField => {
                self.open_popup = None;
                self.input.activate();
            }
            SongsHit::ClearSearch => {
                self.open_popup = None;
                if self.input.clear() {
                    self.trigger_search(api, rt);
                }
            }
            SongsHit::Filter(kind) => {
                self.input.deactivate();
                if self.open_popup == Some(kind) {
                    self.open_popup = None;
                } else {
                    self.open_popup = Some(kind);
                    self.popup_scroll.set_offset(0.0);
                }
            }
            SongsHit::OpenQueue => {
                self.close();
                return true;
            }
            SongsHit::Close | SongsHit::Outside => {
                self.close();
            }
            SongsHit::PopupClose => {
                self.open_popup = None;
            }
            SongsHit::PopupOption(kind, choice) => {
                self.apply_filter_choice(kind, choice);
                self.open_popup = None;
                self.trigger_search(api, rt);
            }
            SongsHit::Letter(initial) => {
                self.initial = initial;
                self.open_popup = None;
                self.trigger_search(api, rt);
            }
            SongsHit::Scrollbar => {
                self.scroll.begin_thumb_drag();
                self.drag_thumb(y, panel);
            }
            SongsHit::Queue(idx) => {
                if let Some(row) = self.rows.get(idx) {
                    self.flash = Some((row.code, Instant::now()));
                    self.toggle_song(row.code, api, rt);
                }
            }
        }
        false
    }

    /// Lays out the [`SongsPanel`] for the current frame, or `None` when closed.
    #[must_use]
    pub fn build_panel(
        &self,
        (room_w, room_h): (f32, f32),
        playing: bool,
        pointer: Option<(f32, f32)>,
        scale: km_display::UiScale,
        queued_codes: &HashSet<SongCode>,
        words: &sm_locale::Catalog,
    ) -> Option<SongsPanel> {
        if !self.open {
            return None;
        }
        let field_label = match self.search_field {
            SearchField::Everything => None,
            SearchField::Title => Some(
                words
                    .msg(km_display::words::SONGS_FILTER_TITLE)
                    .into_owned(),
            ),
            SearchField::Artist => Some(
                words
                    .msg(km_display::words::SONGS_FILTER_ARTIST)
                    .into_owned(),
            ),
            SearchField::Code => Some(words.msg(km_display::words::SONGS_FILTER_CODE).into_owned()),
        };
        let language_label = self.language.as_deref().map(|code| {
            self.languages
                .iter()
                .find(|l| l.value == code)
                .map_or_else(|| code.to_owned(), |l| l.label.clone())
        });
        let initial_label = self.initial.map(|ch| {
            if ch == '#' {
                "0\u{2013}9".to_owned()
            } else {
                ch.to_string()
            }
        });
        let (popup_options, popup_selected) = match self.open_popup {
            Some(SongsFilterKind::Field) => (
                vec![
                    FilterOption {
                        value: "title".to_owned(),
                        label: words
                            .msg(km_display::words::SONGS_FILTER_TITLE)
                            .into_owned(),
                        count: None,
                    },
                    FilterOption {
                        value: "artist".to_owned(),
                        label: words
                            .msg(km_display::words::SONGS_FILTER_ARTIST)
                            .into_owned(),
                        count: None,
                    },
                    FilterOption {
                        value: "code".to_owned(),
                        label: words.msg(km_display::words::SONGS_FILTER_CODE).into_owned(),
                        count: None,
                    },
                ],
                match self.search_field {
                    SearchField::Everything => None,
                    SearchField::Title => Some("title".to_owned()),
                    SearchField::Artist => Some("artist".to_owned()),
                    SearchField::Code => Some("code".to_owned()),
                },
            ),
            Some(SongsFilterKind::Language) => (self.languages.clone(), self.language.clone()),
            Some(SongsFilterKind::Initial) => {
                (self.letters.clone(), self.initial.map(|ch| ch.to_string()))
            }
            None => (Vec::new(), None),
        };
        let rows = self
            .rows
            .iter()
            .map(|r| SongRow {
                queued: queued_codes.contains(&r.code),
                ..r.clone()
            })
            .collect();
        let state = SongsPanelState {
            playing,
            input: self.input.clone(),
            rows,
            loading: self.loading,
            field_label,
            language_label,
            initial_label,
            open_popup: self.open_popup,
            popup_options,
            popup_selected,
            popup_scroll: self.popup_scroll.offset(),
            scroll: self.scroll.offset(),
            dragging_thumb: self.scroll.is_thumb_dragging(),
            letters: self.letters.clone(),
            active_initial: self.initial,
            rail_scroll: self.rail_scroll.offset(),
            focus: self.focus,
            flash: self.flash_left(Instant::now()),
        };
        Some(SongsPanel::with_scale(
            room_w, room_h, state, pointer, scale,
        ))
    }

    fn apply_filter_choice(&mut self, kind: SongsFilterKind, choice: Option<usize>) {
        match kind {
            SongsFilterKind::Field => {
                self.search_field = match choice {
                    None => SearchField::Everything,
                    Some(0) => SearchField::Title,
                    Some(1) => SearchField::Artist,
                    Some(2) => SearchField::Code,
                    _ => SearchField::Everything,
                };
            }
            SongsFilterKind::Language => {
                self.language = choice
                    .and_then(|idx| self.languages.get(idx))
                    .map(|opt| opt.value.clone());
            }
            SongsFilterKind::Initial => {
                self.initial = choice
                    .and_then(|idx| self.letters.get(idx))
                    .and_then(|opt| opt.value.chars().next());
            }
        }
    }

    fn trigger_search(&mut self, api: &ApiState, rt: &tokio::runtime::Handle) {
        self.generation = self.generation.wrapping_add(1);
        let generation = self.generation;
        self.loading = true;
        self.scroll.set_offset(0.0);

        let text = self.input.text().trim();
        let text = (!text.is_empty()).then(|| text.to_owned());
        let sort = if text.is_some() {
            SortOrder::Relevance
        } else {
            SortOrder::Title
        };
        let query = SearchQuery {
            text,
            field: self.search_field,
            language: self.language.clone(),
            initial: self.initial,
            sort,
            limit: PAGE_LIMIT,
            offset: 0,
            ..Default::default()
        };

        let api = api.clone();
        let tx = self.tx.clone();
        rt.spawn(async move {
            match km_api::ops::off_runtime(&api, move |state| {
                km_api::ops::search_songs(state, &query)
            })
            .await
            {
                Ok(songs) => {
                    let rows = songs
                        .into_iter()
                        .map(|s| SongRow {
                            code: s.number,
                            title: s.title,
                            artist: s.artist,
                            duration_ms: s.duration_ms,
                            queued: false,
                        })
                        .collect();
                    let _ = tx.send(Reply::Search { generation, rows });
                }
                Err(error) => {
                    let _ = tx.send(Reply::ActionError(error.to_string()));
                }
            }
        });
    }

    fn fetch_filters(&self, api: &ApiState, rt: &tokio::runtime::Handle) {
        let api = api.clone();
        let tx = self.tx.clone();
        rt.spawn(async move {
            let result = km_api::ops::off_runtime(&api, |state| {
                let langs = km_api::ops::languages(state, &[])?;
                let lets = km_api::ops::letters(state, &[])?;
                Ok((langs, lets))
            })
            .await;

            if let Ok((langs, lets)) = result {
                let languages = langs
                    .into_iter()
                    .map(|(code, count)| FilterOption {
                        label: code.to_uppercase(),
                        value: code,
                        count: Some(count),
                    })
                    .collect();
                let letters = lets
                    .into_iter()
                    .map(|(ch, count)| FilterOption {
                        value: ch.to_string(),
                        label: if ch == '#' {
                            "0\u{2013}9".to_owned()
                        } else {
                            ch.to_string()
                        },
                        count: Some(count),
                    })
                    .collect();
                let _ = tx.send(Reply::Filters { languages, letters });
            }
        });
    }

    /// Queues `code`, or takes it back out when it is the queue's last entry.
    ///
    /// **The queue is read where the change is made**, on the blocking thread, rather than from
    /// the checkmark on the frame: a phone may have queued or removed a song since that frame was
    /// drawn, and the last entry is exactly what that changes.
    fn toggle_song(&self, code: SongCode, api: &ApiState, rt: &tokio::runtime::Handle) {
        let api = api.clone();
        let tx = self.tx.clone();
        rt.spawn(async move {
            let result = km_api::ops::off_runtime(&api, move |state| {
                match entry_to_unqueue(&state.controller().queue(), code) {
                    Some(entry_id) => km_api::ops::dequeue(state, entry_id).map(|_| ()),
                    None => km_api::ops::enqueue(state, code).map(|_| ()),
                }
            })
            .await;
            if let Err(error) = result {
                let _ = tx.send(Reply::ActionError(error.to_string()));
            }
        });
    }
}

/// The entry a press of a row's Queue button takes away instead of queueing `code` again.
///
/// **Only the queue's last entry, and only when it is this song**: a second press straight after
/// the first undoes it. A song waiting further up is queued again, because a room may want the
/// same song twice — and a song that is only playing is queued again too, so the button never
/// stops the song on the deck.
fn entry_to_unqueue(queue: &[km_queue::queue::QueueEntry], code: SongCode) -> Option<u64> {
    queue
        .last()
        .filter(|entry| entry.number == code)
        .map(|entry| entry.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use km_queue::queue::QueueEntry;

    #[test]
    fn a_bare_letter_types_itself_and_shift_or_caps_lock_capitalize_it() {
        assert_eq!(search_letter(Keycode::A, Mod::NOMOD), Some('a'));
        assert_eq!(search_letter(Keycode::Z, Mod::NOMOD), Some('z'));
        assert_eq!(search_letter(Keycode::N, Mod::LSHIFTMOD), Some('N'));
        assert_eq!(search_letter(Keycode::N, Mod::CAPSMOD), Some('N'));
        assert_eq!(
            search_letter(Keycode::N, Mod::CAPSMOD | Mod::RSHIFTMOD),
            Some('n')
        );
    }

    #[test]
    fn only_the_page_keys_page() {
        assert_eq!(page_direction(Keycode::PageUp), Some(UiDirection::Up));
        assert_eq!(page_direction(Keycode::PageDown), Some(UiDirection::Down));
        assert_eq!(page_direction(Keycode::Down), None);
        assert_eq!(page_direction(Keycode::Home), None);
    }

    #[test]
    fn a_modified_letter_a_digit_or_a_symbol_is_not_a_search() {
        assert_eq!(search_letter(Keycode::Q, Mod::LCTRLMOD), None);
        assert_eq!(search_letter(Keycode::F, Mod::RALTMOD), None);
        assert_eq!(search_letter(Keycode::C, Mod::LGUIMOD), None);
        assert_eq!(search_letter(Keycode::_1, Mod::NOMOD), None);
        assert_eq!(search_letter(Keycode::Space, Mod::NOMOD), None);
        assert_eq!(search_letter(Keycode::Slash, Mod::NOMOD), None);
        assert_eq!(search_letter(Keycode::AcSearch, Mod::NOMOD), None);
    }

    fn entry(id: u64, number: u32) -> QueueEntry {
        QueueEntry {
            id,
            number: SongCode::new(number),
            title: format!("Song {number}"),
            artist: None,
            singer: None,
            duration_ms: 0,
            seat: None,
        }
    }

    #[test]
    fn a_song_not_waiting_is_queued() {
        let queue = [entry(1, 1001)];
        assert_eq!(entry_to_unqueue(&queue, SongCode::new(2002)), None);
        assert_eq!(entry_to_unqueue(&[], SongCode::new(2002)), None);
    }

    #[test]
    fn the_last_entry_is_taken_back() {
        let queue = [entry(1, 2002), entry(2, 1001)];
        assert_eq!(entry_to_unqueue(&queue, SongCode::new(1001)), Some(2));
    }

    #[test]
    fn a_song_further_up_is_queued_again() {
        let queue = [entry(1, 1001), entry(2, 2002)];
        assert_eq!(entry_to_unqueue(&queue, SongCode::new(1001)), None);
    }

    #[test]
    fn of_two_copies_only_the_last_goes() {
        let queue = [entry(1, 1001), entry(2, 2002), entry(3, 1001)];
        assert_eq!(entry_to_unqueue(&queue, SongCode::new(1001)), Some(3));
    }

    /// The platform's modifier: what a person reaches for to copy.
    fn primary() -> Mod {
        if cfg!(target_os = "macos") {
            Mod::LGUIMOD
        } else {
            Mod::LCTRLMOD
        }
    }

    #[test]
    fn the_platform_modifier_copies_cuts_and_pastes() {
        assert_eq!(
            clipboard_key(Keycode::C, primary()),
            Some(ClipboardKey::Copy)
        );
        assert_eq!(
            clipboard_key(Keycode::X, primary()),
            Some(ClipboardKey::Cut)
        );
        assert_eq!(
            clipboard_key(Keycode::V, primary()),
            Some(ClipboardKey::Paste)
        );
    }

    #[test]
    fn the_older_insert_and_delete_shortcuts_still_answer() {
        assert_eq!(
            clipboard_key(Keycode::Insert, Mod::LSHIFTMOD),
            Some(ClipboardKey::Paste)
        );
        assert_eq!(
            clipboard_key(Keycode::Insert, Mod::RCTRLMOD),
            Some(ClipboardKey::Copy)
        );
        assert_eq!(
            clipboard_key(Keycode::Delete, Mod::LSHIFTMOD),
            Some(ClipboardKey::Cut)
        );
    }

    #[test]
    fn bare_letters_and_plain_delete_are_typing() {
        assert_eq!(clipboard_key(Keycode::V, Mod::NOMOD), None);
        assert_eq!(clipboard_key(Keycode::C, Mod::LSHIFTMOD), None);
        assert_eq!(clipboard_key(Keycode::Delete, Mod::NOMOD), None);
        assert_eq!(clipboard_key(Keycode::F, primary()), None);
    }
}
