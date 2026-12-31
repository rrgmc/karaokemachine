# KaraokeMachine

A karaoke machine that works like a commercial home unit: you choose a song by its number, it
plays, and the lyrics are highlighted in time with the music. It runs full screen on a television,
and any phone on the same network can be used as a remote to search the catalog, queue a song,
change the key or skip.

![The playing screen on a television: the song's number, title and artist across the top with key and
melody badges and a disc in the corner counting the songs waiting, the line being sung in large
letters with the current syllable half-filled in amber, the line that follows it below in gray, and a
progress bar along the bottom](../images/screen-playing.png)

A song can be any of these:

- a **MIDI file with embedded karaoke lyrics**;
- a **video file**;
- an **MP3+G pair**: an MP3 file and a `.cdg` file with the same name;
- an **UltraStar song**: the `.txt` file a singing game uses for its timed lyrics, and the MP3 file
  it names;
- an **LRC song**: an `.lrc` file of timed lyrics, and the MP3 file with the same name.

An MP3 file on its own cannot be used as a song, because it has no lyrics.

It runs on Windows, macOS and Linux, on Android and Meta Quest, and on iPhone and iPad.

Start it, enter a song number, and the song plays. The screen shows the lyrics, and a phone does
everything else.

## Getting started

- [What it looks like](pictures.md)
- [What it does](what-it-does.md)
- [Installing](installing.md)
- [Running it as an appliance on Debian](appliance.md)
- [Installing on an iPhone or iPad](ios.md)
- [Installing on a Samsung TV](samsung-tv.md)
- [Installing on an LG TV (unofficial)](lg-tv.md)
- [Removing it](removing.md)

## Using it

These chapters need the machine's screen, a phone, a browser or a double-click.

- [The keyboard](keyboard.md)
- [Adding songs](songs.md)
- [Sharing songs between machines](song-library.md)
- [The remotes](remotes.md)
- [Running a public night](venue.md)
- [Watching in another room](streaming.md)
- [Setting it up from a browser](setup.md)
- [The song book](song-book.md)

## For a technical reader

These chapters need a command line or a program of your own. They cover the command-line options,
the song file formats, the API, network discovery, and the tools that build packages.
[`BUILDING.md`](https://github.com/rrgmc/karaokemachine/blob/master/BUILDING.md) explains how to
compile it.

- [The command line](command-line.md)
- [Song files and their formats](formats.md)
- [The HTTP API and the network](api.md)
- [Building song packages](packaging.md)
- [Adding lyrics to a MIDI file](lyric-sync.md)

## About

- [Privacy](privacy.md), also in [Portuguese](privacy-pt-BR.md)
