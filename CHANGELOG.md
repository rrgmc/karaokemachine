# Changelog

What a release of the machine, its remotes and its tools gives the person using them. The format
is [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the numbering is
[semantic versioning](https://semver.org/spec/v2.0.0.html). One number covers every program here, so
a release moves all of them together.

Entries are written for somebody who has the machine. Why any of it is the way it is lives in
[`docs/decisions/`](docs/decisions/), and how it is built in
[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

## [Unreleased]

What the next release gives is one file per change in [`changelog.d/`](changelog.d/), so that two
pull requests never edit the same lines here. A release gathers them into a section below; see
[`RELEASE.md`](RELEASE.md). `bash tools/dist/changelog.sh preview` prints that section now.

## [1.36.1] - 2026-12-17

### Changed

- **The Windows setup no longer starts the song library at every sign-in unless you ask.** "Start
  the song library when I sign in" is now unticked; tick it on the computer that holds the songs, or
  turn it on later from the library's window.

## [1.36.0] - 2026-12-17

### Added

- **A remote's volume buttons turn the music up and down**, 5% a press, and Mute turns it off and
  back on at the same volume. The screen says where the volume went.
- **`Delete` empties the song search in one press**, and Back empties it before it closes anything.
- **A remote's Config button turns the guide melody on and off**, on Linux. Some remotes carry it
  beside the number pad's 3, where it did nothing before.

### Changed

- **A letter always starts a song search, on every machine, and the letter commands moved to
  `Ctrl`.** Skip is `Ctrl+N`, start again `Ctrl+R`, the melody `Ctrl+M`, the next wallpaper
  `Ctrl+W`, the queue `Ctrl+L`, the address and QR code `Ctrl+J`, keep in front `Ctrl+T`, the mouse
  pointer `Ctrl+P` and demo mode `Ctrl+D`. The function keys are unchanged.
- **Back closes and cancels, and never stops the song.** It closes the panels, the bar and a typed
  number one at a time. It leaves the machine only on a television or a phone, from an empty screen.
- **A remote's Next button does nothing**, so a stray press cannot end the song being sung. Skip
  with `F4`, `Ctrl+N` or the bar's Next.
- **Closing the song search forgets what was typed**, so the next person starts from the whole list.

### Removed

- **The *Keyboard is a remote's* switch on the owner's page**, because a letter now searches on every
  machine.

## [1.35.0] - 2026-12-16

### Added

- **A remote's search key opens the song search.** So does a keyboard's Find key.
- **Typing a letter on a remote's keyboard searches for a song.** It no longer presses a
  one-letter shortcut, so a stray `N` cannot skip the song being sung. It is on by default on
  Android, Samsung and LG televisions. On a computer used as the player, turn on *Keyboard is a
  remote's* on the *This machine* page.
- **More of a USB remote's buttons work.** Home opens the song search, the menu button shows the
  queue, and a media button brings up the song's controls. Page Up and Page Down move a page
  through the songs or the queue. Once the search is open, the search button jumps between the
  search box and the list.

### Changed

- **The keyboard uses the keys a desktop already uses.** `F11` fills the screen, with `Alt+Enter`
  as a second way that also works on a Mac, and bare `F` now does nothing. `Ctrl+I` opens the remote
  in this computer's browser, beside `I`, which shows its address. `Ctrl+0` puts the song back in
  its own key, and a remote's keyboard can press it too. `Home` opens the song search. The
  SoundFont bank switcher moved from `Ctrl+1`…`Ctrl+9` to `Alt+1`…`Alt+9`.
- **`Esc` no longer stops the machine.** In a window it does nothing, so one stray press cannot end
  the evening. `Ctrl+Q` stops the machine.
- **The song search on a television shows five songs during a song, not two.** Its rows and words
  are the smaller ones a computer uses, and it keeps the letter column on the left. The song a
  remote has picked is now lit along its whole row, where before it was hard to see.

## [1.34.0] - 2026-12-15

### Changed

- **The Windows setup's last page no longer offers to start the song library.** It still installs,
  starts at the next sign-in when that box is ticked, and opens from the Start menu.
- **The owner's page and KaraokeMachine Admin look and work like a settings window.** The tabs are a
  sidebar, each setting is one row with its control on the right, and an on/off setting is a switch
  that saves on one press. Saving keeps you where you were instead of jumping to the top of the
  page, what it did shows briefly at the bottom, and the descriptions are a sentence each.
- **Where the songs come from is chosen on the Songs tab now**, at the top, instead of on This
  machine.
- **On a song library, the Songs tab no longer offers what the machine would refuse.** It lists the
  library's packages without Add songs, Move, Remove or Linked packages, and no longer says that
  each package "is not in a folder this machine owns".
- **The wallpaper stops cycling behind a video or MP3+G song.** Their picture covers it, so the
  machine no longer decodes a new background every half minute that nobody sees. A song starting
  still brings a new picture, ready for when the song ends.
- **On a Linux box that also runs other services, the machine comes first for the CPU.** Its
  service now carries ten times the usual share when the processor is busy, so a song keeps playing
  smoothly beside containers. It reserves nothing while the processor has room.

### Fixed

- **Turning off "Start the song library when I sign in" works on Windows.** It used to fail with
  access denied and leave the library starting at every sign-in; turning it on again also failed to
  clear Task Manager's "disabled" mark.
- **A lyric line waiting to be sung no longer blinks on a 4K television.** The machine kept too
  little room for a 4K screen's text. Each time a new string was drawn, the line waiting its turn
  was dropped and rebuilt, and it vanished for a fraction of a second about once a second until it
  was sung. The line being sung was never affected.
- **A song whose file damaged one lyric's length shows its words to the end.** One wrong bit in a
  word's length made it swallow the next few words, which showed as stray characters such as `ÿ`,
  and every word after it was lost. The machine now corrects that bit when the file leaves no
  doubt about it.

## [1.33.0] - 2026-12-15

### Added

- **The Songs search field takes copy, cut and paste from a keyboard.** Ctrl+V (⌘V on a Mac)
  pastes, and Ctrl+C or Ctrl+X copies or cuts what is typed.
- **A song library server, `km-library`.** One computer can now hold the household's song packages
  and wallpaper packs, with its own admin PIN and an optional password for reading. It answers the
  same song search and package pages as a machine.
- **The song library has an owner's page.** Open the library's address in a browser and sign in
  with its admin password: the Library tab shows its name, its addresses, its PIN while it is still
  the generated one, and how many packages and wallpaper packs it holds. The Songs, Pictures and
  Problems tabs install, list and remove packages and wallpaper packs, and show what the library
  could not install, exactly as on a machine.
- **On Windows and macOS the song library lives in the icon bar.** Its icon offers Show window,
  Open in browser and Quit, its window is the library's own page, and closing that window leaves the
  library serving the machines that depend on it. Quit on the icon stops it.
- **The song library can start when you sign in.** `km-library --autostart on` arranges it on
  Windows and macOS and starts it to its icon with no window; `--autostart off` takes it back. The
  first start on macOS asks once. On Linux the library starts with the computer instead, through
  `systemctl enable`.
- **KaraokeMachine Admin and the package builder find song libraries beside machines.** Both list
  the libraries on the network with a label, and an address typed in works for a library as for a
  machine. The package builder sends a package to a library as it sends one to a machine.
- **KaraokeMachine Admin manages a song library.** Opened on a library, it shows the Library, Songs
  and Pictures tabs: the library's name, addresses and PIN, its packages and wallpaper packs to
  install, list and remove, and the picture search, which sends to the library. A machine's Sound
  and screen controls are not shown.
- **The song library comes with the setup programs.** The Windows setup installs KM Library and
  starts it whenever you sign in, unless you untick that; the macOS installer puts KM Library in
  Applications; and Linux has a package of its own, `karaokemachine-library`, which installs alone
  on a box with no machine and starts at boot once you run `sudo systemctl enable --now km-library`.
  It is in the portable copy too.
- **A machine can take its songs from the song library.** On the owner's page, This machine has a
  card, Where the songs come from: choose a library found on the network or type its address, give
  its read password if it asks for one, and the machine uses it from its next start. The machine
  keeps only what the library gives back for the password, never the password. Use this machine's
  own songs goes back, and brings back exactly the songs, numbers and queue it had.
- **Start when I sign in is a box on the song library's own page.** It reads and sets whether the
  library starts when you sign in on its computer, from its window or from KaraokeMachine Admin. On
  Linux the page says how to start it with the computer instead.
- **The manual has a chapter on the song library.** *A song library for every machine in the house*
  says how to install it on Windows, macOS and Linux, put packages and pictures on it, put a
  machine on it and back, and what a machine does while the library is switched off.
- **A song library's read password is set on its Library tab.** The tab says whether reading is
  open or needs a password, takes a new one, and opens reading again with one button, in the
  library's own window and in KaraokeMachine Admin.
- **The Linux `.tar.gz` holds the song library beside the machine.** Run `./km-library` from the
  unpacked folder; nothing starts it for you. The machine's Debian package now suggests
  `karaokemachine-library`, so `apt show karaokemachine` names it without installing it.

### Changed

- **With a mouse, clicking anywhere on a song in the Songs list queues it.** The row lights under
  the pointer; the *Queue* button still works, and touch keeps it as the only target.
- **The toolbar's Songs button is two music notes, and it now sits before Queue.** The magnifier it
  replaces looked like a search box rather than the way to pick a song.
- **On a phone the toolbar and the Songs and Queue panels are sized for a finger.** Buttons, rows
  and their words follow the phone's own screen density instead of shrinking with its small size;
  the Songs list's words also step up to match its taller touch rows.
- **In the queue, each song's title stands out in the highlight color**, with the artist dimmed
  beside it, so the list reads at a glance. The Queue panel and the `Q` overlay both do it.
- **Pressing *Queue* again on the song just queued takes it back out**, while that song is still
  the last one in the queue. Further up the queue, the press adds the song again as before. The
  button flashes when pressed, so a press is seen to land even before the checkmark changes.

### Fixed

- **A short filter option no longer goes blank.** The Songs panel's language list could draw the
  checked row's count with no name beside it, at some sizes and positions on screen.
- **The admin page counts the pictures in each wallpaper pack.** Every pack used to say it held one
  picture, however many it had.
- **A machine plays songs from a song library that has a read password.** It fetches them with what
  it kept from the password, as it already did the catalog and the pictures, and a password given
  again on its owner's page counts from the next song. A song the library refuses for its read
  password says so, instead of only that the library cannot serve it.

## [1.32.1] - 2026-12-15

### Fixed

- **1.32.0 was never published.** Its iPhone and iPad build failed, so its download page never
  appeared, and everything listed under 1.32.0 is released here.

## [1.32.0] - 2026-12-15

### Added

- **Songs can be chosen on the machine's own screen**, with a mouse, a touch screen or a television
  remote. The Songs panel opens with `/` or `Ctrl+F`, from the toolbar, or with a downward swipe from
  the top edge. It searches everything or only the song, the artist or the song number, and filters
  by language and by first letter. A tick marks a song already in the queue. While a song plays the
  panel stays above the lyrics, so the words being sung stay in view. It hides itself after twenty
  seconds left alone, and a right-click opens or closes it on a computer.
- **The queue can be changed on the screen as well.** The Queue panel moves a song up or down or
  takes it out, and accepts or declines singers' requests while the room is taking them.
- **A toolbar along the bottom of the screen**, idle or playing, with Songs, Queue and Settings
  buttons. During a song it adds a bar to drag through the song. It shows when the mouse moves or the
  screen is touched, and fades three seconds later unless the song is paused.
- **The panels work from a television remote.** The arrows move between them, OK chooses and Back
  closes. Text is larger on a television, the Songs panel has a letter rail down its side, and on
  Android TV OK in the search box brings up the television's keyboard.
- **The online web remote filters songs by first letter too.**
- **The owner can switch the screen's panels off** for a public night, from *Interactive panels on
  the screen* on the Machine page, so the room uses only phones.
- **A Linux box can run the machine beside other services without the machine switching it off.**
  With `KM_QUIT=none` in the service's environment, `Ctrl+Q` does nothing and the admin page offers
  Restart but not Shut down.

### Changed

- **On a phone, a tablet or a Meta Quest, *Choose songs* opens the same Songs panel** as on every
  other screen. The headset's separate side panel is gone, and its controller points at the panels
  instead.
- **The menu in the desktop window matches the machine's dark and amber look.**

### Fixed

- **A pitch bend whose return was squeezed into one tick and ended off centre is now offered for
  recentring.** The curation tool suggests the fix, unticked, for a part that played sharp or flat to
  the end of the song because its last bends all landed at the same moment; a rescan or rebuild
  finds it.

## [1.31.0] - 2026-12-11

### Added

- **The machine and the remote say when a newer version is out.** Once a day each reads one small
  file from the release page. The machine's admin page then offers the download for its own build
  and the release page. The remote's Setup tab offers the release page. Nothing installs on its own.
  A switch turns the daily check off, **Check now** works either way, and **Skip this version** hides
  one release until a newer one is out.
- **A release's download page says what changed**, under the downloads: the same entries as this
  changelog.

### Fixed

- **The applications' icons show correctly after upgrading on a Mac.** Installing a new version over
  an old one left the Finder drawing a garbled copy of the old icon at small sizes.
- **Numbers on screen in Portuguese use a decimal comma throughout.** The tempo badge, the sound
  level, file sizes and the performance panel now read `0,90x`, `-20,0 dB` and `1,5 MiB` in
  Portuguese, and the package builder's melody confidence reads as a whole percent in both
  languages.
- **A new lyric line no longer drops a frame when it appears.** The machine now builds the next line's
  words, ring and all, a little at a time over the frames before it is needed, rather than all at
  once on the frame that shows it. On a slower tablet that was a visible hitch once per line. The
  words look exactly as they did.
- **An LRC song's next line no longer stutters as it brightens.** For two beats before a line starts
  it brightens toward the color it is sung in, and the machine used to build its words again on
  every frame of that. It now fades the brighter words in over the dimmer ones, using pictures it
  already has.
- **Japanese songs that showed as garbled Latin text now read as Japanese.** A song whose title or
  words mix kana and kanji with more arrows and stars than letters (`↓VIB`), or that carries one
  stray byte, is read as Shift-JIS again. The next scan reads every song once more to pick this up.
- **A wallpaper change does less work in the frame it starts fading in.** The picture now goes to the
  screen in the order it was decoded in, rather than being copied and rearranged first, which took
  about half of that frame's extra time on a desktop.
- **A song starting no longer drops a frame.** The announcement card's words and the song's opening
  line are now built a little at a time over the first few frames, instead of all at once on the
  first one, and each appears once it is ready. The card is still fading in then, and nobody is
  singing yet. On a slower tablet that was a visible hitch at the start of every song.
- **Stopping a song no longer drops frames.** The home screen's name and prompt now stay ready while
  a song plays, instead of being redrawn from scratch when it ends. On a slower tablet that was a
  visible hitch of several frames after every song.
- **A song starting drops less.** The song's title and artist at the top of the screen are now
  prepared over its first few frames, like the lyrics, and appear once ready.
- **Stopping a song is smoother still.** The home screen's number pad, version number and remote
  control panel now also stay ready while a song plays, so nothing on that screen has to be redrawn
  from scratch when the song ends.
- **A song starting no longer stalls on the new wallpaper.** The next picture is now prepared over a
  few frames instead of all at once, which on a slower tablet cost a visible hitch as the song began.
- **A song starting or stopping no longer pauses to look through the wallpaper folder.** The folder
  is now checked in the background, which on a slower tablet removes the last small hitch as a song
  begins or ends.

## [1.30.1] - 2026-12-10

### Fixed

- **1.30.0 was never published.** Its Android and Windows builds failed, so its download page never
  appeared, and everything listed under 1.30.0 is released here.

## [1.30.0] - 2026-12-10

### Changed

- **The Windows setup program starts KaraokeMachine when it finishes.** The "Start KaraokeMachine
  now" box on the last page is ticked by default; untick it to finish without starting.
- **The machine's text, sound, MIDI, song package and lyric handling now come from code it shares
  with PianoMachine and TickTapDrum.** Nothing is meant to look, sound or behave differently, so
  anything that does is a bug to report.

## [1.29.1] - 2026-12-09

### Fixed

- **1.29.0 was never published.** Its Samsung television package could not be built, so its download
  page never appeared, and everything listed under 1.29.0 is released here.

## [1.29.0] - 2026-12-09

### Changed

- **The idle screen no longer redraws itself sixty times a second.** It is drawn when something on it
  changes and every frame while something moves, so a machine waiting between songs uses a fraction
  of the processor it did. A song, a fade, a key press and a song queued from a phone all show as
  quickly as before.
- **Pausing, stopping, skipping and moving within a song no longer click.** The music fades out over
  20 ms before it stops, and changing the volume ramps rather than jumps.

### Fixed

- **A song written with one lyric track per singer shows its words once.** Lines that several singers
  sing together used to show up to four times, as `nonononothing thing thing thing`. Songs whose
  packages were built before this keep the doubled words until the package is rebuilt.
- **A lyric line arriving costs the frame it arrives on less than it did.** The dark ring around the
  words is composed a pixel at a time whenever the line changes, and on a slower tablet that took
  long enough to miss the frame the new line belonged to, so the words stepped instead of gliding.
  The composition now skips the rows and the layers it was reading for nothing, which takes about a
  third off it. The ring looks exactly as it did.
- **Switching Windows to other speakers or headphones no longer silences the machine until a
  restart.** When the output follows the system default, the song moves to the new device and plays
  on.
- **XG songs play the drum kit they choose.** Power, Jazz and TR-808 kits no longer play as the
  standard kit when the SoundFont has them.
- **Portuguese words no longer show Central European letters.** `você` and `não` read as `vocę`
  and `năo` in some files; a Central European, Turkish or Baltic encoding is now taken only where
  the file's letters or its language say so.
- **Korean songs written a syllable at a time show Korean** rather than Cyrillic nonsense.
- **No gap opens in the middle of a word.** Some fonts drew "Type" as "Ty pe" after every pair of
  letters they kern; the DejaVu Sans that Linux and iOS use was one.
- **On Fedora the machine finds DejaVu Sans** where `dejavu-sans-fonts` installs it.
- **One click works on the machine's window when another window is in front.** The click that brings
  it forward also opens the Menu or picks what it lands on, instead of doing nothing.
- **A song that moves its drums off channel 10 plays them as drums.** Files written for Roland GS
  can make another channel the drum kit. That kit played as an instrument, a pitched note for every
  hit, and changed key with the singer. It is never offered as the melody either.
- **On Android, a package opened from a file manager while the machine was closed is no longer
  lost.** A file that is not a package is now refused on screen in that case too, as it is when the
  machine is already running.
- **On Android and the headset, the volume keys set the music's volume** even when no song is
  playing, rather than the ringer's.
- **Moving within a song keeps its expression, modulation and sustain pedal.** A song that resets its
  controllers before it plays came back from a jump with those parts at full expression, no
  modulation and the pedal up.
- **The window's Menu stops highlighting what the mouse was over once it leaves the window.** The
  highlight used to stay on whatever the pointer last crossed until the Menu went away.
- **Portuguese counts zero in the plural.** A count of none read "0 música" or "Uma música" in
  places — the Package Builder's page ranges, the remote's favorites and backup messages, the
  settings page — and now reads "0 músicas".
- **On a phone, the words and the keys stay clear of the notch**, the camera island and the home
  indicator, either way up the phone is held. The wallpaper still fills the whole screen.
- **The words and a video's picture keep time with the sound wherever the system reports its
  output latency**: a Mac, Windows and Bluetooth headphones. They were drawn early by that latency,
  about a fifth of a second on a Mac and more over Bluetooth. Linux and Android draw as they did.
- **The machine starts on Android again.** The previous build stopped at launch with "SDL C/Java
  version mismatch".

## [1.28.0] - 2026-11-27

### Changed

- **The package builder's song buttons come first in each row.** Play, the star, rename and the
  similar-song buttons now sit between the tick box and Artist, so they stay in reach when a wide
  table scrolls sideways.

## [1.27.0] - 2026-11-25

### Added

- **On an LG television, a machine that cannot use the screen says why in a notification**, rather
  than showing nothing. Where a webOS 24 update left Developer Mode half set up, the notification
  says how to fix it.
- **On an LG television the machine opens on its own launch screen**, the KM mark on the machine's
  dark background. It can also be started and stopped over DIAL, the protocol phones use to start
  apps on a television.

### Changed

- **On an LG television the machine's tile in the launcher is drawn at the sizes LG asks for**, on
  the icon's own purple, rather than scaled from a larger icon.

### Fixed

- **On a Samsung television, leaving the machine pauses the song.** Pressing Home or switching to
  another input no longer leaves it playing unseen, and no demo song starts while you are away.
- On a Samsung television, a song pauses when the voice assistant, an alarm or another player takes
  the sound, and one paused for a moment resumes when the sound comes back.

## [1.26.0] - 2026-11-24

### Added

- **A remote's media keys control the song.** Play/Pause pauses and resumes, Play and Pause do only
  what they say, Stop stops, Next skips, Previous starts the song again, and Rewind and
  Fast-forward move ten seconds. This works with a keyboard's media keys too, and on Android TV.
- **The machine runs as an app on a Samsung television.** Download
  `karaokemachine-<version>-tizen.tpk` and install it with Apps2Samsung, which signs it for your
  television. Every kind of song plays, phones reach it as on any other machine, and songs are
  typed on its own number pad. It has run on a 2025 television on Tizen 10. The manual's
  *On a Samsung television* has the steps.
- **The machine runs as an app on an LG television, unofficially.** Download
  `karaokemachine-<version>-webos.ipk` and install it in the television's Developer Mode with LG's
  developer tools. MIDI, MP3+G and video songs play, and phones reach it as on any other machine.
  The television removes it when Developer Mode lapses. It has run on a 2020 television on webOS 5.
  The manual's *On an LG television* has the steps.

### Changed

- **A newly installed app downloads the recommended instrument bank.** On Android, Meta Quest,
  iPhone, iPad and a Samsung television, the machine fetches it the first time it starts, a
  download of 262 MiB, and then uses it. The screen says so while it happens. An app that is
  already installed keeps its bank: choose the recommended one on the SoundFont page.
- **A song sung earlier tonight no longer brings a question on the remote.** Asking for it again
  just asks. A song still waiting in the queue is asked about once, as before.

### Fixed

- **A song no longer starts its first line with its key.** Some files open their words with a key
  signature such as `B=#####C=`, and the screen drew it in front of the first word. Rescan a
  library to see it gone from the song list's preview.

## [1.25.0] - 2026-11-03

### Added

- **Menu, then Install packages, takes several packages at once.** Choose a whole folder's worth
  in the file browser, on Windows, macOS, Android, iPhone and iPad. The machine installs them one
  at a time and says what happened to each.
- **The Songs tab sets the folder linked packages play from.** The **Linked packages** card has a
  box for it, on the machine's own page and in `km-admin`. Type the full path of the folder on the
  machine. The card says when that folder is not there. The admin API has the same, at
  `/api/v1/admin/linked-packages/folder`.
- **The simple package builder can stop a build.** **Cancel** under the progress stops before the
  next song. Measuring each song's loudness is now a box to tick, in an **Advanced** panel that
  starts closed.
- **The simple package builder can write each package's description beside it.** The
  `.kmspec.yaml` file lists the songs that went in and the folder they came from, and is written
  even when the build stops.

### Changed

- **A folder holding two copies of one song builds.** The package builder leaves the copy out and
  lists it with the skipped songs, where before the whole build stopped. `km-pack build
  --skip-duplicates` does the same.
- **A package of MP3+G songs builds several times faster** when it measures loudness, because it
  measures several songs at once.

### Fixed

- **A song number typed into the remote's search finds the song.** It searched the words of songs
  instead.
- **The remote's waiting list moves when a song starts.** It kept its old count until the page was
  reloaded.
- **A song whose length is not known shows no length in the remote**, rather than `0:00`, and the
  queue shows no wait time for it.
- **Downloads no longer trust the emSign ECC Root CA - G3** certificate, which the browsers removed
  after keys under it were found to be recoverable.

## [1.24.2] - 2026-10-15

### Changed

- **The host's tab needs its own code.** A guest's phone skips and plays now, and does not show the
  host's tab. The Access pane has a third code, *Code to do all of that, and to use the host's
  tab*. Give it to the host, who types it on the Setup tab. The code to skip skips and plays now,
  and opens nothing more.

## [1.24.1] - 2026-10-15

### Added

- **An iPhone or iPad running the machine chooses songs without leaving it.** **Menu** at the top
  of the screen opens **Choose songs**, and the machine's own remote covers the screen while the
  song plays on behind it. **Install a package** in the same menu opens the Files browser.
- **A Windows or macOS machine has the same Menu.** Move the mouse over the window and **Menu**
  appears at the top. **Choose songs** opens the remote in the browser, and **Install a package**
  opens the file browser while the song plays on. *Show the Menu when the mouse moves*, on the
  General pane of the setup page, turns it off.
- **The Menu opens the setup page**, on Windows, macOS, Android, iPhone and iPad. **Set up the
  machine** opens it in the browser on a computer and over the lyrics on a phone or tablet. It is
  there even with the remote turned off.
- **`C` shows or hides the mouse pointer.** A window shows it and full screen hides it, and `C`
  changes the one you are in. The machine remembers both.

### Changed

- **A guest's phone is a full remote by default.** With no code it asks for songs, queues them,
  skips, and changes the key and the tempo. Only the admin password changes the machine's settings.
  A machine whose room was at *Ask for songs* moves to *All of that, skip and play now* once. A
  venue sets *Ask for songs* again on the Access pane.

- **The recommended instrument bank downloads from this project's own release page.** Its
  publisher replaces the file at one address with each new version, and each replacement stopped
  the download in every release.

## [1.23.0] - 2026-10-14

### Added

- **A phone running the machine chooses songs without leaving it.** On an Android phone or
  tablet, **Menu** at the top of the screen opens **Choose songs**. The machine's own remote covers
  the screen, and the song plays on behind it. **Install a package** in the same menu opens the
  file browser. A television shows no menu.

- **A machine can keep the night through a restart.** A venue turns on *Keep the queue and the
  singers when the machine restarts*, on the Singers and queue pane. After a power cut the machine
  starts with its queue, its singers and their waiting songs, and each phone still holds its
  singer. The song that was playing is first in the queue. The setting starts off, so a home
  machine starts with an empty queue.
- **A package can name its songs and hold none of them.** A *linked* package plays song files from
  one folder on the machine's disk, so a library that already sits in a folder is stored once.
  KM Simple Package and `km-package-builder` each have a box that builds one, and so does
  `km-pack build --linked`. The package lists mark it *linked*. In KM Simple Package the paths
  can start at a folder above the one you chose, and the form shows the first song's path.
- **A machine takes a linked package only when you allow it.** The owner's page has a
  **Linked packages** card on its Songs tab, and it starts off. The folder the songs play from is
  `linked_packages.dir` in `settings.json`. Each package plays only from its own folder inside it,
  and the **Songs** tab names that folder. A linked package it refuses is on the **Problems** tab,
  with the reason. Removing one deletes the package
  and leaves the song files.
- **A machine that kept the night plays nothing until somebody chooses.** `Space` at the machine
  goes on with the night, and so does **Continue this evening** on the host's tab. `N` pressed
  twice clears the list, and so does **Start a new evening**. The machine also keeps a copy from
  about a minute before, for a list that a power cut damaged.
- **A video, an MP3+G song and a song with recorded audio change key and tempo.** The key and tempo
  buttons on the phone work for them as they do for a MIDI song. A song left at its own key and
  tempo sounds exactly as it did. The change needs more processing, so it starts off on Android
  and iOS. The Playback pane of the owner's page has a box that turns it on or off.
- **A song ends when the rest of it is silent.** Some files go on in silence after the music stops,
  and the machine starts the next song there. A quiet passage in the middle of a song does not end
  it. The Playback pane of the owner's page has a box that turns this off.
- **The packaging tools read a song from a zip.** A `.zip` holding one MP3+G, UltraStar or LRC song
  is packaged as that song, with nothing to unpack first. A zip holding two songs is refused with
  the reason, and any other zip is passed over.
- **The machine announces each queued song before it starts.** For five seconds the whole screen
  shows the title, the artist and the singer's name in large letters. A song with a long
  introduction plays under the card, and a song with a short one waits only for the difference. A
  video or MP3+G song waits the five seconds in silence. Demo songs are not announced. The
  Playback pane of the owner's page changes the length or turns it off.

- **A venue can make the singers take turns.** Songs play in the order asked by default. The
  owner chooses **Singers take turns** under **Queue order**, on the Singers card of the owner's page
  and of km-admin. The machine then keeps one song for each singer in the queue. A singer's next song
  goes in at the end of the queue when theirs starts. So somebody who asks for five songs sings one,
  and then waits for everybody else's turn.
- **The phone's Queue tab lists your own songs.** Each one says whether it is waiting, in the queue
  or started, and a **✕** takes it back with no code.
- **A singer's name is theirs for the evening.** Two phones cannot sing under one name. A name is
  optional, and a singer with none shows no name on the screen.
- **One phone holds several singers.** The Setup tab adds another singer on the same phone and
  chooses who is singing.
- **A host runs the night from a phone.** A phone with the skip code has a host's tab. The host
  adds a song for a guest with no phone, puts a waiting song into the queue early, or refuses it.
  The host also moves a singer to another phone, joins two names that are one person, and takes
  out a singer who went home. On a tablet or a laptop the tab uses the width: the queue stands
  beside the waiting songs, and the buttons are larger.
- **The manual has a chapter for a bar or a hall.** *Running a public night* lists the eight
  settings a venue changes, what a guest and a host each do, and two limits of the network.
- **The host stops taking songs near the end.** Phones then read that the night is closed. Songs
  already waiting still play, and the host still adds one at the desk.
- **The host starts a new evening without a restart.** It empties the queue, the waiting songs and
  the singers, and the song that is playing plays on.
- **A song somebody already has brings a question.** A guest who asks for a song that is in the
  queue, or that somebody sang tonight, is asked once and can ask anyway.
- **The owner's page sets what the machine asks of a singer.** The Singers and queue pane has a
  **Singers** card. It sets the queue order, and whether every singer gives a name. It also caps the
  singers on one phone and the songs one singer may have waiting.
- **The queue on the machine's screen counts the songs that wait behind it.** Its header reads
  *3 songs waiting · 5 more asked for*, so the room sees how much singing is still to come.
- **Each queued song shows about how long until it starts.** The phone's Queue tab and the queue on
  the machine's screen both show `~4 min` or `< 1 min` beside each song. The figure
  counts down as the playing song runs.
- **A program of your own can register singers and ask for their songs.** `POST /api/v1/singers`
  and `POST /api/v1/requests` do what a guest's phone does, and the host's tab has routes of its
  own. The manual's API chapter lists them.

### Changed

- **A guest's phone asks for songs by default, and does not change the key.** A phone with no
  code can ask for songs. It cannot change key, tempo, guide melody or music volume, and it cannot
  add a song with no singer. A machine whose room was at *Queue songs* moves to *Ask for songs*. To
  give every guest those controls again, open the Access pane of the owner's page and choose the
  level above it. *Watch only* and *skip and play now* stay as you set them.
- **This machine groups its settings in five panes, each named for its topic.** General holds the
  name, the screen language and the power. Access holds the password, who may do what and signing
  out. Singers and queue, Playback and Developer follow. Linked packages sits on the Songs tab.
  The machine's own page and km-admin show the same five.
- **The queue code buys the level above asking.** A phone with that code adds a song with no
  singer, which takes no turn, and changes key and tempo.
- **`POST /api/v1/queue` takes no `singer`.** It adds a song with no singer, and it refuses a body
  that names one. A program that queued a named song asks through `POST /api/v1/requests`.
- **The Queue tab sets a phone's own songs apart from the queue.** *The whole queue* heads the list
  below them, under a heavier line. A song shows *Playing now* while it plays, and leaves the
  phone's list when it ends. When singers take turns, a folded list below the queue shows every
  song that waits for its singer's turn.
- **The host's tab shows the song that plays, with its controls always open.** Stop, skip, restart
  and pause are at the top. Each singer takes one short line, and the actions open from the ⋯.
  The name box offers the singers who are here, and tapping a singer's name fills it. Below the
  controls, one tab holds the queue and the waiting songs, and the other holds the singers. A
  host's Songs tab has a 👤 on each song, which opens that tab with the song ready to add.
- **A saved name folds its box away on the Setup tab.** The tab shows the name, and **Change**
  opens the box again. The code box folds the same way: the tab shows what the phone can do, and
  **Enter a code** opens the box. *Set this machine up* shows only to a phone with the code to
  skip.
- **A phone with several singers chooses who is singing on the Songs tab.** The choice stands above
  the list, so the + on a song is for the singer shown there.
- **Each singer's name has a colour of its own.** It is the same colour in the queue, among the
  waiting songs and in the list of singers, so a singer's songs stand out.
- **The queue on the machine's screen gives the title more room.** A row shows the place, the
  title and the artist, and no song number. The singer's name takes only the room it needs. The
  *next:* line names the singer in the same blue.

### Fixed

- **The recommended instrument bank installs.** Its publisher replaced the file, and the machine
  refused the new one as damaged.
- **Each song starts at its own key and tempo.** A song started in the key and tempo that the singer
  before had chosen. A key set while nothing plays still applies to the next song. The music volume,
  the guide melody and the lyric offset stay as you set them.
- **A phone that cannot skip shows no ▾ beside the playing song.** The button opened controls that
  the phone could not use, so it did nothing.

## [1.22.0] - 2026-10-09

### Added

- **A Raspberry Pi can install the machine and its tools.** The release has every Linux file for
  arm64 as well: both `.deb` files, the tarball and the portable copy. They need Raspberry Pi OS
  based on Debian 13. Nobody has run them on a board, so picture, sound and speed there are
  untested.
- **The manual says what each system asks when you install.** Its Installing chapter has a line
  for Windows, macOS, Android, Meta Quest, Debian and Ubuntu, and iPhone and iPad.
- **The README lists sites with karaoke files to download.** `km-site-pack` makes a package from
  each of them.

### Changed

- **The download page opens with one file for each platform.** Each row of its first table links
  the whole machine for one system. The table of every file is below it.
- **The curation tool shows a package's tags under its name.** Every name in the package list
  starts and ends at the same place.
- **`km-admin` asks for the machine's password only when it needs it.** The opening page picks a
  machine, and each row says whether this computer has its password. *Connect* goes straight in when
  it does. A second page asks for the password when it does not, and *Enter a different password*
  opens that page to replace a saved one. The box for typing an address is behind *Use another
  address*.

### Fixed

- **`km-admin` finds a saved password again after you pick another machine.** It asked for the
  password of a machine you had picked before, although the password was saved.
- **The curation tool's delete prompt names the package.** It showed an id that the tool generated,
  and no row of the package list carries that id.

## [1.21.2] - 2026-10-07

### Added

- **A portable copy for Windows and Linux.** Unpack `karaokemachine-portable` anywhere and run it.
  Every program is in it, and each keeps its settings and songs in the `data` folder inside. It
  reads and writes nothing in your user profile, so it runs beside an installed copy without
  changing it. The `packages`, `soundfonts` and `wallpapers` folders are there already, each with a
  note saying what goes in it.
- **The portable copy says how to set it up.** Rename one file to have the machine download the
  recommended instrument bank on its next start. A starter settings file shows the settings people
  change most, and the folder's README lists each program's port. That file lets any phone on your
  network skip a song, play one now and change the queue.
- **A site's song files become a package in one command.** `km-site-pack` reads the pages of a site
  you name and downloads the `.kar`, `.mid` and `.midi` files they link. It opens `.zip` archives,
  and builds a package from the songs that have words. It honours the site's `robots.txt` and waits
  between requests.
- **The curation tool's Folders page shows each folder's average suitability.** The average covers
  the same songs as the count beside it. It appears after the next scan that changes a file, and a
  dash stands in until then.
- **The Folders page sorts by name, by songs or by suitability.** Click a column heading to sort by
  it, and click it again to turn the order around.
- **A lyric sync editor puts words on a MIDI file.** `karaokemachine --sync song.mid --sync-words
  words.txt` plays the song while you press Space on each word. It writes a new `.kar` and never
  changes the MIDI file. Review shows the words as the machine draws them. There you can move a word,
  end it before a pause, or move every word onto the notes of the vocal line. Without a words file
  it opens the words a karaoke file already has, and `--sync-continue` goes on from a file saved
  part-way.
- **The editor counts in to a sung line.** A bar fills while the vocal line is silent and is full
  as it comes in, like the machine's bar before a line. The label above it says the vocal line is
  being detected while a word is untapped.
- **The editor saves the words as text.** Ctrl+T writes them as a `.txt` beside the song, when
  none is there.
- **KM Song Sync starts the lyric sync editor from a page.** `km-song-sync` lists the MIDI files of
  any folder you browse to. Paste a song's words into the box, tick it, select the song, and press
  Start. With the box unticked it uses the text file beside the song, saved in any encoding. It
  installs with the other tools on Windows, macOS and Linux, and it is in the portable copy.
- **KM Song Sync sets a song's title, artist and language.** The page shows what the song states,
  and what you change goes into the synced file.
- **KM Song Sync finds a song by its file name, title or artist.** A tick in the Words column marks
  each song that has words.
- **A folder browser has a shortcut to your home folder.** On macOS it also has one for iCloud
  Drive, and one for each of Dropbox, Google Drive and OneDrive that is installed. KM Song Sync, the
  curation tool and KM Simple Package all show them.
- **The manual is on the website.** It has a chapter for each subject, a list of chapters beside the
  page, and a search across all of them.

### Changed

- **A word can end before the pause after it.** A karaoke file that marks the end of a word with an
  empty event stops that word's highlight there. The highlight does not creep through the pause to
  the next word.
- **The curation tool writes its output into `_kmout`.** The folder is in your karaoke folder, and
  it holds what the tool makes from your songs.
- **Every song counts you back in after a break.** A bar above the next line fills during a long
  pause and is full when the line starts. A MIDI or `.kar` song shows it too, after its intro and
  after a solo of four bars or more.

### Fixed

- **The recommended instrument bank downloads again.** Its publisher replaced the file, and the
  machine refused the new one. The machine now takes the publisher's current release.
- **A bank download that fails says what to do.** The message on the screen tells you to try again
  and then to update. The README of the installed and the portable copy says how to get the bank
  yourself.

## [1.20.0] - 2026-10-06

### Added

- **The package builder's song list shows each song's first words.** Tick *show first words* for a
  column with the line the song book prints. The similar-names and same-words pages open with it
  ticked, so two files matched as one song can be told apart at a glance.
- **KM Simple Package leaves out every song below 8 with one button.** It sits beside the song
  count and covers every page. A song with no suitability stays in, and you can keep any song again
  by hand.

### Changed

- **Words written all in capitals are drawn in sentence case.** A screen of capitals is hard to read
  at singing speed. A credit line that keeps both cases stays as the file wrote it. Packages already
  built draw the new case.
- **A MIDI file takes its title from the file name where its own title is not one.** That covers a
  track named for an instrument, such as `Piano` or `BASS`, and an eight-letter abbreviation of the
  file name.
- **More songs get a guide melody.** The search finds a melody doubled in harmony, and one timed
  loosely against its words. It also finds one in a file that types its words a letter at a time.
- **Every song links to a YouTube search**, in the package builder and on the remote. The search
  takes the title of a song with no artist, and the file name of one with no title.
- **A saved filter in the package builder keeps its page.** It opens where it was saved, and the
  rewrite button on its chip stores the page on screen.
- **The rewrite button on a saved filter asks first.** One misclick replaced a saved position.
- **KM Simple Package shows the page links above the song list as well as below it.**

### Fixed

- **A song carries on when its headphones disconnect.** The song moves to the device the system
  now uses and keeps its position, and it moves back when the headphones return. The machine went
  silent until it was restarted.
- **KM Simple Package stays where you are when you keep a song or leave it out.** The page jumped
  to its foot on every click of a box.
- **A saved filter opens on songs when the list has shrunk.** It came back as an empty page.

## [1.19.0] - 2026-10-02

### Added

- **The admin Sound tab sets when the words light up.** A television that shows its picture late
  draws the words after the music. Move them up to half a second earlier or later on the machine's
  own admin page or in `km-admin`, and the machine remembers it.
- **An LRC file beside an MP3 of the same name is a song.** A file that times each word gets the
  word-by-word highlight. A file that times only its lines lights each whole line as it starts. A
  bar above the next line fills during a break, so you know when to come back in. The next line
  brightens just before it starts, so you see it coming. A package that holds an LRC song needs
  this release, and an older machine refuses the whole package.
- **A MIDI file that times its words a line at a time is drawn the same way.** Its lines light
  whole rather than being wiped across at a speed the file never gave.
- **A folder becomes a package without the curation tool.** KM Simple Package, `km-package-simple`,
  reads a folder and lists its songs, with each one's language and suitability. You can rename a
  song or leave it out, and a shift-click keeps or leaves out a whole run. A folder of more than 999
  songs becomes several packages. Every package it writes is marked *uncurated*, and so is one
  `km-pack spec` describes from a folder.
- **KM Simple Package installs like the other tools.** The setup programs for Windows and macOS
  offer it, and the `karaokemachine-tools` package carries it on Linux. Its icon is the package
  builder's with a lightning bolt.
- **An uncurated package says so.** The machine's list of packages on the admin page, the remote's
  package list and the API mark it, and `km-pack inspect` and `check` print it. The television does
  not show it. The package builder keeps the mark on a package it imports, and every rebuild keeps
  it too.
- **Who may do what, in four levels.** A phone can watch, queue songs, or also skip and play a song
  now. The owner does everything. Out of the box anybody in the room can queue. The
  *This machine* tab sets what a phone with no code gets, and holds a code to queue and a code to
  skip. A guest types a code on the remote's Setup tab, and the remote hides what that phone cannot
  use.

- **The machine runs on a Meta Quest, on a screen that hangs in the room.** It is a separate APK from
  the Android one, and it installs beside it rather than over it, so a headset can hold both. The
  room shows behind the screen, the controllers reach the on-screen keypad, and every song kind plays
  with the words highlighting in time. Only the wearer sees the words, so this suits one person
  practising rather than a room of singers. There is no microphone path either, because a headset
  has no mixer.

- **On a Quest, the screen goes where you put it.** It starts on the main wall of the room the
  headset scanned. Grab it with a hand or a controller to move it, and pull a corner to make it
  larger. It comes back to the same place on the next launch. The headset asks once to read the
  room. A refusal, or a room never scanned, opens the screen in front of you, still moving by hand.
- **On a Quest, a small bar of buttons rides on the screen's right.** It moves with the screen. Its
  buttons put the screen back on the wall, show the queue and open the window. The bar steps aside
  while a song plays.
- **On a Quest, one app shows the machine in the room or in a window.** The Window button beside the
  screen moves it into an ordinary system window, and a button in the window moves it back. The library
  tile opens whichever you used last. A switch restarts the machine, so it waits until no song is
  loaded and the queue is empty. The window's VR Mode button shows only then. A song package opened
  from Files goes to whichever screen is running.
- **On a Quest, the queue hangs beside the screen.** It is the same remote a phone gets, so a
  wearer can search and add songs without holding a phone. A button under the screen hides it.
  It faces you wherever you put it, and a corner resizes it.

- **The package builder has a Folders page.** It lists the corpus by folder, with how many distinct
  songs are in each one and beneath it. Each folder opens the songs list narrowed to that folder,
  and a song page links each copy to the songs beside it. A scan that finds changes builds the
  folder list as its last step, which adds several minutes to it on a large corpus.
- **A song's own words place it when nothing else names its language.** Where neither the file's
  header nor its lyric encoding says anything, the builder reads the words themselves. What comes
  back counts as the song's language, so you can filter to it, sort by it and package it without
  classifying anything by hand. A reading only counts when it is certain, so a song nothing can place
  stays blank rather than guessed at. A song page says which language came back, and how sure the
  reading was. The first open of an existing corpus reads its songs once, showing its progress.
- **The browse bar can leave languages out**, any number of them at once. It is the short way to take
  a folder in a language you do not read out of every list. Songs nothing has classified stay, and
  the filter writes nothing to the corpus.
- **A song can be played without its words.** Some files are well made and their lyric track is
  mistimed, is the arranger's own name and telephone number, or belongs to another song. The
  Advanced tab of a song's page now says whether the machine draws its words, and the television
  says *no lyrics* in the corner. A file whose words are all timed to the
  first instant, or are credits, or are a chord chart, turns them off by itself. Any other file is a
  judgement to make, and the choice survives every rebuild. Video and MP3+G songs carry their words
  in their own picture, so the choice does not reach them.
- **A song in the package builder can be thrown away.** The Delete tab takes the ticked rows, or
  everything a filter matches. It first says how many there are, and how many of them a package
  holds.
  A song thrown away is in no list but the bar's *only deleted* box, and a scan does not read its
  files again. A corpus full of bad rips therefore stops costing time on every scan. Nothing leaves
  the disk, the same tab brings a song back, and a backup carries what you threw away.
- **The song list can show what the analysis found wrong with each file.** Tick *show file warnings*
  and every row carries its warnings as chips beside its title. A file with no lyrics, with words
  timed a line at a time, or with words that stop halfway is then visible down a page. The song page
  is not the only place to find it.
- **The suitability filter takes any range you type into the address.** `suitability=2-5` narrows to
  the files scoring 2 to 5, `suitability=9` to the 9s alone, and `suitability=7-` to 7 and up. The
  dropdown still offers *any*, `8-10`, `5-7` and `<5`, which are the three questions worth a control.
  A range you have asked for appears beside them, selected, for as long as it holds. A range nothing
  can mean, such as `7-3`, shows the whole corpus rather than an empty page.

### Changed

- **A phone with no code queues songs and does not interrupt them.** Skip, play now, pause, stop,
  restart, moving or removing a queued song, the demo song and the next picture need the skip level.
  To give every phone those buttons, set the room level to *Queue, skip and play now* on the
  *This machine* tab. The owner signs in to `/admin` once more after the update.
- **A grayed-out key, tempo or melody button on the phone says why.** A video song says it has no key
  to change, and a MIDI file with no melody line says the search found none. With nothing playing,
  the buttons say nothing.
- **Changing a microphone needs the admin password.** Its name, gain, effects and mute move to
  `PUT /api/v1/admin/mics/{id}`. Reading them at `GET /api/v1/mics` stays open to anybody.
- **A song with barely any singing in it stops sorting above the real ones.** A file sung for less
  than three quarters of a minute rates 4 out of 10 or lower and counts as defective. The package
  builder's default 8–10 band therefore leaves it out, and the under-5 band is where to find it. How
  long the words run is what counts, not how long the file is, so the same rule catches a
  four-minute file holding one verse. The rule reaches karaoke videos, MP3+G pairs and UltraStar
  songs too: a thirty-second video is a clip rather than a karaoke track, whoever made it. The first
  scan after upgrading reads the whole corpus again to work the new number out, and
  `Recalculate suitability` does the same for a package.
- **A streamed television runs three or four seconds behind the machine.** Pause, skip and a newly
  queued song reach it that much sooner. A `settings.json` that already sets
  `stream.segment_seconds` keeps its number, so set it to `1` to get this. An older television that
  stops to buffer plays smoothly at `2`.
- **The `/watch/` page runs under half a second behind the machine.** It takes the stream over a
  WebSocket, so pause, skip and a newly queued song reach it almost at once. A player on the
  playlist stays three or four seconds behind. A television whose page stutters plays the playlist
  at `/watch/?hls`.
- **A browser that cannot decode the stream says so.** The `/watch/` page names the missing H.264
  or AAC support and gives the address to open in VLC.

## [1.18.0] - 2026-09-18

### Added

- **The package builder can number a package's only volume.** Tick the box under the volume name, and
  a package that will pass 999 songs takes the name `vol1` from its first build. Its file then keeps
  that name when a second volume starts.

### Changed

- **The machine is "Karaoke Machine" under its icon, and its streaming launcher is "KM Stream".**
  Launchers on Android, iOS, Linux, Windows and macOS cut the single word "KaraokeMachine"
  mid-word. On Windows the Start menu folder and shortcuts take the new names, and on macOS the
  applications are `Karaoke Machine.app` and `KM Stream.app`. Upgrading removes the old shortcuts
  and applications.

## [1.17.0] - 2026-09-17

### Added

- **A karaoke machine that behaves like a commercial home unit.** Pick a song by number, it plays,
  the words highlight in time. It runs full-screen on a television, and phones on the same network
  are the remotes. Native on Windows, macOS and Linux, on Android, and on an iPhone and an iPad. On
  Debian it draws straight to the screen from a bare TTY, with no desktop installed.

- **Four kinds of song file, and nothing else.** MIDI and KAR files in all three karaoke conventions
  that exist in the wild, and video songs in an MP4. MP3+G pairs, an MP3 with a `.cdg` of the same
  stem. UltraStar songs, the `.txt` a singing game times its words in beside the MP3 it names. An MP3
  on its own is not a song, because it has no words in it.

- **Songs arrive in packages.** A `.kmpkg` carries its own queue numbers, titles, artists and
  analysis. Drop one in the packages folder or onto the machine's window and it goes in without a
  restart.

- **Every song file is rated for suitability out of ten**, with a breakdown. It carries the language
  it is in, and the first line or two of its words. You can therefore ask a catalog what Portuguese
  it holds, and a list shows something a person recognizes a song by. Packaging finds the melody
  channel where it can find one confidently, and abstains with a stated reason where it cannot.

- **Words highlight syllable by syllable on the sequencer's own clock.** Transpose and tempo are per
  song, and the guide melody can be muted. A lyric timing offset in milliseconds is adjustable
  mid-song, because a television adds picture lag and a mixer takes the sound out early. The offset
  moves the highlight only, never the audio, because the microphones are in that audio.

- **A queue with singer names**, shown over whatever is playing, and wallpapers cycling behind it
  with a crossfade. A zip of images counts as a folder of them.

- **A remote at the machine's own address**, with a QR code on the idle screen: search, queue, now
  playing, and whatever controls the song allows. Any phone on the network, no app to install.

- **A standalone offline remote** that keeps its own copy of a machine's catalog, so browsing,
  searching and favorites work with the machine switched off.

- **A television in another room.** Started with `--stream`, the machine opens no window. It serves
  what it would have shown — the words, the wallpaper, the queue and the music — at one address. A
  smart television, a phone or a computer opens `/watch/`, and any playlist player takes
  `/stream/live.m3u8` with no browser.

- **One admin password, which the machine gives itself and shows on screen.** A six-digit PIN at
  first start, beside the address on the idle screen. Everything that reconfigures the machine wants
  it; everything a singer does wants nothing.

- **KaraokeMachine Admin finds pictures and instruments and sends them over.** Photographs the lyrics
  stay readable over, measured in the exact band of the screen the words occupy. General MIDI banks
  from a table of sixty-three. It also sends a file you already have, which on a television box is
  the only way to hand the machine one. The machine downloads nothing itself: it may have no internet
  connection, and it should not hold your accounts.

- **A printed song book**, and a curation tool that turns a folder of files into a package. It scans,
  rates, names, numbers and corrects a corpus a few hundred thousand files deep.

- **An HTTP API for the whole of it**, and discovery on the network. A development console needs no
  password while the machine is in debug mode.

- **A demo mode, off unless asked for.** After a minute of quiet the machine starts a song of its
  own, and another when that ends. Queueing takes the deck off it at once, so nothing has to be
  skipped first.
