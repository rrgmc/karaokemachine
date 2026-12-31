# The native remote, as an Android application

The offline remote drawn with Jetpack Compose and Material 3, for phones and tablets with Android 8 or
later. It is a trial beside the current remote, and the reasons are in
[`The native remote is a trial beside the current one`](../../../docs/decisions/remotes.md#the-native-remote-is-a-trial-beside-the-current-one).

## Building

```sh
export JAVA_HOME=<a JDK 17 or 21>
task build:android:remote-native                # RELEASE=1, ARM64=1, NOAPP=1
tools/port/remote-native/android/build.sh       # ...the same
```

It needs the Android SDK with its Android 37 platform, the NDK, `cargo install cargo-ndk`, and the two
Rust targets that `core.sh` names. **Build the Rust core before you open the project in Android
Studio** (`NOAPP=1`), because the app does not compile without the Kotlin bindings.

A release is signed with the key that `KM_ANDROID_KEYSTORE` names, like the other Android apps, and
with the debug key when nothing names one.

## What is where

| Path | Holds |
|---|---|
| `gradle/libs.versions.toml` | every version, for the app and for the Kotlin test of the bindings |
| `app/src/main/.../pieces/` | the buttons, rows, filters, notices, player and states that every screen is made of |
| `app/src/main/.../theme/` | the theme, over the generated `Palette.kt` |
| `app/src/main/res/drawable/icon_*.xml`, `theme/Palette.kt` | the icons and colors, from `cargo km-native-assets`. Never edit them |
| `app/src/debug/.../gallery/` | every piece with its samples and previews, in a debug build |
| `app/build/generated/km/`, `app/src/main/jniLibs/` | the Kotlin bindings and the Rust core. The build script writes them, and git ignores them |

## Rules for a piece

They are the [Apple app's](../apple/README.md#rules-for-a-piece), with these names:

- **It takes values and lambdas.** It knows nothing of the Rust core.
- **Every word is an input**, TalkBack's included. The sentences come from the Rust catalogs. Only
  the samples have words of their own.
- **A color is a generated name**, `palette.action`, or a Material role that `RemoteTheme` fills from
  the palette. **An icon is `Mark(R.drawable.icon_plus)`.**
- **Anything that can be touched is at least 48 dp on each side.** A button is drawn smaller than the
  area that answers.
- **A control that this phone may not use is not drawn. One that the song refuses is drawn, disabled
  and explained.**
- **A row stacks its parts from font scale 1.5**, where they no longer fit side by side.
- **Its samples have a preview in light, in dark and with the largest text**, and a page in
  `GalleryPage`.

## Looking at the pieces

A debug build has a second icon in the launcher, *KM Gallery*. To save a picture of every page in all
three looks:

```sh
tools/port/remote-native/android/build.sh --arm64-only
tools/port/remote-native/android/gallery.sh <folder>                 # the device that is connected
tools/port/remote-native/android/gallery.sh <folder> <avd> <avd>     # ...or these virtual devices
```

## Testing

```sh
tools/port/gradle.sh ports/remote-native/android testDebugUnitTest lintDebug
tools/port/gradle.sh ports/remote-native/android connectedDebugAndroidTest    # with a device connected
```

The tests on a device check every page of the gallery for contrast, touch targets and labels. They
also check that the Rust core loads and calls back.

**R8 runs on a release only, and what it removes fails only on a device.** `-Pshrink` gives a debug
build the same rules. `CoreActivity` then shows whether the bindings still work, against a machine on
this computer:

```sh
tools/port/gradle.sh ports/remote-native/android assembleDebug -Pshrink
adb install -r ports/remote-native/android/app/build/outputs/apk/debug/app-debug.apk
adb shell am start -n com.rrgmc.karaokemachine.remotenative/.gallery.CoreActivity --es machine 10.0.2.2:<port>
```

## The Rust core

`tools/port/remote-native/android/core.sh` builds `crates/remote/km-remote-native` and its bindings,
and `build.sh` calls it. The crate's documentation says how a screen uses the session:
`cargo doc -p km-remote-native --open`.
