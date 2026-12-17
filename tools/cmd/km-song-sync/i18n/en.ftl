# km-song-sync: every word its page says, in English.
#
# A message with a `{ $variable }` is filled in by the Rust. A template names only messages with
# none.

app-title = KaraokeMachine Song Sync
language-picker = Language
action-quit = Quit

home-heading = Add lyrics to a MIDI file
home-intro = Find the MIDI file of a song and press Select. Then paste its lyrics and press Start. The sync editor opens, and you tap each syllable in time with the music. The editor saves a new .kar file next to the song. The original song file is not changed.
home-no-machine = The karaoke machine was not found in the same folder as this program, so the editor cannot start. Install the karaoke machine, or give its location with --machine-exe.

words-label = Lyrics
words-placeholder = Enter one line of the song per line. Leave a blank line between verses.
words-hint = Use a hyphen to split a word into syllables: ka-ra-o-ke is four taps. Type \- for a hyphen that is sung. If this box is not checked, the song uses the text file next to it, or the lyrics it already has.
words-continue = Keep the part of the song that is already synced, and sync only the rest
words-use = Use the lyrics in this box
words-selected = Song:
words-selected-none = No song selected. Press Select on a song in the first tab.
names-title = Title
names-artist = Artist
names-language = Language
names-language-none = No change
names-hint = These are saved in the synced file. Correct any that are wrong in the song. Leave a field empty to keep the song's own value. A song with no title uses its file name.
tab-song = 1. Choose a song
tab-words = 2. Lyrics and start
column-file = File
column-title = Title
column-artist = Artist
column-words = Lyrics
action-clear = Clear

action-start = Start
action-select = Select
action-reveal = Show in folder
action-go = Go

browse-top-title = Go to the top
browse-up-title = Go up one folder
browse-this-computer = This computer
browse-folder-label = Folder path
browse-place-home = Home
browse-place-icloud = iCloud Drive
browse-named = Find
browse-part-of-a-name = Search by file name, title or artist
browse-nothing-found = This folder has no subfolders or MIDI files.
browse-nothing-called-that = No file name, title or artist in this folder matches your search.
browse-range = { $first } to { $last } of { $count }
page-previous = Previous
page-next = Next

row-not-midi = The editor cannot read this file.
row-uses-text-file = Uses the lyrics in { $file }.
row-own-words = Already has lyrics.
row-output-exists = { $file } already exists.
words-replace = Replace the existing synced file

editor-running = The editor is open for { $song }.
editor-running-hint = Press Ctrl+S in the editor to save, and close its window when you are done.
editor-saved = Saved { $file }.
editor-saved-nothing = The editor was closed without saving { $song }.
editor-failed = The editor could not open { $song }.

said-busy = The editor is already open. Close it before you start another song.
said-no-song = Select a MIDI file first.
said-no-machine = The karaoke machine was not found, so the editor cannot start.
said-no-words = That song has no lyrics. Paste the lyrics in the box and check it.
said-box-empty = The lyrics box is empty. Paste the lyrics, or uncheck the box.
said-not-midi = The editor cannot read that file.
said-output-exists = A synced file already exists. To overwrite it, check the box to replace it first.
said-reveal-failed = The folder could not be opened.
