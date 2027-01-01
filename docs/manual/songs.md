# Adding songs

The machine starts with no songs, because you provide your own. Songs are installed as
**packages**. A package is a single `.kmpkg` file that contains songs with their queue numbers,
titles, artists and analysis. Videos and MP3+G pairs are stored inside it.

On an iPhone, an iPad or an Android phone or tablet, press **Add sample songs** on the idle screen to
try the machine first. The button is there while no songs are installed. Anywhere else, download the
carol package from the [release page](https://github.com/rrgmc/karaokemachine/releases), or one of
the [sample music packs](#sample-music-packs). To make a package from a folder of your own files,
see [Building song packages](packaging.md).

## Install a package

Use whichever of these is easiest. Each one copies the file into the packages folder, so the songs
are still there after a restart.

- **Double-click the package.** The machine installs it and tells you.
- **Drag the file onto the machine's window.** It shows `installing …`, then how many songs were
  added.
- **Copy the file into the packages folder yourself.** `F10` opens the folder, and `Ctrl+F10`
  reloads it, so the songs can be played without a restart.
- **On Windows and macOS, move the mouse over the window and press Menu, then Install packages.**
  A file browser opens, and the machine installs the packages you choose. A song that is playing
  keeps playing. The owner can hide the Menu on the General pane of [the setup page](setup.md).
- **On an Android phone or tablet, press Menu, then Install packages.** A file browser opens, and
  the machine installs the packages you choose. A song that is playing is paused while the browser
  is open.
- **On an iPhone or iPad, press Menu, then Install packages.** The Files browser opens, and the
  machine installs the packages you choose. A song that is playing keeps playing.
- **Upload it from a browser**, on the **Songs** tab of [the setup page](setup.md).
- **Send it through [the API](api.md).**

If you have several machines, you can install it once on a [song library](song-library.md) instead.

In the Menu's file browser you can choose several packages at once. The machine installs them one
at a time and reports the result for each.

Double-clicking requires the machine to be registered to open `.kmpkg` files. The Windows installer
offers to do this, and macOS does it when it installs the app. On Linux and for the portable Windows
folder, run `karaokemachine --register` once. Neither requires administrator rights.

A rebuilt package with the same name replaces the old one.

## Remove a package

**The packages folder determines which packages are installed.** If you remove a package from the
folder, the machine uninstalls it at the next start or the next `Ctrl+F10`. Removing a package on
the **Songs** tab deletes its `.kmpkg` file.

## Linked packages

**A linked package does not contain any song files.** It refers to each song file by its path, and
the machine plays the files from a folder on its own disk. This is useful for a library that is
already in a folder, because a normal package would store a second copy of every file. The
machine's package lists mark these packages as *linked*.

**Linked packages are not allowed until you turn them on.** A linked package makes the machine read
files from its disk, at paths written by whoever built the package. Only allow packages you built
yourself or got from someone you trust. Two settings turn them on. Both are in the
**Linked packages** section, on the **Songs** tab of [the setup page](setup.md) and of `km-admin`:

1. **Set the folder.** Under **Folder for linked packages**, enter the full path of the folder on
   the machine, such as `<your karaoke folder>`, and press **Save the folder**. The section tells you
   if that folder does not exist.
2. **Turn on Allow linked packages.** The switch is saved as soon as you press it.

`settings.json` stores both settings, as
`"linked_packages": { "enabled": true, "dir": "<your karaoke folder>" }`.
`karaokemachine --show-paths` shows where that file is.

**Each linked package plays from its own folder inside that folder.** The package names this folder,
and the **Songs** tab shows it under the package. For example, a package built from `cdg/alpha` in
your library needs `cdg/alpha` inside the folder you set, with the same files in it. The machine
does not read anything outside the package's folder. If a package's folder is missing, the package
is not installed, and the **Problems** tab names the folder.

**If a package's songs are not in one shared folder, it can play from anywhere in the folder you
set.** The **Songs** tab says so. Only install a package like this from someone you trust with
that whole folder.

Install a linked package the same way as any other package. If the machine cannot load a package,
it is listed on the **Problems** tab with the reason.

- **A song whose file is missing does not play**, and the machine moves to the next song.
- **Removing a linked package deletes the package file.** Your song files are not changed.
- **Turning the switch off removes the songs of every linked package**, once nothing is playing.

## The carol package

**The release page has one song package: sixteen Christmas carols.** They are all in the public
domain. The `CREDITS.md` file next to the package lists every source.

The iPhone, iPad and Android phone apps include the same carols and one more song, *Sing It Out Loud*.
**Add sample songs** installs them as one package, which you can remove like any other. No other
version of the machine comes with songs. A karaoke MIDI file is rarely
free to distribute, because the tune, the arrangement and the lyrics each have an owner.

## Sample music packs

**More song packages are on [karaokemachine.cc](https://karaokemachine.cc/).** Each one is a
`.kmpkg` file with a text list of its songs. Install it the same way as any other package.

## How songs are numbered

A singer chooses a song by its number, so the numbers matter once you print a song list.

**A package can hold up to 999 songs**, and the machine can hold up to a thousand packages. The
limit encourages smaller, curated packages.

**Each package has a block of a thousand numbers**, called its bank. A song's number is
`bank × 1000 + slot`, where the slot is the number the package gave the song. So two packages that
both number a song 500 do not conflict: one song is 3500 and the other is 611500.

**A package's bank comes from its id, so its numbers are the same on every machine.** This means a
printed song list stays correct for that package on any machine. If another package already uses
that bank, the package gets the next free one.

## Give a package shorter numbers

Put the package you sing from most into a low bank, and its songs get four-digit numbers instead of
six. You can choose any bank from 1 to 9999, because bank 0 is reserved for the machine. The
**Songs** tab at `http://127.0.0.1:8177/admin/` has a box for it.

**Do this once, when you install the package.** Changing the bank renumbers every song in the
package, so a printed list becomes wrong. The machine does not allow the change while a song from
that package is playing or in the queue.
