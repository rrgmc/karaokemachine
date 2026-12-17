# Adding lyrics to a MIDI file

If a MIDI file has no lyrics, or its lyrics are badly timed, you can add them with the lyric sync
editor. You give it the song and the lyrics as text, and you press Space as each word is sung. It
saves a new `.kar` file. The original MIDI file is not changed.

<p align="center">
<img src="../images/sync-editor-tapping.png" width="90%"
     alt="The lyric sync editor part-way through a carol: three lines of words, with the tapped
words of the middle line in yellow, the next word in blue and the rest in white, a status line that
reads Tapping, Playing, 34 of 229 tapped and not saved, the vocal line named as channel 1, and a
list of keys along the foot of the window">
<br><sub><b>The lyric sync editor.</b> Each press of Space sets the time of the next word.</sub>
</p>

## Start the editor from a command line

```sh
karaokemachine --sync song.mid --sync-words words.txt     # saves song.kar next to the song
karaokemachine --sync song.kar                            # correct the lyrics a file already has
karaokemachine --sync song.kar --sync-words words.txt --sync-continue   # continue a partial file
```

**If a file already has lyrics** and you do not give a lyrics file, the editor opens in review
mode, so you can correct the timing. If a file was saved before every word was tapped, use
`--sync-continue` to continue from the next word. In both cases the result is saved as
`song-synced.kar`. Use `--sync-out` to choose a different file.

## Start the editor from a page

**KM Song Sync, `km-song-sync`, starts the editor from a web page.** On the **1. Choose a song**
tab, browse to the MIDI file and press **Select**. The **2. Lyrics and start** tab opens. Paste the
lyrics into the **Lyrics** box, check **Use the lyrics in this box**, and press **Start**. The first
tab lists only folders and MIDI files. The buttons under the path box open your home folder, and on
macOS your iCloud Drive and Dropbox folders.

If the box is not checked, Song Sync uses the text file next to the song, which has the song's name
and the `.txt` extension, in any encoding. If the song already has lyrics, it opens with them. If a
synced file already exists, it is replaced only when you check **Replace the existing synced file**.

**The page shows the title, the artist and the language of the selected song.** If you change any
of them, the synced file uses what you entered. If you leave a field empty, the song's own value is
kept. A song with no title uses its file name.

<p align="center">
<img src="../images/song-sync-page.png" width="90%"
     alt="KM Song Sync in a browser, on its second tab: the file name of the selected carol,
fields for its title, artist and language, a box that holds the words of that carol with
hyphens between the syllables, a ticked box that says to use them, and a Start button">
<br><sub><b>KM Song Sync</b>, with a song selected and its lyrics pasted.</sub>
</p>

## Write the lyrics file

The lyrics file is plain text. Each line of text is one line on the screen, and an empty line starts
a new page. A hyphen splits a word into syllables, so `ka-ra-o-ke` is tapped four times. Type `\-`
for a hyphen that is part of the word.

## Tap the lyrics

Tapping sets the time of each word. Enter plays and pauses, Space marks the next word, and
Backspace undoes the last tap. `E` ends a word before a pause, so its highlight stops there.

## Review the timing

Review mode plays the song with your lyrics as the machine will show them. Press `R` to open it.
When the last word is tapped, a message tells you, and you can also press `R` before that.

The arrow keys select a word and move it by 10 ms. `C` selects the word being sung.
Ctrl+Shift+Backspace clears every tap, so you can start tapping again from the first word. Pressing
it again restores the taps, as long as you have not tapped a word since.

## Find the vocal line

The vocal line is the channel that plays the sung melody. The editor finds it from your taps, and
`M` changes it. `V` mutes it, so you can hear whether the melody is gone. `N` moves your words onto
its notes. While some words are still untapped, the top right corner says the editor is detecting
the vocal line. It says that none was found only after every word is tapped.

**A bar under the status line counts in to each line of lyrics.** It fills while the vocal line is
silent, and it is full when the vocal line starts. The machine shows the same bar before a line that
follows a long pause.

## Save the result

The list of keys at the bottom of the window shows every key, and `H` hides it. Ctrl+S saves.
Ctrl+T saves the lyrics as a `.txt` file next to the song, if no such file exists. The editor uses
the machine's sound bank, audio device and language, and does not change any settings.
