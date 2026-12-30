# The native remote, as Apple applications

The offline remote drawn with SwiftUI: iOS now, and macOS in milestone 9 of
[the plan](../../../docs/plans/remote-native.md). It is a trial beside the current remote, and the
reasons are in
[`The native remote is a trial beside the current one`](../../../docs/decisions/remotes.md#the-native-remote-is-a-trial-beside-the-current-one).

## Building

```sh
task build:ios:remote-native                    # RELEASE=1, DEVICE=1, SIM=1, NOAPP=1
tools/port/remote-native/apple/build.sh         # ...the same
open ports/remote-native/apple/KaraokeRemoteNative.xcodeproj
```

It needs Xcode with the iOS platform, and `brew install xcodegen`. The script compiles the app for a
device and for the simulator, and `Shared` for macOS 14. **It signs nothing.** To run on a device,
press Run in Xcode, which signs with the team in `project.yml`.

**The project is generated, so edit `project.yml` and never the project.**

## What is where

| Path | Holds |
|---|---|
| `project.yml` | the targets: the app, `SharedMac` and `GalleryTests` |
| `Shared/Pieces/` | the buttons, rows, filters, banners, player and states that every screen is made of |
| `Shared/Gallery/` | every piece with its samples, in a debug build |
| `Shared/Generated/` | the icons and colors, from `cargo km-native-assets`. Never edit them |
| `iOS/` | the app itself |
| `GalleryTests/` | Apple's accessibility audit over the gallery |
| `Frameworks/`, `Bindings/`, `rust.yml` | the Rust core and its Swift bindings. The build script writes them, and git ignores them |

**`Shared` compiles for macOS too, so it has no UIKit.** `SharedMac` is the target that checks this.

## Rules for a piece

- **It takes values and closures.** It knows nothing of the Rust core.
- **Every word is an input**, VoiceOver's included. The sentences come from the Rust catalogs. Only
  the samples have words of their own.
- **A color or an icon is a generated name**: `Color(.action)`, `Mark(.plus)`. A wrong name does not
  compile.
- **Anything that can be touched is at least 44 points on each side.** A button is drawn smaller
  than the area that answers.
- **A control that this phone may not use is not drawn. One that the song refuses is drawn, disabled
  and explained**, through `unavailable(_:)`.
- **Its samples have a preview in light, in dark and with the largest text**, and a page in
  `GalleryPage`.

## Looking at the pieces

A debug build opens on the gallery. To save a picture of every page in all three looks:

```sh
tools/port/remote-native/apple/build.sh --sim-only
tools/port/remote-native/apple/gallery.sh <folder>                    # an iPhone and an iPad
tools/port/remote-native/apple/gallery.sh <folder> 'iPhone 17 Pro'    # ...or those named
```

The accessibility audit is the scheme's test: Test in Xcode, on a simulator. It checks contrast, touch
targets, labels and traits.

## The Rust core

The build script links `crates/remote/km-remote-native` when that crate is in the tree, and builds the
Swift alone when it is not. It expects three things of the crate:

- a `staticlib` target, whose archive is `libkm_remote_native.a`;
- a binary `uniffi-bindgen-swift` that calls `uniffi::uniffi_bindgen_swift()`, behind a feature
  `bindgen` that turns on `uniffi/cli`;
- no feature needed for an ordinary build.

**The bindings are a Swift module of their own, `KmRemoteNative`, in the Swift 5 mode.** Everything
else is in the Swift 6 mode. UniFFI 0.33 supports Swift 6 in part: its manual says that generated
async code does not conform. A screen says `import KmRemoteNative`.
