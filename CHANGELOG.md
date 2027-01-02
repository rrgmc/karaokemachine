# Changelog

The changes in each release of the machine, its remotes and its tools, written for the people who
use them. The format is [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the numbering
is [semantic versioning](https://semver.org/spec/v2.0.0.html). One version number covers every
program here, so a release updates all of them together.

Entries are written for people who use the machine. The reasons behind the design are in
[`docs/decisions/`](docs/decisions/), and how it is built is in
[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

## [Unreleased]

Changes for the next release are kept as one file per change in [`changelog.d/`](changelog.d/), so
that two pull requests never edit the same lines here. A release collects them into a section below;
see [`RELEASE.md`](RELEASE.md). `bash tools/dist/changelog.sh preview` prints that section now.

## [1.44.0] - 2027-01-02

### Changed

- **New app icons.** Every app's icon has a softer, more modern look, with curved bands of color and
  redrawn letters. The colors are the same, so each app is still easy to recognize. The letters are
  also easier to read at small sizes.

## [1.43.0] - 2027-01-02

### Changed

- **KM Remote is a new app on Android, iPhone, iPad and Mac.** It does what the earlier one did, with
  each system's own controls, and it follows the light or dark setting of the device. A tablet or a Mac
  has a sidebar, and a bar that shows the song that is playing on every screen. KM Remote on Windows and
  Linux does not change.
- **Updating KM Remote keeps your favorites, the song list and the machine you use.** It also keeps your
  name, the access code and the language.
- **KM Remote lets you drag a song to its place in the queue** on Android, iPhone, iPad and Mac. Press
  **⋯** on the Queue tab first. On a phone or tablet, you can also swipe a song to remove it.
- **KM Remote on a Mac has a menu bar with a shortcut for each command.** Setup is now the Settings
  window.
- **Buttons that need the karaoke machine turn gray in KM Remote while it is off**, on Android, iPhone,
  iPad and Mac. You can still search the songs and open your favorites.
- **KM Remote asks for permission to use your local network on Android 17.** Android calls it *Nearby
  devices*. Allow it, so that the app can find the machine.

### Removed

- **KM Remote now needs iOS 17, iPadOS 17 or macOS 14.** An older iPhone, iPad or Mac keeps the version
  it has, and the Mac installer leaves that version in place. Any device can still open the remote that
  the machine serves, in its browser. Android 8 and later still work.
- **The `km-remote` command is gone on the Mac.** Open KM Remote from the Applications folder instead.
  Windows and Linux keep the command.
- **KM Remote can no longer hide a song package from your list** on Android, iPhone, iPad and Mac.
  Packages that you had hidden are shown again.

## [1.42.0] - 2027-01-01

### Fixed

- **The iPhone and iPad app no longer contains code for the camera and Bluetooth.** It never used
  either, and the App Store refused it for having them.

## [1.41.0] - 2027-01-01

### Fixed

- **The app icon on iPhone and iPad fills its whole shape.** Its corners were transparent, which the
  App Store does not accept.

## [1.40.0] - 2027-01-01

### Added

- **The iPhone, iPad and Android phone apps come with sample songs.** While no songs are installed,
  the idle screen shows **Add sample songs**. It installs a small package with one original song and
  sixteen Christmas carols, which you can remove like any other package.

### Fixed

- **The number pad no longer covers part of "Enter a song number" on a tablet.** The line is now as
  large as the space beside the number pad allows.
- **The idle screen no longer shows a stray dot before the PIN.** It appeared on a machine with only one
  network address, which is most phones and tablets.
- **The song list and the queue show whole numbers, names and buttons** on iPhones, iPads and Android
  devices. Seven-digit song numbers, singers' names and some buttons were cut off.

## [1.39.0] - 2026-12-31

### Added

- **The apps link to the privacy policy.** In KaraokeMachine, the link is on the setup page's sign-in
  and under **This machine**, beside the version. In the remote, it is at the foot of the **Setup**
  tab. It opens in your browser, in English or Portuguese.

## [1.38.0] - 2026-12-31

### Added

- **The machine and the remote show the licenses of what is in them.** On the remote, tap
  **Licenses** at the foot of Setup. On the machine's own page, it is beside the version on **This
  machine**.
- **Download the recommended sound bank from the Sound tab.** The setup page now offers it on every
  machine that does not have it, and the machine uses it as soon as the download is complete.

### Changed

- **The melody button on the playback bar is now an icon.** It shows a note with sound waves, like
  the round buttons beside it, and lights up while the guide melody is on. Hover over it to see
  its name. The narrower button leaves more room for the seek bar.
- **A lyric line too wide for the screen is split in two instead of shrunk.** The machine breaks it
  between two words, after a comma where there is one, and shows the two halves on the two lyric
  rows, so the words stay large. A line that is still too wide after splitting, or a song timed
  a line at a time, still gets smaller text.
- **The apps ask before they download the recommended sound bank.** On Android, Meta Quest, iOS and a
  Samsung TV, the app downloaded about 240 MB the first time it started. It now asks once and shows
  the size and the license. The app plays with its own sound bank until then.

### Fixed

- **KM Remote keeps an access code after it is closed and opened again.** It still showed the
  controls that the code allows, but the machine refused them with *A code is required*, and the code
  had to be entered again on the *Setup* tab.
- **An empty access code takes the level back at once in KM Remote.** Before, it had no effect until
  KM Remote was closed.

### Security

- **Android's backup no longer includes the machine's codes.** The PIN, the password, the access codes
  and the kept evening stay on the device. A device restored from a backup has your settings and
  shows a new PIN. Songs and sound banks are left out too, because they can make the backup larger than
  Android allows, and then nothing is saved. Add them again after a restore.

## [1.37.1] - 2026-12-19

### Fixed

- **The remote app opens right away when the karaoke machine is off.** It used to wait several
  seconds for the machine on every page, and up to 18 seconds on the Queue tab. If the machine is
  switched on while a page is open, the page now shows the right buttons without being reloaded.

## [1.37.0] - 2026-12-19

### Changed

- **The remote has a new look.** Buttons are solid or lightly tinted instead of outlined, and the
  icons look the same on every phone. Pause, Restart, Skip and Stop are large buttons with their names
  on them, and Favorites has its own amber color. Everything is where it was before.

### Fixed

- **Settings menu actions now work on Meta Quest.** Tapping *Install packages* or *Set up the
  machine* in the bottom toolbar opens the file picker or the setup page over the screen, matching
  phones and tablets.

## [1.36.2] - 2026-12-17

### Changed

- **Everything the machine and its tools say is in plain language now.** Every screen, in English
  and Portuguese, `--help`, terminal messages, the installers, the manual and the website were
  rewritten in the words other software uses. For example, *Take linked packages* is now
  **Allow linked packages**, and *End a song where the rest is silent* is now
  **Skip the silence at the end of a song**.
- **The remote and the setup pages use the same names for access levels**: *View only*,
  *Request songs*, and so on.

## [1.36.1] - 2026-12-17

### Changed

- **The Windows setup no longer starts the song library at every sign-in unless you ask.** "Start
  the song library when I sign in" is now unticked by default. Tick it on the computer that stores
  the songs, or turn it on later from the library's window.

## [1.36.0] - 2026-12-17

### Added

- **A remote's volume buttons turn the music up and down**, 5% per press, and Mute turns the music
  off and back on at the same volume. The screen shows the new volume.
- **`Delete` clears the song search in one press**, and Back clears it before it closes anything.
- **A remote's Config button turns the guide melody on and off**, on Linux. Some remotes have this
  button next to the 3 on the number pad, where it did nothing before.

### Changed

- **Typing a letter always starts a song search, on every machine, and the letter shortcuts moved
  to `Ctrl`.** Skip is `Ctrl+N`, restart the song `Ctrl+R`, guide melody `Ctrl+M`, next wallpaper
  `Ctrl+W`, queue `Ctrl+L`, address and QR code `Ctrl+J`, keep on top `Ctrl+T`, mouse pointer
  `Ctrl+P` and demo mode `Ctrl+D`. The function keys are unchanged.
- **Back closes and cancels things, and never stops the song.** It closes the panels, the bar and a
  typed number, one at a time. It exits the machine only on a television or a phone, and only when
  nothing is open on the screen.
- **A remote's Next button does nothing**, so pressing it by accident cannot end the current song.
  To skip a song, press `F4`, `Ctrl+N` or Next on the bar.
- **Closing the song search clears what was typed**, so the next person starts from the full list.

### Removed

- **The *Keyboard is a remote's* setting on the admin page**, because typing a letter now searches
  on every machine.

## [1.35.0] - 2026-12-16

### Added

- **A remote's search key opens the song search.** So does a keyboard's Find key.
- **Typing a letter on a remote's keyboard searches for a song.** It no longer triggers a
  one-letter shortcut, so pressing `N` by accident cannot skip the current song. It is on by
  default on Android, Samsung and LG televisions. On a computer used as the player, turn on
  *Keyboard is a remote's* on the *This machine* page.
- **More of a USB remote's buttons work.** Home opens the song search, the menu button shows the
  queue, and a media button shows the song's controls. Page Up and Page Down move one page through
  the songs or the queue. Once the search is open, the search button switches between the search
  box and the list.

### Changed

- **Keyboard shortcuts now match the ones desktop apps use.** `F11` switches to full screen, and
  `Alt+Enter` does the same, including on a Mac. `F` on its own now does nothing. `Ctrl+I` opens the
  remote in this computer's browser, and `I` still shows its address. `Ctrl+0` resets the song to
  its original key, and a remote's keyboard can use it too. `Home` opens the song search. The
  SoundFont bank shortcuts moved from `Ctrl+1`…`Ctrl+9` to `Alt+1`…`Alt+9`.
- **`Esc` no longer stops the machine.** In a window it does nothing, so pressing it by accident
  cannot end the evening. `Ctrl+Q` stops the machine.
- **The song search on a television shows five songs during a song, not two.** It uses the smaller
  rows and text of the computer version, and keeps the letter column on the left. The song selected
  with a remote is now highlighted across its whole row; before, it was hard to see.

## [1.34.0] - 2026-12-15

### Changed

- **The Windows setup's last page no longer offers to start the song library.** It still installs,
  starts at the next sign-in when that box is ticked, and opens from the Start menu.
- **The admin page and KaraokeMachine Admin look and work like a settings window.** The tabs are a
  sidebar, each setting is one row with its control on the right, and an on/off setting is a switch
  that saves with one press. Saving keeps you where you were instead of jumping to the top of the
  page, a short confirmation appears at the bottom, and each description is one sentence.
- **Where the songs come from is now chosen at the top of the Songs tab**, instead of on This
  machine.
- **On a song library, the Songs tab no longer offers options the machine would reject.** It lists
  the library's packages without Add songs, Move, Remove or Linked packages, and no longer says that
  each package "is not in a folder this machine owns".
- **The wallpaper no longer changes behind a video or MP3+G song.** The song's picture covers it, so
  the machine no longer loads a new background every 30 seconds that nobody can see. A new picture
  is still loaded when a song starts, ready for when the song ends.
- **On a Linux computer that also runs other services, the machine gets priority for the CPU.** Its
  service now gets ten times the usual CPU share when the processor is busy, so songs keep playing
  smoothly alongside containers. Nothing is reserved while the processor has spare capacity.

### Fixed

- **Turning off "Start the song library when I sign in" works on Windows.** It used to fail with
  "access denied" and leave the library starting at every sign-in. Turning it on again also failed
  to clear the "disabled" status in Task Manager.
- **A lyric line waiting to be sung no longer flickers on a 4K television.** The machine set aside
  too little space for text on a 4K screen. Each time new text was drawn, the waiting line was
  discarded and rebuilt, so it disappeared for a fraction of a second about once a second until it
  was sung. The line being sung was never affected.
- **Songs with one damaged word length now show all of their lyrics.** A single wrong bit in a
  word's length made it absorb the next few words, which appeared as stray characters such as `ÿ`,
  and every word after it was lost. The machine now corrects that bit when the file makes the right
  value clear.

## [1.33.0] - 2026-12-15

### Added

- **The Songs search field supports copy, cut and paste from the keyboard.** Ctrl+V (⌘V on a Mac)
  pastes, and Ctrl+C or Ctrl+X copies or cuts the typed text.
- **A song library server, `km-library`.** One computer can now store the song packages and
  wallpaper packs for the whole house, with its own admin PIN and an optional read password. It
  offers the same song search and package pages as a machine.
- **The song library has an admin page.** Open the library's address in a browser and sign in with
  its admin password. The Library tab shows its name, its addresses, its PIN while it is still the
  automatically generated one, and how many packages and wallpaper packs it holds. The Songs,
  Pictures and Problems tabs install, list and remove packages and wallpaper packs, and show what
  the library could not install, exactly as on a machine.
- **On Windows and macOS the song library runs in the system tray or menu bar.** Its icon offers
  Show window, Open in browser and Quit. Its window shows the library's own page, and closing that
  window keeps the library running for the machines that use it. Quit on the icon stops it.
- **The song library can start when you sign in.** `km-library --autostart on` sets this up on
  Windows and macOS, starting the library as an icon with no window; `--autostart off` turns it off.
  macOS asks for permission once, the first time. On Linux the library starts with the computer
  instead, through `systemctl enable`.
- **KaraokeMachine Admin and the package builder find song libraries as well as machines.** Both
  list the libraries on the network, labeled as libraries, and you can type a library's address
  just as you would a machine's. The package builder sends a package to a library the same way it
  sends one to a machine.
- **KaraokeMachine Admin manages a song library.** Connected to a library, it shows the Library,
  Songs and Pictures tabs: the library's name, addresses and PIN, its packages and wallpaper packs
  to install, list and remove, and the picture search, which sends pictures to the library. A
  machine's Sound and screen settings are not shown.
- **The song library is included in the setup programs.** The Windows setup installs KM Library and
  starts it whenever you sign in, unless you untick that option. The macOS installer puts KM Library
  in Applications. Linux has a separate package, `karaokemachine-library`, which can be installed on
  its own on a computer without the machine, and starts at boot once you run
  `sudo systemctl enable --now km-library`. It is in the portable copy too.
- **A machine can use the songs from a song library.** On the admin page, the This machine tab has
  a Where the songs come from card. Choose a library found on the network or type its address,
  enter its read password if it has one, and the machine uses the library from its next start. The
  machine saves only the access the library grants, never the password itself. Use this machine's
  own songs switches back, and restores exactly the songs, numbers and queue the machine had.
- **The song library's own page has a Start when I sign in setting.** It shows and changes whether
  the library starts when you sign in on its computer, from the library's window or from
  KaraokeMachine Admin. On Linux the page explains how to start it with the computer instead.
- **The manual has a chapter on the song library.** *A song library for every machine in the house*
  explains how to install it on Windows, macOS and Linux, add packages and pictures to it, switch a
  machine to the library and back, and what a machine does while the library is switched off.
- **A song library's read password is set on its Library tab.** The tab shows whether reading needs
  a password, lets you set a new one, and removes the password with one button, in the library's
  own window and in KaraokeMachine Admin.
- **The Linux `.tar.gz` includes the song library as well as the machine.** Run `./km-library` from
  the unpacked folder; it does not start automatically. The machine's Debian package now suggests
  `karaokemachine-library`, so `apt show karaokemachine` lists it without installing it.

### Changed

- **With a mouse, clicking anywhere on a song in the Songs list queues it.** The row is highlighted
  under the pointer. The *Queue* button still works, and on a touch screen it is still the only way
  to queue a song.
- **The toolbar's Songs button is now two music notes, and it comes before Queue.** The magnifying
  glass it replaces looked like a search box rather than the way to pick a song.
- **On a phone the toolbar and the Songs and Queue panels are sized for a finger.** Buttons, rows
  and their text now follow the phone's screen density instead of shrinking on a small screen, and
  the Songs list's text is larger to match its taller rows.
- **In the queue, each song's title is shown in the highlight color**, with the artist dimmed beside
  it, so the list is easy to scan. Both the Queue panel and the `Q` overlay do this.
- **Pressing *Queue* again on the song you just queued removes it**, as long as that song is still
  the last one in the queue. If other songs come after it, pressing *Queue* adds the song again, as
  before. The button flashes when pressed, so you can see the press registered even before the
  checkmark changes.

### Fixed

- **Short filter options no longer appear blank.** The Songs panel's language list could show the
  checked row's count with no name beside it, at some sizes and positions on screen.
- **The admin page counts the pictures in each wallpaper pack.** Every pack used to say it held one
  picture, however many it had.
- **A machine plays songs from a song library that has a read password.** It downloads them using
  the access it saved from the password, as it already did for the catalog and the pictures, and a
  password entered again on its admin page takes effect from the next song. When the library
  refuses a song because of its read password, the machine now says so, instead of only saying that
  the library cannot provide it.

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
  panel stays above the lyrics, so the words being sung stay visible. It closes after twenty seconds
  without use, and on a computer a right-click opens or closes it.
- **The queue can be changed on the screen as well.** The Queue panel moves a song up or down or
  removes it, and accepts or declines singers' requests while requests are open.
- **A toolbar along the bottom of the screen**, idle or playing, with Songs, Queue and Settings
  buttons. During a song it adds a bar to drag through the song. It shows when the mouse moves or the
  screen is touched, and fades three seconds later unless the song is paused.
- **The panels work from a television remote.** The arrows move between them, OK chooses and Back
  closes. Text is larger on a television, the Songs panel has a column of letters down its side, and
  on Android TV, OK in the search box opens the television's keyboard.
- **The online web remote filters songs by first letter too.**
- **The screen's panels can be turned off** for a public night, with *Interactive panels on the
  screen* on the Machine page, so guests use only their phones.
- **A Linux computer can run the machine alongside other services without the machine shutting the
  computer down.** With `KM_QUIT=none` in the service's environment, `Ctrl+Q` does nothing and the
  admin page offers Restart but not Shut down.

### Changed

- **On a phone, a tablet or a Meta Quest, *Choose songs* opens the same Songs panel** as on every
  other screen. The headset's separate side panel is gone, and its controller points at the panels
  instead.
- **The menu in the desktop window matches the machine's dark and amber style.**

### Fixed

- **The curation tool now offers to recentre a pitch bend that returned within one tick and ended
  off centre.** It suggests the fix, unticked, for a part that played sharp or flat until the end of
  the song because its last pitch bends all happened at the same moment. A rescan or rebuild detects
  it.

## [1.31.0] - 2026-12-11

### Added

- **The machine and the remote tell you when a newer version is available.** Once a day each one
  reads a small file from the release page. The machine's admin page then offers the download for
  its own platform, and a link to the release page. The remote's Setup tab links to the release
  page. Nothing is installed automatically. A switch turns the daily check off, **Check now** works
  either way, and **Skip this version** hides one release until a newer one is out.
- **A release's download page lists what changed**, under the downloads, with the same entries as
  this changelog.

### Fixed

- **The applications' icons show correctly after upgrading on a Mac.** Installing a new version over
  an old one left the Finder showing a garbled copy of the old icon at small sizes.
- **Numbers on screen in Portuguese use a decimal comma throughout.** The tempo badge, the sound
  level, file sizes and the performance panel now read `0,90x`, `-20,0 dB` and `1,5 MiB` in
  Portuguese, and the package builder's melody confidence reads as a whole percent in both
  languages.
- **A new lyric line no longer drops a frame when it appears.** The machine now prepares the next
  line's words, including their dark outline, a little at a time over the frames before it is
  needed, rather than all at once on the frame that shows it. On a slower tablet that caused a
  visible stutter once per line. The words look exactly as they did.
- **An LRC song's next line no longer stutters as it brightens.** For two beats before a line starts
  it brightens toward the color it is sung in, and the machine used to redraw its words on every
  frame of that. It now fades the brighter words in over the dimmer ones, using images it has
  already drawn.
- **Japanese songs that showed as garbled Latin text now read as Japanese.** A song whose title or
  lyrics mix kana and kanji with more arrows and stars than letters (`↓VIB`), or that contains one
  stray byte, is read as Shift-JIS again. The next scan reads every song again to apply this.
- **A wallpaper change does less work in the frame where it starts fading in.** The picture now goes
  to the screen in the order it was decoded in, rather than being copied and rearranged first, which
  took about half of that frame's extra time on a desktop.
- **Starting a song no longer drops a frame.** The announcement's text and the song's first line are
  now prepared a little at a time over the first few frames, instead of all at once on the first
  one, and each appears once it is ready. The announcement is still fading in at that point, and
  nobody is singing yet. On a slower tablet that caused a visible stutter at the start of every
  song.
- **Stopping a song no longer drops frames.** The home screen's name and prompt now stay ready while
  a song plays, instead of being redrawn from scratch when it ends. On a slower tablet that caused a
  visible stutter of several frames after every song.
- **Starting a song drops fewer frames.** The song's title and artist at the top of the screen are
  now prepared over its first few frames, like the lyrics, and appear once ready.
- **Stopping a song is even smoother.** The home screen's number pad, version number and remote
  control panel now also stay ready while a song plays, so nothing on that screen has to be redrawn
  from scratch when the song ends.
- **Starting a song no longer stalls on the new wallpaper.** The next picture is now prepared over a
  few frames instead of all at once, which on a slower tablet caused a visible stutter as the song
  began.
- **Starting or stopping a song no longer pauses to check the wallpaper folder.** The folder is now
  checked in the background, which on a slower tablet removes the last small stutter as a song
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
  with PianoMachine and TickTapDrum.** Nothing should look, sound or behave differently, so please
  report anything that does as a bug.

## [1.29.1] - 2026-12-09

### Fixed

- **1.29.0 was never published.** Its Samsung television package could not be built, so its download
  page never appeared, and everything listed under 1.29.0 is released here.

## [1.29.0] - 2026-12-09

### Changed

- **The idle screen no longer redraws itself sixty times a second.** It is redrawn when something on
  it changes, and on every frame while something moves, so a machine waiting between songs uses a
  fraction of the CPU it used before. A song, a fade, a key press and a song queued from a phone all
  appear as quickly as before.
- **Pausing, stopping, skipping and moving within a song no longer click.** The music fades out over
  20 ms before it stops, and changing the volume ramps rather than jumps.

### Fixed

- **A song written with one lyric track per singer shows its words once.** Lines that several singers
  sing together used to show up to four times, as `nonononothing thing thing thing`. Songs whose
  packages were built before this keep the doubled words until the package is rebuilt.
- **Showing a new lyric line takes less time.** The dark outline around the words is drawn one pixel
  at a time whenever the line changes. On a slower tablet that took long enough to miss the frame
  the new line belonged to, so the words jumped instead of moving smoothly. The drawing now skips
  rows and layers it did not need, which makes it about a third faster. The outline looks exactly
  as it did.
- **Switching Windows to other speakers or headphones no longer silences the machine until a
  restart.** When the output follows the system default, the song moves to the new device and plays
  on.
- **XG songs play the drum kit they select.** Power, Jazz and TR-808 kits no longer play as the
  standard kit when the SoundFont has them.
- **Portuguese words no longer show Central European letters.** `você` and `não` appeared as `vocę`
  and `năo` in some files. A Central European, Turkish or Baltic encoding is now used only when the
  file's letters or its language indicate it.
- **Korean songs written one syllable at a time show Korean** rather than garbled Cyrillic.
- **Words no longer have a gap in the middle.** Some fonts drew "Type" as "Ty pe" after every pair
  of letters they kern; the DejaVu Sans font used on Linux and iOS was one of them.
- **On Fedora the machine finds DejaVu Sans** where `dejavu-sans-fonts` installs it.
- **A single click works on the machine's window when another window is in front.** The click that
  brings it forward also opens the Menu or selects what it lands on, instead of doing nothing.
- **A song that moves its drums off channel 10 plays them as drums.** Files written for Roland GS
  can use another channel for the drum kit. That kit played as a pitched instrument, a note for
  every hit, and changed key with the singer. That channel is also never offered as the melody.
- **On Android, a package opened from a file manager while the machine was closed is no longer
  lost.** A file that is not a package is now rejected with a message on screen in that case too,
  as it is when the machine is already running.
- **On Android and the headset, the volume keys set the music's volume** even when no song is
  playing, instead of the ringer volume.
- **Jumping to another point in a song keeps its expression, modulation and sustain pedal.** A song
  that resets its controllers before it plays used to come back from a jump with those parts at
  full expression, no modulation and the pedal up.
- **The window's Menu stops highlighting the item under the mouse once the mouse leaves the
  window.** The highlight used to stay on the last item the pointer crossed until the Menu closed.
- **Portuguese uses the plural for zero.** In some places (the Package Builder's page ranges, the
  remote's favorites and backup messages, and the settings page) a count of zero read "0 música" or
  "Uma música", and now reads "0 músicas".
- **On a phone, the lyrics and the buttons stay clear of the notch**, the camera cutout and the home
  indicator, whichever way up the phone is held. The wallpaper still fills the whole screen.
- **The lyrics and a video's picture stay in sync with the sound wherever the system reports its
  output latency**: on a Mac, on Windows and with Bluetooth headphones. They used to appear early by
  that latency, about a fifth of a second on a Mac and more over Bluetooth. Linux and Android are
  unchanged.
- **The machine starts on Android again.** The previous build stopped at launch with "SDL C/Java
  version mismatch".

## [1.28.0] - 2026-11-27

### Changed

- **The package builder's song buttons come first in each row.** Play, the star, rename and the
  similar-song buttons are now between the checkbox and Artist, so they stay visible when a wide
  table scrolls sideways.

## [1.27.0] - 2026-11-25

### Added

- **On an LG television, a machine that cannot use the screen explains why in a notification**,
  instead of showing nothing. When a webOS 24 update left Developer Mode only partly set up, the
  notification explains how to fix it.
- **On an LG television the machine opens with its own launch screen**, the KM logo on the machine's
  dark background. It can also be started and stopped over DIAL, the protocol phones use to start
  apps on a television.

### Changed

- **On an LG television the machine's tile in the launcher is drawn at the sizes LG requires**, on
  the icon's own purple background, instead of being scaled down from a larger icon.

### Fixed

- **On a Samsung television, leaving the machine pauses the song.** Pressing Home or switching to
  another input no longer leaves it playing in the background, and no demo song starts while you
  are away.
- On a Samsung television, a song pauses when the voice assistant, an alarm or another player takes
  over the sound, and a song paused briefly resumes when the sound comes back.

## [1.26.0] - 2026-11-24

### Added

- **A remote's media keys control the song.** Play/Pause pauses and resumes, Play and Pause do only
  what they say, Stop stops, Next skips, Previous starts the song again, and Rewind and
  Fast-forward move ten seconds. This works with a keyboard's media keys too, and on Android TV.
- **The machine runs as an app on a Samsung television.** Download
  `karaokemachine-<version>-tizen.tpk` and install it with Apps2Samsung, which signs it for your
  television. Every kind of song plays, phones connect to it as to any other machine, and songs are
  entered on its own on-screen number pad. It has been tested on a 2025 television with Tizen 10.
  The manual's *On a Samsung television* has the steps.
- **The machine runs as an app on an LG television, unofficially.** Download
  `karaokemachine-<version>-webos.ipk` and install it in the television's Developer Mode with LG's
  developer tools. MIDI, MP3+G and video songs play, and phones connect to it as to any other
  machine. The television removes it when Developer Mode expires. It has been tested on a 2020
  television with webOS 5. The manual's *On an LG television* has the steps.

### Changed

- **A newly installed app downloads the recommended instrument bank.** On Android, Meta Quest,
  iPhone, iPad and Samsung televisions, the machine downloads it (262 MiB) the first time it starts,
  and then uses it. The screen shows the download while it happens. An app that is already
  installed keeps its bank; to switch, choose the recommended one on the SoundFont page.
- **Requesting a song that was sung earlier tonight no longer shows a question on the remote.** The
  request goes straight through. Requesting a song that is still waiting in the queue asks once, as
  before.

### Fixed

- **The first lyric line no longer shows the song's key signature.** Some files start their lyrics
  with a key signature such as `B=#####C=`, and the screen showed it in front of the first word.
  Rescan a library to remove it from the song list's preview.

## [1.25.0] - 2026-11-03

### Added

- **Menu > Install packages can install several packages at once.** Select as many as you like in
  the file browser, on Windows, macOS, Android, iPhone and iPad. The machine installs them one at a
  time and reports the result for each.
- **The Songs tab sets the folder that linked packages play from.** The **Linked packages** card
  has a field for it, on the machine's own page and in `km-admin`. Type the full path of the folder
  on the machine. The card warns you when that folder does not exist. The admin API offers the same
  at `/api/v1/admin/linked-packages/folder`.
- **The simple package builder can stop a build.** **Cancel** under the progress bar stops before
  the next song. Measuring each song's loudness is now an option you tick, in an **Advanced** panel
  that is closed by default.
- **The simple package builder can save a description file next to each package.** The
  `.kmspec.yaml` file lists the songs that went in and the folder they came from, and is saved even
  when the build is stopped.

### Changed

- **A folder with two copies of the same song can now be built.** The package builder leaves out
  the copy and lists it with the skipped songs; before, the whole build stopped. `km-pack build
  --skip-duplicates` does the same.
- **A package of MP3+G songs builds several times faster** when it measures loudness, because it
  measures several songs at once.

### Fixed

- **A song number typed into the remote's search finds the song.** Before, it searched the songs'
  lyrics instead.
- **The remote's waiting list updates when a song starts.** Before, it kept its old count until the
  page was reloaded.
- **A song whose length is not known shows no length in the remote**, rather than `0:00`, and the
  queue shows no wait time for it.
- **Downloads no longer trust the emSign ECC Root CA - G3** certificate, which the browsers removed
  after keys under it were found to be recoverable.

## [1.24.2] - 2026-10-15

### Changed

- **The host's tab needs its own code.** A guest's phone can skip and play a song now, but no longer
  shows the host's tab. The Access pane has a third code, *Code for the host's tab*. Give it to the
  host, who enters it on the Setup tab. The skip code now allows skipping and playing a song now,
  and nothing more.

## [1.24.1] - 2026-10-15

### Added

- **On an iPhone or iPad running the machine, you can choose songs without leaving it.** **Menu** at
  the top of the screen opens **Choose songs**, and the machine's own remote covers the screen while
  the song keeps playing behind it. **Install a package** in the same menu opens the Files browser.
- **A Windows or macOS machine has the same Menu.** Move the mouse over the window and **Menu**
  appears at the top. **Choose songs** opens the remote in the browser, and **Install a package**
  opens the file browser while the song keeps playing. *Show the Menu when the mouse moves*, on the
  General pane of the setup page, turns it off.
- **The Menu opens the setup page**, on Windows, macOS, Android, iPhone and iPad. **Set up the
  machine** opens it in the browser on a computer, and on top of the lyrics on a phone or tablet. It
  is available even when the remote is turned off.
- **`C` shows or hides the mouse pointer.** By default a window shows it and full screen hides it.
  `C` changes the setting for the mode you are in, and the machine remembers both.

### Changed

- **A guest's phone is a full remote by default.** Without a code it can request songs, queue them,
  skip, and change the key and tempo. Only the admin password can change the machine's settings. A
  machine set to *Ask for songs* is moved once to *All of that, skip and play now*. A venue can set
  *Ask for songs* again on the Access pane.

- **The recommended instrument bank now downloads from this project's own release page.** Its
  publisher replaces the file at the same address with each new version, and each replacement broke
  the download in every released version.

## [1.23.0] - 2026-10-14

### Added

- **A phone running the machine chooses songs without leaving it.** On an Android phone or
  tablet, **Menu** at the top of the screen opens **Choose songs**. The machine's own remote covers
  the screen, and the song keeps playing behind it. **Install a package** in the same menu opens the
  file browser. A television shows no menu.

- **A machine can keep the evening's queue and singers through a restart.** For a venue, turn on
  *Keep the queue and the singers* on the Singers and queue pane. After a power cut the machine
  starts with its queue, its singers and their waiting songs, and each phone keeps its singer. The
  song that was playing is first in the queue. The setting is off by default, so a home machine
  starts with an empty queue.
- **A package can list its songs without containing their files.** A *linked* package plays song
  files from a folder on the machine's disk, so songs already stored in a folder do not need a
  second copy. KM Simple Package and `km-package-builder` each have a checkbox that builds one, and
  so does `km-pack build --linked`. Package lists mark it as *linked*. In KM Simple Package the
  paths can start at a folder above the one you chose, and the form shows the first song's path.
- **A machine accepts linked packages only when you allow them.** The admin page has a
  **Linked packages** card on its Songs tab, and it is off by default. The folder the songs play
  from is `linked_packages.dir` in `settings.json`. Each package plays only from its own folder
  inside it, and the **Songs** tab shows that folder. A linked package the machine rejects is
  listed on the **Problems** tab, with the reason. Removing one deletes the package but keeps the
  song files.
- **A machine that kept the evening plays nothing until someone decides what to do.** Pressing
  `Space` at the machine continues the evening, and so does **Continue this evening** on the host's
  tab. Pressing `N` twice clears the list, and so does **Start a new evening**. The machine also
  keeps a backup from about a minute earlier, in case a power cut damages the list.
- **Videos, MP3+G songs and songs with recorded audio can change key and tempo.** The key and tempo
  buttons on the phone work for them as they do for a MIDI song. A song left at its original key
  and tempo sounds exactly as it did. This needs more processing power, so it is off by default on
  Android and iOS. The Playback pane of the admin page has a checkbox that turns it on or off.
- **Silence at the end of a song is skipped.** Some files continue in silence after the music
  stops; the machine now starts the next song at that point. A quiet passage in the middle of a
  song does not end it. To turn this off, untick **Skip the silence at the end of a song** on the
  Playback pane of the admin page.
- **The packaging tools can read a song from a zip file.** A `.zip` holding one MP3+G, UltraStar or
  LRC song is packaged as that song, with nothing to unpack first. A zip holding two songs is
  rejected with the reason, and any other zip is skipped.
- **The machine announces each queued song before it starts.** For five seconds the whole screen
  shows the title, the artist and the singer's name in large letters. A song with a long
  introduction starts playing behind the announcement, and a song with a short one waits only for
  the remaining time. A video or MP3+G song waits the five seconds in silence. Demo songs are not
  announced. The Playback pane of the admin page sets the length or turns it off.

- **A venue can make the singers take turns.** By default, songs play in the order they were
  requested. Choose **Singers take turns** under **Queue order**, on the Singers card of the admin
  page or of km-admin. The queue then holds one song for each singer. A singer's next song is added
  to the end of the queue when their current one starts. So someone who requests five songs sings
  one, then waits until everyone else has had a turn.
- **The phone's Queue tab lists your own songs.** Each one shows whether it is waiting, in the
  queue or started, and **✕** withdraws it, with no code needed.
- **A singer's name is reserved for the evening.** Two phones cannot use the same name. A name is
  optional, and a singer without one shows no name on the screen.
- **One phone can hold several singers.** The Setup tab adds another singer on the same phone and
  chooses who is singing.
- **A host can run the evening from a phone.** A phone with the skip code has a host's tab. The
  host can add a song for a guest without a phone, move a waiting song into the queue early, or
  decline it. The host can also move a singer to another phone, merge two names that belong to the
  same person, and remove a singer who has left. On a tablet or a laptop the tab uses the extra
  width: the queue appears beside the waiting songs, and the buttons are larger.
- **The manual has a chapter for a bar or a hall.** *Running a public night* lists the eight
  settings a venue changes, what a guest and a host each do, and two limitations of the network.
- **The host can close requests near the end of the night.** Phones then show that requests are
  closed. Songs already waiting still play, and the host can still add songs at the desk.
- **The host can start a new evening without a restart.** It clears the queue, the waiting songs
  and the singers, and the current song keeps playing.
- **Requesting a song that someone already has asks first.** A guest who requests a song that is in
  the queue, or that someone sang tonight, is asked to confirm once and can request it anyway.
- **The admin page sets the rules for singers.** The Singers and queue pane has a **Singers** card.
  It sets the queue order, and whether every singer must give a name. It also limits the number of
  singers per phone and the number of songs each singer can have waiting.
- **The queue on the machine's screen shows how many more songs have been requested.** Its header
  reads *3 songs waiting · 5 more requested*, so everyone can see how much singing is left.
- **Each queued song shows roughly how long until it starts.** The phone's Queue tab and the queue
  on the machine's screen both show `~4 min` or `< 1 min` beside each song. The time counts down as
  the current song plays.
- **Your own programs can register singers and request songs for them.** `POST /api/v1/singers`
  and `POST /api/v1/requests` do what a guest's phone does, and the host's tab has its own routes.
  The manual's API chapter lists them.

### Changed

- **By default, a guest's phone can request songs but not change the key.** A phone without a code
  can request songs. It cannot change the key, tempo, guide melody or music volume, and it cannot
  add a song without a singer. A machine set to *Queue songs* is moved to *Ask for songs*. To give
  every guest those controls again, open the Access pane of the admin page and choose the level
  above it. *Watch only* and *skip and play now* stay as you set them.
- **The This machine tab groups its settings into five panes, each named for its topic.** General
  holds the name, the screen language and the power options. Access holds the password,
  permissions and signing out. The others are Singers and queue, Playback and Developer. Linked
  packages is on the Songs tab. The machine's own page and km-admin show the same five panes.
- **The queue code gives the access level above requesting songs.** A phone with that code can add
  a song without a singer, which does not use anyone's turn, and can change key and tempo.
- **`POST /api/v1/queue` no longer accepts a `singer`.** It adds a song without a singer, and it
  rejects a request body that names one. A program that queued a song for a singer should now use
  `POST /api/v1/requests`.
- **The Queue tab shows a phone's own songs separately from the queue.** The list below them is
  headed *The whole queue*, under a thicker line. A song shows *Playing now* while it plays, and
  disappears from the phone's list when it ends. When singers take turns, a collapsed list below
  the queue shows every song waiting for its singer's turn.
- **The host's tab shows the current song, with its controls always visible.** Stop, skip, restart
  and pause are at the top. Each singer takes one short line, and their actions open from the ⋯
  button. The name box suggests the singers who are present, and tapping a singer's name fills it
  in. Below the controls, one tab holds the queue and the waiting songs, and the other holds the
  singers. A host's Songs tab has a 👤 on each song, which opens that tab with the song ready to
  add.
- **Once a name is saved, the Setup tab hides its box.** The tab shows the name, and **Change**
  opens the box again. The code box works the same way: the tab shows what the phone can do, and
  **Enter a code** opens the box. *Set this machine up* appears only on a phone with the skip code.
- **A phone with several singers chooses who is singing on the Songs tab.** The choice appears
  above the list, so the + on a song adds it for the singer shown there.
- **Each singer's name has its own colour.** It is the same colour in the queue, among the waiting
  songs and in the list of singers, so each singer's songs stand out.
- **The queue on the machine's screen gives the title more space.** A row shows the position, the
  title and the artist, and no song number. The singer's name takes only the space it needs. The
  *next:* line shows the singer's name in the same blue.

### Fixed

- **The recommended instrument bank installs.** Its publisher replaced the file, and the machine
  rejected the new one as damaged.
- **Each song starts at its own key and tempo.** Before, a song started in the key and tempo chosen
  for the song before it. A key set while nothing is playing still applies to the next song. The
  music volume, the guide melody and the lyric offset stay as you set them.
- **A phone that cannot skip no longer shows ▾ beside the current song.** The button opened
  controls that the phone could not use, so it did nothing.

## [1.22.0] - 2026-10-09

### Added

- **A Raspberry Pi can install the machine and its tools.** The release has every Linux file for
  arm64 as well: both `.deb` files, the tarball and the portable copy. They need Raspberry Pi OS
  based on Debian 13. They have not been tested on a Raspberry Pi, so picture, sound and
  performance there are untested.
- **The manual lists what each system asks during installation.** Its Installing chapter has a line
  for Windows, macOS, Android, Meta Quest, Debian and Ubuntu, and iPhone and iPad.
- **The README lists sites with karaoke files to download.** `km-site-pack` can make a package from
  each of them.

### Changed

- **The download page starts with one file for each platform.** Each row of the first table links
  to the full machine for one system. The table of every file is below it.
- **The curation tool shows a package's tags under its name**, so every name in the package list
  lines up.
- **`km-admin` asks for the machine's password only when it needs it.** The first page is for
  choosing a machine, and each row says whether this computer has its password. *Connect* signs in
  straight away when it does. A second page asks for the password when it does not, and *Enter a
  different password* opens that page to replace a saved one. The field for typing an address is
  under *Use another address*.

### Fixed

- **`km-admin` finds a saved password again after you pick another machine.** It asked for the
  password of a machine you had picked before, even though the password was saved.
- **The curation tool's delete prompt names the package.** It showed an internal ID that the tool
  generated, which does not appear anywhere in the package list.

## [1.21.2] - 2026-10-07

### Added

- **A portable copy for Windows and Linux.** Unpack `karaokemachine-portable` anywhere and run it.
  It includes every program, and each one keeps its settings and songs in the `data` folder inside.
  It does not read or write anything in your user profile, so it can run alongside an installed
  copy without changing it. The `packages`, `soundfonts` and `wallpapers` folders are already there,
  each with a note explaining what goes in it.
- **The portable copy explains how to set it up.** Rename one file to have the machine download the
  recommended instrument bank on its next start. A starter settings file shows the most commonly
  changed settings, and the folder's README lists each program's port. That settings file lets any
  phone on your network skip a song, play one now and change the queue.
- **Turn a website's song files into a package with one command.** `km-site-pack` reads the pages
  of a site you name and downloads the `.kar`, `.mid` and `.midi` files they link to. It opens
  `.zip` archives, and builds a package from the songs that have lyrics. It respects the site's
  `robots.txt` and waits between requests.
- **The curation tool's Folders page shows each folder's average suitability.** The average covers
  the same songs as the count beside it. It appears after the next scan that changes a file; until
  then a dash is shown.
- **The Folders page sorts by name, by number of songs or by suitability.** Click a column heading
  to sort by it, and click it again to reverse the order.
- **A lyric sync editor adds lyrics to a MIDI file.** `karaokemachine --sync song.mid --sync-words
  words.txt` plays the song while you press Space on each word. It saves a new `.kar` file and
  never changes the MIDI file. The review screen shows the lyrics as the machine displays them.
  There you can move a word, end it before a pause, or move every word onto the notes of the vocal
  line. Without a words file it opens the lyrics already in a karaoke file, and `--sync-continue`
  resumes from a partly finished file.
- **The editor shows a count-in before each sung line.** A bar fills while the vocal line is silent
  and is full when the singing starts, like the machine's bar before a line. While a word has not
  been tapped yet, the label above it says the vocal line is being detected.
- **The editor can save the lyrics as text.** Ctrl+T saves them as a `.txt` file next to the song,
  if there is not one already.
- **KM Song Sync starts the lyric sync editor from a web page.** `km-song-sync` lists the MIDI
  files of any folder you browse to. Paste a song's lyrics into the box, tick it, select the song,
  and press Start. With the box unticked it uses the text file next to the song, in any encoding.
  It installs with the other tools on Windows, macOS and Linux, and it is in the portable copy.
- **KM Song Sync sets a song's title, artist and language.** The page shows the values stored in
  the song, and your changes are saved in the synced file.
- **KM Song Sync finds a song by its file name, title or artist.** A tick in the Words column marks
  each song that has lyrics.
- **Folder browsers have a shortcut to your home folder.** On macOS they also have one for iCloud
  Drive, and one for each of Dropbox, Google Drive and OneDrive that is installed. KM Song Sync, the
  curation tool and KM Simple Package all show them.
- **The manual is on the website.** It has a chapter for each subject, a list of chapters beside the
  page, and a search across all of them.

### Changed

- **A word's highlight can stop before the pause after it.** When a karaoke file marks the end of a
  word with an empty event, the word's highlight stops there, instead of continuing through the
  pause to the next word.
- **The curation tool saves its output in a `_kmout` folder** inside your karaoke folder. It holds
  everything the tool makes from your songs.
- **Every song shows a count-in after a break.** A bar above the next line fills during a long pause
  and is full when the line starts. MIDI and `.kar` songs show it too, after the intro and after a
  solo of four bars or more.

### Fixed

- **The recommended instrument bank downloads again.** Its publisher replaced the file, and the
  machine rejected the new one. The machine now downloads the publisher's current release.
- **A failed bank download explains what to do.** The message on the screen tells you to try again,
  and then to update. The README in the installed copy and in the portable copy explains how to get
  the bank yourself.

## [1.20.0] - 2026-10-06

### Added

- **The package builder's song list can show each song's first words.** Tick *show first words* to
  add a column with the line the song book prints. The similar-names and same-words pages open with
  it ticked, so you can quickly tell apart two files matched as the same song.
- **KM Simple Package can leave out every song rated below 8 with one button.** The button is next
  to the song count and applies to every page. Songs without a suitability rating stay in, and you
  can add any song back by hand.

### Changed

- **Lyrics written in all capitals are shown in sentence case.** A screen of capitals is hard to
  read at singing speed. A credit line that uses mixed case stays as the file wrote it. Packages
  that are already built also show the new case.
- **A MIDI file uses its file name as the title when its own title is not a real title.** That
  covers a track named after an instrument, such as `Piano` or `BASS`, and an eight-letter
  abbreviation of the file name.
- **More songs get a guide melody.** Melody detection now finds a melody doubled in harmony, and one
  timed loosely against its lyrics. It also finds one in a file that stores its lyrics one letter at
  a time.
- **Every song links to a YouTube search**, in the package builder and on the remote. The search
  uses the title for a song with no artist, and the file name for a song with no title.
- **A saved filter in the package builder remembers its page.** It opens on the page where it was
  saved, and the rewrite button on its chip saves the page currently shown.
- **The rewrite button on a saved filter asks for confirmation.** Before, one misclick replaced a
  saved position.
- **KM Simple Package shows the page links above the song list as well as below it.**

### Fixed

- **A song keeps playing when headphones are disconnected.** The song moves to the device the
  system now uses and keeps its position, and it moves back when the headphones are reconnected.
  Before, the machine went silent until it was restarted.
- **KM Simple Package keeps your place when you keep or leave out a song.** Before, the page jumped
  to the bottom on every click of a checkbox.
- **A saved filter shows songs when the list has become shorter.** Before, it opened an empty page.

## [1.19.0] - 2026-10-02

### Added

- **The admin Sound tab sets the lyric timing.** A television that shows its picture late shows the
  lyrics after the music. Move them up to half a second earlier or later on the machine's own admin
  page or in `km-admin`, and the machine remembers the setting.
- **LRC songs: an LRC file next to an MP3 of the same name is played as a song.** A file that times
  each word gets the word-by-word highlight. A file that times only its lines highlights each whole
  line as it starts. A bar above the next line fills during a break, so you know when to come back
  in. The next line brightens just before it starts, so you see it coming. A package that contains
  an LRC song needs this release, and an older machine rejects the whole package.
- **A MIDI file that times its lyrics one line at a time is shown the same way.** Each line is
  highlighted as a whole, instead of being wiped across at a speed the file never set.
- **A folder can become a package without the curation tool.** KM Simple Package,
  `km-package-simple`, reads a folder and lists its songs, with each one's language and
  suitability. You can rename a song or leave it out, and a shift-click keeps or leaves out a whole
  range. A folder of more than 999 songs becomes several packages. Every package it writes is marked
  *uncurated*, and so is a package that `km-pack spec` describes from a folder.
- **KM Simple Package installs like the other tools.** The setup programs for Windows and macOS
  offer it, and the `karaokemachine-tools` package includes it on Linux. Its icon is the package
  builder's icon with a lightning bolt.
- **Uncurated packages are marked.** The machine's list of packages on the admin page, the remote's
  package list and the API mark them, and `km-pack inspect` and `check` print the mark. The
  television does not show it. The package builder keeps the mark on a package it imports, and
  every rebuild keeps it too.
- **Permissions, in four levels.** A phone can watch, queue songs, or also skip and play a song now.
  The admin can do everything. By default, anyone in the room can queue songs. The *This machine*
  tab sets what a phone without a code can do, and holds a code for queueing and a code for
  skipping. A guest enters a code on the remote's Setup tab, and the remote hides the controls that
  phone cannot use.

- **The machine runs on a Meta Quest, on a screen placed in your room.** It is a separate APK from
  the Android one, and it installs alongside it instead of replacing it, so a headset can have both.
  The room stays visible behind the screen, the controllers can reach the on-screen keypad, and
  every kind of song plays with the lyrics highlighted in time. Only the person wearing the headset
  sees the lyrics, so this suits one person practising rather than a group of singers. There is no
  way to use a microphone either, because a headset has no mixer.

- **On a Quest, you can place the screen anywhere.** It starts on the main wall of the room the
  headset scanned. Grab it with a hand or a controller to move it, and pull a corner to make it
  larger. It returns to the same place the next time you start the app. The headset asks once for
  permission to read the room layout. If you refuse, or the room was never scanned, the screen
  opens in front of you, and you can still move it by hand.
- **On a Quest, a small bar of buttons sits on the right of the screen.** It moves with the screen.
  Its buttons put the screen back on the wall, show the queue and open the window. The bar moves out
  of the way while a song plays.
- **On a Quest, one app shows the machine either in the room or in a window.** The Window button
  beside the screen moves it into a normal system window, and a button in the window moves it back.
  The app's tile in the library opens whichever you used last. Switching restarts the machine, so
  it is only possible when no song is loaded and the queue is empty; the window's VR Mode button
  appears only then. A song package opened from Files goes to whichever screen is running.
- **On a Quest, the queue appears beside the screen.** It is the same remote a phone uses, so you
  can search and add songs without holding a phone. A button under the screen hides it. It turns to
  face you wherever you put it, and you can resize it from a corner.

- **The package builder has a Folders page.** It lists the corpus by folder, with the number of
  distinct songs in each folder and its subfolders. Clicking a folder opens the song list filtered
  to that folder, and a song's page links each copy to the other songs in its folder. A scan that
  finds changes builds the folder list as its last step, which adds several minutes on a large
  corpus.
- **When nothing else names a song's language, it is detected from the lyrics.** When neither the
  file's header nor its lyric encoding indicates a language, the builder analyzes the lyrics. The
  result is used as the song's language, so you can filter, sort and package by it without
  classifying anything by hand. A result is used only when it is certain, so a song that cannot be
  identified stays blank instead of being guessed. A song's page shows the detected language and
  how confident the detection was. The first time an existing corpus is opened, every song is read
  once, with a progress display.
- **The browse bar can exclude languages**, as many as you like at once. This is the quick way to
  hide a folder in a language you do not read from every list. Songs with no detected language
  stay, and the filter changes nothing in the corpus.
- **A song can be played without its lyrics.** Some files have good music but a lyric track that is
  mistimed, contains the arranger's name and telephone number, or belongs to another song. The
  Advanced tab of a song's page now shows whether the machine displays its lyrics, and the
  television shows *no lyrics* in the corner. Lyrics are turned off automatically for a file whose
  words are all timed at the very start, or are credits, or are a chord chart. For any other file
  you decide, and your choice is kept through every rebuild. Video and MP3+G songs have their lyrics
  in the picture, so this setting does not apply to them.
- **Songs can be deleted in the package builder.** The Delete tab deletes the ticked rows, or
  everything a filter matches. It first shows how many songs that is, and how many of them are in a
  package. A deleted song appears only when the bar's *only deleted* filter is ticked, and scans no
  longer read its files, so a corpus full of bad rips no longer slows down every scan. No files are
  removed from the disk, the same tab restores a song, and a backup includes what you deleted.
- **The song list can show the problems the analysis found in each file.** Tick *show file
  warnings* and each row shows its warnings as chips next to its title. You can then spot files with
  no lyrics, with lyrics timed one line at a time, or with lyrics that stop halfway while scrolling
  down a page, instead of only on each song's page.
- **The suitability filter accepts any range you type into the address.** `suitability=2-5` shows
  the files rated 2 to 5, `suitability=9` only the 9s, and `suitability=7-` 7 and up. The dropdown
  still offers *any*, `8-10`, `5-7` and `<5`, the most common choices. A range you typed appears
  among them, selected, while it is in use. An invalid range, such as `7-3`, shows the whole corpus
  instead of an empty page.

### Changed

- **A phone without a code can queue songs but not interrupt them.** Skip, play now, pause, stop,
  restart, moving or removing a queued song, the demo song and the next picture now require the
  skip level. To give every phone those buttons, set the room level to *Queue, skip and play now* on
  the *This machine* tab. After the update, sign in to `/admin` again.
- **A grayed-out key, tempo or melody button on the phone explains why.** For a video song it says
  there is no key to change, and for a MIDI file with no melody line it says that no melody was
  found. When nothing is playing, the buttons show no explanation.
- **Changing a microphone needs the admin password.** Its name, gain, effects and mute moved to
  `PUT /api/v1/admin/mics/{id}`. Anyone can still read them at `GET /api/v1/mics`.
- **Songs with very little singing no longer rank above real songs.** A file with less than 45
  seconds of singing is rated 4 out of 10 or lower and counts as defective, so the package
  builder's default 8–10 filter leaves it out; the under-5 filter shows it. What counts is how long
  the lyrics last, not how long the file is, so the same rule catches a four-minute file with only
  one verse. The rule also applies to karaoke videos, MP3+G pairs and UltraStar songs, because a
  thirty-second video is a clip, not a karaoke track. The first scan after upgrading reads the whole
  corpus again to calculate the new rating, and `Recalculate suitability` does the same for a
  package.
- **The stream to a television now runs three or four seconds behind the machine**, so pause, skip
  and newly queued songs reach it sooner. If your `settings.json` already sets
  `stream.segment_seconds`, that value is kept; set it to `1` to get this. If an older television
  pauses to buffer, set it to `2` for smooth playback.
- **The `/watch/` page now runs less than half a second behind the machine.** It receives the stream
  over a WebSocket, so pause, skip and newly queued songs reach it almost immediately. A player
  using the playlist stays three or four seconds behind. If the page stutters on a television, open
  `/watch/?hls` to play the playlist instead.
- **A browser that cannot decode the stream says so.** The `/watch/` page names the missing H.264
  or AAC support and gives the address to open in VLC.

## [1.18.0] - 2026-09-18

### Added

- **The package builder can number a package's first volume even when it is the only one.** Tick the
  box under the volume name, and a package that will grow past 999 songs is named `vol1` from its
  first build. Its file then keeps that name when a second volume is added.

### Changed

- **The machine is called "Karaoke Machine" under its icon, and its streaming launcher is called "KM
  Stream".** Launchers on Android, iOS, Linux, Windows and macOS cut the single word
  "KaraokeMachine" in the middle. On Windows the Start menu folder and shortcuts use the new names,
  and on macOS the applications are `Karaoke Machine.app` and `KM Stream.app`. Upgrading removes the
  old shortcuts and applications.

## [1.17.0] - 2026-09-17

### Added

- **A karaoke player that works like a commercial home karaoke machine.** Pick a song by number, it
  plays, and the lyrics are highlighted in time. It runs full-screen on a television, and phones on
  the same network are the remotes. It runs natively on Windows, macOS and Linux, on Android, and on
  iPhone and iPad. On Debian it draws directly to the screen from a bare TTY, with no desktop
  installed.

- **Four kinds of song file are supported.** MIDI and KAR files in all three karaoke lyric formats
  in common use, and video songs in MP4 files. MP3+G pairs: an MP3 file with a `.cdg` file of the
  same name. UltraStar songs: the `.txt` file that UltraStar singing games use for timed lyrics, and
  the MP3 file it names. An MP3 file on its own cannot be played, because it has no lyrics.

- **Songs are installed as packages.** A `.kmpkg` file contains its own song numbers, titles,
  artists and analysis. Put one in the packages folder or drop it onto the machine's window, and it
  is installed without a restart.

- **Every song file has a suitability rating out of ten**, with a breakdown. Each file also records
  its language and the first line or two of its lyrics, so you can find the Portuguese songs in a
  catalog, and song lists show something people recognize a song by. Packaging detects the melody
  channel when it can do so confidently, and gives a reason when it cannot.

- **Lyrics are highlighted syllable by syllable, using the sequencer's own clock.** Key and tempo
  can be changed for each song, and the guide melody can be muted. A lyric timing offset in
  milliseconds can be adjusted during a song, because a television delays the picture while a mixer
  outputs the sound early. The offset moves only the highlight, never the audio, because the
  microphones are mixed into that audio.

- **A queue with singer names**, shown on top of whatever is playing, and wallpapers that change
  behind it with a crossfade. A zip file of images works like a folder of images.

- **A remote served at the machine's own address**, with a QR code on the idle screen: search,
  queue, now playing, and the controls the current song supports. It works on any phone on the
  network, with no app to install.

- **A standalone offline remote** that keeps its own copy of a machine's catalog, so browsing,
  searching and favorites work while the machine is switched off.

- **Streaming to a television in another room.** When started with `--stream`, the machine opens no
  window. Instead it serves what it would have shown (the lyrics, the wallpaper, the queue and the
  music) at one address. A smart television, a phone or a computer opens `/watch/`, and any playlist
  player can open `/stream/live.m3u8` without a browser.

- **One admin password, which the machine generates and shows on screen.** On first start it is a
  six-digit PIN, shown next to the address on the idle screen. Every change to the machine's
  settings requires it; nothing a singer does requires a password.

- **KaraokeMachine Admin finds pictures and instrument banks and sends them to the machine.** It
  finds photographs that keep the lyrics readable, measured in the exact part of the screen where
  the lyrics appear, and General MIDI banks from a list of sixty-three. It can also send a file you
  already have, which is the only way to give one to a machine running on a television box. The
  machine downloads none of these itself, because it may have no internet connection and should not
  hold your accounts.

- **A printable song book**, and a curation tool that turns a folder of files into a package. It
  scans, rates, names, numbers and corrects a corpus of a few hundred thousand files.

- **An HTTP API covering everything**, and discovery on the network. A development console is
  available without a password while the machine is in debug mode.

- **A demo mode, off by default.** After a minute with nothing playing, the machine starts a song by
  itself, and another when that one ends. Queueing a song stops the demo immediately, so nothing has
  to be skipped first.
