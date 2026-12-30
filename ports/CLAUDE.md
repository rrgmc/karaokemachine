# `ports/`

**The native application shells**, one directory per platform per product: `ports/machine/android/`, `ports/machine/tizen/`,
`ports/remote/android/`, `ports/remote/ios/`, `ports/remote-native/apple/` and
`ports/remote-native/android/`. Gradle, Xcode and .NET projects and nothing else.

**`tools/port/` mirrors it exactly**, so the answer to "which scripts build this?" is the same path
read twice.

**The native remote's icons and colors are generated and committed.** They are
`remote-native/apple/Shared/Generated/`, the `icon_*.xml` drawables and `Palette.kt`. Never edit one:
change `icons.rs` in `km-remote-pages` or `palette.rs` in `tools/dev/km-native-assets`, then run
`cargo km-native-assets`.
