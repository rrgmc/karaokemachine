# `crates/`

**Five folders, and they are the dependency layering written down.** `song/` is what a song is and
the catalog of them, `playback/` turns one into sound and picture, and `machine/` is the machine
itself. `remote/` is the singer's remote: what it says and draws, its pages and their five hosts, and the core of
the native apps.
`platform/` is what a host asks for rather than what karaoke does — the operating system, and the
person in front of it.

**Code only some platforms compile goes in a file of its own**, picked by one `#[cfg] #[path] mod`
line per platform (`src/<module>/<platform>.rs`, or `src/platform/` for a crate that is mostly
that), with the same API on every platform and a stub where one needs nothing, so call sites carry
no `cfg`. A test gate, a `cfg!()` value or a one-line call into such a module stays where it is.

**They are organizational and enforce nothing** — `remote/km-remote-pages` taking `machine/km-api` is
correct. The full tree and what each crate owns are in
[`docs/ARCHITECTURE.md`](../docs/ARCHITECTURE.md).
