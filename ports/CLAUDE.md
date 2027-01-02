# `ports/`

**The native application shells**, one directory per platform per product: `ports/machine/android/`,
`ports/machine/ios/`, `ports/machine/tizen/`, `ports/remote/apple/`, `ports/remote/android/`,
`ports/remote-web/android/` and `ports/remote-web/ios/`. Gradle, Xcode and .NET projects and nothing else.

**`remote/` is the native remote and `remote-web/` the web-based one.** The reasons are in `Two remotes,
and which one is called what` in `docs/decisions/remotes.md`.

**`tools/port/` mirrors it**, so the answer to "which scripts build this?" is the same path
read twice.

**The native remote's icons and colors are generated and committed.** They are
`remote/apple/Shared/Generated/`, the `icon_*.xml` drawables and `Palette.kt`. Never edit one:
change `icons.rs` in `km-remote-pages` or `palette.rs` in `tools/dev/km-native-assets`, then run
`cargo km-native-assets`.
