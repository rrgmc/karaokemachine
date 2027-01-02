# KM Remote, as an Android application

The native remote: the offline remote drawn with Jetpack Compose and Material 3, for phones and tablets
with Android 8 or later. [`Two remotes, and which one is called what`](../../../docs/decisions/remotes.md#two-remotes-and-which-one-is-called-what)
tells it from the web-based one in [`ports/remote-web/android`](../../remote-web/android/README.md).

**Its ID and its first activity never change**: `com.rrgmc.karaokemachine.remote`, and
`com.rrgmc.karaokemachine.remote.MainActivity`. With another ID, an update would not replace the app or keep
its favorites. With another activity name, the icon would go from the home screen.

## Building

```sh
export JAVA_HOME=<a JDK 17 or 21>
task build:android:remote                # RELEASE=1, ARM64=1, NOAPP=1
tools/port/remote/android/build.sh       # ...the same
```

It needs the Android SDK with its Android 37 platform, the NDK, `cargo install cargo-ndk`, and the two
Rust targets that `core.sh` names. **Build the Rust core before you open the project in Android
Studio** (`NOAPP=1`), because the app does not compile without the Kotlin bindings.

A release is signed with the key that `KM_ANDROID_KEYSTORE` names, like the other Android apps, and
with the debug key when nothing names one.

**After a change of a dependency, write the list for the Licenses page again.** The unit tests fail until
then:

```sh
tools/port/gradle.sh ports/remote/android libraries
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
adb shell am start -n com.rrgmc.karaokemachine.remote/.stage.StageActivity --es stage Several
adb shell am start -S -n com.rrgmc.karaokemachine.remote/.stage.TryActivity --es machine 10.0.2.2:<port> --es folder <name>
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
adb shell am start -n com.rrgmc.karaokemachine.remote/.gallery.GalleryActivity --es page Songs
```

To save a picture of every page in all three looks:

```sh
tools/port/remote/android/build.sh --arm64-only
tools/port/remote/android/gallery.sh <folder>                 # the device that is connected
tools/port/remote/android/gallery.sh <folder> <avd> <avd>     # ...or these virtual devices
```

## Testing

```sh
tools/port/gradle.sh ports/remote/android testDebugUnitTest lintDebug
task test:android:remote                       # on the device that is connected, after core.sh
task test:android:remote -- <avd> <avd>        # ...or on these virtual devices
tools/port/remote/android/app-test.sh --pictures <folder> [avd...]   # a picture of each screen
```

The tests on a device check every page of the gallery for contrast, touch targets and labels, and that
the Rust core loads and calls back. `app/` in them is the real app against `km-api`'s double, from the
first start to a song in the queue, and a host's evening with guests that `Machine` asks for over the API.
`Road` stands between the two, so that a test can cut the connection. `MACHINE` names another machine than
the double. `ScreenAccessibilityTest` does the checks of the gallery on every screen, with a made-up
session, and `LayoutTest` gives the app a window of each size. A new screen gets a step in both that test
and `ScreenPictures.kt`.

**The tests run under the released app's ID.** A phone with the released app refuses the test build, because
its key is another one. Use a virtual device, and never uninstall the released app to make room: that
deletes its favorites.

**No test looks for a machine on the network**: each starts with an address. The search is tested in
Rust, and tried by hand.

**R8 runs on a release only, and what it removes fails only on a device.** `-Pshrink` gives a debug
build the same rules. `CoreActivity` then shows whether the bindings still work, against a machine on
this computer:

```sh
tools/port/gradle.sh ports/remote/android assembleDebug -Pshrink
adb install -r ports/remote/android/app/build/outputs/apk/debug/app-debug.apk
adb shell am start -n com.rrgmc.karaokemachine.remote/.gallery.CoreActivity --es machine 10.0.2.2:<port>
```

## Google Play

Google Play takes an Android App Bundle (`.aab`), not an APK. This task writes it to
`app/build/outputs/bundle/release/app-release.aab`:

```sh
task build:android:remote:bundle
```

It is always a release build with both processors. It comes from the same Gradle variant as the
release APK, so the version, the libraries and the key are the same. The decision is `Google Play takes
a bundle of the phone app and of the remote` in
[`docs/decisions/distribution.md`](../../../docs/decisions/distribution.md).

**A GitHub release carries the same bundle**, as `km-remote-<version>-android.aab`, signed with the
release key. Upload that one. It needs no mark that it is for Google Play: the app asks Android who
installed it, as below.

**Uploading is a person's step.** Nothing in the repository or in CI talks to Google Play.

**Use the existing key in Play App Signing.** Google signs every copy it hands out. When you create
the app in Play Console, choose to use an existing key and upload the release key with the PEPK tool
that Play Console offers. Copies from Google Play and from GitHub then install over each other. If
Google generates a new key instead, somebody who changes from one to the other has to uninstall
first, which deletes the favorites.

**A copy that Google Play installed never checks for a new version.** The app asks
Android who installed it, with `installer()` in `app/Installer.kt`. For `com.android.vending` the app sends no request and shows no
notice. To see that, install with that name and look at the **Setup** tab. It then has no
**Newer versions** card:

```sh
adb install -i com.android.vending app-release.apk
```

**Check a bundle before you upload it.** Install the APKs that Google Play would make from it, with
[bundletool](https://github.com/google/bundletool/releases):

```sh
java -jar bundletool-all.jar build-apks --bundle app-release.aab --output app.apks --connected-device
java -jar bundletool-all.jar install-apks --apks app.apks
```

bundletool signs with the debug key, so uninstall a release build first.

### The store listing

The texts and pictures are in [`play/`](play/): a folder of texts per language, `icon-512.png`,
`feature-graphic.png` and `screenshots/`. `cargo run -p km-display --example icon` draws the icon and
the feature graphic with the other icons. The screenshots show the real app, and every song and singer in
them is invented. To take them again, on a phone and a tablet that are virtual:

```sh
tools/port/remote/android/core.sh --arm64-only
tools/port/remote/pictures.sh android <phone avd> <tablet avd>
```

The script starts the machine, sets the size of each screen and a clean status bar, runs
`PublishedPictures.kt`, and writes the seven files. The songs and the queue are in
[`testing/evening.rs`](../../../crates/machine/km-api/src/testing/evening.rs). **Look at each picture before
you commit it.** Google Play has a place for each kind of device:

| Files | Place in Play Console | Size in pixels |
|---|---|---|
| `1-songs.png` to `5-share.png` | Phone | 1080 by 2160 |
| `tablet-1-songs.png`, `tablet-2-queue.png` | 7-inch tablet and 10-inch tablet | 2560 by 1440 |

It takes PNG files with no alpha channel, and the script removes it.

Google Play's limits are 30 characters for the title, 80 for the short description and 4000 for the
full description. `wc -m play/*/*.txt` counts them, with one more for the line end.

### The forms in Play Console

These are the answers saved in Play Console. They follow from what the app does. **Bold** marks a
choice that the owner made.

| Form | Answer | Why |
|---|---|---|
| Privacy policy | <https://rrgmc.github.io/karaokemachine/docs/privacy.html>, and [`privacy-pt-BR.html`](https://rrgmc.github.io/karaokemachine/docs/privacy-pt-BR.html) for the Portuguese listing | The page covers every program in this repository. The app links to it: the foot of the **Setup** tab |
| Sign in details (app access) | Yes, some functions are restricted. Give the instructions below | The app has no account, but it does nothing useful without a KaraokeMachine on the same network. Sharing the instructions with Google's partner devices is off |
| Ads | No | There is no advertising code |
| Content rating | Category "All other app types". No to online content, age-restricted products and cash rewards. No to users interacting, sharing their location and buying digital goods | The app controls a machine on the local network. It contains and downloads no songs, and a YouTube link opens outside the app. After the "no" to online content, the form does not ask about violence, sexuality, language and drugs. The result is the lowest rating, such as PEGI 3 |
| Target audience | **13 and over** (13-15, 16-17, 18 and over) | Nothing in the app is made for children |
| Data safety | No data collected, no data shared | The developer receives nothing. Singers' names and requests go only to the user's own machine on the local network. The camera's pictures are read on the device and not kept |
| Foreground service | None declared | The app works only while it is on the screen |
| Restricted permissions | None need a form. `CAMERA` is asked for when somebody opens the scanner of a favorites QR code, and it can be refused. `ACCESS_LOCAL_NETWORK` is asked for at the first start on Android 17, and without it the app reaches no machine. After the first upload with it, look in Play Console whether it asks for a declaration | The privacy policy names both. `INTERNET`, `CHANGE_WIFI_MULTICAST_STATE` and `ACCESS_LOCAL_NETWORK` find the machine and talk to it |
| Advertising ID | Not used | The permission is not in the bundle |
| User-generated content | No | A favorites folder is shared from one screen to another camera. The app publishes nothing |
| News, health, finance, government | No | |
| App category | **Music & Audio** | |
| Contact email | **Set in Play Console** | Google Play shows it to everybody |
| Pictures made with AI | **The icon and the feature graphic have Google's label** | The screenshots show the real app, so they have none |

**The instructions for the reviewer.** The form takes 500 characters at most, and now says:

```
No account or payment. This remote control needs KaraokeMachine (free) on a second device on the same Wi-Fi: com.rrgmc.karaokemachine on Google Play, or https://github.com/rrgmc/karaokemachine/releases/latest On it, download christmas-carols-1.0.0.kmpkg from that page and install it (tap the screen > gear > Install packages). Keep it open. Then open this app and allow Nearby devices if asked: it finds the machine, or type the address on its idle screen. Tap + on a song and the machine plays it.
```

KaraokeMachine for Windows, macOS or Linux, on the same page, works as the second device too.

### What the app contains and downloads

**The app contains no songs, no sound banks and no pictures by others, and it downloads none.** It
copies the song list from the user's machine. A YouTube link opens a search in the browser. It
contains:

| Work | License | Where the text is |
|---|---|---|
| Jetpack Compose, Material 3, CameraX and the other AndroidX libraries | Apache 2.0 | on the Licenses page |
| Kotlin and its coroutines | Apache 2.0 | on the Licenses page |
| ZXing, which reads the QR codes | Apache 2.0 | on the Licenses page |
| JNA, which calls the Rust core | Apache 2.0 or LGPL 2.1, at our choice: Apache 2.0 | on the Licenses page |
| libffi, in JNA, and libyuv, in CameraX | MIT, and BSD with 3 clauses | on the Licenses page |
| Rust crates | the licenses that [`deny.toml`](../../../deny.toml) allows | on the Licenses page |

The Licenses page shows the text of each license: open **Setup**, then **Licenses** at the foot. It also
names the smaller libraries that these bring. The whole list from Maven is
[`libraries.txt`](libraries.txt).

## The Rust core

`tools/port/remote/android/core.sh` builds `crates/remote/km-remote-native` and its bindings,
and `build.sh` calls it. The crate's documentation says how a screen uses the session:
`cargo doc -p km-remote-native --open`.
