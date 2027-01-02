# Architecture

How KaraokeMachine is built. This is the overview — the language and toolkit choices, the crate
layering, and the threading model. The detail is one file per area under
[`docs/architecture/`](architecture/).

Two neighbors worth knowing before you start:

- **[`docs/decisions/`](decisions/) says *what was decided and why*** — product-level choices, each
  one an entry with its reasoning. This file and its children say *how the thing is built*. When the
  two seem to disagree, the decision is authoritative and the architecture note is out of date.
- **[`BUILDING.md`](../BUILDING.md) says how to compile it**, and
  [`CONTRIBUTING.md`](../CONTRIBUTING.md) what to run before a pull request.

## The detail, by area

| File | Covers |
|---|---|
| [`song.md`](architecture/song.md) | `km-song` parsing, encoding detection, writing words into a MIDI file, `km-suitability` melody and the rubric, `km-fixes` per-song corrections, language as a code |
| [`audio.md`](architecture/audio.md) | `km-audio` synth and sequencer, the SoundFont, the queue/synth split, ALSA `dmix`, the audio period the display rides on |
| [`packaging.md`](architecture/packaging.md) | `km-kmpkg`, `km-catalog`, how a package is really made, a package is one file |
| [`package-builder.md`](architecture/package-builder.md) | the curation tool, the largest single area here |
| [`video.md`](architecture/video.md) | `km-video` decoding, curating videos |
| [`stream.md`](architecture/stream.md) | `km-stream` encoding, the watch page, and what is silent when it is wrong |
| [`cdg.md`](architecture/cdg.md) | `km-cdg`, packaging and curating MP3+G |
| [`ultrastar.md`](architecture/ultrastar.md) | UltraStar songs: the parser, the timeline entry, finding the audio, playing it on the audio clock |
| [`lrc.md`](architecture/lrc.md) | LRC songs: the parser, pairing by stem, and what they share with UltraStar |
| [`songbook.md`](architecture/songbook.md) | `km-songbook`, the printed book |
| [`api.md`](architecture/api.md) | `km-api` — control surface, admin mode, discovery |
| [`display.md`](architecture/display.md) | `km-display`, the now bar, the browse bar, the keypad, the queue overlay, the lyric timing offset |
| [`remote.md`](architecture/remote.md) | the two remotes, the portable core, the native apps' bindings, the web-based remote's shells, the connection budget, carrying favorites off a phone |
| [`admin.md`](architecture/admin.md) | the owner's page and its two hosts, the trait-per-tab seam, `AdminError`, which types cross it and which does not |
| [`desktop-shell.md`](architecture/desktop-shell.md) | the icon in the bar, the event loop, the webview's profile |
| [`persistence.md`](architecture/persistence.md) | settings, catalog, what is written where |
| [`android.md`](architecture/android.md) | the APK, the armv7 `cdylib`, assets in the APK, video and packages on Android |
| [`ios.md`](architecture/ios.md) | the machine on a phone: SDL from source for iOS, the frameworks the app binary is given, the paths handed down from Swift |
| [`tizen.md`](architecture/tizen.md) | the machine on a Samsung television: the .NET host and the `cdylib`, the host drawing first, the nested Ecore loop, keys, `audio_io` held and dithered, the probe app |
| [`webos.md`](architecture/webos.md) | the machine on an LG webOS 5 set, an unofficial carrier: the custom-role window with the webOS shell roles, Back from evdev 412, the patched prebuilt SDL3, the ffmpeg the `.ipk` carries, the app and its probe |
| [`assets.md`](architecture/assets.md) | the asset directory and local overlay, the application icon, wallpapers, `km-wallpaper-pack`, the README's pictures |
| [`appliance.md`](architecture/appliance.md) | Debian on a bare TTY, and the three cold-boot faults found on it |
| [`distribution.md`](architecture/distribution.md) | the carriers — folders, bundles, `.deb`, tarball, both installers — and what a staging run says |
| [`carols.md`](architecture/carols.md) | the Christmas carol pack and its license gate |

## Context

The brief is a native cross-platform app: Windows/macOS/Linux first, Android second. It has synced
word highlighting and a control API for search/queue/transport/tone. It has song packages with
hardcoded queue numbers, and packaging tools. Explicitly **no scoring of singers**.

## Why Rust

- `midly` parses SMF with complete meta-event coverage, including `MetaMessage::Lyric` and
  `MetaMessage::Text`. Both are needed: Soft Karaoke `.kar` files put lyrics in *Text* events, while
  standard MIDI karaoke uses *Lyric* events.
- `rustysynth` is a pure-Rust SoundFont synthesizer (a port of MeltySynth) with no dependencies
  beyond std. `Synthesizer` is `Send + Sync` and exposes `note_on`/`note_off`/
  `process_midi_message`/`render(&mut [f32], &mut [f32])`, so it can be driven directly from an audio
  callback by our own sequencer. Reverb and chorus are built in. **It is taken from a git branch
  rather than from crates.io**, for SF2 modulators and lenient bank loading. It is the only
  dependency here taken that way; see
  [`The synthesizer is a fork`](decisions/audio.md#the-synthesizer-is-a-fork).
- Both are pure Rust, so the whole audio path is one `cargo build --target ...` per platform with no
  C toolchain. Android becomes `cargo-ndk` rather than a per-platform CMake problem.
- Go was rejected. `go-meltysynth` and `gomidi` exist and are pure Go. But a GC'd runtime inside a
  real-time render callback is a genuine dropout risk. Every GUI option also needs cgo, which forfeits
  Go's cross-compilation advantage.
- C++ has the widest library selection (FluidSynth, JUCE, SDL3 natively) but the worst
  dependency-management story and manual memory management on the audio thread.

## Why SDL3

SDL3 is the right tool for a full-screen, game-loop, GPU-accelerated karaoke display, and it has the
best first-class Android support of the candidates. `sdl3-rs` (0.23.x) is actively maintained.
It exposes `ttf`, `image` and `build-from-source-static` features, so SDL3 itself can be vendored
and statically linked, with no system SDL install on any platform.


## The workspace

A Cargo workspace. Each crate is independently testable; only `km-display` needs a GPU and only
`km-audio` needs an audio device.

```
Cargo.toml                 # workspace
CLAUDE.md                  # repo rules + pointers to the two plan docs
crates/
  song/                    # what a song is, and the catalog of them
    km-songcode/           # how a singer names one: a bank and a slot. A leaf taking
                           # serde + thiserror, because the
                           # catalog, the queue, the API, the display and both remotes all have
                           # to name these types and no other crate is visible to all of them.
    km-song/               # SMF -> Song model; karaoke-format detection & lyric normalization
    km-suitability/        # melody-channel detection + 0-10 suitability scoring (packaging-time)
    km-fixes/              # per-song corrections for a file's own MIDI defects: detected at
                           # packaging time, resolved to a channel table at playback
    km-kmpkg/              # .kmpkg container read/write
    km-own-song/           # *Sing It Out Loud*, the song the project wrote: the promotional video
                           # sings it, and the phone apps' sample songs start with it
    km-langguess/          # what language a song's own words are in, where the file says nothing.
                           # Only the packaging tools name it, so only they carry the detector.
    km-catalog/          # SQLite/FTS5 index over installed packages; search + number lookup
    km-songbook/           # the printed song book: a tiny PDF writer + the layout of a song list.
                           # `km-songcode` and NOTHING else -- no PDF crate, no font crate, no
                           # compression -- because the base-14 fonts need none of the three.
    km-curation/           # km-package-builder without its pages: the curation database, the
                           # corpus scan, the package writer, and the tool's Fluent catalog
  playback/                # turning one into sound and picture
    km-audio/              # audio thread: rustysynth + our sequencer, transpose, the audio feed.
                           # The ONLY crate that names rustysynth or cpal. It also holds the
                           # stretcher a recorded song's key and tempo go through.
    km-cdg/                # MP3+G songs: a CD+G renderer and an MP3 feed. Pure Rust, NO feature.
    km-video/              # video decoding -- the only crate that DECODES with ffmpeg. Optional.
    km-stream/             # ...and the only one that encodes with it: a drawn screen and the sound
                           # beside it into one HLS stream, for a television somewhere else. The
                           # split is by direction and neither takes the other. Its `pixels` module
                           # is outside the feature, because converting a screen into the planes an
                           # encoder wants needs no encoder -- swscale is off by build decision, so
                           # that conversion is written here, and it is tested on a machine with no
                           # ffmpeg at all.
    km-display/            # SDL3 renderer: wallpaper, lyrics, number entry, queue, connect panel
  machine/                 # the machine itself
    km-queue/              # what the machine is DOING: queue, mic registry, transport, playback
                           # limits. A leaf taking `km-songcode` and `thiserror`, so that
                           # describing a queue does not mean linking rustysynth -- see
                           # "The queue and the synthesizer are two different crates".
    km-banks/              # the 63 General MIDI banks this project knows how to fetch, compiled in
                           # from `data/soundfont-banks.conf`, plus the rules for checking one that
                           # arrives: which hash a row is pinned with, how far past the stated size
                           # a body may be, and how a bank published inside a zip is taken out.
                           # A leaf taking `sha1`, `sha2` and `zip` and nothing else -- **which is
                           # the point**: `tools/cmd/assets/km-admin` reads it from outside the
                           # workspace, so anything with TLS in it here would defeat the exclusion.
    km-api/                # axum HTTP + WebSocket server, the admin prefix, discovery advert
    km-install/            # installing packages into a catalog: the folder scan, the install, bank
                           # allocation and the reconcile, with the open archives and the refused
                           # files. NO SDL and NO audio, because the library server does the same
                           # for every machine in the house and cannot link either. What is the
                           # machine's -- the bank record in settings.json, the folders, the queue
                           # that makes pruning wait -- reaches it through its `Host` trait.
                           # `HostCatalog` is the catalog the routes answer from, on the machine
                           # and on the library alike.
                           # Under machine/ because it answers in km-api's types.
    km-library/            # the song library server, headless: the household's packages and
                           # wallpaper packs for every machine. Serves km-api's `shared_router`
                           # over a `HostCatalog`, plus its own `/library/v1/` routes: the whole
                           # catalog for a machine's copy, a package by byte range, a linked file, the wallpaper folder for mirroring, and
                           # the optional read password. Advertised as `_kmlibrary._tcp`.
    km-admin-pages/        # the owner's page at `/admin/`: packages, pictures, sound, the
                           # machine itself, and what it found and could not use. **One page set
                           # behind two hosts** -- this machine through `in_process`, and
                           # `tools/cmd/assets/km-admin` over HTTP -- with a trait per tab as the
                           # seam. Nothing in its handlers names `ApiState`, which is what makes
                           # the second host possible; see docs/architecture/admin.md.
                           # Under machine/ and not remote/ because it is not a remote: it
                           # configures the box rather than driving a performance, and it is the
                           # machine's own surface even where a tool serves the same markup.
                           # Its guard DENIES by default -- where the surface faces a LAN -- which
                           # is the inverse of km-remote-pages': an unlisted route there is a
                           # favorite, and here it is a control-panel button somebody forgot to
                           # gate.
    karaokemachine/        # the binary -- wires audio + api + display. TWO binaries on Windows:
                           # `karaokemachine` (GUI-subsystem, double-click it) and
                           # `karaokemachine-console` (the one that prints). Hence src/cli.rs:
                           # `#![windows_subsystem]` is a property of a binary crate root, so the
                           # command line cannot live in either one's main.rs. Its *library* target
                           # is `km_app` -- the tracing target, and `libkm_app.so` on Android.
    km-machine-ios/        # a staticlib the app binary links: the entry point and the two
                           # directories Swift hands down. A staticlib for the reason
                           # km-remote-web-ios is one, and a shim crate so that the desktop and
                           # Android crate above keeps its two crate-types.
  remote/                  # the singer's remote: one set of pages with five hosts, and the native apps' core
    km-remote-flows/       # the remote with no interface: the four traits, the models, the words
                           # and their catalogs, the folder codes, the backup file, the steps behind
                           # each button and screen, and the feed that turns a machine's events into
                           # updates. No askama and no route, so a remote with native screens can
                           # link it.
    km-remote-pages/       # askama templates + htmx handlers serving BOTH modes, with
                           # `Capabilities` as the seam. Linked into karaokemachine for the
                           # online remote at `/` and into km-remote-web for the
                           # offline one.
    km-remote-core/        # the offline remote as a library: mirror, favorites, machine client,
                           # discovery. `Core` is all of it with no socket; the `pages` feature
                           # adds `Server`, with no `main` in it
    km-remote-native/      # the offline remote for screens written in Swift and Kotlin: one session
                           # object, one listener, the preferences file. The only crate that names
                           # UniFFI, whose generators are two binaries of it behind a feature.
    km-remote-web-host/    # what a host has to drive: the four phases, the process-wide
                           # singleton, the non-blocking stop. No platform in any of it.
    km-remote-web/         # the desktop shell: clap, directories, km-console, tokio::signal. Its
                           # programs are `km-remote` and `km-remote-console`.
    km-remote-web-android/ # a cdylib the APK loads; six JNI functions and nothing that thinks
    km-remote-web-ios/     # a staticlib the app binary links; six extern "C" functions. A
                           # staticlib because iOS forbids fork and exec.
  platform/                # what a host asks for, rather than what karaoke does -- the operating
                           # system, and the person in front of it
    km-console/            # is anybody reading? -- the only whole-module `unsafe` allowance, two
                           # calls. Shared by the machine, km-package-builder and km-remote:
                           # all three have a GUI-subsystem executable on Windows, where
                           # `println!` on a null handle is a panic.
    km-updates/            # whether a newer release is out: the daily thread, Check now and
                           # update-check.json, around the shared update-check crate. Notifies,
                           # never installs. The machine and the installed remote take it.
    km-licenses/           # the license texts of what is in the machine and the remotes, for the
                           # Licenses page of each. `tools/dev/licenses.py` collects them.
    km-tray/               # an icon in the OS icon bar. Takes no `tao`: the caller owns the event
                           # loop and passes a closure, so this is not a second window library.
    km-webshell/           # where a tao/wry window opens: the clamp to the screen and the centering
                           # on the monitor, which were byte-identical in all three shells. Takes
                           # `tao` and *not* `wry` -- deciding where a window opens should not drag
                           # a browser engine in. Deliberately holds no event loop: each shell's
                           # differs in its `Wake`, its tray items and what ends a run.
    km-osopen/             # handing a file or a URL to whatever the OS uses for it. No
                           # dependencies at all. A crate rather than a copied file because
                           # there are three callers.
    km-folders/            # one page of the folders under a folder, for the folder pickers both
                           # package builders draw inside their pages. The listing only: the
                           # builder's "indexed" badge stays in the builder.
    km-dirs/               # where a program keeps its files: the per-user directories, or the
                           # `data` folder beside a portable copy. The one crate that names a
                           # per-user directory, and `clippy.toml` holds the rest to that.
                           # Also every file a machine on a library writes, below `library/`.
    km-androidlog/         # tracing events into logcat, the only place a line goes on a device.
                           # Takes a tag, because there are two Android applications.
    km-logfile/            # ...and the desktop counterpart: those same events into a file, for the
                           # three programs here that can be double-clicked into having no console.
                           # A MakeWriter and a retention policy; no dependency but tracing.
    km-logtap/             # ...and the third destination: the last few hundred records in memory,
                           # for `/admin/logs` to serve and `/dev/` to draw. A `Layer` where the two
                           # above are MakeWriters, because a pane wants the parts -- a level to
                           # colour by, a target to filter on -- where a file wants a line. Not code
                           # in km-api: a Layer is a subscriber implementation, and that crate keeps
                           # tracing-subscriber to its dev-dependencies so nothing describing a
                           # remote links one.
    km-ecapplog/           # ...and the fourth: that stream into the ECAppLog viewer, live, over a
                           # loopback socket. The one a person watches while a run happens, where
                           # the three above serve a terminal, a folder and a browser. Takes
                           # `--ecapplog`'s address and hands back a Layer; the console's is not
                           # built when it does. Four programs assemble it, two of them from the
                           # other workspace, which is why the address parser and the rule filing a
                           # record under its crate live here rather than four times over.
    km-logsettings/        # what a settings file says about all four of those: the `logging`
                           # section, its two either-shape keys, and the peek that reads it before
                           # a subscriber exists. Read by the three programs that keep a settings
                           # file and can be started from an icon -- the machine, the package
                           # builder and km-admin. A crate on km-logfile's axis: the `-v` ladder
                           # stays duplicated because its rungs name a different crate in every
                           # program, and a grammar does not, because three copies of one would be
                           # three answers to what a key accepts.
    km-locale/             # which language a surface speaks, and the machinery for saying it: the
                           # locale, Accept-Language negotiation, a Fluent catalog and an askama
                           # filter. **No product words** -- every catalog lives in the crate whose
                           # words they are, `include_str!`-ed. See `Catalogs live beside the words
                           # they translate`.
tools/                     # six folders and nothing loose -- see "How things here are named"
  cmd/                     # the commands somebody types. A path here is never typed: what selects
                           # one is its package name, `-p km-pack`.
    km-pack/               # lib: the packaging pipeline, shared with km-package-builder
                           # bin: build/inspect/validate .kmpkg packages (runs km-suitability)
    km-lyrics/             # CLI: dump a parsed lyric timeline + analysis as JSON (debugging)
    km-site-pack/          # lib: crawl one site, download its song files, open its archives
                           # bin: the same, then a package through km-pack's describe and build
    km-package-builder/    # the curation tool: a local web server over a folder of source files.
                           # Its pages, server and binaries; the data half is km-curation
    km-package-simple/     # the folder packager: km-pack's describe and build behind one page,
                           # no database, every package it writes marked uncurated
    km-song-sync/          # the page that starts the lyric sync editor: a words box, a browser
                           # of a folder's MIDI files, and karaokemachine --sync as a child
    assets/                # **a second workspace**, excluded from the one above because these two
                           # need TLS from reqwest and km-package-builder needs it to have none.
                           # One root for the pair: one lockfile, one CI job, one fmt line.
      km-wallpaper-pack/      # builds a wallpaper pack of photos that lyrics are easy to read over
      km-admin/           # KaraokeMachine Admin: a local web server that finds pictures (through
                           # km-wallpaper-pack's own three phases) and SoundFont banks (through the
                           # km-banks table), and uploads them to a machine. The fourth product,
                           # and the answer to a machine with no internet and a television box
                           # with no shell.
                           # **It also HOSTS the owner's page** rather than carrying a copy: it
                           # implements `km_admin_pages::machine`'s traits over its HTTP client and
                           # serves that crate's markup at `/admin`, with its own searching merged
                           # beside it. It used to keep a second layout, machine page and output
                           # picker in step with the machine's by hand; see
                           # docs/architecture/admin.md.
  port/                    # building the native shells. Mirrors ports/ exactly, so the answer to
                           # "which scripts build this?" is the same path read twice.
    ndk.sh                 # finds the Android NDK. Here rather than under machine/android/ because
    libc_n.map             # both Android ports use them -- the map via a cfg(target) rustflag.
    machine/android/       # build, stage, assets, ffmpeg -- the machine as an APK
    machine/tizen/         # the build image, build, package, load and songs -- the machine as a .tpk
    machine/webos/         # the build image, the SDL3 patch, build and run, the probe -- the machine as a .ipk
    remote-web/android/    # build, stage -- the web-based remote as an APK
    remote-web/ios/        # build -- the xcframework and the generated Xcode project
    remote/apple/          # core, build, gallery -- the native remote's library, its two apps, and pictures
                           # of its pieces. test -- the bindings from Swift, on this computer.
                           # app-test -- the iOS app on a simulator, and pictures of its screens.
                           # mac-test -- the same for the macOS app, with no window on the screen
    remote/android/        # core, build, gallery -- the native remote's library, its app, and pictures
                           # of its pieces. test -- the bindings from Kotlin, on this computer.
                           # app-test -- the app on a device, and pictures of its screens
  platform/                # what a platform asks for, rather than what karaoke does. The same word
                           # crates/platform/ uses, for the same reason.
    linux/                 # the .deb, the tarball, their verifiers, the build image, and deploy.sh
    macos/                 # the .app bundle, two .pkg drivers over one pkg.sh, the native
                           # remote they carry, two uninstallers and the test of an update,
                           # and the Info.plist files
    windows/               # the portable folder, and two Inno Setup installers over one inno.sh
  dist/                    # producing something to hand over
    common.sh              # sourced by fourteen callers; asserts the caller reached the repo root
    bin.sh cmd.sh clean.sh check-assets.sh
  dev/                     # the working session
    worktree.sh claude-worktree-hook.sh screenshots.sh screen-animation.sh
    sync-pictures.sh       # the two pictures of putting words on a MIDI file
    browser-shot.sh carol-pack.sh   # sourced by the picture scripts
    promo-video.sh promo/  # the promotional video: its song, and a page captured frame by frame
    check-no-local-refs.sh
    clean.sh               # the whole checkout, where dist/clean.sh is the releases in it
    soundfont.sh soundfont-debug.sh soundfont-measure.sh
    km-pick/               # a checkbox list over `inquire`, so a shell script can ask for a
                           # choice. Knows nothing of what it is listing.
    km-testkit/            # what more than one crate's tests need: a scratch folder that removes
                           # itself, and a router driven with no socket. A dev-dependency only.
    km-native-assets/      # writes the native remote's icons and colors, for Xcode and Gradle, and
                           # checks the committed ones. No dependency, so CI's `guards` can run it.
    remote/                # dev web remote: one static HTML page + curl/websocat scripts. Staged
                           # as `remote-dev/` beside an executable -- see the note on that name.
  setup/                   # what a build here needs, and where it comes from
    fetch-assets.sh fetch-ffmpeg.sh ffmpeg-pin.sh features.sh
    asset-cache.sh         # where the fetched things live -- one definition, four readers
ports/                     # the native application shells: machine/android, machine/ios,
                           # machine/tizen, remote/apple, remote/android, remote-web/android,
                           # remote-web/ios. Gradle, Xcode and .NET projects only -- the Rust is in crates/.
icon/                      # generated application icons. NOT under assets/, because nothing reads
                           # them at run time.
assets/
  fonts/                   # Latin-coverage UI/lyric font
  soundfont/               # bundled GM bank (fetched by tools/setup/fetch-assets.sh, not committed)
  wallpapers/              # a few defaults so the app looks right on first run
docs/
  ARCHITECTURE.md          # this file: the overview and the crate map
  architecture/            # one note per subsystem, and what was measured building it
  decisions/               # why something is the way it is, in topic files, indexed
  research/                # investigations -- findings, never commitments
  images/                  # the screenshots the README links
  learning-rust.md         # what a C++ reader needs to read this codebase
```

## How things here are named

**A crate is named for what it holds, not for the category it belongs to.** Where a category has
several members, the name says **which** of them it is. `km-suitability` rather than `km-analyze`,
which is a verb with no object. `km-catalog` rather than `km-library`, because "library" is every
crate here. `km-audio` rather than `km-engine`, an engine of what.

**The `km-` prefix stays on all of them.** Cargo's package namespace is flat. In every file,
`use km_song::` separates a workspace crate from a third-party one at a glance. The bare
alternatives — `song`, `api`, `audio` — are names other people's crates already have.

**`crates/`' five folders are the dependency layering, written down.** The graph is six clean layers,
and a flat listing of twenty-two peers says none of that. Worse, seven of those names begin
`km-remote-`, so an alphabetical listing reads as a third remote by volume. The folders are
organizational and enforce nothing — `remote/km-remote-pages` depending on `machine/km-api` is
correct.

**`tools/`' six folders are the stages of the work.** A scripts directory has no dependency graph to
sort by, but it does have a sequence. Get a machine ready (`setup/`), build a shell (`port/`),
satisfy a platform (`platform/`), hand something over (`dist/`) and work on it (`dev/`). The things
that are not scripts at all go in `cmd/`.

Two of the six are named to be recognized rather than read. `port/` mirrors `ports/` **exactly**.
`platform/` is the same word `crates/platform/` uses, for the same reason. **Nothing is loose at the top level** — a script with no folder is a script nobody
can place.

**A path under `cmd/` is never typed**: a command selects a package by name (`-p km-pack`). The one
exception is `--manifest-path tools/cmd/assets/km-wallpaper-pack/Cargo.toml`, because that crate is
excluded from the workspace and therefore has to be addressed by path.

### A crate name and a runtime identifier are not the same thing

They look identical in a grep, and only one of them is free to move.

- **`km_app` is the machine's library target**, spelled out in the manifest because
  `karaokemachine` would collide with the binary's output name. It is the tracing target in
  `info,km_app=debug`, the `libkm_app.so` the APK stages, and the `System.loadLibrary("km_app")`
  Java calls.
- **`karaokemachine` is a Debian package name, a systemd unit, `/opt/karaokemachine` and an
  on-`PATH` command.** Renaming it would orphan every installed unit on upgrade.
- **The crate `km-remote-web` has the library `km_remote` and the programs `km-remote` and
  `km-remote-console`.** The library's name is the tracing target, so it stands in the log lines that a
  person sees, and in a `RUST_LOG` that somebody wrote down. See
  [`Two remotes, and which one is called what`](decisions/remotes.md#two-remotes-and-which-one-is-called-what).
- **The remote's data directory is `km-remote`** — `ProjectDirs`, `%APPDATA%\km-remote`, and
  `~/Library/Application Support/km-remote` for the native app — and moving it would orphan a `favorites.sqlite`
  somebody built up over a year. The code that opens a *file* inside that directory can rename it,
  because that code knows both names. A moved *directory* is one nothing is left looking in.
- **`tools/dev/remote/` is staged as `remote-dev/`**, beside a staged executable and inside the
  APK's assets. The machine *looks for* that directory at run time, and `api.dev_remote_dir`
  defaults to it. Renaming the deployed name would make every installed machine
  look for a folder that is not there.
- **`include/km_remote.h`** belongs to `km-remote-web-ios` and is a C header other people compile
  against.

### A tracing filter names a target the compiler never checks

**A filter naming a target that does not exist is an error nowhere.** It parses, it does not warn,
and a test asserting the string still passes; `-v` simply stops printing.

So those names are derived rather than typed. A crate's own target is `env!("CARGO_CRATE_NAME")`.
The ones named from elsewhere use an exported `LOG_TARGET` from `km-remote-flows`,
`km-remote-pages`, `km-remote-core` and `km-api`. `CARGO_CRATE_NAME` answers only for whoever is
compiling, and an example is its own crate.

`km-remote-core` re-exports the pages' as `PAGES_LOG_TARGET` and the flows' as `FLOWS_LOG_TARGET`.
None of the three mobile and desktop shells depends on those crates directly, and a dependency edge is
too much to add for a string.
**The tests keep their literals on purpose.** With the name derived in the code and spelled in the
test, a rename fails loudly in one place rather than silently in none.

### What a rename or a move has to touch

The compiler covers every `use` statement, and it covers nothing below.

**The cross-file consistency obligations:**

- **The three copies of the feature string** — `.cargo/config.toml`, `tools/setup/features.sh`,
  `BUILDING.md`. `tools/platform/linux/check.sh` asserts the first two match *literally*, and
  `ci.yml` runs the aliases.
- **The fifteen `-p <package>` aliases** in `.cargo/config.toml`, plus the `-p` sites in
  `Taskfile.yml` and the staging scripts.
- **The `assets` path filter in `ci.yml`'s `changes` job.** It **fails open**: after a move of
  `tools/cmd/assets` it matches nothing, the job skips, and CI is green because nothing ran. The
  weekly run still covers it.

**The escapes out of a crate**, which are the loud ones: `include_bytes!`/`include_str!`,
`build.rs` icon paths, and `CARGO_MANIFEST_DIR` joins. All but the last fail at compile time, so
`cargo km-build` is the proof.

**Every script's `cd` to the repository root is a hard-coded count of `..`**, two, three or four
depending on the folder, across twenty-nine scripts. A wrong count lands somewhere plausible, and
the failure appears later in whatever ran next. So the top of `dist/common.sh` asserts
`dist_assert_root`, and fourteen callers reach that first after their `cd`. The six that
deliberately do not source it carry the same two lines inline. **A new script under
`tools/` must do one or the other.**

**Three more with no compiler and no test behind them:**

- `.cargo/config.toml`'s `--version-script=tools/port/libc_n.map`, reached only by the armv7 Android
  link, so only an Android build says whether it is right.
- `linux/image-tag.sh` hashes the `Dockerfile` and `apt-deps.sh` **by literal path** to name the
  build image. After a move the tag changes, and the first `check.sh` or `deb.sh` rebuilds it once.
- `port/machine/android/ffmpeg.sh` brands a block in `$CARGO_HOME/config.toml` with **its own path**.
  Stripping it by exact match orphans the last block and inserts a second `[env]` key beside it.
  Cargo refuses to read that config at all, so every build on that machine breaks, not only an
  Android build. It matches the marker's stable *prefix* instead.

**And the file lists that name a product by hand:**

- `icon/`'s files and the `include_bytes!` sites that name them: one per program, plus the machine's
  badged mark in `src/tray.rs` and `src/register.rs`.
- `tools/platform/macos/Info.*.plist`. `CFBundleExecutable` and `CFBundleIconFile` are strings Xcode
  never sees.
- The `ALL_APPS` and `ALL_TOOLS` arrays and per-tool `case` arms in `tools/dist/bin.sh` and
  `tools/dist/cmd.sh`, plus the README prose `cmd.sh` generates.
- `installer.iss`'s `Source:` and `Name:` lines, and the literal tool lists in the macOS installer
  and uninstaller.

### Do not sweep the documentation

**A rename's own `sed` must not touch the text that documents the rename.** Three `tools/` strings in
this repository are deliberately not the current path, and a sweep would make each one a lie. They
are the Android SDK's own `[sdk]/tools/proguard`, the `.pkg` payload path in `macos/installer.sh`,
and `tools/km-package-builder/src/console.rs` in `km-console`. That last sentence says where the
module *began*, and no file ever existed at the current path.


## Threading and data flow

```
SDL3 display thread --+                    +-> AtomicU64 position (tick<<8) -> display
                      +-> Command queue -->|   AtomicU8  transport state
axum/tokio (API) -----+   (rtrb SPSC)      +-> event channel -> API WebSocket
                                    |
                          control thread (queue state machine, song loading, persistence)
                                    |  Arc<Song>
                                    v
                          cpal output callback  <- the only real-time thread
                            (opened on demand, dropped when idle)
                            drain commands -> advance sequencer -> synth.render()

wallpaper loader thread -> decoded+downscaled RGBA -> display thread uploads texture

video decoder thread (one per loaded video song, km-video)
   |-> interleaved f32 at the FILE's rate -> rtrb ring -> TrackPlayer resamples in the callback
   +-> pooled YUV420 frames + pts -> bounded channel -> display uploads to an IYUV texture
```

Hard rules: no allocation, file I/O, locking, or parsing in the cpal callback. Songs are parsed on
the control thread and handed over as `Arc<Song>`. State flows out through atomics (for the
per-frame position the display needs) and a channel (for discrete events the API broadcasts). Image
decoding never happens on the render thread.

**Demo mode adds no actor.** It is a deadline on the control thread's own state and three pure
functions over it. The same 20 Hz watchdog that already advances the queue reads them. So "start a
random song after a minute of silence" is a comparison in `Machine::poll` rather than a timer
thread. A separate thread would have to take the state lock to decide whether a song is playing.
It would then race the very transition it was waiting for.

The only new work off that path is one `ORDER BY RANDOM()` per demo song. It is a full table scan,
and it runs on the poll thread, not the callback. `PUT /api/v1/demo` is synchronous for the same
reason: it moves the deadline and returns, and the song starts on the next poll.

**Reclaiming a
staged audition is the same convention's second user.** The sweep runs where the song is displaced.
A folder that would not delete leaves a deadline behind for the same watchdog to pick up. Nothing
waits on a thread of its own for the release of a file handle.

**Advancing the queue is one transaction, and it needs a lock of its own.** The paragraph above
names the hazard, deciding whether a song is playing and then racing that transition, and
`Machine::advance` is where it lands. Three threads reach it: the 20 Hz watchdog when a song
ends, and any number of API threads through `queue_add` and `transport`. Reading
`loaded.is_none()`, dropping the guard and *then* popping lets the answer change between the two.
Both pop, both parse, and the second `start` overwrites the first: one song playing, one gone,
nothing logged. Eight singers queueing at once leaves **one** of eight songs.

The state lock cannot fix it, and deliberately so. Advancing releases it across the slow middle
(archive read, MIDI parse), so that a load does not stall the display or a search. So there is a
fourth mutex, `Machine::advancing`, which guards the *operation* rather than any data. It is held
for the whole of pop-parse-start and always taken before the other three.

Callers who replace what
is on the deck, a song ending and Skip, wait their turn. Callers who merely *choose* a song use
`advance_if_idle`, or `advance_if_idle_or_over_a_demo` from `queue_add`. Both give up if the turn
is busy, because a busy turn already means somebody else is starting the next song.

**The demo test in that second one is inside the turn lock for the same reason the idle test is.**
"Is the deck free?" has two answers that mean yes. Either nothing is loaded, or a demo song is
loaded, which is the machine filling a silence rather than anybody's turn. Both stop being true the
moment the lock is released, because the watchdog advances on its own whenever a song ends.

The function returns whether it took the deck *from a demo* rather than publishing that inside. So
`queue_add` is the one place that decides a `SongEnded { yielded }` is owed.

**The stream comes and goes; the state object does not.** The audio thread creates `SharedState`
once and hands it *into* each `OutputStream::open`, because the machine holds that `Arc` for its
whole life. A reopen that made a fresh one would zero `songs_ended`. The 20 Hz watchdog compares
that against a count of its own. It would read the reset as a song having just finished, and skip
the next one.

The stream closes only at `Transport::Idle`. `Stopped` and `Paused` mean a song is loaded
*inside the player the callback owns*. Closing would drop it while the screen went on showing its
title, and the next `Play` would reach an empty player and silently do nothing. Closing joins cpal's
worker thread, so it happens on the control thread and never anywhere near the callback.


