# What it does

**Songs**

- **Songs are installed as packages** (`.kmpkg` files). Each package contains its songs' numbers,
  titles, artists and analysis, and it can be installed without restarting the machine.
- **Each song has a language**, so you can see which songs in a catalog are in Portuguese, for
  example.
- **Every file gets a suitability rating from 0 to 10**, with a breakdown.
- **The melody channel is identified when the machine is confident about it.** When it is not, the
  machine gives the reason.
- **The first line or two of each song's lyrics is shown**, so you can recognize the song. The
  studio-name banner that many karaoke files start with is skipped.

**Playing**

- The machine plays full screen on a television, drawn with SDL3. On Linux it can draw directly
  with DRM/KMS from a text console, with no desktop installed.
- **It can also play on a television in another room**, as a stream that a browser or a media
  player opens. See [Watching in another room](streaming.md).
- **Lyrics are highlighted in time**, syllable by syllable, using the sequencer's own clock.
- **Each song can change key and tempo**, the **guide melody** can be muted, and each song can have
  its own defaults. Videos, MP3+G songs and other songs with recorded audio can also change key and
  tempo. Because this needs more processing, it is off by default on Android and iOS. To turn it on,
  use **Allow key and tempo changes for recorded songs** in the Playback pane.
- **The silence at the end of a song is skipped**, so the next song starts as soon as the music
  ends. A quiet passage in the middle of a song does not end it. To turn this off, use **Skip the
  silence at the end of a song** in the Playback pane.
- **A lyric timing offset in milliseconds** corrects for a television that shows the picture late.
  You can adjust it during a song. It moves only the highlight, never the audio, because the
  microphones are mixed with that audio.
- **Wallpapers** change with a crossfade. They come from a folder of pictures or a zip file of them.
- **A queue** with singer names is shown over whatever is playing. Each queued song shows about how
  long until it starts.
- **Each queued song is announced before it starts.** For five seconds the screen shows the title,
  the artist and the singer's name. If the song has a long introduction, it plays during the
  announcement. The owner can change how long it lasts or turn it off.
- **Demo mode**, off by default, plays songs automatically after a minute with nothing playing, until
  someone queues a song.

<p align="center">
<img src="../images/screen-singing.webp" width="90%"
     alt="Two lines of the carol Angels From the Realms of Glory sung on the playing screen: each
syllable fills in amber as it is sung, the next line waits below in gray, and when the first line
ends the one after the next takes its row">
<br><sub><b>Singing.</b> Each syllable fills in time with the music, and the next line is shown
below it.</sub>
</p>

**Remotes**

- **The machine serves a remote at its own address.** Any phone on the network can open it, with no
  app to install.
- **A separate offline remote, KM Remote,** keeps its own copy of a machine's catalog and your
  favorites, and works while the machine is turned off. On Android, iPhone, iPad and Mac it uses the
  system's own controls and dark mode, and a tablet or a Mac gets a sidebar. It also runs on Windows
  and Linux.
- **One admin password, shown on the machine's own screen.** Every change to the machine's settings
  requires it. Nothing a singer does requires it.
- **Songs play in the order they are requested, or singers take turns.** A guest can request as many
  songs as they like. By default each song goes to the end of the queue. If you choose turns, the
  machine keeps one song per singer in the queue, and a singer's next song is added when their
  current one starts.
- **Four permission levels below the owner: view, request, add songs out of turn, and skip.** By
  default anyone in the room can request a song. You can lower that to view only, or raise it. Three
  codes that you choose give a single phone more permissions. One adds songs out of turn and changes
  the key, one also skips and plays songs immediately, and one also opens the Host tab.
- **A host can run a public night.** At a bar or a hall, guests request songs from their own phones
  and a host manages the queue from a tablet. See [Running a public night](venue.md).

**Pictures and instrument sounds**

- **KaraokeMachine Admin** (`km-admin`) finds photos that the lyrics stay readable over. It also
  offers General MIDI sound banks from a list of sixty-three. It sends either to the machine, and it
  can also send your own package, sound bank or photo.
- **The machine itself downloads only the recommended sound bank**, because it may have no
  internet connection and should not store your accounts. `km-admin` keeps a copy of everything it downloads, so you can
  send it to the machine later.
- **Pictures come from Openverse by default.** Openverse needs no account, and its picture packs can
  be shared. Pixabay and Pexels need your own API key, and their terms do not allow sharing.

**Not supported, by design**

- No scoring of singers.
- No audio files on their own, and no CD+G disc images. Only the MP3+G file pair is supported.
- No video wallpapers. A video song is supported, but a wallpaper is always a still picture.
- No microphone processing in the app, because microphones are mixed by hardware.
- No Thai, Arabic or Indic lyrics on the screen, and no right-to-left text. Japanese and Chinese are
  supported.

Each of these is a recorded decision with a reason. To propose a change, start with
[`docs/decisions/`](https://github.com/rrgmc/karaokemachine/tree/master/docs/decisions).
