//! Display-loop controller for the native Queue panel.
//!
//! Owns the open/closed state, scroll state, and background action error channel so `display.rs`
//! only feeds SDL events in and pulls a laid-out [`km_display::QueuePanel`] out. Every mutation
//! runs through [`km_api::ops`] (`move_entry`, `dequeue`, `accept_request`, `decline_request`)
//! off the frame thread via [`km_api::ops::off_runtime`] so every connected phone remote stays in
//! step with actions taken on screen.

use std::sync::mpsc;

use km_api::ApiState;
use km_display::{
    QueueFocus, QueueHit, QueuePanel, QueuePanelState, RequestRow, ScrollState, UiDirection,
};
use km_queue::evening::RequestState;
use km_queue::queue::QueueEntry;
use sdl3::keyboard::Keycode;

/// What a key press on [`QueueController`] asks the display loop to do next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueKeyOutcome {
    /// Key was not handled by the Queue panel.
    Ignored,
    /// Key was consumed inside the Queue panel.
    Consumed,
    /// Switch to the Songs search panel (with D-pad focus if `dpad` is true).
    OpenSongs { dpad: bool },
}

/// What a click or tap on [`QueueController`] asks the display loop to do next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueAction {
    /// Handled inside the Queue panel.
    Handled,
    /// Switch to the Songs search panel.
    OpenSongs,
}

/// Application state for the native Queue panel.
pub struct QueueController {
    open: bool,
    scroll: ScrollState,
    focus: Option<QueueFocus>,
    tx: mpsc::Sender<String>,
    rx: mpsc::Receiver<String>,
    last_error: Option<String>,
}

impl Default for QueueController {
    fn default() -> Self {
        Self::new()
    }
}

impl QueueController {
    /// Creates a closed Queue panel controller.
    #[must_use]
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            open: false,
            scroll: ScrollState::new(),
            focus: None,
            tx,
            rx,
            last_error: None,
        }
    }

    /// Whether the Queue panel is currently open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens the Queue panel.
    pub fn open(&mut self) {
        self.open = true;
        self.focus = None;
    }

    /// Opens the Queue panel for D-pad navigation with focus initialized on the header.
    pub fn open_dpad(&mut self) {
        self.open = true;
        self.focus = Some(QueueFocus::Header(0));
    }

    /// Clears D-pad focus (e.g. when a mouse or touch interaction arrives).
    pub fn clear_focus(&mut self) {
        self.focus = None;
    }

    /// Closes the Queue panel and releases any active scroll drag.
    pub fn close(&mut self) {
        self.open = false;
        self.focus = None;
        self.scroll.end_thumb_drag();
        self.scroll.end_touch();
    }

    /// Whether the scrollbar thumb is currently being dragged.
    #[must_use]
    pub fn is_thumb_dragging(&self) -> bool {
        self.scroll.is_thumb_dragging()
    }

    /// Takes the most recent action error message, if any, for display in the status/flash line.
    pub fn take_error(&mut self) -> Option<String> {
        self.last_error.take()
    }

    /// Drains completed background error replies without blocking. Returns `true` if one arrived.
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        while let Ok(message) = self.rx.try_recv() {
            self.last_error = Some(message);
            changed = true;
        }
        changed
    }

    /// Handles a key press while the Queue panel is open.
    pub fn handle_key_down(
        &mut self,
        key: Keycode,
        panel: Option<&QueuePanel>,
        api: &ApiState,
        rt: &tokio::runtime::Handle,
    ) -> QueueKeyOutcome {
        if !self.open {
            return QueueKeyOutcome::Ignored;
        }
        // A remote's queue key closes what it opened, as Back does.
        if matches!(
            key,
            Keycode::Escape | Keycode::AcBack | Keycode::Application | Keycode::Menu
        ) {
            self.close();
            return QueueKeyOutcome::Consumed;
        }
        if let Some(direction) = crate::songs_panel::page_direction(key) {
            if let Some(p) = panel
                && let Some(next) = p.page(direction, &mut self.scroll)
            {
                self.focus = Some(next);
            }
            return QueueKeyOutcome::Consumed;
        }
        let dir = match key {
            Keycode::Up => Some(UiDirection::Up),
            Keycode::Down => Some(UiDirection::Down),
            Keycode::Left => Some(UiDirection::Left),
            Keycode::Right => Some(UiDirection::Right),
            _ => None,
        };
        if let Some(dir) = dir {
            if let Some(p) = panel {
                self.focus = Some(p.move_focus(dir, &mut self.scroll));
            }
            return QueueKeyOutcome::Consumed;
        }
        if matches!(key, Keycode::Return | Keycode::Return2 | Keycode::KpEnter)
            && let Some(p) = panel
            && let Some(hit) = p.focused_hit()
        {
            if self.handle_hit(hit, 0.0, p, api, rt) == QueueAction::OpenSongs {
                return QueueKeyOutcome::OpenSongs { dpad: true };
            }
            return QueueKeyOutcome::Consumed;
        }
        QueueKeyOutcome::Ignored
    }

    /// Scrolls the list on a mouse wheel event.
    pub fn handle_wheel(&mut self, wheel_y: f32, panel: &QueuePanel) {
        let step = panel.scale().target() * 1.5;
        self.scroll
            .set_bounds(panel.viewport().h, panel.content_h());
        self.scroll.wheel(wheel_y, step);
    }

    /// Begins a touch gesture inside the list viewport.
    pub fn begin_touch(&mut self, y: f32, panel: &QueuePanel) {
        self.scroll
            .set_bounds(panel.viewport().h, panel.content_h());
        self.scroll.begin_touch(y);
    }

    /// Updates a touch gesture; returns `true` while actively dragging to scroll.
    pub fn move_touch(&mut self, y: f32, panel: &QueuePanel) -> bool {
        let slop = panel.scale().pt(10.0);
        self.scroll.move_touch(y, slop)
    }

    /// Ends a touch gesture; returns `true` if it was a scroll drag rather than a tap.
    pub fn end_touch(&mut self) -> bool {
        self.scroll.end_touch()
    }

    /// Updates scrollbar thumb drag position.
    pub fn drag_thumb(&mut self, y: f32, panel: &QueuePanel) {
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

    /// Acts on a click or tap hit on the Queue panel.
    pub fn handle_hit(
        &mut self,
        hit: QueueHit,
        y: f32,
        panel: &QueuePanel,
        api: &ApiState,
        rt: &tokio::runtime::Handle,
    ) -> QueueAction {
        match hit {
            QueueHit::OpenSongs => {
                self.close();
                QueueAction::OpenSongs
            }
            QueueHit::Close | QueueHit::Outside => {
                self.close();
                QueueAction::Handled
            }
            QueueHit::Scrollbar => {
                self.scroll.begin_thumb_drag();
                self.drag_thumb(y, panel);
                QueueAction::Handled
            }
            QueueHit::MoveUp { entry_id, index } => {
                if let Some(to_index) = index.checked_sub(1) {
                    self.spawn_op(api, rt, move |state| {
                        km_api::ops::move_entry(state, entry_id, to_index).map(|_| ())
                    });
                }
                QueueAction::Handled
            }
            QueueHit::MoveDown { entry_id, index } => {
                let to_index = index.saturating_add(1);
                self.spawn_op(api, rt, move |state| {
                    km_api::ops::move_entry(state, entry_id, to_index).map(|_| ())
                });
                QueueAction::Handled
            }
            QueueHit::Remove(entry_id) => {
                self.spawn_op(api, rt, move |state| {
                    km_api::ops::dequeue(state, entry_id).map(|_| ())
                });
                QueueAction::Handled
            }
            QueueHit::AcceptRequest(request_id) => {
                self.spawn_op(api, rt, move |state| {
                    km_api::ops::accept_request(state, request_id, false).map(|_| ())
                });
                QueueAction::Handled
            }
            QueueHit::DeclineRequest(request_id) => {
                self.spawn_op(api, rt, move |state| {
                    km_api::ops::decline_request(state, request_id).map(|_| ())
                });
                QueueAction::Handled
            }
        }
    }

    /// Lays out the [`QueuePanel`] for the current frame, or `None` when closed.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn build_panel(
        &mut self,
        room_w: f32,
        room_h: f32,
        playing: bool,
        remaining_ms: u32,
        queue: Vec<QueueEntry>,
        remote_served: bool,
        api: &ApiState,
        pointer: Option<(f32, f32)>,
        scale: km_display::UiScale,
    ) -> Option<QueuePanel> {
        if !self.open {
            return None;
        }
        let evening = api.controller().evening();
        let accepting_requests = remote_served && evening.accepting;
        let requests = if accepting_requests {
            waiting_requests(api)
        } else {
            Vec::new()
        };

        let state = QueuePanelState {
            playing,
            remaining_ms,
            queue,
            accepting_requests,
            requests,
            scroll: self.scroll.offset(),
            dragging_thumb: self.scroll.is_thumb_dragging(),
            focus: self.focus,
        };
        let panel = QueuePanel::with_scale(room_w, room_h, state, pointer, scale);
        // Clamp scroll offset and focus if entries were removed or requests accepted.
        self.scroll
            .set_bounds(panel.viewport().h, panel.content_h());
        self.focus = panel.clamp_focus(self.focus);
        Some(panel)
    }

    fn spawn_op<F>(&self, api: &ApiState, rt: &tokio::runtime::Handle, op: F)
    where
        F: FnOnce(&ApiState) -> km_api::error::ApiResult<()> + Send + 'static,
    {
        let api = api.clone();
        let tx = self.tx.clone();
        rt.spawn(async move {
            if let Err(error) = km_api::ops::off_runtime(&api, op).await {
                let _ = tx.send(error.to_string());
            }
        });
    }
}

/// Collects waiting requests from the machine, resolving each seat's display name.
fn waiting_requests(api: &ApiState) -> Vec<RequestRow> {
    let seats = api.controller().seats();
    api.controller()
        .requests()
        .into_iter()
        .filter(|req| req.state == RequestState::Waiting)
        .map(|req| {
            let singer = seats
                .iter()
                .find(|seat| seat.id == req.seat)
                .and_then(|seat| {
                    seat.name
                        .clone()
                        .or_else(|| seat.guest.map(|n| format!("Guest {n}")))
                });
            RequestRow {
                id: req.id,
                title: req.title,
                artist: req.artist,
                singer,
            }
        })
        .collect()
}
