# Persistence

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

`km-dirs` gives the config and data directories: `settings.json`, `library.sqlite`, a
`packages/` folder and a `soundfonts/` folder. **No list of registered package paths** — what a
folder holds is what is installed. A machine on a library keeps its own files in `library/` instead,
see [A machine on a library](#a-machine-on-a-library).

**`km-dirs` is the one crate that names a per-user directory.** It asks `directories` for the
platform's answer, unless a file named `karaokemachine-portable.txt` sits beside the executable.
Then every program's files go under `data/<program>/` there, with the cache in `cache/` inside it.
Every program asks `km_dirs::for_app`, and `clippy.toml` refuses `ProjectDirs::from` anywhere else.
It reads the marker on Windows and Linux only, and it creates no directory. The rule is
[`A portable copy keeps its state beside its programs`](../decisions/distribution.md#a-portable-copy-keeps-its-state-beside-its-programs).

`auditions/` sits beside them, and it is the one folder that is **scratch rather than storage**. A
song uploaded through `debug/play-upload` is staged there so that it can play as an ordinary loose
file. Nothing in it outlives the **song** that played it. A staged audition is removed as soon as it
stops being the loaded song, because it is never catalogd and can never play again.
`Machine::reclaim_auditions` does the removal, and the two places that write `state.loaded` call it.

A folder that will not go is looked at again eight times at 250 ms. `VideoSong`/`CdgSong` hold the
reader on the machine's side, and the display thread's per-frame `Arc` outlives the displacement by
one drawn frame. Windows will not delete an open file.

Two folders exist only between staging an upload and starting it: one song playing, one still
arriving over the wire. **The peak is therefore what is playing plus one upload in flight.** The
route's gigabyte limit caps each of the two, and that is the number a television is checking. The
purge at startup and the sweep on the way in remain as backstops for a run that was killed. The
folder follows a rule, as `packages/` does, so no setting names it. The setting that exists,
`debug.enabled`, answers *whether* and not *where*.

## Three rules about the settings file

**Nothing in `settings.json` is required.** Every field has a default, and unknown keys are ignored.
A file that will not parse is moved aside as `settings.json.bad`, and the machine starts from
defaults. **A karaoke machine that refuses to boot because a JSON key is missing is a broken
appliance.** Writes go to a temp file and are renamed, so an interrupted write cannot leave a
half-parsed file.

**A *new key* needs no migration and no `settings_version` bump**, and that distinction is the
reason the field exists. `settings_version` moves when a field's *meaning* changes under a file
already on disk. That change comes with one repair step keyed on the new number. `#[serde(default)]`
fills a new key on every file ever written.

A file naming a version below the one this build writes is set aside as `settings.json.bad`, and the
machine starts from defaults. See
[`A store opens at its current version or is refused`](../decisions/foundations.md#a-store-opens-at-its-current-version-or-is-refused).
A file naming none is current, because that is what an installer writes.

**A key that is *removed* needs a migration.** This is the third rule, and the first two do not
cover it: removing a field is neither a new key nor a changed default. Removing one is
*mechanically* safe. Unknown keys are ignored, so an old file still parses and the key simply stops
being written. That silence is the trap: whatever the owner had typed there is dropped on the first
save with nothing said.

So a field being retired keeps a **private, deserialize-only** twin
(`#[serde(default, rename = "<the old key>", skip_serializing)]`). The twin stays for exactly as long
as the migration needs to read it, and the migration decides where the value goes. The twin is
private, so that "nothing reads this any more" is a compiler error rather than a grep.

And whatever the migration decides, it must not decide it by *renaming* the key. A rename would make
every existing value invisible to the very migration meant to convert it, because an unknown key is
ignored rather than refused. So the key keeps its spelling, and the migration reads it through the
twin.

**A fourth rule: a new repair step gets a new version, even when the previous one landed the same
day.** The first change stamps a machine that started between two changes sharing a number. That
machine then skips the second change for ever, and nothing shows it. A fresh install is already
current, and a test that builds its fixture at the previous version exercises the gate that does
work. Reusing a version number that has been stamped on any real install makes the gate a lie.

**One key is read twice, and by two different readers.** `logging` decides how much this run says
and where it says it. That has to be settled *before* the subscriber exists. `Settings::load`
writes, so reading `logging` through `load` would create a `settings.json` for a machine that has
never run. It would also undo the ordering in `cli::main`. So `km_logsettings::peek` parses the file
into a struct holding that one section and nothing else, never writing and never complaining.

A file that will not parse peeks as no opinion at all. `load` is a moment behind the peek, to report
the fault properly and do the rename.

**The same peek serves the package builder and `km-admin`.** Each keeps a settings file of its own
and faces the same ordering. The section and its grammar are one crate, so that three readers cannot
become three dialects. `machine_locale` is the same shape for the same reason, for `--song-book`.
**Two readers of one file is a cost worth naming.** It stays cheap because neither of them decides
anything the other does: a peek answers one question, and `load` owns the rest.

**When settings are written.** Most changes wait for shutdown. A singer nudging a mic slider should
not cause a disk write, and losing the last adjustment to a power cut costs nothing. Installing or
removing a package is different and is written **immediately**. It is a deliberate, durable action.
Losing it would mean the catalog silently shrinking on the next start, and hard-killing the process
just after an install would otherwise produce exactly that.

**On Android, the codes are parted from the settings.** `Paths::codes_dir` is `Some` there alone.
`settings/codes.rs` moves the PIN, the hashes, the session number and the machine's id into
`codes/machine.json` in `Settings::save`, and puts them back in `Settings::load`. The codes are
written first, and a failure leaves `settings.json` as it was. Codes found in `settings.json` win,
because an older version wrote them. A peek at `settings.json` therefore finds no codes there, and no
peek asks for one. The decision is
[`Android's backup leaves out the codes and what can be made again`](../decisions/distribution.md#androids-backup-leaves-out-the-codes-and-what-can-be-made-again).

## The evening a machine keeps

**`evening.json` exists only while `singers.keep_evening` is on.** `evening_store` reads and writes
it, and `Machine` decides when. The file holds a `version`, the evening's word and a
`km_queue::EveningSnapshot`. The decision is
[`The machine can keep the evening across a restart`](../decisions/api-and-network.md#the-machine-can-keep-the-evening-across-a-restart).

**The snapshot holds no time.** `Evening::snapshot` leaves out `finished_at`, and
`Evening::restore` starts each finished request's ten minutes again. So two snapshots of an
unchanged evening are equal, and the writer compares them.

**One thread writes, and it compares before it writes.** `km-evening` calls
`Machine::keep_evening_tick` once a second. The tick takes a snapshot under the state lock,
releases the lock, and writes when the snapshot differs from the last one written. About twenty
methods change an evening, and the keypad reaches one of them past the API. A comparison covers
each of them, and a method added later.

**The write waits for the disk, so it has a thread of its own.** `km_api::files::replace` syncs
the file before the rename. `poll` runs twenty times a second and must not wait for that.

**`Machine::write_evening` keeps an earlier copy.** At most once in `KEEP_PREVIOUS_EVERY`, it
renames `evening.json` to `evening.previous.json` before the write. The first write after a start
does that too, so the copy is the file that the start read. `Machine::restore_evening` reads the
file and then the copy, and takes the first that `Evening::restore` accepts.

**One lock orders the writer, the switch and the shutdown.** `Machine::evening_store` is taken
before the settings and the state. A tick that read the switch as on then cannot write the file
back after `set_keep_evening(false)` removed it.

**`State::playing_entry` is what puts the playing song back.** `advance_holding_the_turn` sets it
under the lock that pops the entry. `Loaded` holds the song's label and not its seat, so the
snapshot needs the whole entry. `Machine::evening_now` uses the entry only while `loaded` names
the same entry id.

**`restore_evening` runs after `install_startup_packages` and before the API.** The startup prune
of the catalog then finds an empty queue, as its own comment says. No phone meets an evening that
changes under it.

**`State::held_for_host` is the wait, and nothing writes it down.** `restore_evening` sets it when
the kept queue holds a song. `a_song_was_queued` starts nothing while it is set. The pop in
`advance_holding_the_turn` clears it, and so do `evening_reset` and a kept queue that somebody
empties.

**The machine holds the evening's word.** `Controller::evening_word` answers with it, and
`ApiState::evening` asks the controller before it reads its own. `ApiState::renew_evening` tells
the controller the new word. A `Controller` with no word, such as the test double, answers `None`.

**The file is the mode's.** On a library it is `library/<library id>/evening.json` and its earlier
copy beside it, through `Mode::evening_files`. A new evening removes only the mode's own pair. See
the next section.

## A machine on a library

**`library.source` is `"local"` or a library's id, one string.** `library.address` beside it is
where that library was last found. It is a new key with a local default, so it takes no
`settings_version` step. `LibrarySettings::mode` turns it into a `Mode`, and `Machine::new` reads
it **once**. The queue and the kept evening hold numbers, and a number means a different song in
each mode, so the mode is held for the run and switching is a restart. The decisions are
[`A machine takes its songs from its own folders or from one library, never both`](../decisions/library.md#a-machine-takes-its-songs-from-its-own-folders-or-from-one-library-never-both)
and [`Switching takes effect when the machine starts again`](../decisions/library.md#switching-takes-effect-when-the-machine-starts-again).

**The owner's page writes the choice, and nothing else changes in the run.**
`karaokemachine/src/library_source.rs` is `km_admin_pages::machine::SongSource` for the machine,
handed to the page by `admin::build` as `SourceCard`. `choose_now` asks the library's `/discover`
(a song library, and the id it was found under when it was found), tries a read with any token kept
for it, spends a password on `POST /library/v1/login` and writes only the token, then
`Machine::choose_library_source` writes `library.source` and `library.address` at once. A refusal
writes nothing. `sources_of` compares the running `Mode` with the settings, which is how the card
says a choice is waiting. `Machine::library_address` is the run's own, read from the settings at
the start, so the running library's copy rounds and queue-time fetches still reach it after the
owner chooses another. `set_library_address` writes `library.address` only while the settings
still name the running library, so those rounds cannot overwrite the address of the next choice. The page's list is a three-second browse of `_kmlibrary._tcp`,
which `KM_NO_MDNS` declines; the page then says the machine does not look and offers the address
box.

**`km_dirs::library_files` names every file library mode writes**, all below
`<data>/library/<library id>/`:

| File | What it holds |
|---|---|
| `catalog.sqlite` | the copy of the library's catalog, opened in place of `library.sqlite` |
| `catalog.incoming.sqlite` | a new copy being gathered, removed once it has replaced `catalog.sqlite` |
| `cache/` | song bytes fetched when a song is queued |
| `wallpapers/` | the copy of the library's wallpaper packs, which takes the owner's folder's place |
| `token` | the read token the library issued, when it has a read password |
| `evening.json`, `evening.previous.json` | the evening kept on this library |

**The id comes from the network**, in the library's advert, so `library_files` takes only ASCII
letters, digits, `-` and `_`, up to 64 bytes, and answers `None` for anything else. A
`library.source` it refuses leaves the machine on its own songs, with an error in the log.
`every_library_mode_file_is_below_the_library_folder` and
`an_id_that_is_not_one_folder_name_has_no_files` in `km-dirs` hold both halves.

**On a library the machine writes nothing of local mode's.** `Machine::new` opens the copy instead
of `library.sqlite` and makes the shared folders only, through `Paths::create_shared`, so no
`packages/` or `wallpapers/` folder appears. `rescan_now` reads no folder. Everything that would
install, remove or move asks `Machine::refuse_on_a_library` first. The catalog routes reach it
through `km_install::CatalogHost::refuse`, which `HostCatalog` asks before `install`,
`install_copied`, `uninstall`, `delete_problem_file`, `rescan` and `set_package_bank`. The trait's
default refuses nothing, so `km-library` is unaffected. Package and wallpaper uploads, removing a
wallpaper and a drop on the window ask the machine directly, and a `.kmpkg` handed over by the
operating system is refused by `handed::take` from the settings, before there is a machine. Moving a
bank is refused with the code `library_owns_banks`, and the rest with prose, because only the owner
reaches them. A SoundFont upload is not refused: banks stay on each machine.

**`switching_to_a_library_and_back_leaves_the_local_catalog_folders_and_banks_as_they_were`** runs
a local evening, a start on a library and a start back. It compares every file outside `library/`
byte for byte, with `settings.json` compared by its banks.

### The copies, and how they are kept

**One thread, `library-copy`, runs a round every 30 seconds** (`karaokemachine/src/library_copy.rs`).
`run` starts it through `Machine::start_following_library`, beside the update check, so no test
that builds a machine reaches the network. Its first round runs at once. A round finds the library
and, reading with the token the owner's page kept if there is one, brings the catalog and the
wallpaper packs into step.

**The catalog copy follows `catalog_version`.** `GET /api/v1/discover` is public and carries the
library's id and version. When the pair matches what `catalog.sqlite` records as `copy_of` and
`catalog_version` in its `meta` table, the round copies nothing. Otherwise it lists
`GET /api/v1/packages` for the banks, then pages `GET /library/v1/catalog` through `export_after`
into `catalog.incoming.sqlite`. That route is the export with every column a machine plays from:
the file, the encoding, the fixes, the melody channel, hidden words and loudness, which `SongDto`
leaves out. Every page carries `x-km-catalog-version`. A page at another version means the catalog
moved part-way, and the gathering is thrown away and tried again, up to three times.
`Library::replace_with_copy` then attaches the gathered file and replaces every package, song and
tag in one transaction, under the installer's lock. A search sees the old copy or the new one. The
copy takes the library's version as its own, so the display's counts and an offline remote
mirroring this machine follow it with nothing more.

**Replaced whole, never merged**, for the reason the offline remote's mirror gives: the export says
what the library has, not what it gained. A package's path is empty in the copy, because the
library's file is not on this machine. Where a song's bytes come from is the queue-time fetch's
question.

**The wallpaper copy follows the library's manifest.** `sm_mirror::Mirror::sync` brings
`library/<id>/wallpapers/` into step with `/library/v1/wallpapers/manifest.json`, by name and
checksum. The round fetches the manifest and syncs only when it differs from the last one that
synced, so the copy's files are hashed once a run and then only on a change. `Paths::wallpapers_dir`
answers the copy on a library, through `Paths::library_wallpapers`, which `Machine::new` fills from
the mode. So the display, the Pictures page and `--show-paths` read the copy, and an empty copy falls
through to the shipped set by the rule that already governs the owner's folder. A changed copy sets
the display's `wallpaper_dir_stale`.

**Absence is not evidence.** A library that does not answer, answers under another id, or fails
part-way leaves both copies as they were. `sm_mirror` already promises that for the folder, and the
catalog's gathering file is only swapped in whole. A problem is logged once until it changes.

**The library is found by its id.** `library.address` is tried first. When it does not answer with
the id `library.source` names, `_kmlibrary._tcp` is browsed for three seconds for that id, which
`KM_NO_MDNS` declines. A library found elsewhere is followed and `library.address` rewritten. A
different library at the old address is never adopted.

**The read token is `library/<id>/token`, written by the owner's page and read by the round and by
song reads.**
[`The owner gives a machine a library's read password on its owner's page`](../decisions/library.md#the-owner-gives-a-machine-a-librarys-read-password-on-its-owners-page):
the card signs in when the library is chosen, so the round never holds a password. Requests carry
`Authorization: Bearer <token>`, the wallpaper sync included. Without a token a protected library
answers 401, the copies stay as they are, and the round logs once that the library needs its
password on the owner's page. `library.read_password`, the settings key that held the password
until the card existed, is gone; no release ever read it.

### A song's bytes

**`Machine::song_source` is the one question**, answered from `karaokemachine/src/library_songs.rs`:
the local package, or the library's read through the cache. A library's package is opened with
`km_kmpkg::Package::open_source` over a `PackageSource` that reads `/library/v1/packages/{id}`, and a
linked package's files from `…/linked/{path}`, by HTTP range. The reader for manifests, graphics,
timelines and media windows is therefore the local one, and playback does not learn the difference.
One `sm_range::RemoteFile` per file is shared by every reader of it, because the package opens its
file again for every read and each open would otherwise be a request.

**The cache is `sm-range`'s, in `cache/`**: blocks of the library's files, keyed by URL, ETag and
length, evicted least recently used first. `library.cache_mib` bounds it, 4096 when absent.
`Package::song_parts` lists the byte ranges a song needs, its file and its `.cdg` or timeline, and
a song is cached when every block of them is.

**Queueing fetches, through `Controller::prepare_song`.** A MIDI file, a `.cdg`, a timeline and an
MP3+G song's audio are fetched whole, a video's first 32 MiB. A song wholly cached needs nothing
more. Any other needs an answer from the library now: when the fetch asked it for nothing new, one
block of the song not yet cached is fetched as the proof. A library that does not answer is
`library_offline`. One that answers and cannot serve the song, a package gone or replaced, is
refused in prose and the open package forgotten, so the next ask opens it again. The fetch uses
`RemoteFile`s of its own, so a video playing from the same package never waits behind it. A catalog
copy replaced by the round forgets every open package.

**The keypad never waits on the fetch.** The display thread draws the screen, and a video's opening
takes seconds. `Machine::queue_keyed` queues a local song at once, and on a library hands the fetch
and the queueing to a `keypad-fetch` thread. The keypad clears, the screen says "Fetching song …
from the song library" while `Machine::keypad_fetching` names the number, and a refusal comes back
through `Machine::take_keypad_refusal` to show where the number was typed, as a phone shows its own.

**The lyrics route reads the same package.** `CatalogHost::song_package` defaults to the installer's
file, and a machine on a library answers with `song_source`, so `GET /songs/{n}/lyrics` reads a
MIDI file or a timeline through the cache. A song not cached while the library does not answer is
`library_offline` there too.

**As its turn comes, the song is readied again**, so a video further down the queue that the library
cannot serve is skipped rather than playing only its opening. A song skipped there, or ended by a
reader whose lead ran out, sets one flag. The display drains it with `Machine::take_library_notice`
into "The song library is not responding". A song opened for demo mode sets nothing: demo mode
tries another song.

**A library video plays through a `LeadReader`.** It wraps the package's media window, and before
each read, at most to the end of a cache block, waits until that block is cached. A thread,
`library-read-ahead`, holds its own `RemoteFile` of the package and fetches the first block not
cached in the 16 MiB ahead of where the reader last read. It rests while it is that far ahead, and
retries every half second while a fetch fails. The decoder therefore never waits on the network. A
read that finds the block missing while the last fetch failed ends the file there: ffmpeg sees an end
of file, the track finishes as at its last frame, and the queue moves on. The thread stops when the
song goes, through a guard `VideoSong` drops before it joins the decoder. A video played to its end
has had every block fetched, so it is wholly cached until the bound evicts it.

**Song reads carry the read token too**, through `sm_range::Options::headers`, which a client
fixes when it is built. So `LibrarySongs` reads `library/<id>/token` again before each package
lookup and, when it changed, forgets every open package and builds a new client over the same
`cache/`. Every cached block survives, and a password the owner's page gives while the machine runs
counts from the next song. A video playing through the old client keeps it until the song ends; the
overlap can only fetch a block twice or count one twice against the bound. A 401 on a song read is
refused in prose, saying the read password is missing or no longer accepted, and the package
forgotten.

## One machine per data directory

**`machine.lock` in the data directory, held open for the life of the run.** `Claim::take` is the
first thing `run` does, before anything reads or writes the directory. So a second machine over one
machine's state is stopped while it has still done nothing. It is not left to open the catalog and
start answering for a queue the first one owns.

**The conflict is the directory and not the port.** `The machine holds its port, rather than
claiming it once` makes a failed bind a state the machine is built to sit in and recover from. A
television switched off at the wall is one such state, and a DHCP lease that arrived late is another.
So a bind failure cannot mean *something else is running*. That reading would contradict the
decision, which exists because a machine which gave up is one nobody notices. What genuinely cannot
be shared is one settings file written whole, one packages folder and one catalog.

**One per directory is a better rule than one at a time.** Two machines with two `--data-dir`s on
two ports are two machines and they work, which is exactly what the development port table assumes.

**Nothing has to be cleaned up.** The operating system releases the lock when the file closes, on
exit *or* on a crash. So there is no stale claim to reason about: a machine that was killed leaves a
file behind and no claim on it. `std::fs::File::try_lock` does the locking, so this costs no
dependency and no `unsafe`. It uses `try_lock` and never `lock`, because waiting would make a second
machine hang with nothing said, when the answer is a different directory.

## The packages folder

`<data_dir>/packages` is created empty on purpose. **The asset directory deliberately is not**,
because an empty one there disguises "nothing installed". This folder is the place an owner is
*meant* to find.

**The scan, the install, bank allocation and the reconcile live in `km-install`, not in
`Machine`.** The library server installs the same way for every machine in the house, and it
cannot link SDL or the audio engine. `km_install::Installer` holds the catalog, the open archives
and the refused packages. What is the machine's reaches it through `km_install::Host`: the bank
record in `settings.json`, `debug.packages` and the folders, the linked-packages gate, the queue
that makes pruning wait, and `not_mine_to_delete`. No `Host` method is called while one of the
installer's locks is held, so the machine's "one lock at a time" rule still holds.

**The catalog the routes answer from is `km_install::HostCatalog`, for both hosts.** It is the one
`km_api::Catalog` implementation, over any `CatalogHost` (a `Host` that holds an `Installer` and
names its write folder). The machine serves `machine.catalog()`, and `km-library` serves the same
type over its `LibraryHost`, so a search, a lyric or a package install answers from one piece of code
on either. The copy policy an upload goes through (`km_install::adopt`) moved with it.

**`packages_to_install` sorts by file name, and that sort now carries the whole stability guarantee
on its own.** Order decides which of two packages wanting one bank keeps it and which takes the
next. An unsorted scan would therefore give the same folder different numbers on two starts. A
printed book would then go stale for no reason anybody could see. Nothing else holds it up. Paths go
through `tidy`, because the spelling the catalog stored need not match the one a directory walk
produces.

**A package there that will not open is logged, skipped and reported above the title.** That is a
fault to fix, and it should keep saying so at every pass until somebody does.

**Deduplication moved out of the scan and became a question about ids.** `km_install::startup_plan`
is the deciding half now. It takes the candidates, `debug.packages` first and then each scanned
folder. It drops any candidate whose **package id** it has already offered this pass.

It works by id rather than by path, because the same package can be present twice under two names.
It can sit in two folders, or be one of the `-2` copies the drop route mints. `Library::install`
replaces by id, so installing it twice is *correct*. It merely re-indexes every song in it for
nothing, at every start, without saying so. Paths are deduplicated first as well, because it is free
and it catches one file named twice.

**What it keeps is the first by name, which is why the file's name is the manifest's to choose.** The
plan walks the sorted candidates in order. So a folder holding two files of one package serves
whichever sorts first, which is as likely as not the older build.

`dropped::place` names an incoming package `PackageMeta::file_stem`. It also sweeps any other file of the same id out of the write
folder. So the pair only arises from a file somebody copied in by hand. See
`What an installed package file is called` in `docs/decisions/packaging.md`.

### Settings name folders, and uninstall deletes the file

**`settings.package_dirs` is the only way to say where packages are.** Naming individual *files* is
what makes such a list fragile: each entry is a standing obligation. A file renamed or moved inside
its own folder therefore becomes a failure the owner has to clear by hand. A folder is stable, and a
package taken out of one simply stops being installed. `debug.packages` is what remains for naming a
single file, and it sits behind `debug.` precisely because that fragility is what it is for.

**Uninstall deletes the file, and there is no ignore list.** An ignore list exists only because a
folder scanned at every start would otherwise put back what the owner had just removed. A file that
has been deleted cannot come back.

**An API call that destroys the owner's only copy of a package is sharp**, and the design answers
that rather than dismissing it. `packages.uninstall` ships **admin**. The deletion is logged at
`warn`, because it is the only account anywhere of a destroyed file. A package reached through
`debug.packages` is refused outright, because a file the owner keeps somewhere of their own is not
the machine's to remove.

### The folder linked packages play from

**`settings.linked_packages` holds a switch and one folder**: `enabled`, which starts false, and
`dir`, which starts unset. `LinkedPackagesSettings::folder` is the one gate. It answers the folder,
or which of three reasons refuses a linked package. They are off, no folder is set, or the folder is
not there.

**Three callers ask it, and none keeps the answer.** The installer asks, through `Host::admit`,
before it reserves a bank. `dropped::adopt` asks before it copies a handed-in file.
`Installer::open_package` asks at every load, through `Host::linked_folder`, for a cached package
too, and then attaches the folder with `Package::with_linked_dir`. The cache keeps a linked package
only for the folder it was given, so a changed `dir` holds for the next song.

**Nothing is deleted from that folder.** It is not among the folders `Paths::is_mine_to_delete`
names, and `km_kmpkg::linked::open` returns an open file and no path.

## Which settings reach the API

`km_api`'s settings are **the knobs that belong to a performance** and that a phone in somebody's hand
should be able to turn. How long the box keeps its sound card is set once, when the machine is
installed. So it is a settings key and not an API field.

**`audio.output_device` is the exception, and the exception is instructive.** It is installation
configuration by exactly the same test, and it *is* on the API. The reason is that it fails a
different test. An operator has to be able to **discover** the identifiers before they can name one.
On an appliance there is no screen to discover them on.

So it gets **routes of its own** rather than a field in the settings DTO. That keeps the rule
intact: the settings route still carries only performance knobs, and nothing about the output device
rides the 250 ms state broadcast. `--list-audio-devices` covers the case where the API is not
reachable yet at all.

**The output's own level rides beside it, on those routes and not in the DTO.** The reason is the
same, with one more: the level is not the machine's to store at all. The operating system already
remembers an endpoint's level. So a copy in `settings.json` would overwrite, at every start, whatever
had been set from anywhere else. The machine reads it when asked and writes it when told, and keeps
nothing.

**The debugging switch is the second such exception, and it followed the pattern rather than
inventing one.** It is installation configuration again, and it is on the API again. The reason is
recognizably similar: the machines where it is most wanted are the ones with no way to edit a file.
It gets a route of its own, `PUT /api/v1/admin/debug`, and not a `SettingsPatchDto` field. So the
rule above is still intact and still says the same thing.

It *does* have a `GET` twin, `GET /api/v1/debug`, and `/discover` carries the same bit as
`debug_enabled`. A client has to ask before it sends a gigabyte, and asking is exactly the half a
switch needs. The counterpart of `--list-audio-devices` does not exist here: there is no CLI flag for
uploads. The two platforms the switch was added for, Android and the appliance, are the two with no
command line to type it on.

**`demo.enabled` is the third, and it is the first one where the split is in the request rather than
between two routes.** `demo` is a settings section with `enabled`, `delay_secs` and
`min_suitability`. Two of the three reach the API. Each goes through a route of its own and neither
through `SettingsPatchDto`, exactly as the two above; `delay_secs` is the sixth entry below. The
difference is that the same route can write the setting or not. `{"enabled": true}` moves a run-only
flag on the machine and leaves the file alone, and `persist: true` writes it as well.

So the machine holds **two** values: `State::demo_enabled` for the run and `settings.demo.enabled`
for the next start. `GET /api/v1/demo` reports both, as `enabled` and `stored`. Collapsing them would
make the un-persisted switch indistinguishable from the persisted one to every client.

A persisted change is written immediately rather than at shutdown. It joins the package install in
the paragraph above, for a recognizably similar reason. It is a deliberate, durable act, and losing
it to a power cut means the machine quietly doing something other than what it was told.

**`machine.name` is the fourth, and it is the plainest.** It is installation configuration on the
API, at `PUT /api/v1/admin/machine/name` rather than in a `SettingsPatchDto` field. The rule holds for
the fourth time without needing a new argument. It has no `GET` twin, for the debugging switch's
reason: `/discover` has carried the name since long before anything could set it.

It *does* have a CLI flag where uploads has none, because the two desktops where a `.kmpkg` is built
and named have a command line. `--set-name` is what a person reaches for before the machine has a
password of their own. The generated PIN is on the screen, but a command line is quicker for
somebody already at one. It is persisted immediately, joining the package install, the session-epoch
write and a persisted demo switch above.

**And it is the first of the four with a live counterpart that has to be told.** The name is
published on the network as well as answered over HTTP. So `ApiState` holds the running value, and
the mDNS advertiser compares it every five seconds. Writing only the file would have renamed the
machine everywhere except the place a phone looks.

**`machine.locale` is the fifth, and it is the same shape with the opposite live story.** It is
installation configuration, persisted immediately, with `POST /admin/machine/locale` on the page and
`PUT /api/v1/admin/machine/locale` on the API. But nothing has to be told, because the display reads
`Machine::locale()` per frame rather than holding a copy. That costs a lock and a `Copy` enum sixty
times a second. It deliberately avoids `settings()`, which clones everything the machine remembers.
The picker therefore takes effect on the next frame rather than the next start.

It needs no migration: every field is optional and the default is English, so an existing file reads
as it always did. A tag with no catalog falls back to English rather than refusing to start. An
appliance under a television that will not come up is the worse failure by a distance.

**`demo.delay_secs` is the sixth, and it is where the *nothing to discover* test stops being the whole
of the question.** One argument keeps it off the API: a plain number that a settings file states
perfectly well has nothing to enumerate the way `audio.output_device` does. That is true, and beside
the point on a television box. The machines where the delay is most wanted are the ones with no way
to edit a file. That same fact put uploads and the demo switch on routes. So it gets
`PUT /api/v1/admin/demo/delay`, a route of its own.

It is not a field on `PUT /api/v1/admin/demo`, because that route's body is *for tonight or for
good*. A delay has no run-only half: it is **always** written down, immediately, joining the four
above. The route refuses a value above `km_api::machine::MAX_DEMO_DELAY_SECS`, an hour, with a 400.
That bounds the route and not the file.

**And it is the first with a live counterpart inside the machine itself.** `demo_resume_at` is
already armed as *last deliberate act + delay*. So a write here shifts it by the difference rather
than re-arming it from now; `karaokemachine::machine::demo_deadline_moved` does that. Writing only the
settings would leave a machine obeying the old delay until the next time somebody touched it. On an
idle box, that is never.

**`playback.end_on_silence` is the seventh, for the delay's reason.** It is one boolean a file
states perfectly well, and the machine that wants it changed has no way to edit a file. It gets
`PUT /api/v1/admin/playback/end-on-silence`, and it is written down at once. Its live counterpart is
in the player: `Machine::set_end_on_silence` sends `Command::SetEndOnSilence`, so the song that is
playing obeys the new value.

**`playback.adjust_recordings` is the eighth, and it has no live counterpart.** It says whether a
recorded song changes key and tempo. It gets `PUT /api/v1/admin/playback/adjust-recordings` and is
written down at once. `Machine::start` reads it when a song loads, so the song that is playing keeps
the stretcher it has or lacks. Its default is `true` on a desktop and `false` on Android and iOS,
through `cfg!`, as `display.number_pad` is.

**`singers.keep_evening` is the ninth, and its counterpart is a file.** It says whether the
evening outlives the process. It gets `PUT /api/v1/admin/evening/keep` and is written down at once.
`Machine::set_keep_evening` writes `evening.json` when the switch goes on, and removes it and its
earlier copy when the switch goes off.

**`linked_packages.enabled` is the tenth, and its counterpart is the catalog.** It gets
`PUT /api/v1/admin/linked-packages` and is written down at once. `Machine::set_linked_packages`
then runs the scan, so a linked package in a scanned folder is installed or dropped by the same
request. **`linked_packages.dir` has its own admin route**,
`PUT /api/v1/admin/linked-packages/folder`. `Machine::set_linked_packages_folder` writes it at once
and runs the same scan.

**`display.window_menu` is the eleventh, and the window reads it when the mouse moves.** It says
whether a Windows or macOS window shows its Menu button. It gets
`PUT /api/v1/admin/display/window-menu` and is written down at once. Its default is `true`, so a
file without the key takes no version step.

**`updates.check` is the twelfth, and its counterpart is `update-check.json`.** It says whether the
machine checks once a day for a newer release. It gets `PUT /api/v1/admin/updates/automatic` and
is written down at once. Its default is `true`, so a file without the key takes no version step.
When the last check ran, which version was skipped and what was found are bookkeeping rather than
settings, so a daily check does not rewrite `settings.json`. They live in `update-check.json` in the
data folder, which `km-updates` writes through a `.part` file. **The installed remote keeps its
switch in that file too**, because the remote's preferences are cookies, one set per browser.

**`settings_version` 7 has two steps.** `Settings::step_up` reads a stored `api.room_access` of
`queue` as `request` below 6, and then a `request` as `control` below 7. So a version 5 `queue`
ends at `control`. `load` writes the file back. A file below `OLDEST_SETTINGS_VERSION` is set
aside. A file with no version is a new file and takes no step, so a hand-written `request` stays
`request`.

**`singers` is a section of three keys, and one route writes all three.** `singers.name_required`
and `singers.max_per_device` are what the owner asks of a singer who registers.
`singers.max_waiting` caps one singer's waiting requests, and it starts at 10. A file that names
none asks for no name and sets no cap on a device.

**`PUT /api/v1/admin/singers/rules` takes the three and writes them at once.** No key has a
run-only half, as with `announcement`. `Machine::seat_register` and `Machine::request_add` read the
section at each call, so nothing running has to be told. `SingerRules::refusal` bounds the route at
`MAX_SINGER_CAP`, and it does not bound the file.

**`announcement` is a section of two keys, and one route writes both.** `announcement.enabled` and
`announcement.length_secs` say whether a card names each queued song and for how many seconds.
`PUT /api/v1/admin/announcement` takes the pair and writes it at once. Neither key has a run-only
half, so the route has no `persist` and the machine holds no second value beside the file's.

**Nothing running has to be told.** `Machine::start` reads the section when a song starts, so a new
length applies from the next song. Switching the announcement off also ends a card that is up. The
route refuses zero and anything above `km_api::machine::MAX_ANNOUNCEMENT_SECS`, thirty seconds, with
a 400. That bounds the route and not the file, where zero means no card. It needs no migration: both
keys are optional, and a file without the section reads as on at five seconds.

`min_suitability` is the one key of the three off the API, for a reason of its own. It is the demo
setting a person cannot judge from the room. A delay is a length somebody feels. A floor of 5 against
6 is a claim about what the packager measured about a file. Choosing it wants the catalog in
front of you.

## A notice that ended in a bare colon

Three places take the *file's name* out of a package problem and deliberately refuse to show its path,
and each says so in a comment. All three then printed a reason with the whole path in it,
**twice**. The error type names the file in every variant it has, and the installer wrapped a second
`could not open {path}:` around that.

**On an appliance the redundancy compounded into an *empty* error rather than a verbose one.** The
notice gets two lines above the title. The wrapper breaks only on whitespace, so a Windows path is
one unbreakable word. The cut was silent: line one held the prefix, and line two the first copy of
the path. The line carrying the actual reason was thrown away with nothing to mark it. What reached
the television read as a machine that will not say what is wrong.

Both wrappers are gone and the cut is now marked with an ellipsis — **that silence is what hid the
evidence**. Stripping the prefix rather than rendering the error a second way is the one judgment
call. Both strings come from the same path inside one call, so the prefix being removed is one this
code put there. A path-free set of error strings plus an accessor would instead ripple into
`km-pack`, whose CLI output genuinely wants the file named.
