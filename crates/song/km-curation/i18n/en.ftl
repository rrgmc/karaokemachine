# KaraokeMachine Package Builder's pages, in English.
#
# **Plain application language**, which is the rule this file is headed with because every catalog in
# the project is: `What a user reads is written in plain application language`. The reader here is a
# curator working a corpus of hundreds of thousands of files at a desktop, so the register is the
# operator's: a sentence or two, consequence first, and a word for a control rather than an
# explanation of it.
#
# **Reasoning goes beside the markup, never on the page.** A `{# #}` in the template is where a
# control's argument lives; what is here is what a curator reads.
#
# **`locale` is this interface's language and `language` is a song's.** Both words are in use on the
# same page here — the browse bar filters by the language a song is sung in, and a package carries a
# default one — so a key says `settings-locale-` for the first and `songs-language-` for the second,
# and neither word crosses. See `The interface has a locale; a song has a language`.
#
# **The data stays as it arrives.** A song's title, its artist, a folder's path, a tag somebody
# typed, and the English names `km_kmpkg::Language` carries for the language pickers: those are
# values, and translating them is not this file's job.

## The header ----------------------------------------------------------------
#
# Drawn on every page. The counts are composed in Rust because each is a plural over a number, and
# `sm_locale::filters` keeps markup to a key and nothing else.

nav-songs = Songs
nav-lyrics = Lyrics
nav-folders = Folders
nav-favorites = Favorites
nav-duplicates = Duplicates
nav-packages = Packages
nav-scan = Scan
nav-settings = Settings

nav-lyrics-title = find a song by a line of its lyrics
nav-root-title = open a different folder

header-songs = { $count ->
    [one] { $count } song
   *[other] { $count } songs
  }
header-files = { $count ->
    [one] { $count } file
   *[other] { $count } files
  }
header-failed = { $count ->
    [one] { $count } failed
   *[other] { $count } failed
  }
header-favorites = { $count ->
    [one] { $count } favorite
   *[other] { $count } favorites
  }

# The tag naming the machine Play and Install would reach. The address is always in the tooltip, so
# a name never hides where it is.
header-machine-title = { $address } (change it in Settings)
header-machine-none = no machine set
header-machine-none-title = Choose a machine in Settings to use Play and Install
header-library-no-play = A song library has no screen, so it cannot play songs.
play-library-refused = A song library has no screen, so it cannot play songs. Choose a machine in Settings to play a song.
header-version-title = this program's version

header-open-browser = Open in browser
header-open-browser-title = open this page in your default web browser
header-quit = Quit
header-quit-title = close this program

## Words a control says on more than one page ----------------------------------

action-save = Save
action-cancel = Cancel
action-ok = OK

## Acting on a whole filter ----------------------------------------------------
#
# The five confirmations, which all say the same three things: how many, which songs, and what would
# happen to them. The count and the button are composed in Rust, each language choosing its own
# plural.

confirm-songs = { $count ->
    [one] { $count } song
   *[other] { $count } songs
  }
confirm-files = { $count ->
    [one] { $count } file
   *[other] { $count } files
  }
confirm-whole-corpus = the whole corpus, because no filter is set
confirm-whole-corpus-unnarrowed = the whole corpus, because no filter is applied
confirm-matching = matching
confirm-with = with
confirm-without = without
confirm-into = into
confirm-out-of = out of
confirm-read-again = read again
confirm-deleting = deleted
confirm-undeleting = restored
confirm-delete-packaged = { $count ->
    [one] { $count } of them is in a package
   *[other] { $count } of them are in a package
  }

confirm-set = Yes, set { $count }
confirm-tag = Yes, tag { $count }
confirm-untag = Yes, remove the tag from { $count }
confirm-file = Yes, add { $count }
confirm-unfile = Yes, remove { $count }
confirm-reread = Yes, re-read { $count }
confirm-delete = Yes, delete { $count }
confirm-undelete = Yes, restore { $count }
package-add-room-left = which has room for { $room }, so only the first { $room } in this order are added

## Filters somebody named -------------------------------------------------------

saved-band = saved
saved-none = No saved filters yet. Filter the list, then give the filter a name to save it.
saved-name-placeholder = name this filter
saved-keep-page = include the page number
saved-whole-corpus = the whole corpus
saved-update-title = replace { $name } with the current filter
saved-rename-title = rename this filter
saved-forget-title = delete this filter
saved-update-confirm = Replace the saved filter “{ $name }” with the current filter? Its current settings, including the page, will be lost.
saved-forget-confirm = Delete the saved filter “{ $name }”? No songs are changed.
saved-already-saved = is already saved, as
saved-replace-it = Yes, replace it

## Paging the browse list --------------------------------------------------------
#
# Two sentences rather than one with a mark in front of the total: while a scan is writing rows the
# total climbs between one click and the next, and a reader is better told than left to decode a `~`.

songs-range = page { $page } of { $pages } ({ $total ->
    [one] { $total } song
   *[other] { $total } songs
  })
songs-range-scanning = page { $page } of about { $pages } (about { $total ->
    [one] { $total } song
   *[other] { $total } songs
  })
pager-scanning = scanning
pager-scanning-title = A scan is still adding songs, so the total may change.
pager-first-title = the first page
pager-last-title = the last page

## A song's words ----------------------------------------------------------------

lyrics-decoded-as = decoded as
lyrics-pin-encoding = Pin this encoding
lyrics-none = This file has no lyrics.

## Opening a folder ---------------------------------------------------------------

open-top-title = the top
open-this-computer = this computer
open-place-home = Home
open-place-icloud = iCloud Drive
open-this-folder = Open this folder
open-create-database = Create a database here
open-folders-named = folders named
open-part-of-a-name = part of a name

## The filter bar's chips ------------------------------------------------------
#
# What is narrowing the list, each with the link that takes it back off.

chips-showing = showing
chips-remove-title = remove this filter
chips-clear-all = clear all

## A song's tags ----------------------------------------------------------------

song-tags-none = None.
song-tag-remove-title = remove this tag

## A song's text meta events ---------------------------------------------------
#
# The raw tab, which is a table of what the file holds. The three column heads are abbreviations a
# sequencer's own screens use.

raw-none = No text meta events.
raw-track = Trk
raw-tick = Tick
raw-kind = Kind
raw-text = Text

## Paging -----------------------------------------------------------------------

pager-previous = previous
pager-next = next
hits-range = page { $page } of { $pages } ({ $total ->
    [one] { $total } song
   *[other] { $total } songs
  }), best match first

## A package's two buttons ------------------------------------------------------

install-button = Install on the current machine
install-build-first = Build it first.
install-sends = Sends the built package to the karaoke app.
renumber-button = Renumber all songs from { $start }
renumber-note = Keeps the current order. Any number you set by hand is overwritten.
package-advanced = Advanced

## Finding a machine on the network ---------------------------------------------
#
# The lead and the tail sit either side of the setting's name, which is drawn as a word a machine
# reads rather than as part of the sentence.

discovered-none-lead = No machines found on this network. A machine can only be found when its
discovered-none-tail = setting is on.
discovered-select = Select
discovered-already-set = already selected
discovered-library = song library

## Settings: this tool's language ---------------------------------------------
#
# **The heading has to settle which of two languages it means**, because both are on the screen: the
# browse bar filters by the language a song is *sung* in, and a package carries a default one. That
# confusion is the likeliest misreading of this panel, so the heading names the pages and the note
# says the other half outright.

settings-locale-heading = This tool's language
settings-locale-field = Show these pages in
settings-locale-note = The language of this tool's own pages. It changes nothing about the songs. A song's language is what it is sung in, and you set that on a song or on a package.
settings-locale-save = Save

## What the browser says for itself -------------------------------------------
#
# `static/ui.js` says these, and a static file cannot go through the `|t` filter — so the layout
# composes them here and puts them on `<body>` as `data-js-` attributes, which is how
# `km-remote-pages`' `scan.js` already reads its own. Two carry a value only the browser has: which
# request failed, and how. Those arrive with `{what}` and `{status}` standing in for them, so the
# word order is this file's and the filling-in is one string replace in the browser.

js-answered = { $what } returned { $status }
js-unreachable = Could not connect to the Package Builder. It may have been closed.
js-timed-out = { $what } took too long to respond.
js-swap-failed = Could not show the response from { $what }.
js-the-tool = the tool

## Files that did not parse -----------------------------------------------------
#
# The Reason column's sentences are reached by a key `ScanStatus::key` returns, because a tally is
# counted where no language is in reach.

failures-heading = Files that could not be read
failures-count = Count
failures-reason = Reason
failures-example = Example
failures-remove = Remove
failures-restore = Restore
failures-remove-title = { $count ->
    [one] Hides the { $count } file that currently fails for this reason. A file that starts failing for this reason later is listed again.
   *[other] Hides the { $count } files that currently fail for this reason. Files that start failing for this reason later are listed again.
  }
failures-reasons-removed = { $count ->
    [one] { $count } reason removed
   *[other] { $count } reasons removed
  }
failures-still-here = These files are still in the folder and still cannot be read. Removing a reason only hides it from the list above.

failure-parsed = read
failure-unreadable = could not be read
failure-not-midi = not a readable MIDI file
failure-not-video = not a readable video file
failure-video-unsupported = a video, and this version was built without video support
failure-missing-graphics = an MP3 with no .cdg file next to it, so it has no lyrics
failure-orphan-graphics = a .cdg file with no audio file next to it
failure-not-audio = not a readable audio file
failure-bad-graphics = a .cdg file that shows no lyrics
failure-bad-ultrastar = an UltraStar file that cannot be played
failure-ultrastar-audio = an UltraStar file whose MP3 is not in the same folder
failure-bad-lrc = an LRC file with no timed lyrics
failure-lrc-audio = an LRC file with no matching MP3 in the same folder
failure-bad-zip = a zip file that cannot be read as a single song
failure-panicked = the file reader crashed on this file

## The checklist a long job draws ---------------------------------------------------
#
# Both the Scan page and the Open page list their steps, so these three belong to neither. The names
# of the steps themselves are `scan-phase-` and `opening-step-`, one set per job.

steps = Steps
step-not-needed = not needed this time
step-not-reached = not run

## Reading the corpus -------------------------------------------------------------
#
# The phases are keys because a phase is named on the worker thread, where no language is in reach.
# The counts are one sentence for the same reason a plural is: seven numbers in a row is arithmetic.

scan-reads-lead = Reads and analyzes every supported file in
scan-unchanged-skipped = Files that have not changed are skipped, unless this version of the program analyzes them differently.
scan-reanalyze = Re-analyze everything
scan-reanalyze-note = reads every file again, then looks for duplicate recordings again.
scan-changed = Scan changed files
scan-last-run = last run
scan-never-run = this folder has never been scanned
scan-stale-analysis = { $count ->
    [one] { $count } song was analyzed by an earlier version of this program. Scan the folder to update it. Nothing else is needed.
   *[other] { $count } songs were analyzed by an earlier version of this program. Scan the folder to update them. Nothing else is needed.
  }
scan-browse-what-was-found = Browse what was found
scan-stopped-early = The scan stopped before it finished. Everything read so far is saved, but the folder is not marked as scanned. Run the scan again to continue. Unchanged files are skipped, so it picks up where it stopped.
scan-stopped-in-tail = The scan stopped after every file was read and saved, so the folder is marked as scanned. The folder list is rebuilt the next time you open the Folders page, which can take a few minutes for a large folder.

scan-tally = { $done } of { $total } read · { $percent }% in the database ({ $written } written this run) · { $parsed } analyzed · { $skipped } unchanged
scan-failed = { $count ->
    [one] { $count } failed
   *[other] { $count } failed
  }
scan-waiting = { $count ->
    [one] { $count } waiting to be written
   *[other] { $count } waiting to be written
  }
scan-waiting-title = Read and analyzed, but not yet saved to the database. New songs keep appearing in the list until this reaches zero.

scan-found = { $count ->
    [one] { $count } file found so far
   *[other] { $count } files found so far
  }
scan-rate = { $rate } files a second
scan-remaining = about { $time } left
scan-step-if-changed = only if something changed
scan-stop = Stop
scan-stop-title = Stops after saving the files already read. Everything read so far is kept, and the next scan continues from there.
scan-stopping = Stopping: saving the files already read.

scan-meter-reading = reading
scan-phase-preparing = loading the results of the last scan
scan-phase-looking = looking for files
scan-phase-reading = reading and analyzing
scan-phase-indexing = indexing folders
scan-phase-forgetting = removing files that no longer exist
scan-phase-duplicates = looking for duplicates
scan-phase-measuring = optimizing the database
scan-phase-stopped = stopped
scan-phase-finished = finished

## The browse table's columns ------------------------------------------------------
#
# `column-language` is the language a song is *sung* in. What language these pages are written in is
# `settings-locale-`, and the two never share a word.

songs-no-matches = No matches.
songs-select-all-title = select all on this page. Shift-click two boxes to select the rows between them
column-artist = Artist
column-title = Title
column-first-words = First words
column-language = Lang
column-length = Len
column-suitability = Suitability
column-score = Score
column-score-title = Your score
column-melody = Melody
column-melody-title = Checked when a melody channel was found. Hover to see which channel
column-copies = Copies
column-copies-title = Byte-identical copies on disk
column-versions = Versions
column-versions-title = Other files that seem to be the same recording

## Walking the folders on this computer ---------------------------------------------

open-indexed = indexed
open-open = Open
open-nothing-found = nothing found
open-no-folder-called-that = no folder with that name here
folders-range = page { $page } of { $pages } ({ $total ->
    [one] { $total } folder
   *[other] { $total } folders
  })

## Favorites ----------------------------------------------------------------------

favorites-new-placeholder = new favorite
favorites-create = Create
favorites-none-yet = None yet.
favorites-name = Name
favorites-songs = Songs
favorites-second-copies = Extra copies
favorites-second-copies-title = Entries that are another version of a song already in this list
favorites-working-list = Working list
favorites-working-list-title = A temporary list of songs to sort later, not a regular favorite
favorites-set-aside-title = the songs in this list are set aside to sort later
favorites-rename = Rename
favorites-tidy = Remove extra copies
favorites-delete = Delete
favorites-tidy-confirm = { $count ->
    [one] Remove { $count } entry from { $name }? It is another copy of a song already in this list. The best copy of each song stays.
   *[other] Remove { $count } entries from { $name }? Each one is another copy of a song already in this list. The best copy of each song stays.
  }
favorites-delete-confirm = Delete { $name }? The songs in it are not deleted.
favorites-delete-confirm-sourcing = { $count ->
    [one] { $packages } gets its songs from this list. Its next sync would remove every song this list added.
   *[other] These packages get their songs from this list, and their next sync would remove every song it added: { $packages }.
  }

## Searching the words --------------------------------------------------------------

lyrics-contain = lyrics contain
lyrics-part-of-a-lyric = part of a lyric
lyrics-how-it-matches = Accents are ignored. The last word can be incomplete. Put words in quotation marks to find them in that order.

## The two curation tabs ------------------------------------------------------------

curate-package = Package
curate-add = Add
curate-no-packages = No packages yet.
curate-put-ticked-in = add selected songs to
curate-file = Add
curate-no-favorites = No favorites yet.

## Building a package -------------------------------------------------------------
#
# The phase is a value rather than a key, because four of the eight carry a count, a position or a
# file name. See `build::Phase`.

build-phase-starting = starting
build-phase-reading = reading the package
build-phase-packaging = { $count ->
    [one] packaging { $count } song
   *[other] packaging { $count } songs
  }
build-phase-song = song { $index } of { $total }: { $name }
build-phase-encoding = re-encoding song { $number } (this may take a while)
build-phase-writing = writing { $name } (all songs read)
build-phase-done = done
build-phase-stopped = stopped

build-done = { $done } of { $total } ({ $percent }%)
build-volume-now = Volume { $number }
build-written = { $count } added
build-skipped = { $count } skipped
build-encoding = re-encoding this song, { $percent }%. The song count does not change until it finishes.

## Searching the words, continued ---------------------------------------------------

lyrics-type-a-line = Type a line of lyrics to find the songs that contain it.
lyrics-none-indexed-lead = No lyrics are indexed yet. Run “Re-analyze everything” on the
lyrics-none-indexed-tail = page.
lyrics-not-found = Not found.

## Songs with a similar name ---------------------------------------------------------

similar-heading = Songs with a similar name
similar-how-it-matches = Capitalization, accents, punctuation and words such as “the” or “karaoke” are ignored. Misspelled words still match. The closest matches come first, and the last ones may be different songs.
similar-type-a-name = Type a title or an artist to find songs with a similar name.
similar-not-found = No song has a similar name.
similar-likeness-title = how alike the two names are
similar-searched-from-title = the song this search started from

## Songs that sing the same words ------------------------------------------------------

words-heading = Songs with the same lyrics
words-how-it-matches = Credits, web addresses and section labels are skipped, and capitalization, accents and punctuation are ignored. A file missing a verse, or with one line transcribed differently, still matches. Covers with rewritten lyrics and medleys do not.
words-too-few = This song has too few lyrics to compare with other songs.
words-not-found = No other song has these lyrics.
words-likeness-title = how much of the two lyrics match word for word
column-likeness = Likeness
column-language-title = What language it is sung in, as an ISO 639-1 code
column-suitability-title = Automatic suitability, 0-10
column-score-own-title = Your own rating, 0-10 or unset

## The folder tree -------------------------------------------------------------------

folders-all = all folders
folders-none-lead = No folders to show. Either this folder contains no readable songs, or the corpus has not been
folders-none-link = scanned
folders-none-tail = yet.
folders-folder = Folder
folders-songs-title = Number of different songs in this folder and its subfolders (not files)
folders-suitability-title = Average automatic suitability of those songs, 0-10
folders-up = up
folders-files-here = files here
folders-browse = Browse
folders-only-this = Only this folder

## A row in the browse list ---------------------------------------------------------
#
# Four of these carry a value and are composed in `SongRow::say`, where a test can reach them.

row-artist-title = every song by { $artist }
row-melody-title = channel { $channel }
row-versions-title = { $count ->
    [one] this row represents { $count } file that seems to be the same recording
   *[other] this row represents { $count } files that seem to be the same recording
  }
row-hidden-version-count-title = { $count ->
    [one] one of { $count } file that seems to be the same recording
   *[other] one of { $count } files that seem to be the same recording
  }
row-hidden-version = hidden
row-hidden-version-title = the song list shows a different version of this recording instead. Click to open that one
row-favorites-close = close the list
row-favorites-filed = { $count ->
    [one] in { $count } favorite. Choose another, or remove it from one
   *[other] in { $count } favorites. Choose another, or remove it from one
  }
row-favorites-working = { $count ->
    [one] in { $count } working list and no regular favorite. Choose a favorite, or remove it from one
   *[other] in { $count } working lists and no regular favorite. Choose a favorite, or remove it from one
  }
row-favorites-none = add to a favorite
row-take-out-of = remove from { $name }
row-put-in = add to { $name }

row-from-file-name = file name
row-no-title-title = no title found in the file
row-edited = ed
row-edited-title = edited
row-deleted = deleted
row-deleted-title = this song was deleted. It does not appear in any list, search or package
row-file-name-title = file name
row-language-unknown = unknown
row-language-more = more
row-set = Set
row-score-title = your own rating
row-edit-title = edit the title and artist here
row-youtube-title = search YouTube
row-similar-title = find songs with a similar name
row-words-title = find songs with the same lyrics
row-which-favorite = in which favorite?
row-working-lists = working lists
row-no-favorites = No favorites yet. Type a name to create one and add this song to it.
row-create-and-file = Create & add

## Opening a folder, while it takes a while -------------------------------------------
#
# The phases are a value rather than a key, because three carry a count and an open runs before any
# page exists. The console banner asks for the English rendering, a log being written in English.

opening-database = opening the database
opening-closing-previous = closing the folder that was open
opening-up-to-date = bringing the database up to date
opening-indexing = { $missing ->
    [one] building { $missing } missing index and gathering statistics
   *[other] building { $missing } missing indexes and gathering statistics
  }
opening-working-out-language = detecting the language of each song
opening-tidying-text = cleaning up the text read from the files
opening-folding = preparing { $done } of { $total } titles for sorting
opening-reading-words = reading the lyrics of { $done } of { $total } songs
opening-gathering-statistics = gathering statistics for the whole corpus
opening-folding-journal = saving pending changes to the database
opening-finishing = finishing

# The same eleven again, as the names on the checklist beside the sentence above. Bare of the counts,
# which arrive next to the running rung as `opening-step-count`, and in the present tense of a list
# rather than of a thing happening now.
opening-step-closing-previous = closing the folder that was open
opening-step-database = opening the database
opening-step-up-to-date = bringing the database up to date
opening-step-indexing = building the indexes
opening-step-folding = preparing titles for sorting
opening-step-working-out-language = detecting the language of each song
opening-step-reading-words = reading the lyrics of each song
opening-step-tidying-text = cleaning up the text read from the files
opening-step-gathering-statistics = gathering statistics for the whole corpus
opening-step-folding-journal = saving pending changes to the database
opening-step-finishing = finishing
opening-step-count = { $done } of { $total } · { $percent }%

## The folder picker ----------------------------------------------------------------

open-title = Open a folder
open-back = back
open-opening-a-folder = opening a folder
open-choose-a-folder = choose a folder of karaoke files
open-opening = Opening
open-opened = Opened
open-progress = Opening { $root }: { $phase } · { $seconds }s.
open-migrating-hint = The first time a new version opens a large corpus, it updates the database, which can take a few minutes. If you stop it, it continues the next time.
open-recent = Recent
open-database-gone = its database no longer exists
open-not-found = not found
open-forget-title = remove from this list
open-browse = Browse
open-browse-this-computer = Browse this computer
open-or-type-a-path = Or type a path
open-path-placeholder = a folder of .mid, .kar, .mp3+.cdg or video files
open-create-here = Create here
open-recent-counts = { $songs ->
    [one] { $songs } song
   *[other] { $songs } songs
  } · { $files ->
    [one] { $files } file
   *[other] { $files } files
  }

## Getting into a machine ------------------------------------------------------------

access-signed-in = Signed in to this machine.
access-forget-it = Forget password
access-debugging-off = Turn Debugging off
access-debugging-on = Turn Debugging on
access-what-signing-in-buys = Signing in gives you admin access, which you need to send and install packages. Debugging is a separate setting on the machine. Play needs it to test a song on a machine other than this computer. A change takes effect when that machine restarts, so the button above shows the setting the machine is using now.
access-password-saved = The password for this machine is saved on this computer.
access-retype = Type a different password
access-password = Password
access-password-placeholder = admin password
access-remember-it = remember the password on this computer
access-sign-in = Sign in
access-which-password-lead = The machine’s admin password, the same one its
access-which-password-tail = page asks for. If no password is set, use the six-digit PIN shown on the machine’s screen. The password is exchanged for a sign-in token, which is kept in memory until you close this program.
access-tick-to-save = Check the box to save the password in this computer’s settings folder, under this machine’s ID. It is never saved in the song folder.
access-owner-only = Only you can read the file.
access-no-protection = The file has no protection beyond your profile folder.
access-nothing-to-save-for = No machine has responded at this address yet, so there is no password to save. Click “Save and check” first.

## Files that look like one recording ---------------------------------------------------

duplicates-heading = Files that seem to be the same recording
duplicates-none-lead = No duplicates found yet. This compares the structure of every song with every other song, so the folder must be scanned first. For a few hundred thousand files it takes a few seconds.
duplicates-none-tail = does this automatically at the end, so you only need to run it yourself between scans.
duplicates-found = { $groups ->
    [one] { $groups } group of files seems to be the same recording. The song list shows only the best copy in each group and hides the other { $hidden } songs, so you do not curate them twice.
   *[other] { $groups } groups of files seem to be the same recording. The song list shows only the best copy in each group and hides the other { $hidden } songs, so you do not curate them twice.
  }
duplicates-nothing-to-judge = Nothing was merged, and you do not need to review anything. Only listening can tell whether the files in a group are really the same recording, so each song's page lists its group with a play button next to every version. To turn grouping off, use “every version” in the song list's filter bar.
duplicates-look-again = Search again
duplicates-look-again-note = Reads the whole corpus and replaces the previous results. A pair that no longer matches is removed. A pair you marked as different stays that way.
duplicates-identical-heading = Byte-identical copies
duplicates-identical-note = There is nothing to do here. Songs are identified by a hash of their contents, so identical files are already one song with several paths. The Copies column shows how many.
duplicates-more-than-one-copy = Songs with more than one copy, most copies first

## Packages -------------------------------------------------------------------------

packages-new = New package
packages-name = Name
packages-name-placeholder = Classic Rock Vol 1
packages-volumes = { $count ->
    [one] { $count } volume
   *[other] { $count } volumes
  }
packages-version = Version
packages-version-title = Three numbers with dots between them, like 1.0.0
packages-publisher = Publisher
packages-first-number = First number
packages-numbering = The package ID is generated and never changes, so rebuilding with more songs updates the same package. Song numbers in a package go from 1 to { $highest }. The machine adds thousands to identify the package, so the numbers you enter here cannot clash with another installed package.
packages-create = Create
packages-open = Open package
packages-path-to = Path to a
packages-import-note = Songs are matched to this corpus by content hash, and any corrections saved in the package are imported too. Songs whose files are not in the corpus folder are listed, not silently skipped.
packages-import = Import
packages-from = From
packages-last-built = Last built
packages-never = never
packages-delete-confirm = Delete the package { $name }? The songs and any .kmpkg files already built are not deleted.

## One package -----------------------------------------------------------------------

package-id-title = This package's generated ID. It never changes.
package-id = ID
package-volume-format = volume name
package-volume-format-title = How the volume number is added after the package name, in the file name and the manifest. It is added once the package has two volumes, or from the first volume when the box below is checked.
package-volume-format-note = {"{"}n{"}"} is the number: vol{"{"}n{"}"} names them vol1, vol2.
package-number-one-volume = number the volume even when there is only one
package-number-one-volume-title = For a package that will grow past 999 songs. The first file is named vol1 from the first build, so its name does not change when a second volume is added.
package-find-songs = Find songs to add
package-folder = folder
package-file = package file
package-build = Build the package file
package-build-all = Build every volume
package-build-all-note = Each volume is written into the folder under its own default name.
package-write-listing = also save a song list next to it
package-build-linked = build a linked package, which does not contain song files
package-build-linked-hint = A linked package refers to each song file by its path in this folder. It only plays on a machine that allows linked packages and has a folder with the same files. Songs inside a zip file are skipped, and videos are not re-encoded.
packages-linked = linked
package-build-linked-root = A linked package plays its songs from the folder { $folder }. The machine needs this folder inside its linked packages folder.
package-build-linked-root-all = The songs are not in one shared folder, so a linked package plays them from anywhere in the machine's linked packages folder.
package-spec-file = spec file
package-write-spec = Write spec
package-spec-for = Spec for
package-name = name
package-version = version
package-volume = volume
package-publisher = publisher
package-first-number = first number
package-default-language-title = Used for any song in this package that has no language set. It only changes the package, not the songs.
package-unclassified-are = Default language
package-refuse-to-build = none (stop the build)
package-in-this-corpus = in this corpus
package-every-language = all languages
package-empty = Empty.
package-member-count = { $count } of { $highest } songs. A package that gets its songs from favorites starts a new volume when its lists grow past this.
package-volume-tab = { $count ->
    [one] Volume { $number } · { $count } song
   *[other] Volume { $number } · { $count } songs
  }
package-number = No.
package-source-missing = source file missing
package-numbering-note = A number is saved when you leave the field. A number already used by another song in this package is not accepted, and numbers are not swapped automatically. When a sync removes a song, its number is reserved for it. No other song gets that number until you fill it or release it.
package-held-for = Reserved for
package-held-title = A sync removed this song, but a printed songbook still lists it at this number. Put another version of it here, or release the number.
package-held-gone = no longer in the corpus
package-held-move = Move No. { $number } here
package-held-move-volume = Move No. { $number } of volume { $volume } here
package-held-from-volume = From volume
package-held-from-number = No.
package-held-fill = Move here
package-held-move-open = Move a song here…
package-held-release = Release

## Sourcing a package from favorites ------------------------------------------

package-sourced-from = Gets songs from
package-no-sources-yet = No lists yet, so you add songs to this package yourself.
package-no-favorites-lead = No favorites yet. Create one on the
package-every-list-is-a-source = This package already gets songs from every available list.
package-also-source-from = Also get songs from
package-add-source = Add
package-sources-note = A package that gets its songs from a list contains what that list contains. It is not offered when you add songs to a package one at a time. Working lists cannot be used, because they hold songs set aside to sort later.
sync-button = { $count ->
    [one] Sync from { $count } list…
   *[other] Sync from { $count } lists…
  }
sync-note = Adds the songs in the lists and removes the songs that are no longer in them. Songs that stay keep their numbers, and the number of a removed song is reserved.
sync-no-sources-note = Add a list above to fill this package from it.
sync-from = from
sync-adding = { $count ->
    [one] { $count } will be added
   *[other] { $count } will be added
  }
sync-removing = { $count ->
    [one] { $count } will be removed, and its number reserved
   *[other] { $count } will be removed, and their numbers reserved
  }
sync-returning = { $count ->
    [one] { $count } will get its reserved number back
   *[other] { $count } will get their reserved numbers back
  }
sync-keeping = { $count ->
    [one] { $count } will stay as it is
   *[other] { $count } will stay as they are
  }
sync-starts-volumes = { $count ->
    [one] every volume is full, so this starts a new one
   *[other] every volume is full, so this starts { $count } new ones
  }
from-filter-keep-sourced = and keep filling it from

package-raise-first-build = increase the version on every build after this one
package-raise-to = increase the version to { $version } on this build
package-raise-not-three-numbers = increase the version (not possible, because “{ $version }” is not three numbers)

## Settings ---------------------------------------------------------------------------

settings-machine = Machine
settings-base-url = base URL
settings-save-and-check = Save and check
settings-discover = Discover
settings-discover-note = Lists machines found on this network. Nothing changes until you click “Select”.
settings-machine-used-for = Used to test-play a song and to install a finished package.
settings-here-lead = This machine runs on this computer, so Test-play sends it the file path without copying the file. It only plays files inside the folders listed in its
settings-here-tail = setting. That list is empty on a new install, so test-play fails until you add a folder to it.
settings-elsewhere-lead = This machine is on another computer on the network, so Test-play uploads the song, which can take a while for a video. It only accepts uploads when its
settings-elsewhere-tail = setting is on. That setting is off on a new machine, so test-play fails until you turn it on.
settings-which-setting-lead = The error message says which setting to change. Run
settings-on-that-machine = on that machine
settings-which-setting-tail = to find the settings file.

settings-backup = Backup
settings-backup-to = backup to
settings-write-backup = Write the backup
settings-hand-set = { $count ->
    [one] { $count } song has changes you made.
   *[other] { $count } songs have changes you made.
  }
settings-restore-from = restore from
settings-overwrite = overwrite
settings-restore = Restore
settings-restore-confirm = Restore from this file?

settings-suggested-tags = Suggested tags
settings-comma-separated = comma-separated
settings-kept-in = Kept in
settings-kept-in-tail = , which you can also edit by hand.

settings-this-folder = This folder
settings-root = Root
settings-files = Files
settings-deleted = Deleted
settings-did-not-parse = { $count ->
    [one] { $count } of them could not be read
   *[other] { $count } of them could not be read
  }

## The songs page's filter bar ---------------------------------------------------------
#
# `songs-language` is the language a song is *sung* in. What language these pages are in is
# `settings-locale-`, and the two never share a word.

songs-find-placeholder = title or artist
songs-find-title = part of a title or an artist. Put words in quotation marks to find them in that order
songs-only-this-artist = only this artist
songs-artist-title = only songs by exactly this artist
songs-sort = sort
songs-sort-title = title
songs-sort-artist = artist
songs-sort-suitability = suitability
songs-sort-length = length
songs-sort-updated = recently updated
songs-sort-added = recently added
songs-your-score = your score
songs-your-score-title = the rating you set, in the Score column
songs-copies = copies
songs-copies-title = how many byte-identical files on disk this song has
songs-language = language
songs-language-not = exclude
songs-language-not-title = hide all songs in this language, in addition to any already excluded
songs-show-filenames = show file names
songs-show-filenames-title = show each song's file name beside its title
songs-show-first-words = show first words
songs-show-first-words-title = show the first line of each song's lyrics, as printed in the songbook
songs-show-warnings = show file warnings
songs-show-warnings-title = show what the analysis found wrong with each song
songs-band-quality = Quality
songs-suitability-title = the quality of the source file
songs-any = any
songs-unset = unset
songs-set = set
songs-melody-channel = melody channel
songs-melody-found = found
songs-melody-not-found = not found
songs-band-song = song
songs-media-type = media type
songs-media-type-title = MIDI, video, MP3+G, or all of them
songs-any-if-set = any known language
songs-tags = tags
songs-add-tag-title = also include songs with this tag
songs-add-one = add one
songs-suggested = suggested
songs-lyrics = lyrics
songs-per-syllable = per syllable
songs-per-line = per line
songs-lyrics-none = none
songs-encoding = encoding
songs-encoding-title = “guessed” means the CP1252 fallback was used. That is about a third of a typical corpus, and these are the songs whose text is worth checking
songs-encoding-guessed = guessed
songs-encoding-detected = detected
songs-encoding-pinned = pinned
songs-band-state = state
songs-favorite = favorite
songs-filed = in favorites
songs-filed-title = whether a song is in any favorite, in a regular favorite (not a working list), or in none
songs-in-any-favorite = in any favorite
songs-in-filed-favorite = in a regular favorite, not a working list
songs-in-no-favorite = in no favorite
songs-in-no-filed-favorite = in no regular favorite
songs-more-than-one = more than 1
songs-more-than-ten = more than 10
songs-added = added
songs-added-title = when a scan first found this song
songs-added-day = in the last day
songs-added-week = in the last 7 days
songs-added-month = in the last 30 days
songs-added-over-month = more than 30 days ago
songs-every-version = every version
songs-every-version-title = show every file of a recording, not just the best copy of each
songs-not-packaged = not packaged
songs-only-deleted = only deleted
songs-only-deleted-title = show only deleted songs

kind-midi = MIDI
kind-video = video
kind-cdg = MP3+G
kind-ultrastar = UltraStar
kind-lrc = LRC

## The curation tabs --------------------------------------------------------------------

songs-tab-language = Language
songs-tab-tags = Tags
songs-tab-titles = Titles
songs-tab-analysis = Analysis
songs-tab-delete = Delete
songs-scope-ticked = the selected songs
songs-scope-matching = every matching song
songs-to = to
songs-set-language-of = set the language of
songs-only-if-not-set = only if not set
songs-tag-add = add
songs-tag-remove = remove
songs-delete = delete
songs-undelete = restore
songs-delete-note = a deleted song only appears with the "only deleted" filter, and its files are not scanned again
songs-the-tag = the tag
songs-tag-title = Only ASCII letters, digits and - are allowed. Accents are removed, so "Forró" becomes "forro"
songs-apply = Apply
songs-make-package-called = create a package from every matching song, named
songs-make = Create
songs-add = add
songs-no-packages-lead = No packages yet. Create one on the
songs-no-favorites-lead = No favorites yet. Create one on the
songs-page-tail = page.
songs-put-into = add to
songs-take-out-of = remove from
songs-title-from-filename = Title from file name
songs-title-from-filename-note = Replace the title of the selected songs with their file names, and clear the artist set in the file.
songs-fix-capitals = Fix capitalization
songs-fix-capitals-note = Capitalize each word in the title and artist of the selected songs, except short words such as "the" and "de". Names you typed that already mix upper and lower case are not changed.
songs-split-artist = Artist from the title
songs-split-artist-note = Split the title of the selected songs at the first "-" and move the part before it to the artist. Only songs with no artist are changed.
songs-recalculate-of = recalculate the suitability of
songs-recalculate = Recalculate
songs-recalculate-note = Reads each file again. Changes you made are kept.
songs-hint = Suggest which to play first
songs-hint-clear = Clear
songs-hint-note = Numbers the selected MIDI songs 1, 2, 3..., best first. The list order does not change and nothing is saved.

## A song's own page ---------------------------------------------------------------------
#
# `songs-tab-language` labels the language a song is *sung* in. Which language these pages are in is
# `settings-locale-`, and the two never share a word.

song-back = back to the list
song-no-title-title = the file has no title, so its file name is shown
song-test-play = Test-play
song-open-in-os = Open in OS
song-similar = Similar names
song-words = Same lyrics
song-download = Download
song-youtube = YouTube
song-favorites-title = the favorites this song is in

song-merged-lead = This song is marked as the same recording as
song-another-song = another song
song-merged-tail = , so it is hidden from the song list.
song-unmerge = Unmerge
song-duplicate-lead = Another file seems to be the same recording and has better quality, so the song list shows
song-that-one = that one
song-duplicate-tail = instead of this one. This was detected automatically by comparing the two files.
song-show-anyway = Show it anyway
song-show-anyway-title = show this file in the song list again, until the next duplicate search

song-tab-details = Details
song-tab-files = Files
song-tab-filing = Organize
song-tab-lyrics = Lyrics
song-tab-advanced = Advanced

# The Advanced tab's words control. A file can be a good arrangement and a bad karaoke song, and
# only somebody listening can tell the difference in the cases the analysis cannot name.
song-lyrics-heading = Lyrics on screen
song-lyrics-automatic = Automatic
song-lyrics-automatic-hidden = hidden, because the file has no lyrics to follow
song-lyrics-automatic-shown = shown
song-lyrics-show = Always show
song-lyrics-hide = Never show
song-lyrics-note =
    The song plays either way. Turn lyrics off for a file whose lyrics are out of sync, contain the
    arranger's notes instead of words, or belong to another song. The screen then shows "no lyrics"
    in the corner. Rebuild the package to apply this change on a machine.

package-tab-songs = Songs
package-tab-sources = Sources
package-tab-build = Build

song-file-says-nothing = (not set in the file)
song-language-declared = Not set, so this song is treated as { $name }. The file's header says { $code }.
song-language-declared-default = Not set, so this song is treated as { $name }. The file's header says { $code }, which most karaoke files use regardless of their language.
song-language-from-encoding = Not set, so this song is treated as { $name }, based on the encoding of its lyrics.
song-language-guessed = Not set, so this song is treated as { $name }, detected from its lyrics with { $percent }% confidence.
song-language-unknown-code = The file's header says { $code }, which is not a language code this version recognizes.

song-transpose = Transpose
song-semitones = semitones, applied by default
song-notes = Notes
song-correction-note = applied every time this song plays, here and on the machine

song-file-analysis = File analysis
song-file-info = File info
song-suitability-parts = lyrics { $lyrics }/3 - sync { $sync }/3 - channels { $channels }/2 - arrangement { $arrangement }/2
song-native-karaoke = Native karaoke file.
song-your-rating = Your rating
song-melody-channel = channel { $channel }
song-melody-channel-confidence = channel { $channel } ({ $percent }% confidence)
song-melody-not-found = not found
song-melody-no-candidates = not found - no instrument plays any notes
song-melody-nothing-monophonic = not found - no channel plays one note at a time
song-melody-outside-vocal-range = not found - every channel that plays one note at a time is outside the singing range
song-melody-silent-under-the-words = not found - no channel plays while the lyrics are sung
song-melody-no-supporting-evidence = not found - no channel that plays one note at a time follows the lyrics
song-melody-ambiguous = not found - two or more channels fit equally well
song-format = Format
column-length-full = Length
song-content-label = Content
song-content = { $notes } notes across { $channels } channels - { $lines } lines, { $syllables } syllables
song-encoding = Encoding
song-encoding-guess = This is a guess. Check the lyrics on the Lyrics tab, and pin the correct encoding if the text looks wrong.
song-picture = Picture
song-codecs = Codecs
song-audio = audio
song-graphics-file = Graphics file
song-graphics = Graphics
song-cdg-length = lyrics last { $words }
song-cdg-audio = { $channels ->
    [one] { $channels } channel
   *[other] { $channels } channels
  }
song-cdg-graphics = { $tiles } tiles - { $packets } packets
song-cdg-unknown = { $count ->
    [one] { $count } packet uses a CD+G instruction this build does not implement.
   *[other] { $count } packets use a CD+G instruction this build does not implement.
  }
song-added = Added
song-hash = Hash
song-warnings = Warnings

song-files-heading = { $count ->
    [one] Files on disk
   *[other] Files on disk - { $count } identical copies
  }
song-no-files = None of this song's files are in the corpus folder anymore. It is kept because a package still includes it. Restore the folder and scan again, or remove the song from the package.
song-bytes = bytes
song-folder-title = every song under this folder, subfolders included
song-songs-in-folder = songs in this folder
song-versions-heading = { $count ->
    [zero] Other versions
   *[other] Other versions - { $count }
  }
song-no-other-versions = No other file here looks like this recording.
song-other-versions-note = These files have different contents but the same structure and name. The song list shows one of them and hides the rest, so you do not curate the same song twice. Use the play buttons to check whether they really are the same recording.
song-test-play-version-title = test-play it, to hear whether it is the same recording
song-not-the-same = Not the same
song-not-the-same-title = never group these two again

song-tag-title = what you type is converted to lowercase, and only ASCII letters, digits and - are kept
song-no-favorites-defined = No favorites yet.
song-save-favorites = Save favorites
song-no-packages = Not in any package.
song-as-number = as number
song-add-to-package = Add to package
song-replace-number = Put in place of number
song-replace-in = in
song-replace = Replace
song-replace-title = Give this song the number another song has in a package. The other song leaves the package, and the number stays the same.

song-decode-as = decode as
song-show = Show
song-loading = loading
song-text-events = Text events in this file
song-show-raw = Show the raw text

song-channels = Channels
song-channel = Channel
song-instrument-in-file = Instrument in the file
song-notes-column = Notes
song-track = Track
song-ignore-bank = Ignore bank select
song-silence = Mute
song-recentre-bend = Fix a stuck bend
song-recentre-bend-title = This part bends a note and never fully returns it, so later notes play out of tune. Check this to reset the bend before those notes.
song-play-as = Play as
song-drums = drums
song-no-melody = no melody
song-melody-is-this = the melody is on this channel
song-a-kit = a kit, not an instrument
song-save-corrections = Save corrections

## What an action answers with -----------------------------------------------------------
#
# Each of these is said from a handler, in the language the page that pressed the button is being
# drawn in. A sentence carrying a count or a name is composed with arguments instead; those sit with
# the page they belong to.

said-added-to-favorite = Added to that favorite.
said-build-it-first = Build the package first. There is no file to install yet.
said-choose-a-favorite = Choose a favorite first.
said-corrections-saved = Corrections saved.
said-favorite-created = Created { $name }. Add songs to it from the Songs page.
said-favorite-renamed = Renamed to { $name }.
said-favorite-deleted = Deleted. The songs in it were not changed.
said-favorite-gone = That favorite no longer exists. Reload the page.
said-filter-already-gone = That filter was already deleted.
said-filter-renamed = Renamed to { $name }.
said-filter-saved = Saved as { $name }.
said-filter-saved-not-drawn = Saved { $name }, but the list of saved filters could not be updated: { $error }
said-filter-updated = { $name } was updated.
said-forgotten = Removed.
said-in-no-favorites = In no favorites.
said-name-first = Enter a name first.
said-name-the-backup = Enter the backup file to restore from.
said-name-the-package = Give the package a name first.
said-no-folder-given = No folder specified.
said-no-folder-open = No folder is open.
said-no-numbers-to-clear = There are no numbers to clear.
said-not-a-number = That is not a number.
said-now-number = Now number { $number }.
said-choose-a-package = Choose a package first.
confirm-replace = Number { $number } in { $package } is { $old }. Put { $new } in its place?
confirm-replace-favorites = { $count ->
    [one] This package follows the list { $favorites }, so { $new } also takes its place there.
   *[other] This package follows the lists { $favorites }, so { $new } also takes its place in them.
  }
said-replaced = { $new } is now number { $number } in { $package }, in place of { $old }.
said-replaced-in-favorites = It also took its place in { $favorites }.
said-replace-empty = No song has number { $number } in { $package }.
said-replace-held = Number { $number } in { $package } is reserved for { $title }. Fill it on the package's Songs tab, with a song already in the package.
said-held-filled = Number { $number } is filled.
said-held-released = Number { $number } is released. The next sync can give it to another song.
said-replace-same-song = This song already has number { $number } there.
said-replace-already-in = This song is already in that package, as number { $number } in { $package }. Remove it there first, or replace another song with it.
said-replace-merged = This song was merged into another song. Use that song instead.
said-replace-deleted = This song was deleted. Restore it first, or choose another song.
said-nothing-change = Nothing to change.
said-nothing-is-ticked = No songs are selected.
said-nothing-matches-filter = Nothing matches that filter.
said-nothing-to-drop = Nothing to remove: every song in it is a different recording.
said-nothing-was-ticked = No songs were selected.
said-opened-in-browser = Opened in your browser.
said-package-created = Created { $name }. Open it to choose its songs and build it.
said-package-deleted = Deleted. Any .kmpkg files already built were not deleted.
said-rated = Rated { $value }/10.
said-rating-cleared = Rating cleared.
said-lyrics-hidden = The lyrics will not be shown while this song plays.
said-lyrics-shown = The lyrics will be shown while this song plays.
said-lyrics-automatic = The lyrics are shown or hidden automatically.
said-removed-from-favorite = Removed from that favorite.
said-removed = Removed from this package. The song itself was not changed.
said-renumbered = { $count ->
    [one] Renumbered { $count } song from this package’s first number, keeping the order.
   *[other] Renumbered { $count } songs from this package’s first number, keeping the order.
  }
said-saved = Saved.
said-volume-format-refused = A volume name must contain {"{"}n{"}"} for the number, or every volume would be written to the same file. “{ $format }” was not saved.
said-saved-no-tags = Saved. No tags are suggested now.
said-suggestion-pass-unfinished = the duplicate search did not finish
said-type-a-tag = Type a tag first.
said-unmerged = Unmerged. It appears in the song list again.

## ...and what an action answers with when it counts something ---------------------------

said-language-set = { $count ->
    [one] Set the language of { $count } song.
   *[other] Set the language of { $count } songs.
  }
said-tag-set = { $count ->
    [one] Set the tag on { $count } song.
   *[other] Set the tag on { $count } songs.
  }
said-tag-removed = { $count ->
    [one] Removed the tag on { $count } song.
   *[other] Removed the tag on { $count } songs.
  }
said-deleted = { $count ->
    [one] Deleted { $count } song.
   *[other] Deleted { $count } songs.
  }
said-undeleted = { $count ->
    [one] Restored { $count } song.
   *[other] Restored { $count } songs.
  }
said-filed = { $count ->
    [one] Added { $count } song.
   *[other] Added { $count } songs.
  }
said-took-out = { $count ->
    [one] Removed { $count } song.
   *[other] Removed { $count } songs.
  }
said-re-reading = { $count ->
    [one] Re-reading { $count } file. Watch it on the Scan page.
   *[other] Re-reading { $count } files. Watch it on the Scan page.
  }
said-cleared-numbers = { $count ->
    [one] Cleared { $count } number.
   *[other] Cleared { $count } numbers.
  }
said-not-a-tag = { $typed } is not a valid tag. A tag can only contain ASCII letters, digits and hyphens. Accents are removed, so an accented o becomes a plain o, but other characters are not allowed.
said-encoding-pinned = Pinned { $encoding }. Every package built from this song will use this encoding.
said-now-a-working-list = { $name } is now a working list. Its songs no longer count as being in a regular favorite.
said-now-a-filing = { $name } is a regular favorite again.
said-dropped-second-copies = { $count ->
    [one] Removed { $count } entry. The best copy of each song stays in the list.
   *[other] Removed { $count } entries. The best copy of each song stays in the list.
  }
said-grouping-done = Found { $groups } groups of duplicate recordings, hiding { $hidden } songs ({ $pairs } pairs).
said-version-refused = A version must be three numbers separated by dots, such as 1.0.0. “{ $version }” was not saved.
said-start-number-refused = Song numbers in a package go from 1 to { $highest }. The machine adds the package's thousands, so a higher first number would belong to another package. { $number } was not saved.
said-package-full = { $name } is full. A package can hold { $highest } songs.
said-name-has-no-file-name = { $name } cannot be used as a file name. Use a name with letters or digits.
said-spec-written = { $count ->
    [one] Saved { $file } with { $count } song. You can edit it in any text editor and build it with km-pack, or keep building from this page, which does not need the file.
   *[other] Saved { $file } with { $count } songs. You can edit it in any text editor and build it with km-pack, or keep building from this page, which does not need the file.
  }
said-build-gone = { $file } no longer exists. Build it again.
said-import-uncurated = The file is marked as uncurated, and every build of this package keeps that mark.
said-imported-all = { $count ->
    [one] Imported { $package } with { $count } song, matched to a file in this folder.
   *[other] Imported { $package } with { $count } songs, all matched to files in this folder.
  }
said-imported = { $count ->
    [one] Imported { $package } with { $count } song.
   *[other] Imported { $package } with { $count } songs.
  }
said-machine-reached = Saved. Connected to “{ $name }” at { $url }.
said-machine-saved-no-answer = Saved { $url }, but no machine responded there: { $why }
said-backup-written = Saved { $file }: { $songs ->
    [one] { $songs } song
   *[other] { $songs } songs
  } with changes you made, and { $favorites ->
    [one] { $favorites } favorite
   *[other] { $favorites } favorites
  }. Keep it outside this folder. It holds your own work, which a new scan cannot recreate.
said-restored = Restored { $songs ->
    [one] { $songs } song
   *[other] { $songs } songs
  }, filed { $filed } into { $favorites ->
    [one] { $favorites } new favorite
   *[other] { $favorites } new favorites
  }, and recorded { $merges ->
    [one] { $merges } merge
   *[other] { $merges } merges
  }.
said-restored-later-format = This file was written by a newer version (format { $format }). Everything this version understands was restored.

## What a chip says a filter is doing -----------------------------------------------------
#
# A language's own name is not here: `km_kmpkg::Language` carries an English name for the pickers
# that have to show it, and that is data about the corpus.

chip-by = by { $artist }
chip-starts-with = starts with { $letter }
chip-starts-with-a-number = starts with a number
chip-starts-with-a-symbol = starts with a symbol
initial-any = any
initial-symbol = symbol
chip-suitability-high = suitability 8–10
chip-suitability-middle = suitability 5–7
chip-suitability-low = suitability under 5
chip-suitability-range = suitability { $range }
chip-score-set = { $name } set
chip-score-unset = { $name } unset
chip-score-at-least = { $name } ≥ { $score }
chip-melody-found = melody found
chip-melody-abstained = melody abstained
chip-midi-only = MIDI only
chip-video-only = video only
chip-cdg-only = MP3+G only
chip-language-unset = language unset
chip-language-any = any language
chip-language-not = not { $language }
chip-tag = tag: { $tag }
chip-lyrics-per-syllable = lyrics per syllable
chip-lyrics-per-line = lyrics per line
chip-no-lyrics = no lyrics
chip-in-favorite = in { $name }
chip-one-copy = one copy
chip-two-to-ten-copies = 2–10 copies
chip-over-ten-copies = more than 10 copies
chip-added-day = added in the last day
chip-added-week = added in the last 7 days
chip-added-month = added in the last 30 days
chip-added-over-month = added more than 30 days ago
chip-more-than-one-copy = more than one copy

## ...and the rest of what an action answers with ------------------------------------------

said-no-address-yet = The tool does not know its own address yet.
said-nothing-ticked-on-disk = No songs are selected, or none of the selected songs still has a file on disk.
said-nothing-matching-on-disk = Nothing matches that filter, or none of the matching songs still has a file on disk.
said-titles-taken = { $count ->
    [one] Took the title of { $count } song from its file name and cleared the artist.
   *[other] Took the title of { $count } songs from their file names and cleared the artist.
  }
said-titles-taken-short = { $count ->
    [one] Took the title of { $count } song from its file name and cleared the artist; { $short } had no file name to take.
   *[other] Took the title of { $count } songs from their file names and cleared the artist; { $short } had no file name to take.
  }
said-capitals-fixed = { $count ->
    [one] Fixed the capitalization of { $count } song.
   *[other] Fixed the capitalization of { $count } songs.
  }
said-capitals-fixed-short = { $count ->
    [one] Fixed the capitalization of { $count } song. { $short } already had mixed capitalization.
   *[other] Fixed the capitalization of { $count } songs. { $short } already had mixed capitalization.
  }
said-artist-split = { $count ->
    [one] Moved the artist out of the title of { $count } song.
   *[other] Moved the artist out of the title of { $count } songs.
  }
said-artist-split-short = { $count ->
    [one] Moved the artist out of the title of { $count } song. { $short } already had an artist or had no "-" in the title.
   *[other] Moved the artist out of the title of { $count } songs. { $short } already had an artist or had no "-" in the title.
  }
said-nothing-ticked-is-midi = None of the selected songs is a MIDI file. Video and MP3+G songs always have a suitability of 10, so there is nothing to compare.
said-numbered = { $count ->
    [one] Numbered { $count } song, best first.
   *[other] Numbered { $count } songs, best first.
  }
said-numbered-skipped = { $count ->
    [one] Numbered { $count } song, best first. { $skipped } are not MIDI files, so they were skipped.
   *[other] Numbered { $count } songs, best first. { $skipped } are not MIDI files, so they were skipped.
  }
said-handed-to-opener = Opened { $file } with its default app on the computer running the Package Builder. If your browser is on a different computer, use Download instead.
said-could-not-open = could not open it: { $why }
said-worker-died = the background task stopped unexpectedly: { $why }
said-shown-again = Shown in the song list again, until the next duplicate search hides it. To keep both, mark the pair as not the same.
said-pair-dismissed = Done. These two will not be grouped again, and both appear in the song list.

## What a build, an import or a restore reports -------------------------------------------

said-package-needs-a-name = A package needs a name. The name is what you see, and the ID is generated.
said-default-language-set = Saved. Songs with no language are added as { $code }. This only affects the package, not the songs.
said-default-language-cleared = Saved. A song with no language now stops the build and is listed so you can set its language.
said-package-made = { $count ->
    [one] Created { $package } with { $count } song. Build it from the Packages page.
   *[other] Created { $package } with { $count } songs. Build it from the Packages page.
  }
said-package-made-sourced = It keeps getting its songs from that list, so it is not offered when you add songs to a package one at a time. Use Sync on its page to keep it up to date with the list.
said-package-took-the-first = The filter matched more songs than a package can hold, so only the first { $count } in this order were added.
said-package-no-room = { $count ->
    [one] { $count } of them did not fit, because the package has no free numbers.
   *[other] { $count } of them did not fit, because the package has no free numbers.
  }
said-name-a-list = Choose a list first.
said-source-added = Now gets songs from { $name }. Click Sync to update the package from its lists.
said-source-removed = No longer gets songs from { $name }. The songs it added stay until the next sync.
said-source-is-a-working-list = { $name } is a working list, and a package cannot get songs from a working list. Turn off its working list setting on the Favorites page, or choose another list.
said-sources-cleared = This package no longer gets songs from any list, so you can add songs to it one at a time again. The songs already in it stay.
said-no-sources-to-sync = This package does not get songs from any list, so a sync would empty it. Add a list first.
said-nothing-to-sync = { $count ->
    [one] Already up to date with its lists: 1 song, nothing to add or remove.
   *[other] Already up to date with its lists: { $count } songs, nothing to add or remove.
  }
said-synced = Synced: { $added } added, { $removed } removed with their numbers reserved, { $kept } kept their numbers.
said-sync-returned = { $count ->
    [one] { $count } of them got its reserved number back.
   *[other] { $count } of them got their reserved numbers back.
  }
said-sync-new-volumes = { $count ->
    [one] The lists no longer fit in the package, so it has a new volume.
   *[other] The lists no longer fit in the package, so it has { $count } new volumes.
  }
said-sync-clashed = { $count ->
    [one] { $count } of them is another copy of a song already in this package. It was kept, because two recordings of a song can be different songs. Use Remove extra copies on the Favorites page to remove the extra copies.
   *[other] { $count } of them are other copies of songs already in this package. They were kept, because two recordings of a song can be different songs. Use Remove extra copies on the Favorites page to remove the extra copies.
  }
said-package-is-sourced = { $count ->
    [one] That package gets its songs from { $favorites }, so a song added here would be removed on the next sync. Add the song to that list instead.
   *[other] That package gets its songs from { $favorites }, so a song added here would be removed on the next sync. Add the song to one of those lists instead.
  }

said-build-stopped = Stopped before anything was written. The existing package was not changed.
said-build-volume = Volume { $number }:
said-build-nothing-readable = Nothing was written: no song in this package could be read.
said-build-manifest-problems = Not written. The manifest has problems:
said-build-unlanguaged = { $count ->
    [one] Not written. { $count } song has no language, and every song in a package needs one:
   *[other] Not written. { $count } songs have no language, and every song in a package needs one:
  }
said-build-unlanguaged-ways-out = Either choose a “Default language” above, which applies only to this package and does not change the songs. Or set their language on the Songs page: filter to the songs with no language in their folder, then set the language of every matching song.
said-build-written = { $count ->
    [one] Wrote { $file }, version { $version }, with { $count } song
   *[other] Wrote { $file }, version { $version }, with { $count } songs
  }
said-build-listing-written = The song list is in { $file }.
said-build-re-encoded = { $count ->
    [one] { $count } video re-encoded
   *[other] { $count } videos re-encoded
  }
said-build-copied = { $count ->
    [one] { $count } copied as it was
   *[other] { $count } copied as they were
  }
said-build-cdg-pairs = { $count ->
    [one] { $count } MP3+G pair
   *[other] { $count } MP3+G pairs
  }
said-build-ultrastar = { $count ->
    [one] { $count } UltraStar song
   *[other] { $count } UltraStar songs
  }
said-build-lrc = { $count ->
    [one] { $count } LRC song
   *[other] { $count } LRC songs
  }
said-build-left-out = { $count ->
    [one] { $count } song left out:
   *[other] { $count } songs left out:
  }
said-and-more = ... and { $count } more
said-import-unmatched = { $count ->
    [one] { $count } could not be matched to any file in this folder:
   *[other] { $count } could not be matched to any file in this folder:
  }
said-import-unreadable-language = { $count ->
    [one] { $count } song has a language this version does not recognize, so it was not imported:
   *[other] { $count } songs have a language this version does not recognize, so they were not imported:
  }
said-install-already-in-catalog = { $count ->
    [one] { $count } song already in the catalog:
   *[other] { $count } songs already in the catalog:
  }
said-restore-unmatched = { $count ->
    [one] { $count } song in the file is not in this folder. Scan the folder, then restore again:
   *[other] { $count } songs in the file are not in this folder. Scan the folder, then restore again:
  }
said-restore-rejected = { $count ->
    [one] { $count } value this version does not accept:
   *[other] { $count } values this version does not accept:
  }
said-type-the-password = Type the machine's password first.
said-signed-in-with-saved = Signed in with the password saved on this computer.
said-signed-in-remembered = Signed in. This computer will remember the password for this machine.
said-signed-in-not-written = Signed in. The password was not saved.
said-signed-out = Signed out. No password is saved for this machine.

said-package-name-taken = There is already a package called { $name }. Give this one another name.
said-debugging-on = Debugging will be on after this machine restarts. Until then, test-play does not work.
said-debugging-off = Debugging will be off after this machine restarts.

## When something goes wrong ---------------------------------------------------------------
#
# The `Display` on each error stays English: that is what the log carries. What a page says is here.

db-error-sqlite = The database returned an error: { $why }
db-error-not-found = There is no { $what } here.
db-error-no-folder = No folder is open.
db-error-busy = The database is busy saving changes. Try again in a moment.

# The page a refused navigation becomes. The sentence above is what it prints; these are the words
# around it, and the two controls are the way out that a plain sentence did not have.
error-page-title = This page could not be loaded
error-try-again = Try again
error-back-to-songs = Go to the songs
error-will-retry = This page retries automatically every few seconds.
app-error-unreachable = The karaoke machine is not responding at { $url } ({ $why }).
app-error-unexpected = The karaoke machine returned { $status }: { $body }
said-folder-not-listed = The folder could not be listed: { $why }
row-path-copies = { $path }
    { $count } copies

## The window a failure before the page shows ----------------------------------------------

window-could-not-start = { $program } could not start

said-machine-reached-at = Connected to “{ $name }” at { $url }.
said-machine-holds = { $count ->
    [one] It has { $count } song installed.
   *[other] It has { $count } songs installed.
  }
said-machine-stale = No machine has responded at this address for six hours or more. If this corpus has moved to another computer, click Discover and choose a machine on this network.
