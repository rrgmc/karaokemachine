//! What the singer's remote is, without any interface.
//!
//! The four traits that stand between the remote and whatever answers it, the models an interface
//! draws, the folder codes, the backup file, every sentence the remote says, and **the steps behind
//! each button and each screen**. The web pages in `km-remote-pages` draw these, and so does each
//! native app through the bindings.
//!
//! [`Flows`] holds the traits, and each step is one of its methods. A step takes plain typed input
//! and answers with a typed result: what happened, what to draw, and the sentence to say. Each
//! module holds one part of the remote:
//!
//! | Module | Steps |
//! |---|---|
//! | [`access`] | what a phone may do, and what stands around every screen |
//! | [`browse`] | a page of songs, artists or folders, with its filters |
//! | [`queue`] | the queue with its waits, moving an entry, and adding a song |
//! | [`player`] | the song that plays, and every control over it |
//! | [`singers`] | the singers on this phone, and the songs each one asked for |
//! | [`favorites`] | filing songs in folders |
//! | [`sharing`] | handing a folder to another phone as a code |
//! | [`keeping`] | keeping the favorites in a file, and reading one back |
//! | [`connecting`] | which machine this device talks to |
//! | [`settings`] | the packages a phone searches, and its access code |
//! | [`host`] | running the evening: the singers, the requests, and adding songs for people |
//! | [`feed`] | what changed on the machine, as it changes |
//!
//! **Nothing here names HTML, a cookie or a route.** An interface that is not a web page links this
//! crate and gets none of the three. `axum` is in the dependency tree all the same, through `km-api`,
//! which holds the DTOs these types are made of and the server that sends them.

use std::sync::Arc;

pub mod access;
pub mod backup;
pub mod browse;
pub mod connecting;
pub mod escape;
pub mod favorites;
pub mod feed;
pub mod host;
pub mod keeping;
pub mod machine;
pub mod model;
pub mod phone;
pub mod player;
pub mod queue;
pub mod said;
pub mod sentences;
pub mod settings;
pub mod share;
pub mod sharing;
pub mod singers;
#[cfg(test)]
mod testing;
pub mod updates;
pub mod words;

use machine::{Connect, Favorites, Machine, Songs};

/// This crate's `tracing` target, for a host's `-v` to name.
///
/// `CARGO_CRATE_NAME` rather than the name typed out, so a renamed crate cannot leave a filter
/// naming a target that is not there.
pub const LOG_TARGET: &str = env!("CARGO_CRATE_NAME");

/// The remote's steps, over whatever answers them.
///
/// Cheap to clone: each field is a pointer. [`Self::favorites`] and [`Self::connect`] are absent on
/// the machine's own remote, and a step that needs one then answers with the refusal that says so.
#[derive(Clone)]
pub struct Flows {
    /// The catalog.
    pub songs: Arc<dyn Songs>,
    /// The machine that plays.
    pub machine: Arc<dyn Machine>,
    /// This device's own collection, where it keeps one.
    pub favorites: Option<Arc<dyn Favorites>>,
    /// The choice of machine, where there is one to make.
    pub connect: Option<Arc<dyn Connect>>,
}
