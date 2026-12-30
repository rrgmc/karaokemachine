//! What the singer's remote is, without any interface.
//!
//! The four traits that stand between the remote and whatever answers it, the models an interface
//! draws, the updates that follow a machine, the folder codes, the backup file, and every sentence
//! the remote says. The web pages in `km-remote-pages` draw these, and so does each native app
//! through the bindings.
//!
//! **Nothing here names HTML, a cookie or a route.** An interface that is not a web page links this
//! crate and gets none of the three. `axum` is in the dependency tree all the same, through `km-api`,
//! which holds the DTOs these types are made of and the server that sends them.

/// This crate's tracing target, for the hosts that name it in a filter string.
///
/// `CARGO_CRATE_NAME` answers for the crate doing the asking, so a host cannot derive it.
pub const LOG_TARGET: &str = env!("CARGO_CRATE_NAME");

pub mod backup;
pub mod escape;
pub mod feed;
pub mod machine;
pub mod model;
pub mod share;
pub mod words;
