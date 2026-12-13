//! Display-loop controller for the native Songs search panel.
//!
//! Owns the search text, active filters, scroll state, and background query channel so
//! `display.rs` only feeds SDL events in and pulls a laid-out [`km_display::SongsPanel`] out.
//! Every catalog query and queue action runs through [`km_api::ops`] off the frame thread via
//! [`km_api::ops::off_runtime`], and the previous result list stays on screen until the new one
//! arrives so the panel never flashes empty between keystrokes.

use std::sync::mpsc;
use std::time::Duration;

use km_api::ApiState;
use km_api::machine::TransportCommand;
use km_catalog::{SearchQuery, SortOrder};
use km_display::{
    FilterOption, ScrollState, SongRow, SongsFilterKind, SongsHit, SongsPanel, SongsPanelState,
    TextInput, TextInputEvent, UiMode,
};
use km_songcode::SongCode;
use sdl3::keyboard::{Keycode, Mod};

/// Maximum rows fetched per Songs panel query.
const PAGE_LIMIT: usize = 200;

/// What a background task finished computing for [`SongsController`].
enum Reply {
    Search {
        generation: u64,
        rows: Vec<SongRow>,
    },
    Filters {
        packages: Vec<FilterOption>,
        languages: Vec<FilterOption>,
        letters: Vec<FilterOption>,
    },
    ActionError(String),
}

/// Which queue action a row button asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RowAction {
    Queue,
    Next,
    Now,
}

/// Application state for the native Songs search panel.
pub struct SongsController {
    open: bool,
    input: TextInput,
    scroll: ScrollState,
    popup_scroll: ScrollState,
    package_id: Option<String>,
    language: Option<String>,
    initial: Option<char>,
    open_popup: Option<SongsFilterKind>,
    rows: Vec<SongRow>,
    packages: Vec<FilterOption>,
    languages: Vec<FilterOption>,
    letters: Vec<FilterOption>,
    loading: bool,
    generation: u64,
    tx: mpsc::Sender<Reply>,
    rx: mpsc::Receiver<Reply>,
    last_error: Option<String>,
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
            input: TextInput::new(),
            scroll: ScrollState::new(),
            popup_scroll: ScrollState::new(),
            package_id: None,
            language: None,
            initial: None,
            open_popup: None,
            rows: Vec::new(),
            packages: Vec::new(),
            languages: Vec::new(),
            letters: Vec::new(),
            loading: false,
            generation: 0,
            tx,
            rx,
            last_error: None,
        }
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
        self.open_popup = None;
        if focus_input {
            self.input.activate();
        } else {
            self.input.deactivate();
        }
        self.fetch_filters(api, rt);
        self.trigger_search(api, rt);
    }

    /// Closes the Songs panel and releases any active text input or scroll drag.
    pub fn close(&mut self) {
        self.open = false;
        self.open_popup = None;
        self.input.deactivate();
        self.scroll.end_thumb_drag();
        self.scroll.end_touch();
    }

    /// Advances the search caret blink timer; returns `true` if caret visibility flipped.
    pub fn advance_blink(&mut self, dt: Duration) -> bool {
        self.open && self.input.advance_blink(dt)
    }

    /// Soonest wake-up needed by the Songs panel (caret blink or in-flight query polling).
    #[must_use]
    pub fn next_wake_in(&self) -> Option<Duration> {
        if !self.open {
            return None;
        }
        let mut wake = self.input.next_blink_in();
        if self.loading {
            let poll = Duration::from_millis(16);
            wake = Some(wake.map_or(poll, |d| d.min(poll)));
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
                Reply::Filters {
                    packages,
                    languages,
                    letters,
                } => {
                    self.packages = packages;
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
            self.trigger_search(api, rt);
            return true;
        }
        false
    }

    /// Handles a key press while the Songs panel is open. Returns `true` if the event was consumed.
    pub fn handle_key_down(
        &mut self,
        key: Keycode,
        keymod: Mod,
        api: &ApiState,
        rt: &tokio::runtime::Handle,
    ) -> bool {
        if !self.open {
            return false;
        }
        if key == Keycode::Escape {
            if self.open_popup.is_some() {
                self.open_popup = None;
            } else {
                self.close();
            }
            return true;
        }
        if self.input.is_active() {
            match self.input.handle_key(key, keymod) {
                TextInputEvent::Changed => {
                    self.trigger_search(api, rt);
                    return true;
                }
                TextInputEvent::Moved => return true,
                TextInputEvent::Submitted => {
                    self.input.deactivate();
                    return true;
                }
                TextInputEvent::Cancelled => {
                    self.close();
                    return true;
                }
                TextInputEvent::Ignored => {
                    // Consume printable / editing keys while the search box is focused so bare
                    // letter hotkeys (`F`, `Q`, `N`, etc.) never fire while typing.
                    return true;
                }
            }
        }
        // When the search box is not active, `/` or `Ctrl+F` focuses it again.
        let ctrl = keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD);
        if (key == Keycode::Slash && !ctrl) || (key == Keycode::F && ctrl) {
            self.input.activate();
            self.open_popup = None;
            return true;
        }
        false
    }

    /// Scrolls the open popup or the results list on a mouse wheel event.
    pub fn handle_wheel(
        &mut self,
        wheel_y: f32,
        panel: &SongsPanel,
        popup_max_scroll: Option<f32>,
    ) {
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
        self.scroll
            .set_bounds(panel.viewport().h, panel.content_h());
        self.scroll.begin_touch(y);
    }

    /// Updates a touch gesture; returns `true` while actively dragging to scroll.
    pub fn move_touch(&mut self, y: f32, panel: &SongsPanel) -> bool {
        let slop = panel.scale().pt(10.0);
        self.scroll.move_touch(y, slop)
    }

    /// Ends a touch gesture; returns `true` if it was a scroll drag rather than a tap.
    pub fn end_touch(&mut self) -> bool {
        self.scroll.end_touch()
    }

    /// Updates scrollbar thumb drag position.
    pub fn drag_thumb(&mut self, y: f32, panel: &SongsPanel) {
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
            SongsHit::Scrollbar => {
                self.scroll.begin_thumb_drag();
                self.drag_thumb(y, panel);
            }
            SongsHit::Queue(idx) => {
                if let Some(row) = self.rows.get(idx) {
                    self.run_row_action(row.code, RowAction::Queue, api, rt);
                }
            }
            SongsHit::Next(idx) => {
                if let Some(row) = self.rows.get(idx) {
                    self.run_row_action(row.code, RowAction::Next, api, rt);
                }
            }
            SongsHit::Now(idx) => {
                if let Some(row) = self.rows.get(idx) {
                    self.run_row_action(row.code, RowAction::Now, api, rt);
                }
            }
        }
        false
    }

    /// Lays out the [`SongsPanel`] for the current frame, or `None` when closed.
    #[must_use]
    pub fn build_panel(
        &self,
        room_w: f32,
        room_h: f32,
        playing: bool,
        pointer: Option<(f32, f32)>,
        mode: UiMode,
    ) -> Option<SongsPanel> {
        if !self.open {
            return None;
        }
        let package_label = self.package_id.as_deref().map(|id| {
            self.packages
                .iter()
                .find(|p| p.value == id)
                .map_or_else(|| id.to_owned(), |p| p.label.clone())
        });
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
            Some(SongsFilterKind::Package) => (self.packages.clone(), self.package_id.clone()),
            Some(SongsFilterKind::Language) => (self.languages.clone(), self.language.clone()),
            Some(SongsFilterKind::Initial) => {
                (self.letters.clone(), self.initial.map(|ch| ch.to_string()))
            }
            None => (Vec::new(), None),
        };
        let state = SongsPanelState {
            playing,
            input: self.input.clone(),
            rows: self.rows.clone(),
            loading: self.loading,
            package_label,
            language_label,
            initial_label,
            open_popup: self.open_popup,
            popup_options,
            popup_selected,
            popup_scroll: self.popup_scroll.offset(),
            scroll: self.scroll.offset(),
            dragging_thumb: self.scroll.is_thumb_dragging(),
        };
        Some(SongsPanel::for_screen(room_w, room_h, state, pointer, mode))
    }

    fn apply_filter_choice(&mut self, kind: SongsFilterKind, choice: Option<usize>) {
        match kind {
            SongsFilterKind::Package => {
                self.package_id = choice
                    .and_then(|idx| self.packages.get(idx))
                    .map(|opt| opt.value.clone());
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
            package_id: self.package_id.clone(),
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
                let mut pkgs = km_api::ops::packages(state)?;
                pkgs.sort_by(|a, b| {
                    a.name
                        .to_lowercase()
                        .cmp(&b.name.to_lowercase())
                        .then_with(|| a.id.cmp(&b.id))
                });
                let langs = km_api::ops::languages(state, &[])?;
                let lets = km_api::ops::letters(state, &[])?;
                Ok((pkgs, langs, lets))
            })
            .await;

            if let Ok((pkgs, langs, lets)) = result {
                let packages = pkgs
                    .into_iter()
                    .map(|p| FilterOption {
                        label: if p.name.is_empty() {
                            p.id.clone()
                        } else {
                            p.name
                        },
                        value: p.id,
                        count: Some(p.song_count),
                    })
                    .collect();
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
                let _ = tx.send(Reply::Filters {
                    packages,
                    languages,
                    letters,
                });
            }
        });
    }

    fn run_row_action(
        &self,
        code: SongCode,
        action: RowAction,
        api: &ApiState,
        rt: &tokio::runtime::Handle,
    ) {
        let api = api.clone();
        let tx = self.tx.clone();
        rt.spawn(async move {
            let result = km_api::ops::off_runtime(&api, move |state| match action {
                RowAction::Queue => {
                    km_api::ops::enqueue(state, code)?;
                    Ok(())
                }
                RowAction::Next => {
                    let added = km_api::ops::enqueue(state, code)?;
                    // If the machine was idle, `enqueue` already started the song on the deck, so
                    // `move_entry` answering NotFound means it is already playing.
                    let _ = km_api::ops::move_entry(state, added.entry_id, 0);
                    Ok(())
                }
                RowAction::Now => {
                    let added = km_api::ops::enqueue(state, code)?;
                    if km_api::ops::move_entry(state, added.entry_id, 0).is_ok() {
                        km_api::ops::transport(state, TransportCommand::Skip)?;
                    }
                    Ok(())
                }
            })
            .await;
            if let Err(error) = result {
                let _ = tx.send(Reply::ActionError(error.to_string()));
            }
        });
    }
}
