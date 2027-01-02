# Plan: the offline remote with native screens

**What.** `km-remote-native`: the offline remote as three native apps, on iOS, Android and macOS. Each
app does what `km-remote` does today and draws it with its platform's own controls. It keeps the
current remote's icons, colors and meanings.

**It started as a trial beside the current remote, and it now replaces it** on those three platforms.
Milestone 10 is the switch. Windows and Linux keep the current one. A native one there may follow and
is not planned here.

**The work lives on the branch `remote-native`, not on `master`.** See
[How the branch works](#how-the-branch-works).

## What was chosen

| Question | Answer |
|---|---|
| What the apps are built on | The Rust core that the current remote runs on, called through generated bindings ([UniFFI](https://mozilla.github.io/uniffi-rs/)). No web server and no web view inside the app |
| iOS and macOS | One SwiftUI project with two apps. iOS 17 and macOS 14 are the minimum |
| Android | Kotlin, Jetpack Compose and Material 3. Android 8 (API 26) is the minimum, as today |
| Order | iOS, then Android, then macOS |
| Dark mode | The apps follow the system. The web pages stay light |
| Tablets and the Mac | A sidebar, the list beside it, and a player bar that is always visible |
| Favorites | The app starts empty and restores the backup file that the current remote saves |
| Packaging | Local builds only, until milestone 10 |

## How it is built

```
SwiftUI (iOS, macOS)      Compose (Android)
          \                  /
        km-remote-native            UniFFI: typed calls, and a stream of updates
                |
        km-remote-core              catalog copy, favorites, machine client, discovery, sync
                |
        km-remote-flows             what each action does, and every sentence it says
                |
        km-remote-pages             the web pages: templates and routes, for the current remote
                                    (depends on km-remote-flows; the native apps do not link it)
```

**`km-remote-flows` is new, and it is the main Rust change.** Today the steps behind each button are
inside the web handlers in `km-remote-pages/src/handlers.rs`. *Play now*, for example, queues the
song, moves it to the front, then skips or plays. The handler mixes those steps with cookies and HTML.
The native apps need the steps without the HTML, and
[`One implementation of each operation`](../decisions/remotes.md#one-implementation-of-each-operation)
rules out a second copy. So these move to `km-remote-flows`:

- the four traits `Songs`, `Machine`, `Favorites` and `Connect`, and the models in `model.rs`;
- the folder codes (`share.rs`), the backup file (`backup.rs`), and the messages (`words.rs`, `i18n/`);
- the steps behind each action, which return a typed result instead of a page.

`km-remote-pages` keeps the templates, the routes, the cookies and the event stream. `km-remote-core`
has a cargo feature `pages`, on by default, for the server. `Core` opens the remote without a socket,
and `Server` is a `Core` with one and the pages.

**`km-remote-native` holds the bindings and one session object.** Its crate documentation says how a
screen uses it, and [`The bindings`](../architecture/remote.md#the-bindings-for-swift-and-kotlin) says
how it works.

- Calls are `async`. They become `async` functions in Swift and `suspend` functions in Kotlin.
- One listener receives typed updates: player, position, queue, connection, access level, singers,
  this phone's songs, waiting songs, the Host lists, and the copy of the song list.
- `resume()` replaces the page's fresh stream. It is `Core::resume`, which makes the core try the
  machine at once when the app returns to the front.
- Preferences that are cookies today (singer, seats, code, language) become one file
  in the app's data folder. The session reads and writes it, so both languages share one
  implementation.

**The words stay in the Rust catalogs**, in English and Brazilian Portuguese, and the apps ask for
them by key. Only text that the system shows itself, such as the camera permission, lives in a
platform file.

**The icons come from one source.** A small tool turns the marks in `icons.rs` into an Apple asset
catalog and Android vector drawables, and a check fails when they differ. Parts that the platform
draws itself keep the platform's mark: the back button, the search field, the system share sheet.

**The colors come from one table** with a light and a dark value for each name. Light is today's
`app.css`. Dark uses the television's blue and amber, checked for contrast. Blue still means *this can
be pressed*, and amber still means *this is happening now*. Android's wallpaper-based colors stay off,
because they would remove those meanings.

**Discovery stays as it is on each platform**: mDNS on Android and macOS, with Android's multicast
lock held by the app, and the subnet sweep on iOS.

### Where the files go

| Path | Holds |
|---|---|
| `crates/remote/km-remote-flows` | the steps, the models, the words |
| `crates/remote/km-remote-native` | the UniFFI bindings |
| `ports/remote/apple` | the XcodeGen project: `Shared`, `iOS`, `macOS` |
| `ports/remote/android` | the Gradle project |
| `tools/port/remote/apple`, `.../android` | the build scripts, which mirror `ports/` |

The web-based remote is in `ports/remote-web` and `tools/port/remote-web`. The IDs, names and data folders
of both are in
[`Two remotes, and which one is called what`](../decisions/remotes.md#two-remotes-and-which-one-is-called-what).

## What the person sees

| Today | iPhone | Android phone | iPad, Android tablet, Mac |
|---|---|---|---|
| Tab bar: Songs, Now, Queue, Host, Setup | Tab bar | Navigation bar | Sidebar. On the Mac, Setup is the Settings window (`⌘,`) |
| Songs, Artists, Favorites switch | Segmented control | A filled track with three parts | Sidebar entries |
| Search box | `.searchable` | A filled field above the list | Search field in the toolbar, `⌘F` on the Mac |
| Language, A–Z and tag pickers | Menus and removable chips | Filled buttons with menus, and removable chips | The same, in one row |
| `+` and the star on a song | Buttons on the row | Buttons on the row | Buttons on the row |
| ⋯ shows *next*, *now*, *no singer* on every row | One ⋯ in the row of pickers | The same | The same |
| The list scrolls under a fixed top | The same | The same | The same |
| Folder sheet for the star | Sheet | Bottom sheet | Popover |
| Player card on Now | Native slider and switch. The stepper is the app's: two round buttons with the value between | Material controls | Player bar with no transport, and the full card one click away |
| Transport folded away on Queue | Folded, one tap to open | Folded, one tap to open | The same, on one line. It folds away by itself after five seconds |
| Toast and row badge | Banner at the top, and the row badge | Snackbar, and the row badge | Banner, and the row badge |
| ⋯ shows the buttons that move and remove, on every row of the queue | The same, plus drag and swipe while it is on | The same | The same, without the swipe on the Mac |
| QR code for a folder | Drawn natively; read by the camera | The same | The same, with the Mac's camera |
| Backup file | Files picker and share sheet | System file picker and share sheet | Save and open panels |

**These differ from today on purpose:**

- The queue can be dragged and swiped, while its ⋯ is on.
- Every tab has a word under its icon, as both platforms ask. Host and Setup have none today.
- Nothing is reachable only by a gesture.
- Dark mode.
- No notice about a newer release, because the trial has no releases.

**These stay the same, by decision:** no lyrics, no scoring, the
[phone is never held awake](../decisions/remotes.md#a-remote-never-holds-a-phone-awake), no service in
the background, controls that the song refuses are drawn and disabled with the reason, and the
offline banner waits before it says anything.

**Left out of the trial:** widgets, Live Activities, lock-screen controls, watch apps, app stores.

**Every app follows this table.** The one ⋯ for each list, the top that stays, the transport on the Queue
screen and
[round buttons of one size at every text size](../decisions/remotes.md#what-the-native-remote-draws-differently)
are the same everywhere. The controls at the top are each platform's own.

## How the branch works

- `remote-native` starts from `master`.
- Each piece of work has its own worktree and a pull request with `--base remote-native`. The
  existing CI runs on it, because `ci.yml` starts for a pull request into any branch.
- `master` is merged into `remote-native` before each milestone starts, and after any large change to
  `crates/remote/`. It is never rebased.
- Nothing goes from `remote-native` to `master` before milestone 10.
- Changelog fragments wait for milestone 10, because nobody who uses a release sees this work earlier.

**The main risk is milestone 1.** It moves code out of files that `master` changes every week. It is
therefore done first and quickly, in small pull requests that only move code, and `master` is merged
in after each one.

## Milestones

Each one ends with something that can be tried. A milestone is finished when its tests pass and the
app was run on a simulator or device against a real machine, not only compiled.

### 0. The decision and the branch

- [x] Push `remote-native`, with this plan as its first pull request.
- [x] Entries in [`remotes.md`](../decisions/remotes.md): the native remote and why there are two; the
      Rust core behind native screens; dark mode for the native apps only; the sidebar and player bar.
- [x] An entry for the new dependencies. The current Android app has none by decision; Compose and
      UniFFI's runtime end that for this app only.

### 1. `km-remote-flows`

- [x] Move the traits, models, words, folder codes and backup file. No change in behavior.
- [x] Move the steps, one group for each pull request: songs and queue, singers and requests, host,
      favorites, sharing and backup, machine and settings. Each returns a typed result.
- [x] `km-remote-pages` calls them. Its page tests pass unchanged, which proves that the current
      remote still behaves the same.
- [x] `km-remote-core` opens without a socket, and builds without the `pages` feature.

### 2. The bindings

- [x] `km-remote-native` with the session, the calls, the updates and the preferences file.
- [x] Rust tests against `km_api`'s `TestMachine`: start, queue a song, lose the machine, find it
      again.
- [x] One Swift test and one Kotlin test on the desktop that load the library, call it and receive an
      update. The Kotlin test comes this early so that a fault in the bindings is found before
      Android starts.
- [x] The library builds for the iOS device and simulator, macOS, and both Android ABIs. Check that
      the Android libraries support 16 KB memory pages, UniFFI's JNA dependency included.
- [x] The icon and color tool, with its check.

### 3. iOS: find a machine and browse

- [x] The XcodeGen project, the build script and `task build:ios:remote`.
- [x] Colors, icons, rows, buttons, banner and badge as shared SwiftUI pieces, with a preview of each
      in light and dark.
- [x] First start: the local network permission, finding a machine, typing an address, the catalog
      download.
- [x] Songs and Artists: search, language, A–Z, tags, endless scrolling, and coming
      back to the same row within two hours.
- [x] **Try it:** browse and search with the machine on, then with it off.

### 4. iOS: sing

- [x] `+` with the *already in the queue* question, and the extra steps.
- [x] Now: key, tempo, music volume, melody, position, demo song.
- [x] Queue: waits, this phone's own songs, waiting requests, move, remove, transport.
- [x] Singer names, several singers on one phone, and the access code. Controls appear by access
      level.
- [x] Coming back from the background shows the current state without a tap.
- [ ] **Try it:** use it for an evening beside the current remote.

### 5. iOS: favorites

- [x] Folders, the star, the folder sheet, and favorites that find their song again after a package
      changes.
- [x] Send and receive a folder by QR code, in both directions with the current remote. The reader
      uses AVFoundation, because VisionKit's scanner does not run on every device that has iOS 17.
- [x] Backup and restore, with a file saved by the current remote.

### 6. iOS: complete

- [x] The Host tab: accept, decline, add for a singer, merge, reissue and remove singers, open and
      close requests, new evening.
- [x] The rest of Setup: machine card, rescan, language, version.
- [x] The iPad layout: sidebar and player bar.
- [x] VoiceOver, large text, landscape, Portuguese.
- [x] Every route of `km-remote-pages` is checked against the app. A missing one is built or listed
      above as a difference.
- [x] A CI job that compiles the app, under `ci-ok`'s `needs`.
- [x] **Stop and decide:** is the result good enough to build Android and macOS? The answer was to go
      on. What the design got wrong is corrected here, before it is copied.

### 7. Android: browse and sing

- [x] The Gradle project, the build script and `task build:android:remote`.
- [x] The shared Compose pieces, in light and dark.
- [x] First start, with the multicast lock held while the app is visible.
- [x] Everything in milestones 3 and 4, with Android's back gesture and edge-to-edge drawing.
- [x] **Try it:** on a phone, with the current remote beside it.

### 8. Android: complete

- [x] Favorites, QR codes (CameraX and ZXing, with no Google Play services) and backup.
- [x] Host, and the rest of Setup.
- [x] The tablet layout, TalkBack, large text, rotation, Portuguese.
- [x] A CI job that compiles the app.
- [x] What the first try on a phone asked for: one ⋯ for each list, smaller buttons on the rows, a top that
      stays and looks like the current remote's, no title bar on a tab, no choice of packages, and the
      transport on the Queue screen of a tablet.
- [x] **iPhone, iPad and Mac:** the same ⋯, buttons, fixed top and transport, and no choice of packages. The
      list of songs is a `List` with light rows, because it dropped frames on an old iPad.

### 9. macOS

- [x] The macOS app from the shared SwiftUI code: sidebar, player bar, Settings window.
- [x] The menu bar with a shortcut for each command, right click on the rows of the queue, and the window's size and
      place kept. The shortcuts are in
      [`The native remote on the Mac`](../decisions/remotes.md#the-native-remote-on-the-mac).
- [x] Save and open panels for the backup, and the camera for QR codes.
- [x] Its data folder is its own, so it runs beside the current remote.

### 10. The switch

The native apps become *KM Remote* on Android, iOS and macOS. Windows and Linux keep the web-based one.

| | Android, iOS, macOS | Windows, Linux |
|---|---|---|
| *KM Remote* in the packages | the native app | the web-based app, as today |
| The web-based app, built by hand | *KM Remote Web*, with an ID and a data folder of its own | *KM Remote* |

**In the code, the web-based app is `km-remote-web` everywhere.** The packaging for Windows and Linux
names its program `km-remote`, and it keeps the data folder `km-remote` there. So their shortcuts,
firewall rules, commands and favorites stay as they are.

**A native app replaces the current one and keeps its data.** It has the same ID, name and signing key:

| | ID | Data folder, as today |
|---|---|---|
| Android | `com.rrgmc.karaokemachine.remote` | `files/remote` |
| iOS | `com.rrgmc.karaokemachine.remote` | `Application Support/km-remote-pages` |
| macOS | `com.karaokemachine.remote`, as `/Applications/KM Remote.app` | `Application Support/km-remote` |

- **Favorites, the song list and the last machine** need no conversion. Both apps use `km-remote-core`,
  so the files are the same, and the native app opens the same folder.
- **The typed address** is in `SharedPreferences` on Android and `UserDefaults` on iOS. The first start
  reads it.
- **The singer's name, this phone's singers, the access code, the language and the device's id** are
  cookies of the web view. The first start reads them through the system's cookie store, and only when
  there is no `preferences.json`. It deletes nothing.
- **Android's launcher keeps the icon on the home screen** only when the activity has the same full
  name, `com.rrgmc.karaokemachine.remote.MainActivity`. So the package is renamed too.

**What an update takes away:**

- iOS 15 and 16, and macOS 11 to 13, are too old for the native app. They keep the version they have.
  The Mac installers must leave an old remote alone there, and not put an app in its place that does
  not start.
- On the Mac, the `km-remote` command goes, because the native app has none.

#### 10a. What the native apps still lack

- [x] The licenses of the libraries, font and artwork, as
      [`The machine and the remote show the licenses of what is in them`](../decisions/interface.md#the-machine-and-the-remote-show-the-licenses-of-what-is-in-them)
      asks.
- [x] The notice about a newer release, with its switch and *Check now*. A copy from Google Play has
      neither.

#### 10b. Taking over the data

- [x] **First, prove on each platform that the new app can read the old app's cookies.** All three can. The
      measurements are in [`docs/architecture/remote.md`](../architecture/remote.md#the-bindings-for-swift-and-kotlin).
- [x] The import in `km-remote-native`, with its tests, and the folders above.
- [x] On the Mac, a development build has its own ID and folder. Tests must not reach the real
      favorites of the person whose Mac it is.

#### 10c. The names

In one pull request that only renames, made when 10a and 10b are merged, because `master` keeps
changing these files.

- [x] `km-remote`, `km-remote-host`, `km-remote-android` and `km-remote-ios` become `km-remote-web`,
      `km-remote-web-host`, `km-remote-web-android` and `km-remote-web-ios`. The crates `-core`,
      `-flows`, `-pages` and `-native` keep their names.
- [x] `ports/remote` becomes `ports/remote-web`, and `ports/remote-native` becomes `ports/remote`. The
      same in `tools/port/`, and in the names of the tasks.
- [x] The IDs and names above. The store listing moves to the native Android project.

#### 10d. The packages

| Package | Change |
|---|---|
| `km-remote-<version>-android.apk` and `.aab` | the native app, with the release key |
| `km-remote-<version>-ios-unsigned.ipa` | the native app |
| both macOS packages | the native app, signed and notarized, with the camera entitlement; the remote is not offered before macOS 14 |
| Windows setup programs, `.deb`, portable copies | no change for the person |

- [x] The file names on the release page stay, and CI builds all of them.
- [x] The Mac uninstallers also remove what the older version installed.
- [x] CI builds the web-based app for Android only when its own files change, or what it is built from, and
      for iOS and the Mac as it does today.

#### 10e. Update tests

Each one starts from release 1.42.0 with favorites, a singer, an access code and a typed address.

- [x] Android: on the emulators, over an older version with the same key. The icon on the home screen
      stays. `tools/port/remote/android/update-test.sh` repeats it.
- [x] iOS: on a simulator, with the released app itself. `tools/port/remote/apple/update-test.sh` repeats it.
- [ ] macOS: with both packages, over an older version, and the uninstallers. Not in the account of the
      person whose Mac it is. `installer-test.sh --released` checks the files of 1.42.0 in an invented
      installation. Left: macOS's Installer itself, in another account or on another Mac.
- [x] Linux: the current packages install over the older ones, and the checks of each package pass.
      `tools/platform/linux/verify-deb-update.sh` repeats it.
- [ ] Windows: the same. The setup scripts and the names of the files are those of 1.42.0. Left: a real
      installation over 1.42.0, with the remote open.

#### 10f. Documents and release

- [x] Decisions, architecture, `BUILDING.md`, `DEPLOYING.md`, the manual, the site, the privacy policy,
      the changelog, and the texts for Google Play.
- [x] The new pictures in the manual, on the site and for Google Play.
- [ ] The owner's full test on real devices.
- [ ] One pull request from `remote-native` into `master`. Then a normal release. Its draft holds the
      signed packages, and the owner updates a device from them before publishing it.
- [ ] Delete this plan.
