# The application icons

Everything here is generated. Do not edit these files:

```sh
cargo run -p km-display --example icon
```

That writes this directory, **two** sets of Android launcher resources, and **two** iOS app icons. The
machine's Android set is under `ports/machine/android/app/src/main/res/mipmap-*/` and the offline
remote's under `ports/remote-web/android/app/src/main/res/mipmap-*/`. The iOS icons are at
`ports/machine/ios/KaraokeMachine/Assets.xcassets/AppIcon.appiconset/icon-1024.png` and
`ports/remote-web/ios/KaraokeRemoteWeb/Assets.xcassets/AppIcon.appiconset/icon-1024.png`. It also writes the
icon and the feature graphic of both Google Play listings, under `ports/machine/android/play/` and
`ports/remote/android/play/`. Last, it writes `docs/icon.png`, the machine's 512-pixel tile. That is the
place where tools that list repositories look for a project's icon.

The renderer is
[`crates/playback/km-display/examples/icon.rs`](../crates/playback/km-display/examples/icon.rs), and
it is where the design lives. Everything is signed distance functions over a unit square. One drawing
therefore serves a 16-pixel favicon and a 1024-pixel macOS icon, rather than two that can drift
apart.

Colors come from `km_display::theme::Theme`, so the icon tracks the app. **Seven of them, and not one
is new.** The four leads are `lyric_sung`, `accent`, `accent_alt` and `icon_glow`. The two supporting
bands are mixed between `icon_ground` and `icon_glow`, the plate is `background`, and the `K` is
`lyric_pending`.

**Still seven with a fourth program**, which is the whole of what the fourth lead cost. It had to
reuse one, and the section below says which, and what that costs. `icon_ground` and `icon_glow` are
the icons' own and deliberately **not** `background`. The fields say why, and the temptation to fold
them back together is the thing to resist. `background` doing duty as the *plate* is not that. A
television ground and a plate are both dark **objects**, and a ground is what they could not share.

Rendering is deterministic: regenerating produces byte-identical files, so re-running the example is
not a diff.

## Three layers, four palettes, one drawing

Every icon here is the same three layers. **Curved bands of color** filling the tile, a **near-black
plate** over them, and **`KM`** on the plate. The K takes the theme's near-white, and the M the hue
that names the program.

The letters leave **about a sixth of the plate clear on each side**. A tenth reads as a plate the mark
has outgrown, at every size and on every platform. They sit a little above the middle, because the
strip under them is where a badge goes.

**The light comes from above.** Each band shades the one behind it, and the plate shades the bands. The
plate catches a thin light along its top edge, and each letter is brighter at its top. At 32 pixels and
below the shadows and the edge light are left out, because they would be a smudge there.

The large corners are *smooth* ones: the side bends into the corner gradually, where a quarter circle
starts at a point the eye can find. `SMOOTH` in the example is that exponent. The macOS square keeps
Apple's own cut at the corner, through `SMOOTH_FROM_CIRCLE`.

The **M is colored because the wordmark colors it.** `site/index.html` sets the name as
`Karaoke<span>Machine</span>`, and `site/style.css` gives that span the amber. The machine's icon is
therefore its own wordmark with everything but the initials taken away. The other two are the same
idea in their own hue.

**A fifth mark carries a badge instead of a hue.** The machine is one program with two launchers, one
that draws a television and one given `--stream`. A hue would say they were two programs.
`karaokemachine-stream-*` is the machine's own amber mark with a source and two waves added in the
strip of plate the letters leave empty. Outside that corner it is byte-identical to `icon-*`, which a
test holds.

It goes to the launchers that pass `--stream`, and to the Windows notification area of a run that
was. Nowhere else: the window icon, the favicons, the Plymouth logo and the phone launchers have
nothing beside them to be told apart from. The reasoning is
[`A badge says how the machine was started`](../docs/decisions/interface.md#a-badge-says-how-the-machine-was-started).

**A sixth mark is a silhouette, and it is the only file here with no palette in it.**
`karaokemachine-bar.png` is what the macOS menu bar is handed for a streaming run. That bar draws
*template images*. The system reads a picture's alpha and paints the shape itself. One file is right
on a light bar, on a dark one, and inverted while its menu is open.

None of the five marks above can be one, because each is a full-bleed rounded tile and its silhouette
is that tile. This one can, because the plate and the bands are left out.

**Leaving them out is what makes it belong there.** A plate is a dark object, and a dark object in a
dark menu bar is a hole. The letters are the mark's content, and content is what the glyphs beside it
are. So it is `monogram_distance` over the same coordinates the tile uses, cropped to the letters'
own box by `bar_box`. That box is computed from `monogram`'s constants rather than typed out, so
moving a letter moves the crop with it.

**No badge, although it is only ever in the bar for a streaming run.** A badge separates two things
standing next to each other, and nothing else this program has ever puts an icon up there. That is
the same argument that keeps one off the window icon and the favicons. What it buys is the letters at
a legible size instead of two thirds of one.

Two numbers decide how it is drawn, and they are deliberately separate. `BAR_ICON_HEIGHT` is the
resolution, 128 pixels. `km-tray` resizes down to the bar's own size, and a filter for making things
smaller wants something larger to work from. `BAR_ICON_INK` is how much of that is letter, 74%. A
menu bar item is 22 points tall, and nothing in one is 22 points of ink.

The file is wider than it is tall, and `km-tray` fixes its height and lets the width follow. Forcing
both would scale the two axes by different amounts and draw the letters stretched.

Windows takes no such file. The notification area draws the colored mark out of the executable's own
resources, and has no template convention to follow.

**A seventh mark carries a badge too, on the package builder's blue.** `km-package-simple-*` is the
simple package builder: it makes the same packages as the builder, in one step and without a
curation database. The theme has no hue left for it. The blue says it is the builder's sibling, and
a lightning bolt in the same corner as the stream badge tells the two apart. Outside that corner it
is byte-identical to `km-package-builder-*`, which a test holds.

**An eighth mark carries a badge on the package builder's blue too.** `km-song-sync-*` is the song sync
program, which puts words on a MIDI file. It wears the builder's mark, with three
beats in the corner the bolt uses. Outside that corner it is byte-identical to
`km-package-builder-*`, which a test holds.

**A ninth mark carries a badge on the machine's amber.** `km-library-*` is the library server, which
holds the machine's songs, so it wears the machine's mark, with three discs stacked and offset in the
corner the stream badge uses. It is the one badge on the amber that marks a program of its own
rather than the machine started another way. The discs are closed and round, so they read apart from
the stream badge's open waves. Outside that corner it is byte-identical to `icon-*`, which a test
holds. Below 32 pixels the discs are an amber corner rather than a glyph.

There are **four** icons, and they are the same artwork under four palettes. The machine leads with
the theme's sung-lyric amber and `km-package-builder` with its blue accent. `km-remote` leads with
the second accent green, and `km-admin` with the magenta. That hue reaches exactly
two places, the widest band and the M. Everything else is the same code producing the same pixels, so
the four cannot drift into four designs. `render` takes the color and nothing else in
the example knows which program it is drawing for.

**The fourth one is where "and not one is new" started to bite**, and what it cost is worth writing
down. By the time a fourth program wanted a lead, `Theme` held no unclaimed hue. `alert` means
*warning*, `icon_ground` is a ground and too dark to lead, and the `lyric_*` pair are the words on a
screen. What was left was `icon_glow`, the magenta that is already the bright end of the two
*supporting* bands in every mark.

Two consequences, both taken deliberately rather than designed away:

- **This icon's lead band and its middle band are the same hue.** They differ in value, because the
  lead band starts darker than the middle band ends. The tile still reads as three steps, one of
  which is a fold rather than a hue change. Tinting the supporting bands to avoid it was the
  alternative, and it is the thing not to do. `the_hue_reaches_two_places_and_nowhere_else` holds
  that the deep purple, the magenta, the plate and the K are byte-for-byte identical in every mark.
  That is what stops four programs becoming four designs.
- **The magenta is lifted 12% toward white to lead.** Straight, it measured **4.05:1** for the M
  against the plate, under the 4.5:1 floor the letters have to clear. That is not bad luck.
  `Theme::icon_glow`'s own note records that it lost its contrast ceiling *when the mark stopped
  standing on the ground*. Making it a mark color again re-imposes exactly that.

  Lifting is the established answer here rather than a new one. "The blue was lifted once to keep a
  contrast floor, and the green followed it to stay a set." It happens where the palette is read, not
  in `Theme`. Lifting it there would change the bands of all four marks to fix one letter.

**The ground is tinted per mark rather than shared**, which the `Application icon` decision argues.
A shared ground is right while the mark is a colored glyph carrying the difference on its own. It is
wrong once the mark is two letters, one of which is the same near-white in all of them.

There is more than one icon because these are the programs in this product somebody runs *next to
each other*, on a desktop. An identical icon on two windows and two taskbar buttons is an icon doing
no work. "It is the same product" would give the offline remote `karaokemachine.ico` byte for byte,
and the package builder with it. What settles it is not products but taskbars, and the offline remote
is the one program here somebody runs *while the machine is playing*.

**16 pixels is where this design is weakest**, and the trade is taken deliberately. Two letters in a
twelve-pixel plate are a smear. What identifies an icon at that size is the palette rather than the
letters, which is why the palette carries the identity. Everything from 32 up reads
`KM` cleanly. The plate *grows* below 32 rather than going away, because the plate is where all of
the letters' contrast comes from. At 24 pixels and below the strokes are also about a quarter heavier,
which fills the one pixel a stroke has there.

The four get different numbers of loose sizes, and the rule is that every file here has a reader.

The machine gets **eight**. Seven because its Debian package fills `hicolor` up to 512. The 1024 is
there for that same package's Plymouth theme, which draws the mark on a television during boot
rather than in a taskbar. It is the only size here whose reader is neither a desktop, an
executable nor a web page. `hicolor` still stops at 512. The package's asset list names every
destination one by one, and a size added to the generator does not silently acquire a directory.

The builder gets six: no Debian package, so no 512, but `--register` writes 16 through 256 into the
user's `hicolor`. The remote, `km-admin`, `km-package-simple`, `km-song-sync` and `km-library` get **two** each. The
32 is what each one's own page serves, and the 256 is what the icon tests sample and the menu bar
takes. None of the five registers anything into `hicolor`. **All six desktop programs have a macOS bundle, the library server will too, and
therefore an `.icns`**, which moves no loose-size count. An `.icns` carries its own sizes, and
`ICNS_MEMBERS` is what writes it.

**The remote has an Android launcher entry too.** It is an application on a phone, so it gets the
same three files per density the machine does, in the green. The loose-size count still does not
move, for the same reason the `.icns` does not move it. A *page* and a *test* read those two files,
and a launcher reads neither. It gets no `drawable-xhdpi/banner.png`, because a banner is the tile a
television's home row draws, and a remote is the thing you hold instead.

**And an iOS one, which is one file where Android is fifteen.** That is the platform being simpler
rather than the icon being unfinished. iOS applies its own superellipse mask and resamples a single
1024-pixel image everywhere it appears, so there is no foreground/background split and no density
ladder.

Two things about drawing it are different from everything else here, and both are in `icon.rs`. It
uses a **full-bleed** ground, because Apple's mask rounds a rounded square twice. That is the
identical argument `Ground::Bleed` already makes about Android's launcher. And `opaque_png` writes it
rather than `png`, because **iOS rejects an app icon with an alpha channel**. The mask is the
system's, and a transparent pixel is a hole in it. The loose-size count did not move for this either.
The machine's iOS icon is drawn the same way, in the amber.

## What is here, and who reads it

| File | Read by |
|---|---|
| `icon-16.png` … `icon-512.png` | `hicolor` in the Debian package; `icon-32.png` is the favicon compiled into `km-api` **and the one `km-remote-pages` serves for the remote the machine itself hosts**; `icon-64.png` is the mark beside the title in the repository's own `README.md`, the one reader here that is neither compiled in nor installed — GitHub renders it from the relative path, so nothing stages a second copy; `icon-256.png` is the window icon compiled into `km-display` |
| `icon-1024.png` | The Debian package again, as `usr/share/plymouth/themes/karaokemachine/logo.png` — the boot splash on the appliance, drawn on a television between the bootloader and the machine's first frame. Under the theme rather than under `hicolor`, which stops at 512; and the theme scales it to a fraction of the panel, so 1024 is the ceiling rather than the size anybody sees |
| `icon-80.png`, `icon-130.png`, `splash-1920x1080.png` | `tools/port/machine/webos/build.sh`, as the LG television's `icon`, `largeIcon` and `splashBackground`. The splash is the Plymouth composition: the tile at a fifth of the width on `Theme::background` |
| `karaokemachine.ico` | `crates/machine/karaokemachine/build.rs`, which puts it in the Windows executable |
| `karaokemachine.icns` | `tools/platform/macos/app-bundle.sh` |
| `km-package-builder-16.png` … `-256.png` | `tools/cmd/km-package-builder/src/register.rs`, which compiles them in and writes them into the user's `hicolor` on `--register`; `-32.png` is also that tool's favicon, compiled into `src/server.rs`; and `-256.png` is what that tool's `src/desktop.rs` hands `km-tray` for the **macOS menu bar**, decoded and resized to 44 — 256 rather than 32 because the bar wants 44 physical pixels on a Retina display, and downscaling beats upscaling |
| `km-package-builder.ico` | `tools/cmd/km-package-builder/build.rs`, which puts it in the Windows executable — and `km_webshell::with_icons` then reads it back out of the running process for the title bar and the taskbar, as `km-tray` does for the notification area. Windows therefore decodes no PNG for either |
| `km-package-builder.icns` | `tools/dist/cmd.sh`, which puts it in `KM Package Builder.app/Contents/Resources`. Its name without the extension is what `tools/platform/macos/Info.package-builder.plist` holds in `CFBundleIconFile` — and in the document type's `CFBundleTypeIconFile` and `UTTypeIconFile`, so a `.kmbuild` in the Finder wears it too |
| `km-remote-32.png` | `crates/remote/km-remote-pages`, as `ICON_REMOTE_PNG` — the favicon the *offline* remote serves at `/static/icon.png`. That crate holds both marks and `km-remote-core` picks this one, because the same pages are served by the machine, where the amber is right |
| `km-remote-256.png` | `crates/playback/km-display/src/icon.rs`'s test, which samples it to check each program's hue is still its own — and `crates/remote/km-remote-web/src/desktop.rs`, which hands it to `km-tray` for the **macOS menu bar**, on the same terms as the package builder's |
| `km-remote.ico` | `crates/remote/km-remote-web/build.rs`, which puts it in the Windows executable — and `km_webshell::with_icons` then reads it back out of the running process for the title bar and the taskbar, as `km-tray` does for the notification area |
| `km-remote.icns` | `tools/dist/cmd.sh`, which puts it in `KM Remote Web.app/Contents/Resources`, and `ports/remote/apple/project.yml`, which puts it in `KM Remote.app`. Its name without the extension is what `tools/platform/macos/Info.remote-web.plist` holds in `CFBundleIconFile` — once and not three times, unlike the builder's, because the remote declares no document type |
| `km-admin-32.png` | `tools/cmd/assets/km-admin/src/server.rs`, as `ICON_PNG` — the favicon that tool's own page serves |
| `km-admin-256.png` | `crates/playback/km-display/src/icon.rs`'s tests, which sample it with the other three and check its lead is the magenta and nobody else's hue — and `tools/cmd/assets/km-admin/src/desktop.rs`, which hands it to `km-tray` for the **macOS menu bar**, on the same terms as the package builder's |
| `km-admin.ico` | `tools/cmd/assets/km-admin/build.rs`, which puts it in the Windows executable — and `km_webshell::with_icons` then reads it back out of the running process, at 16 for the title bar and at the large metric for the taskbar, as `km-tray` does for the notification area. It was the last of the three to ask for one, and looked right in the taskbar the whole time it did not — then stopped looking right the moment it got one, which is how the missing second slot was found |
| `km-admin.icns` | `tools/dist/cmd.sh`, which puts it in `KM Admin.app/Contents/Resources`. Its name without the extension is what `tools/platform/macos/Info.admin.plist` holds in `CFBundleIconFile` — once, like the remote's, because it declares no document type either |
| `km-package-simple-32.png` | `tools/cmd/km-package-simple/src/server.rs`, as `ICON_PNG`: the favicon that tool's own page serves |
| `km-package-simple-256.png` | `crates/playback/km-display/src/icon.rs`'s test, which checks it is the builder's mark with a bolt and nothing else. `tools/cmd/km-package-simple/src/desktop.rs` hands it to `km-tray` for the **macOS menu bar**, on the same terms as the package builder's |
| `km-package-simple.ico` | `tools/cmd/km-package-simple/build.rs`, which puts it in the Windows executable. `km_webshell::with_icons` then reads it back out of the running process for the title bar and the taskbar |
| `km-package-simple.icns` | `tools/dist/cmd.sh`, which puts it in `KM Simple Package.app/Contents/Resources`. Its name without the extension is what `tools/platform/macos/Info.package-simple.plist` holds in `CFBundleIconFile` |
| `km-song-sync-32.png` | `tools/cmd/km-song-sync/src/server.rs`, as `ICON_PNG`: the favicon that tool's own page serves |
| `km-song-sync-256.png` | `crates/playback/km-display/src/icon.rs`'s test, which checks it is the builder's mark with three beats and nothing else. `tools/cmd/km-song-sync/src/desktop.rs` hands it to `km-tray` for the **macOS menu bar**, on the same terms as the package builder's |
| `km-song-sync.ico` | `tools/cmd/km-song-sync/build.rs`, which puts it in the Windows executable. `km_webshell::with_icons` then reads it back out of the running process for the title bar and the taskbar |
| `km-song-sync.icns` | `tools/dist/cmd.sh`, which puts it in `KM Song Sync.app/Contents/Resources`. Its name without the extension is what `tools/platform/macos/Info.song-sync.plist` holds in `CFBundleIconFile` |
| `km-library-32.png` | `km-library` (`crates/machine/km-library`), as the favicon its own page serves; nothing reads it yet |
| `km-library-256.png` | `crates/playback/km-display/src/icon.rs`'s test, which checks it is the machine's mark with a stack of discs and nothing else; and `km-library`'s tray, for the **macOS menu bar**, on the same terms as the package builder's, once milestone 4 writes it |
| `km-library.ico` | `km-library`'s `build.rs`, to put it in the Windows executable, once milestone 4 writes it |
| `km-library.icns` | `KM Library.app/Contents/Resources`, once milestone 7 of the plan packages it |
| `karaokemachine-stream-16.png` … `-256.png` | `hicolor` again, under the name the desktop entry's stream action gives: the Debian package installs them and `crates/machine/karaokemachine/src/register.rs` compiles them in for `--register`. `-32.png` is also what `src/tray.rs` hands `km-tray` for the **macOS menu bar**, and `-256.png` is what `km_display::icon`'s test samples |
| `karaokemachine-stream.ico` | `crates/machine/karaokemachine/build.rs`, which puts it in the Windows executable **beside** `karaokemachine.ico` at the next ordinal — so the notification area of a `--stream` run and the Start Menu entry that passes `--stream` both find it without a second file being installed anywhere |
| `karaokemachine-stream.icns` | `tools/platform/macos/app-bundle.sh`, which puts it in `KM Stream.app/Contents/Resources`. Its name without the extension is what `tools/platform/macos/Info.stream.plist` holds in `CFBundleIconFile` |

Committed rather than built, because these are assets. Gradle needs Android's copies present in
`res/`, and `build.rs` needs the `.ico` before the executable can carry it. Nobody should need a Rust
toolchain to build an APK.

## Why they are not under `assets/`

`assets/` is *shipped*. `tools/platform/windows/dist.sh`, `tools/port/machine/android/assets.sh` and
the Debian package each copy all of it beside the binary. Nothing here is needed at run time. The two
icons a running process wants are compiled into it, and installers and build scripts read the rest.
Putting them in `assets/` would ship several megabytes of dead weight to every user.
