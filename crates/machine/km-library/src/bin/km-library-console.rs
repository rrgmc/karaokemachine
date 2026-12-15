//! The console executable: `km-library-console`.
//!
//! The same library as `km-library`, with no icon, no window and its console kept. It exists
//! because its twin is GUI-subsystem on Windows and so cannot answer `--help`, print a version, or
//! show the PIN to somebody at a terminal. Built only with the `desktop` feature: without it the
//! other executable already *is* this one.

fn main() -> anyhow::Result<()> {
    km_library::run::run(km_library::run::Shell::Console)
}
