# The library server

A household with several machines installs every package on every one of them. These decisions
put one copy on one computer instead. How it is built is in
[`api.md`](../architecture/api.md#the-routes-a-library-shares) and
[`persistence.md`](../architecture/persistence.md#a-machine-on-a-library).

## One library serves every machine in the house

**`km-library` holds packages and wallpapers, and a machine can take its songs from it instead of
from its own folders.** Installing a package once makes it available on every machine that uses the
library. A machine that holds a package of its own is unaffected.

**It is a program of its own, with no screen and no sound.** It needs the catalog, the package
reader and the API, and nothing that draws or plays. So it runs on a computer with no television,
such as a desktop in another room or a Linux box in a cupboard, and starts no audio device.

**It is for the home network only**, on the judgment
[`Network reach`](api-and-network.md#network-reach) already makes about the machine. It binds
`0.0.0.0` so that machines can reach it, and it takes the next port, 8183, by
[`The ports are adjacent, and the order is the order they arrived`](api-and-network.md#the-ports-are-adjacent-and-the-order-is-the-order-they-arrived).

**It takes the machine's routes for installing, listing and removing packages and wallpaper packs,
with the same meaning**: `GET /packages` and `GET /wallpapers` to list them,
`POST /admin/packages/upload`, `POST /admin/packages` and `POST /admin/wallpapers` to install,
`POST /admin/packages/rescan`, and `DELETE /admin/packages/{id}` and `DELETE /admin/wallpapers/{id}`
to remove. `km-admin`, `km-package-builder` and any other client then manage a library over the
network as they manage a machine, and none of them needs to know which one it is talking to.

## On a desktop the library lives in the icon bar, and its window manages it

**On Windows and macOS the library is an icon in the bar, with a small window behind it.** The
window says what the library is and whether it is well: its name, its address, its PIN while it is
the generated one, and how many packages and wallpaper packs it holds. It also has what the library
could not install. From it the owner installs, removes and inspects packages and wallpaper packs.

**The window is the owner's page, served by the library.** `km-admin-pages` already has two hosts,
the machine and `km-admin`. The library is a third, serving the Songs and Pictures tabs and the
Problems tab, and nothing that belongs to a machine with a screen and sound. One page set keeps
"install a package" the same act in every program.

**`km-admin` manages a library too, with fewer tabs than a machine.** Its front door lists
libraries beside machines. It finds them on the network the way it finds machines, by browsing
`_kmlibrary._tcp` beside `_karaokemachine._tcp`, and an address typed in still works for either.
Opened on a library, it shows the Songs and Pictures tabs, where the
owner installs, lists and removes packages and wallpaper packs, and the Library tab. It shows
nothing a library does not have: no Sound tab, no screen language, no microphones, no rotation, no
password reset. Its searching for pictures sends to a library as it sends to a machine. It goes
through the routes above, so a library on another computer is managed from here exactly as the
library's own window manages it.

**Closing the window leaves the library running, which is the exception to
[`A running server has an icon in the bar`](interface.md#a-running-server-has-an-icon-in-the-bar).**
That decision makes closing the window quit, because a program somebody thinks they closed must not
go on running unseen. The library is the opposite case. It is a service that machines in other rooms
depend on for the whole evening, and somebody closing its window wants it out of the way, not gone.
The icon is there from the first start, so it is never running unannounced. `Quit` on the icon's
menu stops it.

**On Linux it runs without an icon or a window**, for the reason that decision gives: the tray's
only backend there links the library that the desktop feature refuses. The owner's page is reached
in a browser at the library's address.

## The library can start when its owner signs in

**A library that has to be started by hand is off on the evening it is needed.** So both the setup
and the library's window offer to start it at sign-in, and it starts to its icon with no window.

**The program owns the registration, and everything else asks it.** `km-library --autostart on` and
`off` make and remove it, as `--register` already owns the file associations that the Windows
setup asks for. The setup and the window's checkbox both call it, so there is one definition of
what "starts at sign-in" writes and one way to take it back. Uninstalling removes it.

| Platform | What it writes | Where it is offered |
|---|---|---|
| Windows | a value under the current user's `Run` key | a task in the setup, unticked by default, and the window |
| macOS | a login item through `SMAppService` | the window, and once at the first start |
| Linux | a systemd unit the `.deb` installs, disabled | `systemctl enable`, named in the manual |

**The Windows setup leaves the sign-in task unticked.** *Everything* installs the library on every
computer that takes the full setup, most of which will never hold the household's songs, and a
program that starts at every sign-in is its owner's choice, not the setup's. Ticking the box, or the
window's checkbox later, is that choice.

**The Windows setup's finish page does not offer to start the library.** It is an advanced program,
and that page is read by somebody who wants the machine. The sign-in task starts it at the next
sign-in, and the Start menu starts it now.

**On macOS the setup cannot do it.** The `.pkg` installs as root, and a login item belongs to one
user and is registered by the app itself. So the first start asks once, with the same checkbox the
window keeps.

**On Linux it is a service, not a login.** The box a library runs on there has nobody signing in,
so it starts with the computer. The unit ships disabled, because installing a package should not
by itself open a port on the network.

**The checkbox reads the registration, not a setting.** Whether the library starts at sign-in is a
fact the operating system holds, and the owner can change it there too. A copy in `settings.json`
would be a second answer that could disagree.

**The checkbox is *Start when I sign in*, on the Library tab, and `km-admin` draws it too.** Opened
on a library, `km-admin` manages it as the library's window does, so the same box reads and sets
the registration on the computer the library runs on, through the library's admin route. Where that
computer has no sign-in to start at, the box is not drawn, and the sentence saying what to do
instead is.

**What the registration starts is the run that made it.** On Windows the `Run` value is the windowed
`km-library` with `--background`, which is what starts it to its icon, and with `--data-dir` when the
run that registered had one, so the same library starts. A value Task Manager switched off counts as
off. A macOS login item takes no arguments, so the app tells a login launch apart by its own launch
event. **On Linux `--autostart` registers nothing**: it names `systemctl enable` and exits with an
error, so a script that expected a registration notices.

## On Linux the library is a package of its own

**`karaokemachine-library` is a third `.deb`, beside the machine's and `karaokemachine-tools`.** The
tools package Depends on the machine, which brings SDL, the GPU stack, the fonts and the appliance's
own unit, and a box that holds songs in a cupboard needs none of them. The library's package Depends
only on what `km-library` links, so it installs alone on a server, a NAS or a Raspberry Pi.

| What | Where |
|---|---|
| the program | `/usr/bin/km-library`, built without the `desktop` feature |
| the unit | `km-library.service`, installed **disabled** |
| the user it runs as | `km-library`, a system user the package makes and keeps on removal |
| its files | `/var/lib/km-library`, kept on removal and on purge |
| the address | `0.0.0.0:8183`, the program's own default |

**A system user of its own**, not the machine's `karaoke`: a library box usually has no machine on
it, and the songs it holds are not the business of a desktop session's user. **Purge keeps the
songs** for the reason uninstalling everywhere else does: a package is the program, and the
library's packages and pictures are the household's.

On Windows and macOS the library is one more program in the full setup, the way every other one is.
The Windows setup does not stop a running library before it updates or removes it; Restart Manager
asks to close it, as it does for every other program there.

## SoundFonts stay on each machine

**The library holds packages and wallpaper packs, and no instrument banks.** A machine needs its bank
before its first note, including on an evening when the library is switched off, and a bank is
chosen per machine.

## A machine takes its songs from its own folders or from one library, never both

**`library.source` is either `local` or one library, named by its id.** A mix of the two would be
two allocators assigning banks to one catalog, and the
[`same package gets the same numbers on every machine`](packaging.md#a-packages-bank-comes-from-its-id-and-from-nothing-else)
guarantee would then depend on which source a package arrived from.

**Switching is the owner's act, on the owner's page**, behind the admin password, and it goes both
ways. Switching back to `local` brings back exactly what the machine had.

**The two modes write no file in common.** Library mode writes only below `library/<library id>/`
in the data directory: its catalog copy, its cache of song bytes, its wallpaper packs and its token.
Nothing in library mode writes the local `library.sqlite`, the `packages` and `wallpapers` folders,
or `settings.package_banks`, and local mode never writes below `library/`. A mode that wrote the
other's files would make switching back a repair instead of a return. The one write across the line
is the switch itself: choosing a library keeps its token in that library's folder, below
`library/`, at the moment of choosing.

## Switching takes effect when the machine starts again

**The owner chooses on the owner's page, and the machine goes on as it is until its next start.**
The *Songs* tab opens with a section, **Where the songs come from**. It says what the songs come from now and,
when the owner has chosen something else, what they come from from the next start, with a line
saying the change waits for the machine to start again. **Choose a song library** opens a page
listing the libraries found on the network, with a box for an address, and **Use this machine's own
songs** goes back.

**The section is on *Songs* because it decides what that tab is.** It sat on *This machine* at first,
which left *Songs* offering controls that were refused on every row of a library's list.

**On a library, *Songs* lists the library's packages and offers nothing to change them.** No
**Add songs**, no **Move**, no **Remove**, and no **Linked packages** section. Each of these is refused
while the machine runs on a library, by the rule above, so the control is left out rather than drawn
to be refused. The decision is on what this run uses, not on what the next start will.

**A live switch was the alternative, and it was declined.** A song number means a different song
in each mode, so switching under a running machine would have to replace the catalog, the queue,
the kept evening and the copying all at once, in the middle of whatever was playing. A restart does
all of that already, and the evening each mode keeps waits for it.

**Where the machine can restart itself, the card offers it.** On the appliance, which runs under a
supervisor, **Restart the application** sits beside the waiting line. Anywhere else the owner closes
the machine and starts it again, as after any other change that is read at the start.

**A library is asked before it is chosen, and nothing is written for one that is refused.** It has
to answer as a song library. One picked from the list has to answer with the id it was found under,
so a different library at that address is never adopted. One that wants its read password is not
chosen until it has been given. Then `library.source` names it, and `library.address` holds where it
answered.

## The owner gives a machine a library's read password on its owner's page

**The password box appears only when the chosen library says it wants one.** The machine spends the
password at once, signing in to the library, and keeps only the token it gets back, in that
library's folder. The password itself is written nowhere, so a settings file copied off the machine
carries no password. A password the library refuses is said, and nothing is chosen.

**A token the library stops taking asks for the password again.** When the owner changes the
library's read password, a machine following it keeps the copy it has and says in its log that the
library needs its password. Choosing the same library again on the card, with the new password,
replaces the token.

**What a song number refers to belongs to the mode, so the kept evening does too.** A queue saved by
[`The machine can keep the evening across a restart`](api-and-network.md#the-machine-can-keep-the-evening-across-a-restart)
holds numbers. It is kept per mode, so an evening saved on the library does not come back as songs
from the local catalog. Settings that are not about the catalog, such as the name, the password,
the display and the sound, are one machine's settings whichever mode it is in.

## Each machine keeps a copy of the library's catalog, and searches the copy

**The library owns the catalog. A machine holds a read-only copy and answers every search from
it.** The copy follows the library's `catalog_version` and pages through `export_after`, which is
how the offline remote already copies a machine's catalog
([`Mirroring the catalog`](../architecture/remote.md#mirroring-the-catalog)).

**Searching on the library was the alternative, and it was declined.** The television's song list,
dialing a number, the phone remote's search and the song book all read the catalog directly. Every
one of them would need an interface with a network implementation behind it. A list typed into on a
television would make a round trip per key, and a library switched off would leave a machine with
nothing to show.

**The library still answers every search itself, through the machine's own routes.**
`GET /api/v1/songs` with all its filters, a single song, its words, the artists, languages, tags
and letters, the export and the song book, with the same DTOs. A phone, a script or a tool can then
browse the library without a machine switched on. What is declined is a *machine* asking the library
for each search, not the library being able to answer one.

**The copy is replaced, never edited.** A machine changes nothing in it. A copy whose library id
does not match the one the machine follows is thrown away and fetched again, as the offline remote
does when it is pointed at another machine.

## The library assigns the banks

**A package's bank is chosen once, by the library, and every machine shows the same number for the
same song.** The library runs the allocator in
[`A package's id asks for a bank; the machine assigns one`](packaging.md#a-packages-id-asks-for-a-bank-the-machine-assigns-one),
and the copy carries the result. One printed song book is then right in every room.

**Moving a bank is a library operation.** On a machine using a library,
`PUT /api/v1/packages/{id}/bank` is refused with `library_owns_banks`, because the machine does not
own the number. The code is there so a tool that manages machines and libraries alike can send the
move to the library.

## A song's bytes are fetched when it is queued

**A machine on a library fetches a song when it enters the queue, into a bounded cache, and plays it
from there.** A MIDI file, a `.cdg` and a lyric timeline are fetched whole. An MP3+G song's audio is
fetched whole, because it is a few megabytes. A video's opening is fetched, and the rest is read by
range while it plays.

**A video's opening is its first 32 MiB, and playing keeps 16 MiB ahead.** That is about half a
minute at a karaoke video's bit rate. The amounts are bytes, not seconds, because the cache and the
range reads count bytes. While a video plays, a background reader stays that far ahead of the
decoder, so the decoder never waits on the network itself. A slow read uses up the lead instead of
showing as a stutter.

**A video whose library stops answering ends there.** The reader keeps trying while the lead
lasts. When it runs out, the song stops as if it had reached its last frame, the screen says "The
song library is not responding", and the evening goes on to the next song. A video further down the
queue that the library cannot serve when its turn comes is skipped with the same notice, so it never
plays only its opening.

**A song counts as cached only when all of it is.** A video that has only its opening in the cache
needs the library, and is refused with `library_offline` while the library does not answer. A video
played to its end is wholly in the cache until the cache's bound evicts it.

**A song the library cannot serve is refused at the queue, not at the microphone.** A failure that
lands on a person standing up to sing is
[the worst way for a karaoke machine to be wrong](packaging.md#the-catalog-is-what-the-folders-hold).
Queuing is the last moment the failure can still land on the phone that asked.

**The library serves a package as one file, by byte range.** A machine opens the package over the
network the way it opens a local one, so the reader for manifests, graphics, timelines and media
windows is one piece of code. A linked package's files are served by path, below the package's own
folder, with the checks in
[`A linked file is read only from inside one folder`](packaging.md#a-linked-file-is-read-only-from-inside-one-folder)
applied by the library before it opens anything.

## A library that does not answer leaves the copy in place

**A machine whose library does not answer keeps its copy, and queues only what is already
cached.** The catalog stays browsable and every number still dials. A song that would need the
library is refused at the queue with `library_offline`, which the remote words as "The song library
is not reachable."

**This does not reopen [`No removable media`](foundations.md#no-removable-media).** That decision
refuses reasoning about a *folder* that is gone. A library is a server, and a server that does not
answer is the same absence the remote already handles for a machine: absence is never evidence, and
nothing is pruned because of it. The copy is only ever replaced by a newer catalog from the library
itself.

## Wallpapers are copied to each machine

**A machine on a library copies the library's wallpaper packs into a folder of its own and shows them
from there.** Packs are small, and the idle screen needs a picture whether or not the library is
answering. Packs are compared by name and checksum, so a pack sent again replaces the copy.

**The copy takes the owner's folder's place in
[`Where the owner's own wallpapers live`](interface.md#where-the-owners-own-wallpapers-live)**, under
the same rule: an empty copy falls through to the shipped set.

## The library advertises under a name of its own

**`_kmlibrary._tcp`, not `_karaokemachine._tcp`.** A remote browsing for machines then never offers
a library as a machine to sing on. The TXT records are the machine's: `id`, `url`, and `auth`, which
says whether reading needs a password.

**`/discover` says so too**, as `app: "km-library"` where a machine says `karaokemachine`. An
address typed into a tool has no advert to go by, so this is how the tool knows which tabs to draw.
A remote that checks `app` keeps refusing a library as a machine to sing on.

**A machine anchors on the library's id**, by
[`A machine is known by its id, and its address is a cache`](api-and-network.md#a-machine-is-known-by-its-id-and-its-address-is-a-cache).
A library that moves address overnight is followed. A different library at the old address is not
adopted.

## A library's password is optional for reading and never for changing it

**Reading the catalog, the packages and the wallpapers is open unless the owner sets a read
password.** A machine that knows the password stores the token the library gives it, keyed by the
library's id.

**Installing and removing packages and wallpapers always needs the admin password.** A library has
no television, so
[`A machine gives itself a password, and shows it on the television`](api-and-network.md#a-machine-gives-itself-a-password-and-shows-it-on-the-television)
cannot be followed as written. The library generates its PIN the same way and shows it in its
window. A run with no window prints it to its console and its log at every start, until the owner
sets their own. Seeing the window or the console of the computer the library runs on is its
equivalent of being in the room.
