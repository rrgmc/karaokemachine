# The song book

A singer chooses a song by its number, and a printed book is the quickest way to find one. The
machine can create this book as a PDF of every installed song.

```sh
karaokemachine --song-book ./songbook.pdf
karaokemachine --song-book ./songbook.pdf --book-name "Sitting room"
```

**The book has four columns: artist, number, title and first line.** It is sorted by artist, with a
section for each language. `--book-name` sets the heading. By default the heading is
`KaraokeMachine` followed by the machine's name, such as `KaraokeMachine - Living Room`.

**After you add a package, start the machine once before you create the book.** The book is made
from the catalog, and a new package is added to the catalog when the machine starts.

A printed number stays correct as long as its package keeps the same block of numbers. See
[How songs are numbered](songs.md#how-songs-are-numbered).
