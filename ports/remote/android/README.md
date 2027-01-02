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

**After a change of a dependency, write the list for the Licenses page again.** The unit tests fail until
then:

```sh
tools/port/gradle.sh ports/remote-native/android libraries
task licenses
```

## What is where

| Path | Holds |
|---|---|
| `gradle/libs.versions.toml` | every version, for the app and for the Kotlin test of the bindings |
| `app/src/main/.../app/` | the frame: the store, the tabs, the sidebar with the player bar, the snackbar, the words, the multicast lock, the network permission, and what the web-based remote left |
| `app/src/main/.../screens/` | the screens of the tabs, except Songs |
| `app/src/main/.../machine/`, `songs/`, `sing/`, `host/` | what the screens are made of: the machine, the language, newer releases and the licenses, the lists, singing, and the host's evening |
| `app/src/main/.../favorites/` | the star's sheet, the share of a folder with its camera, and the backup |
| `app/src/main/.../pieces/` | the buttons, rows, filters, notices, player and states that every screen is made of |
| `app/src/main/.../theme/` | the theme, over the generated `Palette.kt` |
| `app/src/main/res/drawable/icon_*.xml`, `theme/Palette.kt` | the icons and colors, from `cargo km-native-assets`. Never edit them |
| `app/src/debug/.../gallery/` | every piece with its samples and previews, in a debug build |
| `app/src/debug/.../stage/` | a made-up session, the moments that are hard to bring about, and `TryActivity` |
| `app/src/testDebug/`, `app/src/test/` | the tests of the store, the lists and the pieces, with no device |
| `app/src/androidTest/` | the tests on a device |
| `libraries.txt` | what Maven puts in a release, for the Licenses page. Gradle writes it |
| `app/build/generated/km/`, `app/src/main/jniLibs/` | the Kotlin bindings and the Rust core. The build script writes them, and git ignores them |

## The frame, and how a screen joins it

It is the [Apple app's](../apple/README.md#the-frame-and-how-a-screen-joins-it), with these names:

- **`RemoteApp` holds the one `RemoteStore` of the process, and the store holds the `Session`.** Two
  sessions never share a folder, and a rotation makes a new activity. A screen reads the store with
  `LocalStore.current`. Nothing in the app ends the session, because Android ends the process.
- **What must outlive a rotation is in the store**, as `SongsModel` is. A lambda that goes on after its
  screen is gone runs in `store.scope`.
- **A tab's screen is one line in `TabScreen`.** `AppTab` has the icon and the title. `TabPage` says the
  title to TalkBack and keeps the words away from the system's bars, because the app draws from edge to edge.
  `ScrollingColumn` is one page of text and fields. `ListWidth` keeps a list narrow enough to read on a tablet.
- **A tablet's window has a sidebar and a player bar in place of the tabs**, and `LocalHasSidebar` says so.
  A screen then draws no second way to the lists. The transport is on the Queue and the Host screen alone,
  and never in the bar, which is on every screen. `SidebarEntry` holds the
  entries. A screen keeps what is on it when the window changes from one layout to the other.
- **What the host's press leads to is shown at once** by `store.changeEvening(expected)`, and the machine's
  answer takes its place.
- **Pages over a tab are a `StepStack`**, whose back gesture shows the page under the one that leaves. Its
  steps are a list in the store, and `StepScreen` draws the title, the way back and the edges. The
  backup in Setup is the example.
- **What stands over every tab is in `FavoritesHost`**, with Android's own screens for files. Android may
  end the app while one of those is open, and gives its answer to the new one, so a screen that comes and
  goes must not ask for them.
- **An action goes through `store.ask { it.skip() }`**, which answers null after a failure and puts its
  sentence in the snackbar. `store.say(answer.said)` shows any other one.
- **What the machine tells is drawn only while `store.reach` is `Here`**, and else the screen is
  `MachineAway`.
- **A control that asks the machine follows `store.offers`, and is disabled with `store.awayReason`.** While the
  machine is away, the offers are the last ones that it told.
- **A word is `words("queue-empty-hint")` with `val words = store.words`**, and the key written out.
  `task lint:native-words` looks for that spelling.
- **`SongRow`, `QueueRow`, `Position` and `Connection` are the pieces here.** The core's are `SongRecord`,
  `QueueRecord`, `PositionRecord` and `MachineConnection`, from `Records.kt`.
- **`FakeSession` stands in for the core** in a test and a picture. A call that it does not override fails
  with its name.

Two activities of a debug build help with a look at a screen. The second one is the real app, with a
folder of its own and a machine on this computer:

```sh
adb shell am start -n com.rrgmc.karaokemachine.remotenative/.stage.StageActivity --es stage Several
adb shell am start -S -n com.rrgmc.karaokemachine.remotenative/.stage.TryActivity --es machine 10.0.2.2:<port> --es folder <name>
```

An emulator has nothing to hold in front of its camera. `--es camera <what>` puts a stand-in there:
`refused`, `missing` or `failed` for that state, or the path of a picture of a code, which is then read.

## Rules for a piece

They are the [Apple app's](../apple/README.md#rules-for-a-piece), with these names:

- **It takes values and lambdas.** It knows nothing of the Rust core.
- **Every word is an input**, TalkBack's included. The sentences come from the Rust catalogs. Only
  the samples have words of their own.
- **A color is a generated name**, `palette.action`, or a Material role that `RemoteTheme` fills from
  the palette. **An icon is `Mark(R.drawable.icon_plus)`.**
- **Anything that can be touched is at least 48 dp on each side.** A button is drawn smaller than the
  area that answers. The one exception is a round button on a row, a `RowButton`: its area is 40 dp wide and
  48 dp high, so that six of them fit on a phone and no two overlap.
- **A round button keeps its size at every text size.** `RoundButton` and `RowButton` take a size in dp and
  never `withText()`. A button with words grows with them.
- **What could end or skip somebody's turn is behind a switch.** A row has no menu and no long press. Its
  extra buttons are drawn while the `ExtraSwitch` over the list is on.
- **The top of a list is `FixedTop`.** It stays while the rows scroll. Under 200 dp of room for them, it
  scrolls away with them. That line grows with the text, up to one and a half times.
- **A tab has no title bar.** A page over a tab is a `StepScreen`, with a small bar.
- **A control that this phone may not use is not drawn. One that the song refuses is drawn, disabled
  and explained.**
- **A row stacks its parts from font scale 1.5**, where they no longer fit side by side.
- **Its samples have a preview in light, in dark and with the largest text**, and a page in
  `GalleryPage`.

## Looking at the pieces

A debug build has a gallery of them. It has no icon in the launcher, so `adb` opens it, with a page or
with the list of all pages:

```sh
adb shell am start -n com.rrgmc.karaokemachine.remotenative/.gallery.GalleryActivity --es page Songs
```

To save a picture of every page in all three looks:

```sh
tools/port/remote-native/android/build.sh --arm64-only
tools/port/remote-native/android/gallery.sh <folder>                 # the device that is connected
tools/port/remote-native/android/gallery.sh <folder> <avd> <avd>     # ...or these virtual devices
```

## Testing

```sh
tools/port/gradle.sh ports/remote-native/android testDebugUnitTest lintDebug
task test:android:remote-native                       # on the device that is connected, after core.sh
task test:android:remote-native -- <avd> <avd>        # ...or on these virtual devices
tools/port/remote-native/android/app-test.sh --pictures <folder> [avd...]   # a picture of each screen
```

The tests on a device check every page of the gallery for contrast, touch targets and labels, and that
the Rust core loads and calls back. `app/` in them is the real app against `km-api`'s double, from the
first start to a song in the queue, and a host's evening with guests that `Machine` asks for over the API.
`Road` stands between the two, so that a test can cut the connection. `MACHINE` names another machine than
the double. `ScreenAccessibilityTest` does the checks of the gallery on every screen, with a made-up
session, and `LayoutTest` gives the app a window of each size. A new screen gets a step in both that test
and `ScreenPictures.kt`.

**No test looks for a machine on the network**: each starts with an address. The search is tested in
Rust, and tried by hand.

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
