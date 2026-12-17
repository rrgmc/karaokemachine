# The command line

For everyday use you do not need any command-line options: double-click the machine to start it.
The options are for setting it up from a command line, running it without a screen, and finding out
why something went wrong.

## Find where files are stored

```sh
karaokemachine --show-paths              # settings, catalog, packages folder, assets
karaokemachine --list-audio-devices      # audio output devices and their stable ids
```

## Set the password and the name

The [setup page](setup.md) and the API change the same settings.

```sh
karaokemachine --set-password hunter2    # change the admin password
karaokemachine --reset-password          # generate a new PIN, shown on the machine's screen
karaokemachine --reset-sessions          # sign out every phone and browser
karaokemachine --set-name "Living Room"  # the name phones show for this machine
```

## Install packages and print the song book

See [Adding songs](songs.md) and [The song book](song-book.md).

```sh
karaokemachine vol1.kmpkg                # install a package (same as double-clicking it)
karaokemachine --register                # open .kmpkg files with this machine
karaokemachine --unregister              # stop opening .kmpkg files with this machine
karaokemachine --song-book ./songbook.pdf   # a printable PDF of every installed song
```

## Choose how it runs

```sh
karaokemachine --headless                # no window: only the API, playback and the catalog
karaokemachine --stream                  # no window: stream to http://<the machine>/watch/
karaokemachine --fullscreen              # run full screen this time, whatever the settings say
karaokemachine --windowed                # run in a window this time
```

**`--fullscreen` and `--windowed` apply to one run only, and do not change any settings.** An
installed machine runs full screen by default, and one you built yourself opens in a window.

`--stream` is described in its own chapter, [Watching in another room](streaming.md).

## Find out what went wrong

```sh
karaokemachine -v                        # more detail; -vv for everything
karaokemachine --frame-stats             # fps, frame times and decoding, once a second
karaokemachine --log-file                # also write this run's log to a file
```

**Use `--log-file` when something goes wrong.** When you start the machine by double-clicking it,
there is no console, so the log is not shown anywhere else. It writes one file per run into the
`logs` folder of the data directory, and keeps the ten newest files. `--show-paths` shows the
folder.
