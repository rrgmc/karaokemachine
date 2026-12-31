//! The remote's icons, drawn inline on a 24-unit grid.
//!
//! A template writes one as `{{ crate::icons::PLUS|safe }}`. **Constants and not a lookup by name**,
//! so a misspelled icon is a build failure rather than an empty button.
//!
//! **Drawn rather than written as characters**, because a phone picks its own font for a character
//! such as ▶ or ⚙, sometimes the emoji one, and each phone then shows a different size and color.
//! Inline rather than `<img>`, so a list of songs costs no request per row and an icon takes the
//! color of the button around it. `app.css` sizes them in `em`.
//!
//! Each carries its name as a second class, which is how a test finds one in a page. **An icon has no
//! accessible name**: the button around it needs a label or an `aria-label`.
//!
//! **The native remote draws these too.** `cargo km-native-assets` turns this file into its icons, and
//! `task check` fails until that has run after a change here.
//!
//! The set follows the owner's Go remote, which drew most of these first.

/// One icon: the name in its class, and what is drawn inside the 24-unit box.
macro_rules! icon {
    ($name:literal, $body:literal) => {
        concat!(
            r#"<svg class="icon icon-"#,
            $name,
            r#"" viewBox="0 0 24 24" aria-hidden="true" focusable="false">"#,
            $body,
            "</svg>"
        )
    };
}

pub const PLUS: &str = icon!("plus", r#"<path d="M12 5v14M5 12h14"/>"#);
pub const MINUS: &str = icon!("minus", r#"<path d="M5 12h14"/>"#);
pub const CLOSE: &str = icon!("close", r#"<path d="M6 6l12 12M18 6L6 18"/>"#);
/// Something failed. The native remote's empty screens draw it, and no page of the web remote does.
pub const ALERT: &str = icon!(
    "alert",
    r#"<path d="M12 4L21.5 20h-19zM12 10v4.5M12 17.2v.1"/>"#
);
pub const CHECK: &str = icon!("check", r#"<path d="M5 12.5l4.5 4.5L19 7.5"/>"#);
pub const UP: &str = icon!("up", r#"<path d="M12 19V5M6 11l6-6 6 6"/>"#);
pub const DOWN: &str = icon!("down", r#"<path d="M12 5v14M6 13l6 6 6-6"/>"#);
pub const LEFT: &str = icon!("left", r#"<path d="M15 5l-7 7 7 7"/>"#);
pub const RIGHT: &str = icon!("right", r#"<path d="M9 5l7 7-7 7"/>"#);

/// The fold, closed and open. A panel's other half, where [`MORE`] is actions not on the screen.
pub const FOLDED: &str = icon!("folded", r#"<path d="M5 9l7 7 7-7"/>"#);
pub const UNFOLDED: &str = icon!("unfolded", r#"<path d="M5 15l7-7 7 7"/>"#);
pub const MORE: &str = icon!(
    "more",
    r#"<g class="icon-fill"><circle cx="5" cy="12" r="2"/><circle cx="12" cy="12" r="2"/><circle cx="19" cy="12" r="2"/></g>"#
);

pub const SEARCH: &str = icon!(
    "search",
    r#"<circle cx="10.5" cy="10.5" r="6.5"/><path d="M15.5 15.5L20.5 20.5"/>"#
);
pub const STAR: &str = icon!(
    "star",
    r#"<path d="M12 3.2l2.7 5.6 6.1.8-4.5 4.2 1.1 6.1L12 17l-5.4 2.9 1.1-6.1-4.5-4.2 6.1-.8z"/>"#
);
pub const STAR_ON: &str = icon!(
    "star-on",
    r#"<path class="icon-fill" d="M12 3.2l2.7 5.6 6.1.8-4.5 4.2 1.1 6.1L12 17l-5.4 2.9 1.1-6.1-4.5-4.2 6.1-.8z"/>"#
);
pub const FOLDER: &str = icon!(
    "folder",
    r#"<path class="icon-fill" d="M4 6.5h5.5l2 2.5H20v10H4z"/>"#
);

pub const PLAY: &str = icon!(
    "play",
    r#"<path class="icon-fill" d="M8 5.5v13l10.5-6.5z"/>"#
);
pub const PAUSE: &str = icon!(
    "pause",
    r#"<path class="icon-fill" d="M7.5 5.5h2v13h-2zM14.5 5.5h2v13h-2z"/>"#
);
pub const STOP: &str = icon!("stop", r#"<path class="icon-fill" d="M7 7h10v10H7z"/>"#);
pub const SKIP: &str = icon!(
    "skip",
    r#"<path class="icon-fill" d="M6 6v12l9-6z"/><path d="M18.5 6v12"/>"#
);
pub const RESTART: &str = icon!(
    "restart",
    r#"<path d="M4.5 12a7.5 7.5 0 1 0 2.3-5.4L4 9M4 4v5h5"/>"#
);

pub const NOTE: &str = icon!(
    "note",
    r#"<path d="M9.5 17.5V6l10-2v11.5"/><circle cx="6.8" cy="17.5" r="2.7"/><circle cx="16.8" cy="15.5" r="2.7"/>"#
);
pub const QUEUE: &str = icon!(
    "queue",
    r#"<path d="M4 6h16M4 12h9M4 18h9"/><path class="icon-fill" d="M17 11.5v7l4.5-3.5z"/>"#
);
/// The Host tab: what waits, and what has been dealt with. Not a star, which is a favorite here.
pub const CHECKLIST: &str = icon!(
    "checklist",
    r#"<path d="M3.5 7l2 2 3.5-4M3.5 16.5l2 2 3.5-4M13 7h7.5M13 16.5h7.5"/>"#
);
/// The Setup tab's own mark, and worn by nothing else.
pub const GEAR: &str = icon!(
    "gear",
    r#"<circle cx="12" cy="12" r="6.4"/><circle cx="12" cy="12" r="2"/><path d="M12 5.6V3M12 21v-2.6M5.6 12H3M21 12h-2.6M7.5 7.5L5.6 5.6M18.4 18.4l-1.9-1.9M16.5 7.5l1.9-1.9M5.6 18.4l1.9-1.9"/>"#
);
pub const PERSON: &str = icon!(
    "person",
    r#"<circle cx="12" cy="8" r="4"/><path d="M4.5 20.5c.6-4 3.6-6 7.5-6s6.9 2 7.5 6"/>"#
);
/// A song queued with no singer: the plus, set apart from the ordinary one by its ring.
pub const PLUS_RING: &str = icon!(
    "plus-ring",
    r#"<circle cx="12" cy="12" r="8.5"/><path d="M12 8.2v7.6M8.2 12h7.6"/>"#
);
pub const BOOK: &str = icon!(
    "book",
    r#"<path d="M12 6.5C10 5 7 4.5 4 5v13c3-.5 6 0 8 1.5 2-1.5 5-2 8-1.5V5c-3-.5-6 0-8 1.5zM12 6.5v13"/>"#
);
pub const SHARE: &str = icon!(
    "share",
    r#"<path d="M4 8.5h15M15 4.5l4 4-4 4M20 15.5H5M9 11.5l-4 4 4 4"/>"#
);
pub const PENCIL: &str = icon!(
    "pencil",
    r#"<path d="M4.5 19.5l1-4.5L16 4.5l3.5 3.5L9 18.5z"/>"#
);
pub const DOWNLOAD: &str = icon!("download", r#"<path d="M12 4v11M7 10.5l5 5 5-5M5 20h14"/>"#);
pub const UPLOAD: &str = icon!("upload", r#"<path d="M12 15V4M7 8.5l5-5 5 5M5 20h14"/>"#);
pub const SEND: &str = icon!("send", r#"<path d="M7 17L17 7M8.5 7H17v8.5"/>"#);
pub const RECEIVE: &str = icon!("receive", r#"<path d="M17 7L7 17M15.5 17H7V8.5"/>"#);

/// The YouTube mark: a badge whose triangle is a hole, so it takes the button's color too. It is
/// wider than it is high, so it has a box and a class of its own, and nothing strokes it.
pub const YOUTUBE: &str = r#"<svg class="yt-icon" viewBox="0 0 24 17" aria-hidden="true" focusable="false"><path fill="currentColor" fill-rule="evenodd" d="M3.4 0h17.2A3.4 3.4 0 0 1 24 3.4v10.2a3.4 3.4 0 0 1-3.4 3.4H3.4A3.4 3.4 0 0 1 0 13.6V3.4A3.4 3.4 0 0 1 3.4 0zm6.4 4.4v8.2l7.1-4.1z"/></svg>"#;
