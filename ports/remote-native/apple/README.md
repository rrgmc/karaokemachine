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

It needs Xcode with the iOS platform, `brew install xcodegen`, and the three Rust targets that the
script names. The script compiles the app for a
device and for the simulator, and `Shared` for macOS 14. **It signs nothing.** To run on a device,
press Run in Xcode, which signs with the team in `project.yml`.

**The project is generated, so edit `project.yml` and never the project.**

## What is where

| Path | Holds |
|---|---|
| `project.yml` | the targets: the app, `SharedMac`, `UnitTests` and `UITests` |
| `Shared/App/` | the frame: the store, the tabs, the banner, the words and the local network permission |
| `Shared/Screens/` | one file for each screen |
| `Shared/Machine/`, `Shared/Songs/` | what those screens are made of |
| `Shared/Favorites/` | the star and its folders, sharing a folder, the camera, and the backup |
| `Shared/Sing/` | adding songs, the player card's values, the singers, the access code, and what a lost machine leaves |
| `Shared/Pieces/` | the buttons, rows, filters, banners, player and states that every screen is made of |
| `Shared/Gallery/` | every piece with its samples, in a debug build |
| `Shared/Generated/` | the icons and colors, from `cargo km-native-assets`. Never edit them |
| `iOS/` | the app's start, and the two texts that the system shows |
| `UnitTests/` | the store, the lists and singing, with a made-up session |
| `UITests/` | the path from the first start to a found song, a song that is queued, moved and removed, and Apple's accessibility audit over the gallery |
| `Frameworks/`, `Bindings/` | the Rust core and its Swift bindings. The build script writes them, and git ignores them |

**`Shared` compiles for macOS too, so it has no UIKit.** `SharedMac` is the target that checks this. Two
files are the exception, each with both systems in it: `CodeCamera.swift`, for the camera's picture, and
`Pasteboard.swift`.

## The frame, and how a screen joins it

- **`RemoteStore` is the one store.** It holds the `Session`, is its listener, and has the newest of
  everything the session tells: `now`, `queue`, `singers`, `access` and the rest. A screen takes it with
  `@Environment(RemoteStore.self)`.
- **A tab's screen is its file in `Shared/Screens/`.** Replace the `NotReadyScreen` in it. `AppTab` has the
  tab's icon and title already. `.screenTitle(_:)` sets the title.
- **An action goes through `store.ask { try await $0.pause() }`.** It answers `nil` after a failure, whose
  sentence is then in the banner. When an answer has a `said`, call `store.say(answer.said)`. The short
  answer on a song's row is `store.mark(number, …)`.
- **A press on the player goes through `store.adjust`, and one on the queue through `store.change`.** Both
  hold what is shown until the machine has answered, so an update that left before the press does not take
  it back.
- **What the machine tells is drawn only while `store.reach` is `.here`.** Otherwise the screen is
  `MachineAway`. *Songs* and *Setup* go on, because they are about this device.
- **What the access level hides follows `store.offers`.** It offers nothing until the machine said what
  this phone may do. The store asks again at each change of `store.tab`.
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
`iOS/App.swift` lists them.

`-camera <what>` puts a stand-in in front of the camera, which a simulator does not have: `refused`,
`missing` or `failed` for that state, or the path of a picture of a code, which is then read.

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

`-gallery list` opens a debug build on the gallery. To save a picture of every page in all three looks:

```sh
tools/port/remote-native/apple/build.sh --sim-only
tools/port/remote-native/apple/gallery.sh <folder>                    # an iPhone and an iPad
tools/port/remote-native/apple/gallery.sh <folder> 'iPhone 17 Pro'    # ...or those named
```

The accessibility audit checks contrast, touch targets, labels and traits:
`task test:ios:remote-native AUDIT=1`.

## Testing the app

```sh
task test:ios:remote-native                                                 # after a build
tools/port/remote-native/apple/app-test.sh 'iPad (A16)'                     # another simulator
tools/port/remote-native/apple/app-test.sh --pictures <folder> [simulator]  # a picture of each screen
```

The unit tests need no machine. The other tests start `km-api`'s double on a loopback port, and `MACHINE`
names another machine instead. **No test looks for a machine on the network**: each starts with an address.
So the search over the subnet is tested in Rust, in `km_remote_core::find`, and tried by hand. The
simulator never refuses the local network either, so that screen is drawn from a stage.

A new screen gets a step in `UITests/ScreenPictures.swift`.

**The camera itself needs a device.** The tests read a picture of the code that the app draws, and enter
codes through the box for a pasted one.

## The Rust core

`tools/port/remote-native/apple/core.sh` builds `crates/remote/km-remote-native` and its bindings, and
`build.sh` calls it. The crate's documentation says how a screen uses the session:
`cargo doc -p km-remote-native --open`.

**The bindings are a Swift module of their own, `KmRemoteNative`, in the Swift 5 mode.** Everything
else is in the Swift 6 mode. UniFFI 0.33 supports Swift 6 in part: its manual says that generated
async code does not conform. A screen says `import KmRemoteNative`.
