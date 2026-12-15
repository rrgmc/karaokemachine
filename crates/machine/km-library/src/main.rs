//! `km-library`: the song library server.
//!
//! ```sh
//! km-library                                  # every interface, port 8183, the per-user folders
//! km-library --api-bind 127.0.0.1:8381 --data-dir ./local/km-library-claude
//! km-library --autostart on                   # start at sign-in (Windows, macOS)
//! ```
//!
//! **With the `desktop` feature on Windows this is a GUI-subsystem executable**, so a start at
//! sign-in puts an icon in the bar and flashes no console. `km-library-console` beside it is the one
//! to type at. Without the feature, and on Linux always, this is the headless server it always was.
//! Everything real is in the library's [`km_library::run`].
#![cfg_attr(all(windows, feature = "desktop"), windows_subsystem = "windows")]

fn main() -> anyhow::Result<()> {
    km_library::run::run(km_library::run::Shell::Windowed)
}
