# Song files and their formats

The machine plays five kinds of song. Each one is a file, or a pair of files, that contains both the
music and the timed lyrics. An MP3 file on its own cannot be used as a song, because it has no
lyrics.

## The five kinds of song

| Kind | The files | What the machine does with it |
|---|---|---|
| **MIDI and KAR** | One `.mid` or `.kar` file | Reads all three karaoke conventions: Soft Karaoke `@` headers, `Lyric` meta-events, and a named text track. |
| **Video** | One MP4 file, with H.264 video and AAC audio | Plays it as it is. |
| **MP3+G** | An MP3 file and a `.cdg` file with the same name | Draws the CD+G graphics itself, in Rust. |
| **UltraStar** | A `.txt` file next to the MP3 file it names | Reads its timed lyrics and ignores its pitches. |
| **LRC** | An `.lrc` file next to the MP3 file with the same name | Highlights each word, or each line. |

**The LRC file determines how lyrics are highlighted.** If the file times each word, each word is
highlighted as it is sung. If it times only its lines, a whole line is highlighted at a time, with a
countdown after a break.

**A song's language is an ISO 639-1 code**, such as `pt` or `en`.

**A two-file song can be inside a `.zip` file.** The packaging tools read an MP3+G, UltraStar or LRC
song from a zip file that contains only that song. A zip file with two songs is rejected, and any
other zip file is skipped.

These files are added to the machine inside a package. See [Adding songs](songs.md).

## Text encodings and writing systems

Many karaoke files are old, and their lyrics are not in Unicode.

- **The machine detects older encodings**: Shift-JIS and the Windows code pages.
- **Japanese, Chinese and Korean work**: the lyrics use a font installed on the system.
- **Scripts that need text shaping, and right-to-left text, are not supported.** Thai, Arabic and
  Indic scripts need a text shaper, and this build does not include one.
