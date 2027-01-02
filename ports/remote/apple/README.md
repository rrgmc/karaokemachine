# KM Remote, as Apple applications

The native remote: the offline remote drawn with SwiftUI, as an iOS app and a macOS app.
[`Two remotes, and which one is called what`](../../../docs/decisions/remotes.md#two-remotes-and-which-one-is-called-what)
tells it from the web-based one in [`ports/remote-web/ios`](../../remote-web/ios/README.md).

## Building

```sh
task build:ios:remote                    # both apps; RELEASE=1, DEVICE=1, SIM=1, NOAPP=1, IPA=1
task build:macos:remote                  # the Mac app alone; RELEASE=1, NOAPP=1
tools/port/remote/apple/build.sh         # ...the same
open ports/remote/apple/KaraokeRemote.xcodeproj
```

It needs Xcode, `brew install xcodegen`, and the Rust targets that the script names. The iOS app also
needs Xcode's iOS platform. **The script signs nothing with a certificate.** To run on a device, press Run
in Xcode, which signs with the team in `project.yml`. The Mac app is signed ad hoc, for the Mac that built
it.

**The project is generated, so edit `project.yml` and never the project.** It holds no version: the script
passes the one of the root `Cargo.toml`, and the build number that comes from it.

**`IPA=1` packages the iOS app as a release carries it**, and needs `RELEASE=1 DEVICE=1`. It writes
`dist/km-remote/ios/km-remote-<version>-ios-unsigned.ipa` and leaves the Mac app out.
[`distribution.md`](../../../docs/architecture/distribution.md#the-remote-on-a-phone) has the rest.

**On the Mac, the app's ID decides which favorites it opens**, in `Shared/App/RemoteFolder.swift`:

| Build | ID | Folder in Application Support |
|---|---|---|
| a debug build, which is what the commands above make, and every test | `com.karaokemachine.remote.dev` | `km-remote-dev` |
| `RELEASE=1` | `com.karaokemachine.remote`, the released app's | `km-remote` |

**A `RELEASE=1` build opens your real favorites.** Use a debug build to try something.

## What is where

| Path | Holds |
|---|---|
| `project.yml` | the targets: the two apps, `UnitTests`, `UITests` and `MacTests` |
| `Shared/App/` | the frame: the store, the tabs, the sidebar with the player bar, the words, the local network permission, the data folder, and what the web-based remote left |
| `Shared/Screens/` | one file for each screen |
| `Shared/Machine/`, `Shared/Songs/` | what those screens are made of |
| `Shared/Favorites/` | the star and its folders, sharing a folder, the camera, and the backup |
| `Shared/Sing/` | adding songs, the player card's values, the singers, the access code, and what a lost machine leaves |
| `Shared/Host/` | the host's evening: the requests, the singers and the form that adds a song for one |
| `Shared/Pieces/` | the buttons, rows, filters, banners, player and states that every screen is made of |
| `Shared/Gallery/` | every piece with its samples, in a debug build |
| `Shared/Generated/` | the icons and colors, from `cargo km-native-assets`. Never edit them |
| `iOS/` | the app's start, the two texts that the system shows, and Apple's privacy manifest |
| `macOS/` | the same for the Mac, with the menu bar, the Settings window and the file panels |
| `UnitTests/` | the store, the lists, singing and hosting, with a made-up session, and the first start after an update. Both apps run them |
| `MacTests/` | the Mac's menu bar, folder, panels, codes and window, and the pictures of its screens |
| `UITests/` | the path from the first start to a found song, a song that is queued, moved and removed, the host's evening, Apple's accessibility audit over the gallery and the screens, and the pictures |
| `Frameworks/`, `Bindings/` | the Rust core and its Swift bindings. The build script writes them, and git ignores them |

**`Shared` is compiled for both systems, so it has no UIKit.** Three files are the exception, each with both
systems in it: `CodeCamera.swift`, for the camera's picture, `Pasteboard.swift`, and `ListScroll.swift`, for
where a list of songs stands.

## The frame, and how a screen joins it

- **`RemoteStore` is the one store.** It holds the `Session`, is its listener, and has the newest of
  everything the session tells: `now`, `queue`, `singers`, `access` and the rest. A screen takes it with
  `@Environment(RemoteStore.self)`.
- **A tab's screen is its file in `Shared/Screens/`.** `AppTab` has the tab's icon and title.
  `.screenTitle(_:)` sets the title.
- **A wide window has `SidebarLayout` in place of the tabs**: the screens in a sidebar, and `PlayerBar`
  along the bottom. `RootView` chooses: an iPad with room for both, and the Mac at every width. A narrow
  window of an iPad has the tabs, and so has an iPad with one of the five largest sizes of text. A screen
  reads `\.hasSidebar` to leave out what the sidebar and the bar have already. `SidebarEntry` is the list
  of entries.
- **What a screen remembers on its own is in `ScreenModels`**, so it is still there when a window changes
  between the two.
- **An action goes through `store.ask { try await $0.pause() }`.** It answers `nil` after a failure, whose
  sentence is then in the banner. When an answer has a `said`, call `store.say(answer.said)`. The short
  answer on a song's row is `store.mark(number, …)`.
- **A press on the player goes through `store.adjust`, and one on the queue through `store.change`.** Both
  hold what is shown until the machine has answered, so an update that left before the press does not take
  it back. The host's presses do the same through `store.changeEvening`.
- **What the machine tells is drawn only while `store.reach` is `.here`.** Otherwise the screen is
  `MachineAway`. *Songs* and *Setup* go on, because they are about this device.
- **What the access level hides follows `store.offers`.** While the machine is away, it is what the machine
  offered last. A control that asks the machine then stays, disabled with `store.awayReason`. The store asks again at each change of `store.tab`, and `store.screenOpened()` is for
  another screen on the same tab.
- **What one screen alone shows is in a model of its own**, as `SongsModel` is. A list of songs reads its
  rows again when `store.songsVersion` changes. A step that changes them, such as a favorite, calls
  `store.songsChanged()`.
- **Another tab opens one of the song lists with `store.show(.favorites)`.** Over the list stands at most one
  artist or folder, an `OpenedList` in `SongsModel.path`.
- **A view that draws nothing yet starts no `.task`.** Put the task on a view that is always there: an empty
  `Group` hands it to nobody.
- **A word is `store.words("queue-empty-hint")`**, with the key written out. A sentence that no web page has
  gets a key that starts with `native-` in both catalogs, and a line in `km-remote-pages/src/markup.rs`.
  `task lint:native-words` checks them.
- **`SongRow`, `QueueRow` and `Position` are the views here.** The core's are `SongRecord`, `QueueRecord`
  and `PositionRecord`, from `Records.swift`.
- **`FakeSession` stands in for the core** in a test, a preview and a picture. A call that it does not
  override ends the app, so a screen adds the ones it makes.

A debug build takes `-machine <address>` and `-folder <name>`, which leave the network and the app's own
data alone, `-tab <name>` to open on a tab, and `-stage <name>` for a moment that is hard to bring about.
`Shared/App/Launch.swift` lists them. The Mac app takes them too, except `-gallery`.

`-camera <what>` puts a stand-in in front of the camera, which a simulator does not have: `refused`,
`missing` or `failed` for that state, or the path of a picture of a code, which is then read.

## The list of songs

It must scroll without dropped frames on the oldest iPad that iPadOS 17 runs on. The simulator is too fast to
show a mistake here, so measure a change on a device.

- **It is a `List`**, which uses its rows again. A `LazyVStack` in a `ScrollView` builds each one anew.
- **Each element of its `ForEach` is exactly one view**, in a stack. With a bare `if`, the list builds every loaded
  row to count them, again with each page, and it stutters more the further down it is.
- **Nothing that a view watches changes while it scrolls.** `ListScroll` reads where the list stands from the
  system's own view, and only when somebody asks or the list stands still. `scrollPosition(id:)` changes a
  value with every row, and each change draws the screen again.
- **A row is light.** It has no menu, no `contextMenu`, no popover and no scaled button. The popover of the
  star is on the row whose star was pressed. The words are read once for all rows, because each comes from the
  Rust core.
- **Exactly one row stands above the first song**, with the notices in it. `ListScroll` counts on it, and
  finds the system's view from it.
- **The list opens at its exact row.** `ListWindowTests` checks that with titles of every length and with the
  largest text.
- **`FixedTop` keeps what is above the list in place**, and makes it the first row in a low window.

## Rules for a piece

- **It takes values and closures.** It knows nothing of the Rust core.
- **Every word is an input**, VoiceOver's included. The sentences come from the Rust catalogs. Only
  the samples have words of their own.
- **A color or an icon is a generated name**: `Color(.action)`, `Mark(.plus)`. A wrong name does not
  compile.
- **Anything that can be pressed is at least `touchTarget` on each side**: 44 points, and 32 for a Mac's
  pointer. A button is drawn smaller than the area that answers. A size drawn for a phone goes through
  `besideText(_:)`, and small words are `.detail` or `.label`, because a Mac's own small sizes are too
  small to read.
- **A round button is `.round(_:)` with a `ButtonMark`**, and has one size at every size of the text. A button
  with words is `.remote(_:_:)`, and grows with them.
- **What a row offers is a list of `RowAction`**, drawn as buttons with `ActionButton`. The ones that skip the
  line, or change the queue, are there only while the list's one ⋯ is on, an `ExtraSwitch` or the button in the
  queue's bar. No long press, right click, swipe or VoiceOver action offers them otherwise.
- **A control that this phone may not use is not drawn. One that the song refuses is drawn, disabled
  and explained**, through `unavailable(_:)`.
- **A text field that shares its line with a button takes `besideItsButton(_:)`.** Without it, a long text
  moves the button under the field, and the keyboard goes away in the middle of a word.
- **Its samples have a preview in light, in dark and with the largest text**, and a page in
  `GalleryPage`.

## Looking at the pieces

`-gallery list` opens a debug build on the gallery. To save a picture of every page in all three looks:

```sh
tools/port/remote/apple/build.sh --sim-only
tools/port/remote/apple/gallery.sh <folder>                    # an iPhone and an iPad
tools/port/remote/apple/gallery.sh <folder> 'iPhone 17 Pro'    # ...or those named
```

The accessibility audit checks contrast, touch targets, labels and traits, of the pieces and of every
screen: `task test:ios:remote AUDIT=1`. `UITests/Audit.swift` says what it leaves out, and why.

## Testing the app

```sh
task test:ios:remote                                                 # after a build
tools/port/remote/apple/app-test.sh 'iPad (A16)'                     # another simulator
tools/port/remote/apple/app-test.sh --pictures <folder> [simulator]  # a picture of each screen
```

The unit tests need no machine. The other tests start `km-api`'s double on a loopback port, and `MACHINE`
names another machine instead. **No test looks for a machine on the network**: each starts with an address.
So the search over the subnet is tested in Rust, in `km_remote_core::find`, and tried by hand. The
simulator never refuses the local network either, so that screen is drawn from a stage.

The pictures are in light, in dark with Portuguese, with the largest text, and on the device's side.

**The manual's pictures of the iPhone, iPad and Mac app have a script of their own**, which writes them to
`docs/images/`. Every song and singer in them is invented:

```sh
tools/port/remote/apple/build.sh --sim-only
tools/port/remote/pictures.sh ios [iphone] [ipad]
tools/port/remote/pictures.sh macos
```

It runs `PublishedPictures.swift` of the iOS or of the Mac tests. **Look at each picture before you commit
it.**

**A new screen gets a step in `UITests/ScreenPictures.swift` and one in `UITests/ScreenAudit.swift`.**
A control that a test presses gets an identifier, because its label is another in each language.

**The camera itself needs a device.** The tests read a picture of the code that the app draws, and enter
codes through the box for a pasted one.

## The Mac app

- **`MenuBar.swift` holds every command**, with its shortcut and whether it can be used. A new action of a
  screen gets a line there, and one in the table of
  [`The native remote on the Mac`](../../../docs/decisions/remotes.md#the-native-remote-on-the-mac).
- **`MacModel` is what the window, the Settings window and the menu bar share.** The screens' own models are
  in it, so a command reaches the list that is on the screen.
- **A list's selected row is `BrowseList.selected`**, and the queue's is `ScreenModels.queueEntry`.

```sh
task test:macos:remote                                               # after a build
tools/port/remote/apple/mac-test.sh --pictures <folder>              # and a picture of each screen
```

**No test opens a window on the screen**, so somebody can go on using the Mac. The panels for files, the
camera and the search on the network ask the system for something, so they are tried by hand.

To start it with a machine and a folder that you choose. **Without `-g`**: an app that macOS opens in the
background gets no window, and the session opens with the window.

```sh
open "ports/remote/apple/build/dd/Build/Products/Debug/KM Remote.app" \
  --args -machine 127.0.0.1:8177 -folder "$PWD/local/km-trial"
```

## The Rust core

`tools/port/remote/apple/core.sh` builds `crates/remote/km-remote-native` and its bindings, and
`build.sh` calls it. The crate's documentation says how a screen uses the session:
`cargo doc -p km-remote-native --open`.

**The bindings are a Swift module of their own, `KmRemoteNative`, in the Swift 5 mode.** Everything
else is in the Swift 6 mode. UniFFI 0.33 supports Swift 6 in part: its manual says that generated
async code does not conform. A screen says `import KmRemoteNative`.
