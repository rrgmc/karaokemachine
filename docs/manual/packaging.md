# Building song packages

The machine plays songs from packages, and you build the packages. A few files need only one step.
A large folder of files of mixed quality needs curating first: find the good files, correct their
names, and remove the duplicates.

## Make a package from a folder in one step

**KM Simple Package, `km-package-simple`, makes a package from a folder in one step.** Use it for
songs you want on the machine without curating them first. Choose the folder, rename songs or leave
some out, and build. Each package it builds is marked *uncurated*, and the machine's package lists
show that mark.

## Linked packages

**Three tools can build a linked package.** A linked package refers to each song file by its path
in the folder you built it from, and does not contain the files. The machine plays the songs from
that folder, or from a copy of it. [Adding songs](songs.md#linked-packages) explains how to set up
the machine for linked packages.

- **`km-package-simple`**: check **Build linked packages that do not contain song files** on the
  package form. **Linked paths start at** is the folder you chose, or a folder above it. Choose the
  folder above if the machine already plays other linked packages from there. The form shows the
  path of the first song, and the folder to set on the machine.
- **`km-package-builder`**: check **build a linked package, which does not contain song files** on
  a package's **Build** tab. The package remembers this setting.
- **`km-pack`**: use `km-pack build --linked`, or `linked: true` in the description file.

A linked package leaves out songs inside a `.zip` file, and does not re-encode videos.

## Tools for a large folder

| Tool | What it does |
|---|---|
| `km-package-builder` | Curates a folder, in a browser |
| `km-pack` | Builds and checks packages |
| `km-lyrics` | Shows the parsed timeline of one file |
| `km-site-pack` | Downloads the song files linked from a website, and builds a package from them |
| `km-wallpaper-pack` | Builds a wallpaper pack from pictures that lyrics stay readable over |

**KM Song Sync, `km-song-sync`, adds lyrics to a MIDI file that has none.** Paste the lyrics, choose
the file, and tap each word as it is sung. See [Adding lyrics to a MIDI file](lyric-sync.md).

## Curate the folder

`km-package-builder` is a local web server at `http://127.0.0.1:8178`. You can browse the files,
search the lyrics, rate songs, correct names, group duplicates, and choose songs for packages.

<p align="center">
<img src="../images/package-builder-songs.png" width="90%"
     alt="km-package-builder in a browser: a wide filter panel whose narrowed list can be saved
under a name, over a table of songs with columns for artist, title, language, length, suitability,
your own rating, melody and duplicate count, and per-row buttons to play a song, file it in a
favorite, edit its title and artist, and look it up on YouTube">
<br><sub><b>km-package-builder</b>, for sorting out a folder of files before you package it.</sub>
</p>

```sh
km-package-builder ./songs --init --scan --open   # the first time
km-package-builder ./songs                        # after the database exists
```

Only `--init` creates the database, so if you give the wrong folder, you get an error instead of an
empty index.

## Build the package

Packaging has three steps: create a description of the folder, edit the description, and build it.

```sh
km-pack spec ./songs --out vol1.kmspec.yaml     # list what is in the folder, and what it is called
km-pack spec ./songs --out vol1.kmspec.yaml --min-suitability 6 --require-lyrics   # ...or filter
km-pack build vol1.kmspec.yaml                  # build what the description lists
km-pack check vol1.kmpkg                        # validate and report suitability
```

`build` takes a description file, never a folder. `km-pack` does not accept a folder with more than
999 songs. Split the folder, or narrow it down with the options.

## Look inside one file

When a song does not play as expected, `km-lyrics` prints its parsed lyric timeline and its
analysis.

```sh
km-lyrics dump ./song.kar
```

## Download songs from a website

`km-site-pack` downloads a website's song files into a folder. It then builds a package from the
ones that have lyrics.

```sh
km-site-pack <address> ./songs --dry-run        # list what would be downloaded
km-site-pack <address> ./songs                  # download, then build the package next to ./songs
```

It follows the site's `robots.txt` and waits between requests. It is up to you to check whether you
are allowed to keep the files.
