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
password-field = The password
password-placeholder = at least 4 characters

## Logging a tool in to the machine

login-yes = This program is logged in.
login-no = This program is not logged in, so nothing here can be changed yet.
login-needed = This machine asks for its password before anything can change. Type it here.
login-forgotten = This computer has forgotten that password.

## The machine

machine-name = Machine name
machine-where = Where to find it
machine-unreachable = Machine not reachable.
machine-open-hint = { $addresses ->
    [one] Open this on a phone to search and queue songs.
   *[other] Open one of these on a phone to search and queue songs.
 }
password-change = Change
password-change-warning = This machine has a password. Changing it signs out every browser, including this one.

## Songs

songs-add = Add songs
songs-empty = No songs yet. Add a package above.
column-package = Package
column-songs = Songs
column-numbers = Numbers
column-bank = Bank
column-move = Move
package-bank = Package { $package } bank
package-remove = Remove { $package }

## Sound

bank-add = Add a sound bank
bank-add-hint = A SoundFont decides what the instruments sound like. An .sf2 file, up to 1 GB.
banks-here = Banks on this machine
bank-use = Use this one
bank-bundled = came with the machine
bank-playing = playing
bank-remove = Remove { $bank }
column-file = File
column-size = Size
package-flag-uncurated = uncurated
package-flag-linked = linked
package-reads-from = Plays from { $folder }
package-reads-from-all = Plays from anywhere in the linked folder
column-version = Version
output-heading = Where the sound comes out
output-hint = The machine remembers this.
output-system = Follow the system
output-choose = Choose the output
output-save = Use this output
output-playing = Playing through { $device }.
output-is-system = what the system points at now
output-absent = not plugged in
output-changed = The sound comes out of { $device } now.
output-changed-system = The sound follows the system default now.
output-fell-back = The output that was chosen is not there, so “{ $device }” is playing instead.
output-show-all = Show every way of naming these
output-show-fewer = Show one row per output
output-busy = The output cannot be changed while a song is playing or waiting. Stop the music first.
output-none = This machine did not report any outputs.
level-heading = How loud the machine sends it
level-hint = Set this once, then use the amplifier’s own volume. Sending at full is usually right.
level-now = Sending at { $db } dB.
level-decibels = { $db } dB
level-choose = Choose the level
level-save = Use this level
level-change = Change the level
level-hide = Leave the level alone
level-changed = The machine sends at { $db } dB now.
level-deeper = The control goes quieter than the slider does.
level-none = This output has no level the machine can set. Whatever it is plugged into holds the volume.
level-unreadable = That level could not be read.
level-confirm-from = Now
level-confirm-to = After
confirm-level-heading = Turn the machine up?
confirm-level = This is the level going into the amplifier, and everything will be louder by the same amount. Turn the amplifier down first if the room is already set up.
confirm-level-button = Turn it up
lyric-offset-heading = When the words light up
lyric-offset-hint = Move the words earlier when they light up after the music on this television. The machine remembers this.
lyric-offset-none = The words light up with the music.
lyric-offset-early = The words light up { $ms } ms before the music.
lyric-offset-late = The words light up { $ms } ms after the music.
lyric-offset-choose = Choose when the words light up
lyric-offset-save = Use this timing
lyric-offset-unreadable = That timing could not be read.

## Pictures

picture-add = Add a pack
picture-showing = Showing now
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
upload-sending = Sending. Leave this page open until it finishes.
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
pictures-find-heading = Find some
pictures-find-hint = Search for photographs, check that words will read over them, and build a set to send.
pictures-find-link = Find pictures
banks-fetch-heading = Get one
banks-fetch-hint = Download a sound bank and send it, for a machine with no internet of its own.
banks-fetch-link = Get a sound bank
locale-save = Save
locale-changed = The screen is now in this language.
no-such-locale = This build does not have that language.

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
demo-hint = When nobody is singing, the machine plays a song it chooses, and then another.
demo-enabled = Enable demo mode
demo-persist = Keep this after a restart
demo-save = Save
demo-on-run = Demo mode enabled until restart.
demo-on-stored = Demo mode enabled, including after a restart.
demo-off-run = Demo mode disabled until restart.
demo-off-stored = Demo mode disabled, including after a restart.
demo-delay-label = Start after this many seconds of quiet
demo-delay-save = Save
demo-delay-saved = The machine will wait { $seconds } seconds. Saved for good, as a delay always is.
demo-delay-bad = That is not a number of seconds.

## The end of a song

# On the Playback pane, beside demo mode, because both cards say what the machine does when nobody
# is singing.
end-on-silence-heading = The end of a song
end-on-silence-hint = Some song files go on in silence after the music stops. The machine can end the song there and start the next one.
end-on-silence-enabled = End a song when the rest of it is silent
end-on-silence-save = Save
end-on-silence-on = The machine ends a song when the rest of it is silent.
end-on-silence-off = The machine plays every song to the end of its file.

# A recorded song is a video, an MP3+G song, or an UltraStar or LRC song. The hint names the cost,
# because the cost is the reason somebody turns this off.
adjust-recordings-heading = Key and tempo for recorded songs
adjust-recordings-hint = A video, an MP3+G song and a song with recorded audio can change key and tempo. The change needs more processing. Turn it off if those songs stutter on this machine.
adjust-recordings-enabled = Let recorded songs change key and tempo
adjust-recordings-save = Save
adjust-recordings-on = Recorded songs change key and tempo, from the next song.
adjust-recordings-off = Recorded songs play at their own key and tempo, from the next song.

## The announcement
#
# One Save for the switch and the length, so one confirmation covers both. The confirmation names
# the length the machine stored.
announcement-heading = Announcement
announcement-hint = Before a queued song starts, the screen shows its title and who sings it. A song with a long introduction plays under the card.
announcement-enabled = Announce each queued song
announcement-length-label = Show the card for this many seconds
announcement-save = Save
announcement-on = Each queued song is announced for { $seconds } seconds.
announcement-off = Queued songs start with no announcement.
announcement-length-bad = That is not a number of seconds.

## Power
#
# Only a Windows or macOS machine draws this card. The Menu's two items are named in the hint,
# because they are what somebody gives up by turning it off.
window-menu-heading = The Menu on the screen
window-menu-hint = When the mouse moves over the machine's window, a Menu button appears at the top. It opens the remote in a browser, or installs a package from a file. The keys and dropping a file still work with it off.
window-menu-enabled = Show the Menu when the mouse moves
window-menu-save = Save
window-menu-on = The window shows the Menu when the mouse moves.
window-menu-off = The window shows no Menu.

display-panels-heading = Interactive panels on the screen
display-panels-hint = Allow searching, queueing, and controlling playback directly on the machine's screen. Turn this off for a hosted public night where guests can reach the screen or mouse and host actions should stay behind the host code.
display-panels-enabled = Show interactive panels on the screen
display-panels-save = Save
display-panels-on = The screen shows interactive panels.
display-panels-off = Interactive panels on the screen are off.

updates-heading = Newer versions
updates-hint = The machine reads one small file from the release page to learn whether a newer version is out. It never installs anything: you install a new version the way you installed this one.
updates-found = Version { $version } is out.
updates-download = Download { $name }
updates-release-page = What is new, and every download
updates-skip = Skip this version
updates-checking = Checking now. Reload this page in a moment.
updates-failed = The release page could not be reached. Check the network and try again.
updates-current = This is the newest version.
updates-checked-on = Last checked on { $date }.
updates-check-now = Check now
updates-automatic = Check once a day
updates-save = Save
updates-declined = This run does not check on its own. Check now still works.
updates-check-started = Checking for a newer version. Reload this page in a moment.
updates-automatic-on = The machine checks once a day for a newer version.
updates-automatic-off = The machine checks only when you press Check now.
updates-skipped = Version { $version } will not be offered again. A newer one will.

# The card is absent altogether on a machine whose host has no power control, so none of these are
# ever shown beside a button that cannot work.
#
# The two are deliberately not parallel in weight. Restarting interrupts the evening for ten seconds
# and mends itself; shutting down ends it and needs somebody to walk to the box, which is why only
# one of them asks first.

power-heading = Power
power-restart = Restart the application
power-restart-hint = Some settings only take effect when the machine starts. This restarts it without touching the box.
power-shutdown = Shut the machine down
power-shutdown-hint = Do this before unplugging it, so nothing is lost.

confirm-shutdown-heading = Shut this machine down?
confirm-shutdown = The machine goes off. Somebody has to press its power button to bring it back.
confirm-shutdown-button = Shut it down

farewell-restart-heading = Restarting
farewell-restart = The machine is starting again. This page comes back on its own in a few seconds.
farewell-shutdown-heading = Shutting down
farewell-shutdown = The machine is going off. Press its power button when you want it again.

## Confirming a removal
#
# These pages exist because the thing they do cannot be undone. They name what goes, in a sentence,
# before the button that does it — so the prose is deliberately longer than anything on the singer's
# remote, and every one of them says what does *not* come back.

confirm-remove-heading = Remove “{ $name }”?
confirm-remove-button = Remove it
confirm-remove-package = Its { $songs ->
    [one] one song goes
   *[other] { $songs } songs go
 } from this machine, and the package file itself is deleted.
confirm-remove-bank = The bank file is deleted from this machine.
confirm-remove-bank-playing = This is the bank the machine is playing.
confirm-remove-picture = The picture file is deleted from this machine.

## What a page says when it cannot find what a URL named

no-such-package = There is no package by that name.
no-such-bank = There is no bank by that name.
no-such-picture = There is no picture by that name.
confirm-remove-picture-last = This is the last custom picture. The machine will use the default ones.
pictures-in-it = Pictures in it

## Prose the pages carry
#
# Longer than anything on the singer's remote, deliberately: this reader is deciding whether to do
# something, and the consequence is what they need before the button rather than after it.

password-new = New password
machine-name-hint = Machine name. Up to 63 characters.
machine-name-field = Name
pictures-bundled-hint = Default pictures. Adding your own replaces them.
picture-kinds-hint = A zip of pictures. JPEG, PNG and WebP inside it.
picture-showing-nothing = nothing yet
songs-add-hint = A package is one file carrying its own songs, numbers, titles and artists. Build one with the Package Builder, then send it here.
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
problems-refused-heading = Packages failing
problems-refused-hint = These package files are on this machine, but their songs could not be loaded.
problems-refused-empty = Every package was loaded.
problems-other-heading = Everything else
problems-other-empty = The sound and the pictures are working.
column-what-is-wrong = What is wrong
problems-delete = Delete the file
problems-delete-label = Delete { $file }
problems-go-there = More about this on its own tab
problems-choose-bank = Choose a sound bank
confirm-delete-heading = Delete “{ $file }”?
confirm-delete-button = Delete the file
problems-nothing-refusing = This fault no longer occurs. It has been fixed, or the file is gone.
problems-file-gone = The file is gone.

## Where the wallpapers on screen come from

pictures-from-owner = Your own pictures.
pictures-from-overlay = Local pictures.
pictures-from-bundled = Default pictures.
column-folder = Folder
confirm-delete-problem = The file is deleted from this machine.
confirm-delete-problem-rebuild = If you can build this package again, rebuilding and sending it fixes the problem rather than only removing the file.
pictures-from-setting = Pictures are coming from the folder set by wallpaper.dir in settings.json, which takes priority. Pictures added here will not be shown until that setting is removed.
factory-password-banner = This machine is still on the default password.
factory-password-change = Change it
factory-password-explained = This is the password the machine generated at its first start, and it is shown on the machine's screen. Once you change it, the screen stops showing it.
password-reset = Reset to a new PIN
sessions-heading = Signed-in devices
sessions-explained = Signs out every phone and browser, including this one, without changing the password.
sessions-reset = Sign out everywhere
access-heading = Who may do what
access-explained = A phone with no code gets the room level. A code raises a phone to its level. The password above opens everything.
access-room = With no code, anybody can
access-view = Watch only
access-request = Ask for songs
access-queue = Ask for songs, add a song out of turn, and change key and tempo
access-control = All of that, skip and play now
singers-heading = Singers
singers-explained = A phone asks for songs. These say the order they play in, and what the machine asks of a singer.
singers-queue-order = Queue order
singers-order-arrival = In the order asked
singers-order-turns = Singers take turns: one song for each singer in the queue
singers-name-required = Every singer gives a name
singers-max-per-device = Singers on one phone. Leave it empty for no limit.
singers-max-waiting = When singers take turns, songs one singer may have waiting behind the one in the queue
singers-save = Save
singers-saved = The machine now asks that of every singer.
keep-evening-heading = The evening after a restart
keep-evening-hint = A venue turns this on, so a power cut does not end the night. The machine then starts with the queue, the singers and their requests it had. It plays nothing until somebody presses play, and Start a new evening empties it.
keep-evening-enabled = Keep the queue and the singers when the machine restarts
keep-evening-save = Save
keep-evening-on = The machine keeps the evening when it restarts.
keep-evening-off = The machine starts each time with an empty queue.
linked-packages-heading = Linked packages
linked-packages-hint = A linked package holds no songs. It plays song files from one folder on this machine. Turn this on only for packages you built, or from somebody you trust.
linked-packages-folder = Folder for linked packages
linked-packages-folder-hint = The full path of the folder on the machine, for example /tunes/karaoke or D:\tunes\karaoke. Leave it blank to set no folder.
linked-packages-folder-save = Save the folder
linked-packages-folder-saved = The machine plays linked packages from that folder.
linked-packages-folder-saved-missing = Saved. That folder is not there, so the machine takes no linked package until it is.
linked-packages-folder-cleared = No folder is set. The machine takes no linked package.
linked-packages-folder-unset = No folder is set, so the machine takes no linked package yet.
linked-packages-folder-missing = The folder that is set is not there, so the machine takes no linked package yet.
linked-packages-enabled = Take linked packages
linked-packages-save = Save
linked-packages-on = The machine takes linked packages.
linked-packages-on-no-folder = Saved. The machine takes no linked package until a folder is set.
linked-packages-on-folder-missing = Saved. The machine takes no linked package until the folder that is set is there.
linked-packages-off = The machine takes no linked packages. The songs of any it had are removed when nothing is playing.
singers-number-bad = Type a whole number, or leave the first box empty.
access-queue-code = Code to add a song out of turn, and to change key and tempo
access-control-code = Code to do all of that, skip and play now
access-host-code = Code to do all of that, and to use the host's tab
access-code-set = set
access-code-unset = not set
access-code-clear = Clear
access-save = Save
debug-heading = Debugging
debug-explained = Lets the machine play a file directly from its own disk, and enables the debug settings that name individual files. Takes effect at the next restart.
debug-turn-on = Turn debugging on
debug-turn-off = Turn debugging off
switch-after-restart = This is set, and takes effect the next time the machine starts.
console-heading = Development console
console-explained = A page for whoever is working on this machine, at /dev/. Its own copy of the machine's controls needs no password, so anyone on this network can change anything while it is on. Needs debugging on as well. Takes effect at the next restart.
console-needs-debugging = The console is on, but debugging is off. It needs both.
console-turn-on = Turn the console on
console-turn-off = Turn the console off
performance-heading = Frame statistics
performance-explained = Draws what the machine measures about its own screen, over the picture. The same panel the F12 key draws, for a machine that has no keyboard. Takes effect immediately.
performance-turn-on = Draw the panel
performance-turn-off = Hide the panel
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
library-what = What this library is
library-name = Library name
library-packages = Packages
library-wallpaper-packs = Wallpaper packs
library-unreadable = The library's facts could not be read.
library-no-address = The library is not reachable on the network yet.
library-address-hint = Machines on this network find the library by themselves. Where a machine or a tool asks for an address, type one of these.
library-pin = Admin PIN
library-pin-hint = The library generated this PIN at its first start. It is the password for installing and removing until you set your own, and the library prints it in its console and its log at every start until then.
library-password-warning = Changing it signs out every browser and tool, including this one. Machines reading songs from the library are not affected.
library-name-hint = Machines show this name when they offer the library. Up to 63 characters.
autostart-heading = Start when I sign in
autostart-hint = On the computer this library runs on, it starts to its icon in the bar, with no window, when you sign in there. Machines then find it on the evening they need it.
autostart-enabled = Start the library when I sign in
autostart-save = Save
autostart-on = The library starts when you sign in.
autostart-off = The library no longer starts when you sign in.
autostart-needs-approval = Allow KaraokeMachine Library in System Settings, under General, Login Items. It starts at sign-in once you do.
read-password-heading = Who may read
read-password-is-open = Reading is open: any machine or tool on the network can read this library's songs and pictures.
read-password-is-set = Reading needs a password: machines and tools sign in before they read.
read-password-hint = Installing and removing always need the library's password above, whatever you choose here. A machine asks for the read password when its owner chooses this library.
read-password-limit = For now, a machine cannot play songs from a library with a read password: it copies the catalog and the pictures, and refuses each song when it is queued. Leave reading open for now.
read-password-save = Set the read password
read-password-clear = Open reading again
read-password-set = Reading now needs the password.
read-password-cleared = Reading is open again.
read-password-too-short = A password wants at least { $min } characters.
source-heading = Where the songs come from
source-now = Now
source-next = From the next start
source-library = The song library
source-local = This machine's own songs
source-address = Address
source-pending = The change takes effect when the machine starts again. Until then it keeps the songs and the queue it has. Each source keeps its own queue for when it comes back.
source-choose = Choose a song library
source-use-local = Use this machine's own songs
source-page-hint = A song library holds the household's packages on one computer, and every machine that uses it shows the same songs under the same numbers. This machine's own packages, catalog and banks stay as they are, and going back to them brings back exactly what it had.
source-password-heading = This library needs its read password
source-password-hint = The machine signs in once and keeps only what the library gives back. The password itself is kept nowhere.
source-password = Read password
source-sign-in = Sign in and use this library
source-found = Found on the network
source-found-none = No song library answered on the network. Type its address below.
source-found-off = This machine does not look on the network. Type the library's address below.
source-in-use = in use
source-use = Use this library
source-address-heading = By address
source-address-hint = The library's window shows its addresses. An address without a port takes the library's own.
source-back = Back to This machine
source-blank-address = Type the library's address.
source-chosen = From its next start, this machine takes its songs from { $name }.
source-unreachable = Nothing answered at { $address }.
source-not-a-library = Something answered at { $address }, and it is not a song library.
source-not-the-one = A different library answers at { $address } now. Look again, or type its address.
source-needs-password = { $name } needs its read password.
source-wrong-password = { $name } did not take that password.
source-failed = The library could not be used: { $why }
source-local-chosen = From its next start, this machine takes its songs from its own folders again.
factory-password-banner-library = This library is still on the PIN it generated.
