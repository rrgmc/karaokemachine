<h1>
  <img src="icon/icon-64.png" width="48" align="absmiddle"
       alt="The KaraokeMachine icon: the letters KM on a near-black plate, over angular bands of
color, with the M in amber">
  KaraokeMachine
</h1>

A karaoke player that works like a commercial home karaoke machine: you pick a song by number, it
plays, and the lyrics are highlighted in time with the music. It runs full-screen on a television,
and any phone on the same network can be used as a remote. From a phone you can search the song list
and request a song, and with a code you can also change the key or skip a song.

It plays five kinds of song:

- a **MIDI file with embedded karaoke lyrics**;
- a **video file**;
- an **MP3+G pair**: an MP3 file with a `.cdg` file of the same name beside it;
- an **UltraStar song**: the `.txt` file that UltraStar singing games use for timed lyrics, and the
  MP3 file it names;
- an **LRC song**: an `.lrc` file of timed lyrics, and the MP3 file with the same name.

An MP3 file on its own cannot be played, because it has no lyrics.

It runs on Windows, macOS and Linux, on Android and Meta Quest, on iPhone and iPad, and on Samsung
televisions with Tizen 10. It also runs, unofficially, on LG televisions with webOS 5. Screenshots
and downloads are on the website,
**[rrgmc.github.io/karaokemachine](https://rrgmc.github.io/karaokemachine/)**.

## What it looks like

![The playing screen on a television: the song's number, title and artist across the top with key and
melody badges and a disc in the corner counting the songs waiting, the line being sung in large
letters with the current syllable half-filled in amber, the line that follows it below in gray, and a
progress bar along the bottom](docs/images/screen-playing.png)

<table>
<tr>
<td width="50%"><img src="docs/images/screen-idle-connect.png" alt="The idle screen: a partly typed
song number in blue, a disc in the corner counting the songs waiting, and a panel giving the
machine's address on the network beside a QR code"></td>
<td width="50%"><img src="docs/images/screen-queue.png" alt="The queue overlay drawn over a dimmed
playing screen, listing four waiting songs by place and title with the singer who asked for each in
blue at the right"></td>
</tr>
<tr>
<td><sub><b>Idle.</b> Type a song number, or scan the QR code with a phone.</sub></td>
<td><sub><b>The queue.</b> The songs waiting to play, and who requested each one.</sub></td>
</tr>
</table>

<img src="docs/images/screen-singing.webp" alt="Two lines of the carol Angels From the Realms of
Glory sung on the playing screen: each syllable fills in amber as it is sung, the next line waits
below in gray, and when the first line ends the one after the next takes its row">

<sub><b>Singing.</b> Each syllable is highlighted in time with the music, and the next line is shown
in advance.</sub>

<table>
<tr>
<td width="25%"><img src="docs/images/remote-browse.png" alt="The singer's remote on a phone: mode
buttons for songs, artists and a printed book, a search box, a language filter, and a list of songs
with artist, duration and number, each with a button to look it up on YouTube and a button to add it
to the queue"></td>
<td width="25%"><img src="docs/images/remote-now.png" alt="The remote's now-playing page: the song,
the singer it was queued for, a progress bar, and steppers for key and tempo, a music volume slider
and a guide-melody toggle"></td>
<td width="25%"><img src="docs/images/remote-queue.png" alt="The remote's queue page: the song playing across the top, then six queued songs by position, title, artist and the singer who asked for each, in that singer's colour, with about how long until each starts"></td>
<td width="25%"><img src="docs/images/remote-offline.png" alt="The offline remote showing its song
list, with a favorites mode, an A to Z picker, and a star beside each song for filing it as a
favorite"></td>
</tr>
<tr>
<td><sub><b>Search for a song and request it</b> from any phone, with no app to install.</sub></td>
<td><sub><b>Now playing.</b> Change the key, tempo, guide melody and music volume.</sub></td>
<td><sub><b>Who sings next</b>, and roughly when. Each singer has their own colour.</sub></td>
<td><sub><b>The offline remote</b> adds favorites and an A–Z picker, and works while the machine
is switched off. This is the one on Windows and Linux.</sub></td>
</tr>
</table>

<img src="docs/images/remote-mac.png" alt="KM Remote on a Mac: a sidebar with songs,
artists, favorites, now, queue and setup, the song list with a star and a button to add each song to
the queue, and a bar along the bottom with the song that is playing">

<sub><b>The offline remote on a Mac.</b> On a phone it has the same lists, with tabs along the
bottom.</sub>

<img src="docs/images/headset-room.webp" alt="The machine inside a Meta Quest: the playing screen
hanging on a bare wall with the room still visible around it, and beside it a second panel showing
the queue of six waiting songs with the singer who asked for each">

<sub><b>In a Meta Quest headset</b>, the screen appears on your wall with the queue beside it.</sub>

## Features

**Songs**

- **Five kinds of song**: MIDI and KAR, video, MP3+G, UltraStar and LRC. See
  [Song files and their formats](https://rrgmc.github.io/karaokemachine/docs/formats.html).
- **Songs are installed as packages** (`.kmpkg`). Double-click a package or drag it onto the window
  to install it, with no restart needed. See
  [Adding songs](https://rrgmc.github.io/karaokemachine/docs/songs.html).
- **Song numbers never conflict.** Each package has its own range of a thousand numbers, the same on
  every machine, so a printed song list stays correct wherever the package is installed.
- **Each song has a language, and each file has a 0–10 suitability rating**, with a breakdown.
- **A printable song book** of every installed song, as a PDF. See
  [The song book](https://rrgmc.github.io/karaokemachine/docs/song-book.html).

**Playing**

- **Lyrics are highlighted in time**, syllable by syllable, using the sequencer's own clock.
- **Change the key and tempo** of each song, and turn the **guide melody** on or off.
- **A lyric timing offset** that you can adjust during a song, to make up for a television's picture
  delay.
- **A queue** with singer names, which can be shown on top of the song that is playing.
- **A full-screen announcement before each queued song**, showing the title and the singer.
- **Wallpapers** that change with a crossfade, and a **demo mode** that plays songs automatically.
- **Every function works from the keyboard** and from a television remote. See
  [The keyboard](https://rrgmc.github.io/karaokemachine/docs/keyboard.html).
- **A video stream for a television in another room**, which a web browser or a playlist player can
  open. See
  [Watching in another room](https://rrgmc.github.io/karaokemachine/docs/streaming.html).
- **A Debian computer can run as a dedicated karaoke appliance**: the machine starts when the
  computer is switched on and draws directly to the screen, with no desktop installed. See
  [Running it as an appliance on Debian](https://rrgmc.github.io/karaokemachine/docs/appliance.html).
- **Every Linux download is also available for the Raspberry Pi**, on Raspberry Pi OS based on
  Debian 13. They are built for arm64 but have not been tested on a Raspberry Pi.

**Remotes and setup**

- **Any phone on the network can be a remote**, with no app to install.
- **An offline remote app**, KM Remote, keeps your favorites and a copy of the song list, and works
  while the machine is switched off. It is a native app on Android, iPhone, iPad and Mac, and also runs
  on Windows and Linux. See [The remotes](https://rrgmc.github.io/karaokemachine/docs/remotes.html).
- **Songs play in the order they were requested, or singers take turns.** Guests request songs from
  their phones. When singers take turns, which suits a venue, the queue holds one song for each
  singer at a time.
- **A host can run a public karaoke night** at a bar or a hall from a tablet, with no other software
  needed. See
  [Running a public night](https://rrgmc.github.io/karaokemachine/docs/venue.html).
- **Four access levels for guests**: watch only, request songs, add songs without a singer, and
  skip. One admin password protects every setting that changes the machine.
- **Set it up from a web browser**: songs, pictures, sound banks, and a list of problems to fix. See
  [Setting it up from a browser](https://rrgmc.github.io/karaokemachine/docs/setup.html).
- **An HTTP API with a WebSocket event stream**, and discovery on the local network over mDNS. See
  [The HTTP API and the network](https://rrgmc.github.io/karaokemachine/docs/api.html).

**Tools**

- **Packaging tools** that sort through a folder of song files, build packages from them and check
  the result. See
  [Building song packages](https://rrgmc.github.io/karaokemachine/docs/packaging.html).
- **A lyric sync editor** that adds lyrics to a MIDI file as you tap along. See
  [Adding lyrics to a MIDI file](https://rrgmc.github.io/karaokemachine/docs/lyric-sync.html).
- **KaraokeMachine Admin** finds background photos that keep the lyrics readable, and downloads
  General MIDI instrument banks.

[What it does](https://rrgmc.github.io/karaokemachine/docs/what-it-does.html) has the full feature
list, and the features that are deliberately left out.

## Installing

**The downloads are on the [release page](https://github.com/rrgmc/karaokemachine/releases/latest)**, one
file per platform. The manual's [Installing](https://rrgmc.github.io/karaokemachine/docs/installing.html)
chapter explains each file. To build from source, see [`BUILDING.md`](BUILDING.md).

**Windows shows *"Windows protected your PC"* when you open a setup program**, because the Windows
downloads are not signed. Click **More info**, then **Run anyway**.

## Getting started

1. Install KaraokeMachine and start it.
2. Double-click a `.kmpkg` package, or drag it onto the machine's window. The release page has a
   package of sixteen Christmas carols you can start with.
3. Type a song number and press `Enter`.

The idle screen shows the machine's address and a QR code. Scan the code with a phone to search the
songs and add one to the queue.

## The manual

**The manual is at
[rrgmc.github.io/karaokemachine/docs](https://rrgmc.github.io/karaokemachine/docs/).** Its source is
[`docs/manual/`](docs/manual/).

| Part | What it covers |
|---|---|
| [Getting started](https://rrgmc.github.io/karaokemachine/docs/pictures.html) | What it looks like and what it does. Installing on each platform, the Debian appliance, signing for an iPhone, and removing it. |
| [Using it](https://rrgmc.github.io/karaokemachine/docs/keyboard.html) | The keyboard, adding songs, the remotes, running a public night, watching it in another room, setting it up from a browser, and the song book. |
| [For a technical reader](https://rrgmc.github.io/karaokemachine/docs/command-line.html) | The command line, the song file formats, the HTTP API, the tools that make a package, and the lyric sync editor. |

## Documentation

| File | What it is |
|---|---|
| [`docs/manual/`](docs/manual/) | **Installing and using it.** The manual, a chapter per file. |
| [`CHANGELOG.md`](CHANGELOG.md) | **What changed.** What each release added, changed and fixed. |
| [`BUILDING.md`](BUILDING.md) | **Building it.** Prerequisites, the cargo aliases and the Taskfile, video, the release scripts and CI. |
| [`RELEASE.md`](RELEASE.md) | **Cutting a release.** The order the steps go in. |
| [`DEPLOYING.md`](DEPLOYING.md) | **Getting it onto a device.** Android and iOS, and a Linux computer over SSH. |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | **Working on it.** What to run before a pull request, the conventions, and the invariants. |
| [`SECURITY.md`](SECURITY.md) | **Reporting a vulnerability.** Privately, through GitHub, and what counts as one. |
| [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) | **How people treat each other here.** The Contributor Covenant. |
| [`docs/decisions/`](docs/decisions/) | **Design decisions.** Every product decision and the reason for it, in topic files, with an [index](docs/decisions/README.md). |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | **How it is built.** The overview and the crate map; [`docs/architecture/`](docs/architecture/) has a note per subsystem. |
| [`docs/research/`](docs/research/) | Research notes. They record findings, not decisions. |
| [`docs/learning-rust.md`](docs/learning-rust.md) | An introduction to the Rust used in this codebase, for C++ programmers. |
| [`docs/HISTORY.md`](docs/HISTORY.md) | **Project history.** Five attempts at building this over eighteen years, and how far each one got. |
| [`CLAUDE.md`](CLAUDE.md) | The repository guide, and the rules for keeping these documents up to date. |

## Related projects

- [PianoMachine](https://github.com/rrgmc/pianomachine): learn to play songs from MIDI and KAR files,
  on any instrument.
- [TickTapDrum](https://github.com/rrgmc/ticktapdrum): make drum beats by tapping boxes in a grid,
  with no music knowledge needed.
- [KaraokeMachine Video Tools](https://github.com/rrgmc/km-video-tools)

### Sample music packs

* [karaokemachine.cc](https://karaokemachine.cc/)

### Sites with downloadable karaoke files

The `km-site-pack` command-line tool can make a package from the song files on these sites.

* [Geoff Carters MIDI Page](https://midkar.com/Geoff_Carters_MIDI_Page/GeoffCartersMIDIs_A_to_Z.html)
* [karaokemusic weebly](https://karaokemusic.weebly.com/)
* [Jimmy Sears](http://jimmy-sears.awardspace.biz/music/music.htm)
* [mg20.vc-graz](https://mg20.vc-graz.ac.at/karaoke/songs/)

## License

Licensed under either the MIT license or the Apache License 2.0 (`MIT OR Apache-2.0`), at your
option, as every crate in the workspace declares. The license texts are [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).

Unless you explicitly state otherwise, any contribution you intentionally submit is dual licensed as
above, without any additional terms or conditions.

**This license covers the application only.** Releases include the ffmpeg libraries, which are
licensed under the LGPL; their license terms are in the same folder as the libraries. The
instrument bank has its own license.

**The seven default wallpapers are CC0 photographs**, in `assets/wallpapers/default-wallpapers.zip`.
`CREDITS.md`, next to the zip, names the photographer and source page of each image, and says how
each image was edited.

**Wallpaper packs you build with
[`tools/cmd/assets/km-wallpaper-pack`](tools/cmd/assets/km-wallpaper-pack) are never included in a
release.** Only a pack built from Openverse may be shared. A pack built from Pixabay or Pexels must
stay on the computer that built it. Each pack's `manifest.json` records the license of every image.
See [`Where a wallpaper pack's photographs may come
from`](docs/decisions/repository.md#where-a-wallpaper-packs-photographs-may-come-from).

## Privacy

**No program sends telemetry, crash reports or usage data.** Crash reports are saved to a file on
your computer and are not sent anywhere. A program connects to the internet to check for a newer
version once a day, which you can turn off, to download a sound bank, and when you search for
pictures. A copy from Google Play does not check for a newer version. The manual's
[Privacy](https://rrgmc.github.io/karaokemachine/docs/privacy.html) chapter lists each case.

## Author

Rangel Reale (realerangel@gmail.com)
