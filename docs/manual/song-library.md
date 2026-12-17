# A song library for every machine in the house

With more than one machine, every package has to be installed on every one of them. A **song
library** holds the packages and wallpaper packs once, on one computer, and every machine set to
use it shows the same songs under the same numbers. Install a package on the library, and every
machine has it. That includes a television, where installing anything else is hard.

**Use one when you have two machines or more.** With a single machine, a library only adds a
computer that has to be switched on.

The library is a program of its own, **KM Library**. It has no screen and no sound, so it runs on
any computer on the network: a desktop in another room, or a Linux box with no monitor.

## Install it

| System | What to do |
|---|---|
| **Windows** | The full setup installs **KM Library**. Tick **Start the song library when I sign in** on the computer that holds the songs, and it starts whenever you sign in there. |
| **macOS** | The installer puts **KM Library** in Applications. Open it once. It asks whether to start when you sign in; leave **Start when I sign in** ticked. |
| **Debian, Ubuntu, Raspberry Pi OS** | Install the `karaokemachine-library` package. It installs alone, with no machine beside it. Then run `sudo systemctl enable --now km-library` so it starts with the computer. |
| **Any other Linux** | The `.tar.gz` holds `km-library` beside the machine. Run `./km-library` from the unpacked folder. Nothing starts it for you; to have it start with the computer, use the package above. |
| **A portable copy** | `km-library` is in the folder, on Windows and on Linux. It keeps its files in `data/km-library` there. |

**The library listens on port 8183.** A machine and the tools find it on the network by themselves.
Where one asks for an address, type the computer's address with that port, such as
`192.168.1.x:8183`.

## Its icon and its window

**On Windows and macOS the library is an icon in the bar.** Its menu has **Show window**, **Open in
browser** and **Quit**. Closing the window leaves the library running, because the machines in
other rooms depend on it. **Quit** stops it.

**The window is the library's own page.** Its tabs:

| Tab | What you do there |
|---|---|
| **Library** | See its name and addresses, its PIN, and how many packages and wallpaper packs it holds. Rename it, set your own password, choose who may read it, and choose whether it starts when you sign in. |
| **Songs** | Add, list and remove packages. |
| **Pictures** | Add, list and remove wallpaper packs. |
| **Problems** | See what the library could not install. |

**On Linux there is no icon and no window.** Open `http://192.168.1.x:8183/admin` in a browser on
any computer on the network for the same page.

## The password

**The library makes a six-digit PIN at its first start.** The Library tab shows it, and a library
with no window prints it in its console and its log at every start. Anybody who can see that
computer can read it. Set your own password on the Library tab; until you do, every tab says the
library is still on its PIN.

**Installing and removing always needs the password. Reading needs none, unless you set a read
password.** It is set on the **Library** tab, in the library's window or in KaraokeMachine Admin:

1. Under **Who may read**, the tab says whether reading is open or needs a password.
2. Type the read password in **New password** and press **Set the read password**.
3. To open reading again, press **Open reading again** in the same section.

**A machine given the read password reads everything with it**: the catalog, the pictures and the
songs. After you change the read password, a machine refuses the songs it has to ask the library
for, saying the library needs its read password, until you choose the same library again on its
**Songs** tab with the new one. It uses the new one from the next song, with no restart.

## Put packages and pictures on it

Any of these works, and each sees the others' changes:

- **The library's window**, on the **Songs** and **Pictures** tabs.
- **KaraokeMachine Admin.** Its front page lists libraries beside machines, with a label. Opened on a
  library, it shows the Library, Songs and Pictures tabs, and its picture search sends to the
  library.
- **The package builder.** It lists libraries beside machines, and sends a package to a library as
  it sends one to a machine.

**Sound banks stay on each machine.** A library holds no `.sf2`. Add one on the machine's own
**Sound** tab, as before.

## Put a machine on the library

1. Open the machine's [setup page](setup.md), **Songs**.
2. In the **Where the songs come from** section at the top, press **Choose a song library**.
3. Pick the library under **Found on the network** and press **Use this library**. If it is not
   listed, type its address under **By address**, such as `192.168.1.x:8183`.
4. If the library has a read password, the page asks for it. The machine signs in once and keeps
   only what the library gives back, never the password.

**The change takes effect when the machine starts again.** Until then it keeps the songs and the
queue it has. On the appliance, **Restart the application** sits beside the section's waiting line.
Anywhere else, close the machine and start it again.

**On a library, the Songs tab lists the library's packages and nothing to change them.** Adding,
moving and removing are done on the library, and linked packages are not taken.

**The machine keeps a copy of the library's catalog**, so searching, dialing a number and the song
book all work from the copy. A song's file is fetched when the song is queued, and kept in a cache
on the machine. A video's opening is fetched at the queue and the rest while it plays. Pictures are
copied to the machine.

**To go back, press Use this machine's own songs** in the same section, and start the machine again.
It comes back with exactly the packages, numbers and banks it had, and the queue it kept for its
own songs. Each source keeps its own queue.

## When the library is switched off

**A machine keeps its copy of the catalog.** Every song still shows, and every number still dials.

**Only songs already in the cache can be queued.** Any other is refused, and the remote says "The
song library is not reachable." A video that is playing when the library stops ends where the
fetched part runs out, the screen says "The song library stopped answering", and the next song
starts.

**Nothing is lost.** When the library answers again, the machine catches up by itself.
