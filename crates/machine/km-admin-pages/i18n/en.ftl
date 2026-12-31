# What the owner's `/admin/` pages say.
#
# The source catalog: every message is written here first, in US English, and every other locale is
# a translation of this file. See `The prose and the names are US English`.
#
# **A different reader from the singer's remote.** This is whoever set the machine up, sitting down
# to it on purpose — so a sentence here may explain a consequence, where a toast on a phone may not.

## The pages

admin-title = Setting up the karaoke machine
tab-machine = This machine
tab-songs = Songs
tab-sound = Sound
tab-pictures = Pictures

## The panes on This machine

pane-general = General
pane-access = Access
pane-singers = Singers and queue
pane-playback = Playback
pane-developer = Developer
pane-singers-none = This machine has no singer settings.

## Signing in

sign-in = Sign in
password-field = Password
password-placeholder = at least 4 characters

## Logging a tool in to the machine

login-yes = This program is logged in.
login-no = This program is not logged in, so nothing here can be changed yet.
login-needed = Enter this machine's password to make changes.
login-forgotten = The saved password was removed from this computer.

## The machine

machine-name = Machine name
machine-where = Address
machine-unreachable = Machine not reachable.
machine-open-hint = { $addresses ->
    [one] Open this on a phone to search and queue songs.
   *[other] Open one of these on a phone to search and queue songs.
 }
password-change = Change
password-change-warning = Changing it signs out all browsers, including this one.

## Songs

songs-add = Add songs
songs-empty = No songs yet. Add a package above.
column-package = Package
column-songs = Songs
column-numbers = Numbers
column-bank = Bank
column-move = Move
package-bank = Sound bank for { $package }
package-remove = Remove { $package }

## Sound

bank-add = Add a sound bank
bank-add-hint = A SoundFont sets how the instruments sound. An .sf2 file, up to 1 GB.
recommended-bank-heading = Recommended sound bank
recommended-bank-offer = { $bank } ({ $size } MB) sounds better than the one that comes with the app.
recommended-bank-license = License: { $license }
recommended-bank-download = Download and use it
recommended-bank-not-now = Not now
recommended-bank-working = Downloading { $bank }: { $percent }%. Reload this page to see how far it is.
recommended-bank-started = The download started. The machine uses the sound bank when it is complete.
recommended-bank-declined = The machine does not ask about the sound bank again. You can download it here at any time.
banks-here = Sound banks on this machine
bank-use = Use this one
bank-bundled = built in
bank-playing = playing
bank-remove = Remove { $bank }
column-file = File
column-size = Size
package-flag-uncurated = uncurated
package-flag-linked = linked
package-reads-from = Plays from { $folder }
package-reads-from-all = Plays from anywhere in the linked folder
column-version = Version
output-heading = Audio output
output-hint = This setting is saved.
output-system = System default
output-choose = Choose an output
output-save = Use this output
output-playing = Playing through { $device }.
output-is-system = current system default
output-absent = not connected
output-changed = Sound now plays through { $device }.
output-changed-system = Sound now plays through the system default output.
output-fell-back = The chosen output was not found, so sound is playing through “{ $device }” instead.
output-show-all = Show all names for each output
output-show-fewer = Show one row per output
output-busy = You cannot change the output while a song is playing or queued. Stop the music first.
output-none = This machine reported no audio outputs.
level-heading = Output level
level-hint = Set this once, then use the amplifier’s volume control. Full level is usually best.
level-now = Output level: { $db } dB.
level-decibels = { $db } dB
level-save = Use this level
level-change = Change the level
level-hide = Keep the current level
level-changed = Output level set to { $db } dB.
level-deeper = The current level is below the slider's range.
level-none = This output has no adjustable level. Use the volume control on the device it is connected to.
level-unreadable = That level could not be read.
level-confirm-from = Now
level-confirm-to = After
confirm-level-heading = Raise the output level?
confirm-level = This is the level sent to the amplifier, so everything will get louder by the same amount. If the amplifier volume is already set, turn it down first.
confirm-level-button = Raise level
lyric-offset-heading = Lyric timing
lyric-offset-hint = If the lyrics are highlighted after the music on this TV, move them earlier. This setting is saved.
lyric-offset-none = Lyrics are highlighted in time with the music.
lyric-offset-early = Lyrics are highlighted { $ms } ms before the music.
lyric-offset-late = Lyrics are highlighted { $ms } ms after the music.
lyric-offset-save = Use this timing
lyric-offset-unreadable = That timing could not be read.

## Pictures

picture-add = Add a picture pack
picture-next = Next
picture-changes-every = Changes every
picture-interval = { $seconds ->
    [one] { $seconds } second
   *[other] { $seconds } seconds
 }
picture-interval-and-song = { $interval }, and when a song starts
picture-in-folder = In folder
picture-remove = Remove { $picture }

## Actions

action-add = Add
upload-sending = Uploading. Keep this page open until it finishes.
action-remove = Remove
action-rename = Rename
action-cancel = Cancel
action-on-screen = On screen
action-on-machine = On this machine

## Language

# The picker by which the owner sets what the *television* says.
#
# **The only language control on these pages, and it is not about these pages.** What language
# `/admin/` itself is in follows the browser and the `km_locale` cookie, which on the machine the
# singer's remote writes at `/` on the same origin — and on `km-admin` its own front door writes,
# from a key in that program's catalog. What the *screen in the room* says has no other way to be
# set but by hand in `settings.json`. So the heading says which one it is, plainly, because the
# likeliest misunderstanding of this whole feature is that the two are one thing.
locale-machine = Screen language

# The way back to a host's front door, which only a host that can be pointed at more than one
# machine draws: in the tab strip, and beside the sentence saying whether this program is logged in.
# What changes either -- an address box, a password field -- is on that door and not here.
machine-elsewhere = Different machine

# The two doors out to a host's own searching. Only a host that serves those pages draws them.
pictures-find-heading = Search online
pictures-find-hint = Search for photos, check that lyrics are readable over them, and build a pack to send to the machine.
pictures-find-link = Find pictures
banks-fetch-heading = Download online
banks-fetch-hint = Download a sound bank and send it to a machine that has no internet connection.
banks-fetch-link = Download a sound bank
locale-save = Save
locale-changed = The screen is now in this language.
no-such-locale = That language is not available in this version.

## Demo mode
#
# The two boxes are two different questions and the words have to keep them apart: one is about
# tonight and the other is about every night after it. The four confirmations say which of the two
# just happened, because "Saved." would leave somebody unsure whether they had changed the machine
# for an evening or for good.
#
# The hint no longer names the delay, because the box below it does. A sentence and a box saying the
# same number is one of them going stale the moment somebody edits the other.
demo-heading = Demo mode
demo-hint = Plays songs by itself when nobody is singing.
demo-enabled = Demo mode
demo-persist = Keep after a restart
demo-save = Save
demo-on-run = Demo mode enabled until restart.
demo-on-stored = Demo mode enabled, including after a restart.
demo-off-run = Demo mode disabled until restart.
demo-off-stored = Demo mode disabled, including after a restart.
demo-delay-label = Start after this many idle seconds
demo-delay-save = Save
demo-delay-saved = Demo mode will start after { $seconds } idle seconds. This setting is kept after a restart.
demo-delay-bad = Enter a number of seconds.

## The end of a song

# On the Playback pane, beside demo mode, because both cards say what the machine does when nobody
# is singing.
end-on-silence-hint = Some files run on in silence after the music ends.
end-on-silence-enabled = Skip the silence at the end of a song
end-on-silence-on = The machine moves to the next song as soon as the music ends.
end-on-silence-off = The machine plays every song to the end of its file, silence included.

# A recorded song is a video, an MP3+G song, or an UltraStar or LRC song. The hint names the cost,
# because the cost is the reason somebody turns this off.
adjust-recordings-hint = Applies to videos, MP3+G and other recorded songs. Turn off if playback stutters.
adjust-recordings-enabled = Allow key and tempo changes for recorded songs
adjust-recordings-on = Key and tempo changes apply to recorded songs, starting with the next song.
adjust-recordings-off = Recorded songs play in their original key and tempo, starting with the next song.

## The announcement
#
# One Save for the switch and the length, so one confirmation covers both. The confirmation names
# the length the machine stored.
announcement-heading = Announcement
announcement-hint = Shows the title and the singer before a queued song starts.
announcement-enabled = Announce each song
announcement-length-label = Seconds on screen
announcement-save = Save
announcement-on = Each queued song is announced for { $seconds } seconds.
announcement-off = Queued songs start without an announcement.
announcement-length-bad = Enter a number of seconds.

## Power
#
# Only a Windows or macOS machine draws this card. The Menu's two items are named in the hint,
# because they are what somebody gives up by turning it off.
window-menu-heading = On-screen menu
window-menu-hint = A Menu button appears when the mouse moves over the window.
window-menu-on = The Menu button appears when the mouse moves over the window.
window-menu-off = The Menu button is hidden.

display-panels-heading = On-screen panels
display-panels-hint = Shows search, queue and playback controls on the machine's own screen. Turn off if guests can reach it.
display-panels-on = Interactive panels are shown on the screen.
display-panels-off = Interactive panels are turned off.

updates-heading = Updates
updates-hint = Checks a small file on the release page. Nothing is installed.
updates-found = Version { $version } is available.
updates-download = Download { $name }
updates-release-page = Release notes and all downloads
updates-skip = Skip this version
updates-checking = Checking now. Reload in a moment.
updates-failed = The release page could not be reached. Check the network and try again.
updates-current = This is the newest version.
updates-checked-on = Last checked on { $date }.
updates-check-now = Check now
updates-automatic = Check once a day
updates-declined = Automatic checks are turned off for this session. You can still use Check now.
updates-check-started = Checking for a newer version. Reload in a moment.
updates-automatic-on = Updates are checked once a day.
updates-automatic-off = Updates are checked only when you press Check now.
updates-skipped = Version { $version } will not be offered again. Later versions will still be offered.

# The card is absent altogether on a machine whose host has no power control, so none of these are
# ever shown beside a button that cannot work.
#
# The two are deliberately not parallel in weight. Restarting interrupts the evening for ten seconds
# and mends itself; shutting down ends it and needs somebody to walk to the box, which is why only
# one of them asks first.

power-heading = Power
power-restart = Restart the application
power-restart-hint = Applies settings that need a restart.
power-shutdown = Shut down the machine
power-shutdown-hint = Do this before unplugging it.

confirm-shutdown-heading = Shut this machine down?
confirm-shutdown = The machine will turn off. Someone will need to press its power button to turn it back on.
confirm-shutdown-button = Shut down

farewell-restart-heading = Restarting
farewell-restart = The machine is restarting. This page will reload by itself in a few seconds.
farewell-shutdown-heading = Shutting down
farewell-shutdown = The machine is turning off. Press its power button to turn it back on.

## Confirming a removal
#
# These pages exist because the thing they do cannot be undone. They name what goes, in a sentence,
# before the button that does it — so the prose is deliberately longer than anything on the singer's
# remote, and every one of them says what does *not* come back.

confirm-remove-heading = Remove “{ $name }”?
confirm-remove-button = Remove it
confirm-remove-package = Its { $songs ->
    [one] one song is
   *[other] { $songs } songs are
 } removed from this machine, and the package file is deleted.
confirm-remove-bank = The bank file is deleted from this machine.
confirm-remove-bank-playing = This sound bank is in use. The built-in sound bank will be used instead.
confirm-remove-picture = The picture file is deleted from this machine.

## What a page says when it cannot find what a URL named

no-such-package = Package not found.
no-such-bank = Sound bank not found.
no-such-picture = Picture not found.
confirm-remove-picture-last = This is the last custom picture. The default pictures will be shown instead.
pictures-in-it = Pictures in this pack

## Prose the pages carry
#
# Longer than anything on the singer's remote, deliberately: this reader is deciding whether to do
# something, and the consequence is what they need before the button rather than after it.

password-new = New password
machine-name-hint = Phones and tools show this name.
pictures-bundled-hint = Default pictures. Adding your own replaces them.
picture-kinds-hint = A .zip file of JPEG, PNG or WebP pictures.
picture-showing-nothing = nothing yet
songs-add-hint = A package is a single file that contains songs with their numbers, titles and artists. Create one with the Package Builder, then upload it here.
songs-count = { $songs ->
    [one] { $songs } song
   *[other] { $songs } songs
 } in { $packages ->
    [one] { $packages } package
   *[other] { $packages } packages
 }.
page-title = { $machine } — setup

## The Problems tab
#
# The one tab that is always in the bar whether or not it has anything to say, so its empty states
# are load-bearing rather than decoration: a page that says nothing reads as broken where a page that
# says everything is fine reads as a machine that is fine.

tab-problems = Problems
problems-refused-heading = Packages that failed to load
problems-refused-hint = These package files are on this machine, but their songs could not be loaded.
problems-refused-empty = All packages loaded.
problems-other-heading = Other problems
problems-other-empty = The sound and the pictures are working.
column-what-is-wrong = Problem
problems-delete = Delete the file
problems-delete-label = Delete { $file }
problems-go-there = Open its tab for details
problems-choose-bank = Choose a sound bank
confirm-delete-heading = Delete “{ $file }”?
confirm-delete-button = Delete the file
problems-nothing-refusing = This problem is resolved. It was fixed, or the file was removed.
problems-file-gone = The file no longer exists.

## Where the wallpapers on screen come from

pictures-from-owner = Your own pictures.
pictures-from-overlay = Local pictures.
pictures-from-bundled = Default pictures.
column-folder = Folder
confirm-delete-problem = The file is deleted from this machine.
confirm-delete-problem-rebuild = If you can, rebuild this package and send it again. That fixes the problem instead of only removing the file.
pictures-from-setting = Pictures are coming from the folder set by wallpaper.dir in settings.json, which takes priority. Pictures added here will not be shown until that setting is removed.
factory-password-banner = This machine is still using its default password.
factory-password-change = Change it
factory-password-explained = This PIN was created when the machine first started. It is shown on the machine's screen until you change it.
password-reset = Generate a new PIN
sessions-heading = Signed-in devices
sessions-explained = Signs out all phones and browsers, including this one. The password does not change.
sessions-reset = Sign out everywhere
access-heading = Permissions
access-explained = What a phone without a code can do. The admin password allows everything.
access-room = Without a code
access-view = View only
access-request = Request songs
access-queue = Request songs, add songs out of turn, change key and tempo
access-control = All of the above, plus skip and play now
singers-heading = Singers
singers-queue-order = Queue order
singers-order-arrival = In the order requested
singers-order-turns = Singers take turns
singers-name-required = Require a singer name
singers-max-per-device = Singers per phone
singers-max-waiting = Songs waiting per singer
singers-save = Save
singers-saved = Singer settings saved.
keep-evening-heading = After a restart
keep-evening-hint = Keeps the evening going after a power cut. Nothing plays until someone presses Play.
keep-evening-enabled = Keep the queue and the singers
keep-evening-on = The queue and singers are kept after a restart.
keep-evening-off = The queue starts empty after each restart.
linked-packages-heading = Linked packages
linked-packages-hint = A linked package does not contain song files. It plays them from a folder on this machine instead. Only allow linked packages you built yourself or got from someone you trust.
linked-packages-folder = Folder for linked packages
linked-packages-folder-hint = The full path to the folder on this machine, for example /tunes/karaoke or D:\tunes\karaoke. Leave it blank for no folder.
linked-packages-folder-save = Save the folder
linked-packages-folder-saved = Linked packages will play from this folder.
linked-packages-folder-saved-missing = Saved, but this folder does not exist. Linked packages will not work until it does.
linked-packages-folder-cleared = The folder was cleared. Linked packages will not work without one.
linked-packages-folder-unset = No folder is set, so linked packages will not work yet.
linked-packages-folder-missing = The folder does not exist, so linked packages will not work yet.
linked-packages-enabled = Allow linked packages
linked-packages-on = Linked packages are allowed.
linked-packages-on-no-folder = Saved. Linked packages will not work until you set a folder.
linked-packages-on-folder-missing = Saved. Linked packages will not work until the folder exists.
linked-packages-off = Linked packages are not allowed. Songs from linked packages already added are removed when nothing is playing.
singers-number-bad = Type a whole number, or leave the first box empty.
access-queue-code = Code for adding songs out of turn
access-control-code = Code for skip and play now, as well as adding out of turn
access-host-code = Code for the host's tab
access-code-set = set
access-code-unset = not set
access-code-clear = Clear
access-save = Save
debug-heading = Debugging
debug-explained = Plays files straight from the machine's disk. Takes effect at the next restart.
switch-after-restart = Takes effect at the next restart.
console-heading = Development console
console-explained = A page at /dev/ that does not require a password while it is on. Debugging must also be on. Takes effect at the next restart.
console-needs-debugging = The console is on, but debugging is off. Turn on both to use the console.
performance-heading = Frame statistics
performance-explained = Draws the frame statistics over the picture, like the F12 key.
songs-uncounted = could not be counted

# What went wrong reaching the machine, for the host that has to reach one over a network.
#
# **Keyed by a code rather than by a sentence**, which is the arrangement `km-remote-pages` already
# keeps: the program that finds out about the fault may be talking to a machine in another language,
# and the page doing the rendering is the one that knows what its reader speaks. A refusal the
# machine worded itself is not in here at all -- `AdminError::Refused` carries it through untouched,
# because the machine is the authority on what a name may be and a second opinion here would be a
# second thing to keep in agreement with it.
#
# These three are listed in `machine::ERROR_KEYS` as well, and a test asserts the two agree -- they
# are a `match` rather than `msg("…")` calls, so `words`' scanner cannot see them.
error-offline = This machine is not answering.
error-unauthorized = This machine requires a password.
error-not-found = Not found.

# A song library's own page: the Library tab in place of This machine, and the few words the shared
# tabs say differently on a host with no screen and no sound.
tab-library = Library
action-in-library = In this library
library-what = This library
library-name = Library name
library-packages = Packages
library-wallpaper-packs = Wallpaper packs
library-unreadable = Could not read the library's details.
library-no-address = Not on the network yet.
library-address-hint = Machines find this library automatically. If asked for an address, enter one of these.
library-pin = Admin PIN
library-pin-hint = Use this as the password until you set your own. It is also written to the library's log each time it starts.
library-password-warning = Signs out all browsers and tools, including this one. Machines can still read from the library.
library-name-hint = Machines show this name when they offer the library.
autostart-heading = Start when I sign in
autostart-hint = Starts as an icon in the system tray or menu bar, with no window, so machines can find it.
autostart-enabled = Start the library when I sign in
autostart-on = The library starts when you sign in.
autostart-off = The library no longer starts when you sign in.
autostart-needs-approval = Allow KaraokeMachine Library in System Settings, General, Login Items.
read-password-heading = Read access
read-password-is-open = Anyone on the network can read
read-password-is-set = Reading requires a password
read-password-hint = Installing and removing always require the admin password above. A machine asks for this password when it connects to this library.
read-password-save = Set the read password
read-password-clear = Remove the read password
read-password-set = Reading now requires the password.
read-password-cleared = Anyone on the network can read again.
read-password-too-short = The password must be at least { $min } characters.
source-heading = Where the songs come from
source-now = Now
source-next = After the next restart
source-library = The song library
source-local = This machine's own songs
source-address = Address
source-pending = The change takes effect after the next restart. Until then, the current songs and queue stay as they are. Each source keeps its own queue, which comes back when you switch back to it.
source-choose = Choose a song library
source-use-local = Use this machine's own songs
source-page-hint = A song library keeps your packages on one computer, and every machine that uses it shows the same songs with the same numbers. This machine's own packages, catalog and sound banks are not changed, so switching back restores exactly what it had.
source-password-heading = This library needs its read password
source-password-hint = The machine signs in once and keeps only the access the library grants. The password itself is not saved.
source-password = Read password
source-sign-in = Sign in and use this library
source-found = Found on the network
source-found-none = No song library answered on the network. Type its address below.
source-found-off = Network discovery is off on this machine. Type the library's address below.
source-in-use = in use
source-use = Use this library
source-address-heading = By address
source-address-hint = The library's window shows its addresses. If you leave out the port, the library's default port is used.
source-back = Back to Songs
source-blank-address = Type the library's address.
source-chosen = After the next restart, this machine will use songs from { $name }.
source-unreachable = Nothing answered at { $address }.
source-not-a-library = The device at { $address } is not a song library.
source-not-the-one = A different library is now at { $address }. Search again, or type the library's address.
source-needs-password = { $name } requires a read password.
source-wrong-password = { $name } did not accept that password.
source-failed = The library could not be used: { $why }
source-local-chosen = After the next restart, this machine will use its own songs again.
factory-password-banner-library = This library is still using its generated PIN.
action-close = Close
group-screen = Screen
group-songs = While a song plays
singers-max-per-device-hint = Leave empty for no limit.
singers-max-waiting-hint = Applies when singers take turns.
action-from-library = From the song library
songs-from-library-hint = These come from a song library. Add, move and remove them there.

# The licenses of the application, and of the libraries, fonts and sounds in it.
licenses-link = Licenses
licenses-about = The licenses of KaraokeMachine, and of the libraries, fonts and sounds in it. Tap a name to read its license.

# The address is the policy in this language, on the project's site.
privacy-link = Privacy policy
privacy-url = https://rrgmc.github.io/karaokemachine/docs/privacy.html
