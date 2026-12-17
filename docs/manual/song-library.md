# Sharing songs between machines

If you have more than one machine, every package normally has to be installed on each of them. A
**song library** stores the packages and wallpaper packs once, on one computer, and every machine
that uses it shows the same songs with the same numbers. When you install a package on the library,
every machine gets it. This includes a television, where installing anything else is difficult.

**Use a library when you have two or more machines.** With only one machine, a library just adds
another computer that has to be turned on.

The library is a separate program, **KM Library**. It has no screen and no sound, so it can run on
any computer on the network, such as a desktop in another room or a Linux computer with no monitor.

## Install it

| System | What to do |
|---|---|
| **Windows** | The full setup installs **KM Library**. On the computer that stores the songs, check **Start the song library when I sign in**, and it starts every time you sign in there. |
| **macOS** | The installer puts **KM Library** in Applications. Open it once. It asks whether to start when you sign in; leave **Start when I sign in** checked. |
| **Debian, Ubuntu, Raspberry Pi OS** | Install the `karaokemachine-library` package. It can be installed on its own, without the machine. Then run `sudo systemctl enable --now km-library` so it starts with the computer. |
| **Any other Linux** | The `.tar.gz` file contains `km-library` next to the machine. Run `./km-library` from the unpacked folder. It does not start automatically. To have it start with the computer, use the package above. |
| **A portable copy** | `km-library` is in the folder, on Windows and on Linux. It stores its files in `data/km-library` there. |

**The library uses port 8183.** Machines and tools find it on the network automatically. If one asks
for an address, enter the computer's address with that port, such as `192.168.1.x:8183`.

## Its icon and window

**On Windows and macOS the library appears as an icon in the system tray or menu bar.** Its menu has
**Show window**, **Open in browser** and **Quit**. Closing the window does not stop the library,
because the machines in other rooms depend on it. **Quit** stops it.

**The window shows the library's own setup page.** It has these tabs:

| Tab | What you do there |
|---|---|
| **Library** | See its name and addresses, its PIN, and how many packages and wallpaper packs it holds. Rename it, set your own password, set a read password, and choose whether it starts when you sign in. |
| **Songs** | Add, view and remove packages. |
| **Pictures** | Add, view and remove wallpaper packs. |
| **Problems** | See what the library could not install. |

**On Linux there is no icon and no window.** Open `http://192.168.1.x:8183/admin` in a browser on
any computer on the network to see the same page.

## The password

**The library creates a six-digit PIN the first time it starts.** The Library tab shows it, and a
library with no window writes it to its console and its log every time it starts. Anyone who can
see that computer can read it. Set your own password on the Library tab. Until you do, every tab
reminds you that the library is still using its PIN.

**Installing and removing always require the admin password. Reading requires no password, unless
you set a read password.** You set it on the **Library** tab, in the library's window or in
KaraokeMachine Admin:

1. Under **Read access**, the tab shows whether anyone on the network can read, or whether reading
   requires a password.
2. Enter the read password in **New password** and press **Set the read password**.
3. To let anyone read again, press **Remove the read password** in the same section.

**A machine that has the read password can read everything**: the catalog, the pictures and the
songs. If you change the read password, a machine can no longer get the songs it has to download
from the library, and it reports that the library needs its read password. To fix this, choose the
same library again on the machine's **Songs** tab and enter the new password. The machine uses it
from the next song, with no restart.

## Add packages and pictures to it

You can use any of these, and each one sees the changes made by the others:

- **The library's window**, on the **Songs** and **Pictures** tabs.
- **KaraokeMachine Admin.** Its start page lists libraries together with machines, and labels each
  library as a *song library*. When you open a library, it shows the Library, Songs and Pictures
  tabs, and its picture search sends pictures to the library.
- **The package builder.** It lists libraries together with machines, and sends a package to a
  library the same way it sends one to a machine.

**Sound banks stay on each machine.** A library does not store `.sf2` files. Add a sound bank on the
machine's own **Sound** tab.

## Connect a machine to the library

1. Open the machine's [setup page](setup.md) and go to **Songs**.
2. In the **Where the songs come from** section at the top, press **Choose a song library**.
3. Select the library under **Found on the network** and press **Use this library**. If it is not
   listed, enter its address under **By address**, such as `192.168.1.x:8183`.
4. If the library has a read password, the page asks for it. The machine signs in once and keeps
   only the access the library grants. The password itself is not saved.

**The change takes effect when the machine restarts.** Until then, it keeps its current songs and
queue. On the appliance, **Restart the application** is shown next to the message about the pending
change. On other systems, close the machine and start it again.

**When a machine uses a library, its Songs tab lists the library's packages but cannot change
them.** Packages are added, moved and removed on the library, and linked packages are not
supported.

**The machine keeps a copy of the library's catalog**, so search, song numbers and the song book all
work from that copy. A song's file is downloaded when the song is queued, and kept in a cache on the
machine. For a video, the beginning is downloaded when it is queued and the rest while it plays.
Pictures are copied to the machine.

**To switch back, press Use this machine's own songs** in the same section, and restart the machine.
It returns to exactly the packages, numbers and banks it had, and the queue it kept for its own
songs. Each source keeps its own queue.

## When the library is turned off

**The machine keeps its copy of the catalog.** Every song is still listed, and every number still
works.

**Only songs that are already in the cache can be queued.** Any other song is refused, and the
remote says "The song library is not reachable." If a video is playing when the library stops, it
ends when the downloaded part runs out, the screen says "The song library is not responding", and
the next song starts.

**Nothing is lost.** When the library is available again, the machine catches up automatically.
