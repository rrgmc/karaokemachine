# Plan: the library server

**What.** `km-library` is one program on one computer that holds the household's packages and
wallpaper packs. Every machine set to use it shows the same catalog, with the same song numbers,
and fetches a song's bytes when the song is queued. Installing a package once installs it
everywhere. That includes the televisions, where the only other way in is `adb push`. The decisions
are in [`library.md`](../decisions/library.md).

**PianoMachine gets the same thing**, so the parts that know nothing about karaoke go to
[songmachine-lib](https://github.com/rrgmc/songmachine-lib). Its rule is that a crate enters only
when two applications use it. Milestone 1 builds the crates there in the knowledge that
PianoMachine adopts them in milestone 8. That milestone is part of this plan, not a later wish.

## What goes where

| Piece | Home | Why there |
|---|---|---|
| Advertising and finding a service; `Known`, `choose`, the registry, the `url` TXT check | `sm-discover`, moved out of `km_api::discover` | The policy is about addresses and ids, not karaoke. The service type is a parameter |
| Opening a package from any seekable source, not only a `File` | `sm-pkg` | The container is already shared |
| Serving a file by HTTP `Range`, and a `Read + Seek` client that reads ahead and caches to disk | a new `sm-` crate in the `web` layer | Both libraries serve package files the same way |
| An optional read password and the token it issues | `sm-web-guard` | It already holds the request guards |
| Keeping a folder of files in step with a server's list, by name and checksum | a new `sm-` crate | The wallpaper packs here, and whatever PianoMachine copies |
| The catalog, its copy, search, banks, the queue-time fetch, the owner's pages | KaraokeMachine | Product logic stays in each application |
| The `km-library` program itself | `crates/machine/km-library` | Its catalog and routes are karaoke ones |

## How it is built

- **Installing leaves `Machine`.** The scan, install, bank allocation and reconcile in
  `karaokemachine/src/machine.rs` move into a crate with no SDL and no audio, which the machine and
  the library both call. The library cannot depend on the machine's crate.
- **The library serves the machine's routes where it can**: `/api/v1/discover`, the whole catalog
  surface (`/songs` with every filter, `/songs/{number}`, its lyrics, the artists, languages, tags
  and letters, `/songs/export`, `/songs/book.pdf`), and installing, listing and removing packages
  and wallpaper packs over the network: `GET /packages`, `GET /wallpapers`,
  `POST /admin/packages/upload`, `POST /admin/packages`, `POST /admin/packages/rescan`,
  `DELETE /admin/packages/{id}`, `POST /admin/wallpapers` and `DELETE /admin/wallpapers/{id}`. The handlers that serve these move out of the machine's in-process state
  and onto the shared catalog crate, so the two hosts answer with one implementation. It adds `/library/v1/packages/{id}`
  (the file, by range), `…/linked/{path}`, and `/library/v1/wallpapers`.
- **The machine's copy is a `Library` built from exported rows**, in
  `library/<library id>/catalog.sqlite`, never in its own `library.sqlite`. One function in
  `km-dirs` names every path library mode writes, and a test checks that none of them falls outside
  `library/`. Switching back to `local` then needs no rebuild.
- **`Machine` asks one function where a song's bytes are**: the local package, the cache, or the
  library. Playback code does not learn the difference.
- **The desktop shell is the remote's and the package builder's**: `tao`, `wry` and `km-tray` behind
  the `desktop` feature, with the window showing the library's own `/admin/`.

## Milestones

### 0. The decisions

- [x] [`library.md`](../decisions/library.md), indexed in the decisions README.
- [x] Amend [`A running server has an icon in the bar`](../decisions/interface.md#a-running-server-has-an-icon-in-the-bar)
      for the library's window closing to the icon.

### 1. songmachine-lib

- [ ] `sm-discover`, with `km_api::discover`'s tests moved alongside it.
- [ ] `sm-pkg` reads from a seekable source; a `File` stays the common case and costs nothing new.
- [ ] The range crate: the server half serves a byte range of a file and answers `206`, and the
      client half is a `Read + Seek + Send + Sync` source with read-ahead and a bounded disk cache.
- [ ] The read password and token in `sm-web-guard`.
- [ ] The mirror crate for a folder of files.
- [ ] Tag a release.

### 2. KaraokeMachine on the shared crates

- [x] Raise the songmachine-lib tag. `km-api` advertises and browses through `sm-discover`, and
      `km-kmpkg` opens through `sm-pkg`'s source.
- [x] Move scan, install, banks and reconcile out of `Machine` into a crate of their own:
      `km-install`, with the machine as its `Host`.

### 3. `km-library`, headless

- [x] Folders, catalog, banks and reconcile through the crate from milestone 2.
- [x] The routes above, the whole search API and the install, list and remove routes for packages
      and wallpaper packs included, checked against the machine's by one shared test of the
      catalog routes and one of the package and wallpaper routes. The admin PIN is generated and printed at start, and the read password is
      optional.
- [x] `_kmlibrary._tcp` advert with `id`, `url` and `auth`.
- [x] `--port`, `--api-bind`, `--data-dir`, as the machine takes them.

### 4. The library's window and icon

- [x] The `km-library` mark: the machine's amber with a stack of discs in the badge corner, from
      `crates/playback/km-display/examples/icon.rs`, written as `icon/km-library-32.png`,
      `-256.png`, `.ico` and `.icns`. `km_display::icon`'s test holds it byte-identical to the
      machine's outside that corner, and `icon/README.md` gains its rows.

- [x] `km-admin-pages` gains a third host: Songs, Pictures and Problems, and a Library tab with the
      name, the address, the PIN while it is the generated one, and the counts.
- [x] Windows and macOS: an icon in the bar with `Show window`, `Open in browser` and `Quit`. The
      window closes to the icon.
- [x] Linux runs headless, as it does today for the other tools.
- [x] `--autostart on|off`: the `Run` value on Windows and `SMAppService` on macOS, and the first
      start on macOS asks once. `GET` and `PUT /library/v1/admin/autostart` read and set the
      registration itself.
- [ ] The **Start when I sign in** checkbox on the Library tab, over those two routes: hidden when
      `available` is false, with `detail` beside it.

### 5. A machine on a library

- [x] `library.source` in settings.
- [ ] A card on the owner's page to choose a library from those found or by address, and to
      switch back to `local`. It takes the read password too. Until it does, the
      password goes in `library.read_password`.
- [x] Every library-mode file under `library/<library id>/`, the kept evening per mode, and a test
      that switching to a library and back leaves the local catalog, folders and banks as they
      were.
- [x] The catalog copy, following `catalog_version`.
- [ ] Fetching at queue time, the bounded cache, and refusing with `library_offline`.
- [ ] A video: its first 32 MiB at queue time, a background reader 16 MiB ahead while it plays,
      ending the song with a notice when the library stops answering, and skipping a later video
      the library cannot serve. A test plays a video from a library that goes away mid-song.
- [x] Wallpaper packs copied into the machine's own folder.
- [x] `PUT /packages/{id}/bank` refused on a machine using a library.

### 6. The tools

- [x] `km-admin` and `km-package-builder` list libraries beside machines and send to them, finding
      both by discovery (`_kmlibrary._tcp` beside `_karaokemachine._tcp`) as well as by a typed
      address.
- [x] `km-admin` opens a library as a fourth `km-admin-pages` capability set: Songs, Pictures and
      Library, installing, listing and removing packages and wallpaper packs over HTTP, and none of
      a machine's Sound, screen language, microphone, rotation or password-reset controls.
- [x] The offline remote can copy the catalog of a machine that uses a library, and nothing changes
      for it.

### 7. Distribution and the manual

- [x] `km-library` in the Windows setup, the macOS `.pkg` and the Linux `.deb` and tarball. On
      Linux it is a `.deb` of its own, `karaokemachine-library`, and it is in the portable tarball.
- [ ] A chapter in [`docs/manual/`](../manual/).
- [x] The Windows setup's **Start the song library when I sign in** task, ticked by default and
      calling `--autostart on`, with the uninstaller calling `off`. The `.deb`'s systemd unit,
      installed disabled.
- [ ] Move what this plan found into `docs/architecture/`, and delete this file.

### 8. PianoMachine

- [ ] PianoMachine's library on the same `sm-` crates, planned in its own repository.
