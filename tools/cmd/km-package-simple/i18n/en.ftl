# km-package-simple: every word its pages say, in English.
#
# A message with a `{ $variable }` is filled in by the Rust. A template names only messages with
# none.

app-title = KaraokeMachine Simple Package Builder
language-picker = Language
action-quit = Quit

home-heading = Make a package from a folder
home-intro = Choose a folder of karaoke files. Every MIDI file, video, MP3+G pair and UltraStar song in it and in its subfolders becomes a song in the package. You can rename songs and leave some out before you build.
home-uncurated = Packages made here are marked as uncurated because nobody has reviewed their songs. The mark appears in the machine's package lists, but not on the television.
home-folder = Folder
home-folder-placeholder = The full path of a folder
action-read = Scan folder
action-other-folder = Choose another folder

action-browse = Browse
action-use-folder = Use this folder
action-close-browser = Close
browse-top-title = Go to the top
browse-up-title = Go up one folder
browse-this-computer = This computer
browse-place-home = Home
browse-place-icloud = iCloud Drive
browse-folders-named = Filter by name
browse-part-of-a-name = Part of a folder name
browse-nothing-found = There are no folders here.
browse-no-folder-called-that = No folders here match that name.
browse-range = Folders { $first } to { $last } of { $count }

said-failed = Something went wrong:
said-busy = Wait for the current task to finish.
said-canceled = The build was canceled. Any packages already finished are still in the output folder.
said-no-folder = That folder does not exist.
said-nothing-kept = Keep at least one song.
said-no-name = Enter a name for the package.
said-reveal-failed = The folder could not be opened.
said-linked-base-missing = The folder that linked paths start at does not exist.
said-linked-base-outside = The paths must start at the folder you chose or a folder above it.
said-linked-base-name = A folder between the two has a name that cannot be used in a linked path.

progress-reading = Reading the folder: { $done } of { $total } MIDI files.
progress-building = Writing package { $volume } of { $volumes }: song { $done } of { $total }.
progress-stopping = Stopping after the current song.

form-uncurated = The package is marked as uncurated.
form-name = Name
form-version = Version
form-publisher = Publisher
form-language = Default song language
form-out = Save to folder
form-language-hint = Used for songs whose files do not specify a language. Choose Undetermined if you do not know.
form-advanced = Advanced
form-linked = Build linked packages that do not contain song files
form-linked-hint = A linked package names each song by its path below the folder the paths start at. It only plays on a machine that allows linked packages and has this folder or a copy of it. A song inside a zip is left out.
form-linked-base = Linked paths start at
form-loudness = Measure how loud each song is
form-loudness-hint = The machine uses this to play video and MP3+G songs at the same volume as other songs. Measuring reads each song from start to end, which takes most of the build time. Songs built without it play at their original volume.
form-write-spec = Also save each package's description
form-write-spec-hint = The description is a .kmspec.yaml file saved next to the package. It lists the songs in the package, and km-pack build can use it to build the package again. It is saved even if the build fails.
linked-path-example = Path of the first song, inside the machine's linked packages folder:
linked-path-machine = On the machine, set the linked packages folder to { $folder } or a copy of it.
action-build = Build

songs-summary = { $count ->
    [one] { $kept } of { $count } song goes in
   *[other] { $kept } of { $count } songs go in
  }, as { $volumes ->
    [one] { $volumes } package.
   *[other] { $volumes } packages.
  }
songs-range = Songs { $first } to { $last } of { $count }
songs-shift-hint = Shift-click a box to keep or leave out every song between it and the last box you clicked.
column-number = Number
column-kind = Kind
column-title = Title
column-artist = Artist
column-language = Language
column-suitability = Suitability
column-keep = Keep
action-leave-out-low = Leave out every song with a suitability below { $threshold }
page-previous = Previous
page-next = Next

kind-midi = MIDI
kind-video = Video
kind-cdg = MP3+G
kind-ultrastar = UltraStar
kind-lrc = LRC

left-heading = { $count ->
    [one] { $count } file is not a song
   *[other] { $count } files are not songs
  }
left-unreadable = could not be read.
left-not-midi = is not a MIDI file this program can read.
left-copy = is a duplicate of { $detail }.
left-ultrastar = is an UltraStar file this program cannot use: { $detail }
left-lrc = is an LRC file this program cannot use: { $detail }
left-no-graphics = has no matching .cdg file, so it has no lyrics.
left-no-audio = has no matching audio file, so it has no music.
left-other = was left out: { $detail }

built-heading = { $count ->
    [one] Wrote { $count } package.
   *[other] Wrote { $count } packages.
  }
built-uncurated = Each one is marked as uncurated.
built-linked = Each one is a linked package that does not contain song files, so the machine also needs the song folder.
built-listing = Each package has a list of its songs next to it, in a .txt file with the same name.
built-spec = Each package's description is saved next to it:
built-skipped = { $count ->
    [one] { $count } song did not go in
   *[other] { $count } songs did not go in
  }
count-songs = { $count ->
    [one] { $count } song
   *[other] { $count } songs
  }
action-reveal = Show in folder
action-back = Back to the songs
action-cancel = Cancel
