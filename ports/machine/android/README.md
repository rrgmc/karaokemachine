# The Android app

A thin Gradle wrapper around the Rust machine. **There is no `externalNativeBuild` block anywhere in
this project, on purpose** — cargo builds the native side and Gradle only packages it. That keeps one
build system responsible for the Rust and one for the APK, instead of Gradle driving CMake driving
cargo.

## Building

```sh
tools/setup/fetch-assets.sh        # once: the GM SoundFont, which is not committed
tools/port/machine/android/ffmpeg.sh  # once per machine: the LGPL ffmpeg, per ABI (video builds only)
tools/port/machine/android/build.sh   # cargo -> libkm_app.so, libSDL3.so, libSDL3_ttf.so (both ABIs)
tools/port/machine/android/stage.sh   # copy them into app/src/main/jniLibs/<abi>/
tools/port/machine/android/assets.sh  # bundle assets/ + the dev remote into app/src/main/assets/
cd ports/machine/android && ./gradlew assembleDebug
```

`task build:android` is those four steps under one name, and `task build:android:native` is the three
before Gradle — the cargo half, which needs no JDK. `RELEASE=1` reaches all four and puts optimized
native libraries inside a release APK. `ARM64=1` is `--arm64-only` and **also reaches both**, for the
reason below. `NO_VIDEO=1` is `--no-video`, and `task ffmpeg:android` is the once-per-machine step.

**`--arm64-only` has to be given to `stage.sh` as well as to `build.sh`**, and typing it on the first
line alone is the trap. Skipping an ABI leaves the library an earlier both-ABI build put in the
target directory, so staging copies that one and the APK carries it. That is not merely wasted space,
because a television loads `armeabi-v7a` and nothing else. The APK would then be current on a phone
and months old on the television. `stage.sh` removes any ABI directory the run did not stage, so the
two halves cannot disagree, and its closing warning depends on that.

The Taskfile wraps these commands and is not a substitute for them: `task` is optional, and every line
above works with it absent.

**Video is on by default**, as it is in every other release command. See the `Video in a release
build` decision in `docs/decisions/`. It needs `tools/port/machine/android/ffmpeg.sh` to have run
once per ABI. `build.sh` refuses to start rather than quietly producing an APK that lists video songs
and cannot read them.

That script cross-compiles the same pinned LGPL ffmpeg 7.1.5 the macOS bundle and the Linux tarball
carry, into `~/.cache/karaokemachine/assets/ffmpeg-android/<id>/<abi>/`. It needs nothing installed
that an Android build did not already need, because the NDK supplies clang **and** a GNU make,
including on Windows. It also writes two `force`d entries into cargo's own `[env]`, without which
bindgen cannot find clang's builtin headers. The header of the script says why, and why the obvious
fix for that is a trap. `--no-video` skips all of it and stages no ffmpeg libraries.

`assets.sh` is what makes the app work on a device without pushing files by hand. Android assets live
inside the APK rather than on the filesystem, so `km_app`'s `androidassets` module unpacks them into
app-private storage on first run. Its module docs say why a `MANIFEST` is needed and why no JNI is.
Skip the step and the machine still starts, on its test tone with a system font and a generated
gradient.

Out comes `app/build/outputs/apk/flat/debug/app-flat-debug.apk`, about 78 MB with video and the
wallpaper pack. `task build:android:quest` produces the headset's `app-headset-debug.apk` beside it,
from the same native libraries.
The four ffmpeg libraries across both ABIs are only ~5 MB of that. The SoundFont (31 MB) and a
wallpaper pack (19 MB) are most of it; both are assets, and `assets.sh` prints the total.

`task build:android RELEASE=1` writes `app/build/outputs/apk/flat/release/app-flat-release.apk`, signed
with the key `KM_ANDROID_KEYSTORE` names and with `android:debuggable` off. That is the one to hand
somebody; see `How the Android applications are signed` in `docs/decisions/remotes.md`.

**`JAVA_HOME` must name a JDK 17 or 21.** Gradle 8.12 fails on JDK 25 with `Unsupported class file
major version 69`, and Android Studio's bundled JBR *is* 25. The JDK already on the machine is
therefore the wrong one. `winget install Microsoft.OpenJDK.21`. A Gradle toolchain does not help:
what fails is the JVM compiling the build script, not the one compiling the app.

The Taskfile runs Gradle through `tools/port/gradle.sh`, which checks that JDK by its version and
finds the SDK: `ANDROID_HOME`, `ANDROID_SDK_ROOT`, or Android Studio's default folder. A
`local.properties` setting `sdk.dir` (not committed, being machine-specific) is still honoured.

`app/build.gradle` fails the build with a readable message if the libraries have not been staged. The
alternative is an APK that installs and then dies at launch with `UnsatisfiedLinkError`, which says
nothing about the cause.

Worth knowing when editing the manifest: **a `--` cannot appear inside an XML comment**. The manifest
merger reports it only as `Error parsing AndroidManifest.xml`, with no line number unless you pass
`--stacktrace`. Writing out a `cargo … --example …` command in a comment is what tripped it.

`app/src/main/jniLibs/` is gitignored: it holds build products, and the debug `libkm_app.so` is over
150 MB.

## Google Play

Google Play takes an Android App Bundle (`.aab`), not an APK. This task writes it to
`app/build/outputs/bundle/flatRelease/app-flat-release.aab`:

```sh
task build:android:bundle
```

It is always a release build with both processors. It comes from the same Gradle variant as the
release APK, so the version, the libraries and the key are the same. The release workflow attaches it
to each GitHub release as `karaokemachine-<version>-android.aab`. The decision is `Google Play takes a bundle of the phone app and of the remote` in
[`docs/decisions/distribution.md`](../../../docs/decisions/distribution.md).

**Uploading is a person's step.** Nothing in the repository or in CI talks to Google Play.

**Use the existing key in Play App Signing.** Google signs every copy it hands out. When you create
the app in Play Console, choose to use an existing key and upload the release key with the PEPK tool
that Play Console offers. Copies from Google Play and from GitHub then install over each other. If
Google generates a new key instead, somebody who changes from one to the other has to uninstall
first, which deletes the songs and settings in the app.

**A copy that Google Play installed never checks for a new version.** `MainActivity.installer()` asks
Android who installed the app. For `com.android.vending` the app sends no request and shows no
notice. To see that, install with that name and look at the **This machine** tab of the setup page.
It then has no **Updates** card:

```sh
adb install -i com.android.vending app-flat-release.apk
```

**Check a bundle before you upload it.** Install the APKs that Google Play would make from it, with
[bundletool](https://github.com/google/bundletool/releases):

```sh
java -jar bundletool-all.jar build-apks --bundle app-flat-release.aab --output app.apks --connected-device
java -jar bundletool-all.jar install-apks --apks app.apks
```

bundletool signs with the debug key, so uninstall a release build first.

### The store listing

The texts and pictures are in [`play/`](play/): a folder of texts per language, `icon-512.png`,
`feature-graphic.png` and `screenshots/`. `cargo run -p km-display --example icon` draws the icon and
the feature graphic with the other icons. The screenshots show the real app with the project's own
package of public domain carols.

Google Play's limits are 30 characters for the title, 80 for the short description and 4000 for the
full description. `wc -m play/*/*.txt` counts them, with one more for the line end.

### The forms in Play Console

These are the answers saved in Play Console. They follow from what the app does. **Bold** marks a
choice that the owner made.

| Form | Answer | Why |
|---|---|---|
| Privacy policy | <https://rrgmc.github.io/karaokemachine/docs/privacy.html>, and [`privacy-pt-BR.html`](https://rrgmc.github.io/karaokemachine/docs/privacy-pt-BR.html) for the Portuguese listing | The page covers every program in this repository. The app links to it: the setup page's sign-in, and **This machine**, beside the version |
| Sign in details (app access) | Yes, some functions are restricted. Give the instructions below | The app has no account. The setup page asks for a PIN that the app shows on its own screen. Sharing the instructions with Google's partner devices is off |
| Ads | No | There is no advertising code |
| Content rating | Category "All other app types". Yes to online content. No to violence, sexuality, language, controlled substances, age-restricted products and cash rewards. No to users interacting, sharing their location and buying digital goods | The app can download the optional sound bank, which counts as online content. It contains only sample songs: carols, and one made for this project. Requests and singers' names stay on the local network. The result is the lowest rating, such as PEGI 3 |
| Target audience | **13 and over** (13-15, 16-17, 18 and over) | Nothing in the app is made for children |
| Data safety | No data collected, no data shared | The developer receives nothing. A download is a plain request with no user data. Singers' names and requests stay on the device and the local network |
| Foreground service | None declared | The app plays only while it is on the screen |
| Restricted permissions | None | `INTERNET`, `ACCESS_NETWORK_STATE` and `CHANGE_WIFI_MULTICAST_STATE` need no form. The microphone, the camera, storage and location are not requested |
| Advertising ID | Not used | The permission is not in the bundle |
| User-generated content | No | People add their own files for their own use. The app publishes nothing |
| News, health, finance, government | No | |
| App category | **Music & Audio** | |
| Contact email | **Set in Play Console** | Google Play shows it to everybody |
| Pictures made with AI | **The icon and the feature graphic have Google's label** | The screenshots show the real app, so they have none |
| Android TV | **Optional.** The app has a television launcher and banner. It reaches televisions on Google Play only after the owner opts in, which needs television screenshots and a separate review | A phone listing works without it |

**The instructions for the reviewer.** The form takes 500 characters at most. Google Play has 1.39.0,
which has no sample songs in it, so the form now says:

```
No account or payment. The app has no songs of its own. 1) Download christmas-carols-1.0.0.kmpkg (public domain) from https://github.com/rrgmc/karaokemachine/releases/latest 2) Tap the screen > gear > Install packages, and choose it. 3) Tap the screen > music notes > Queue next to a song. The setup page (gear > Set up the machine) asks for a PIN that the app shows on its idle screen; each device makes its own. Choose "Not now" for the optional sound bank.
```

**Change the form when 1.40.0 or later goes to Google Play.** These versions carry the sample songs:

```
No account or payment. 1) On the start screen, tap "Add sample songs". It installs 16 public domain Christmas carols and one song made for this project. 2) Tap the screen > music notes > Queue next to a song. It plays with its lyrics on the screen. The setup page (gear > Set up the machine) asks for a PIN that the app shows on its idle screen; each device makes its own. Choose "Not now" for the optional sound bank.
```

### What the app contains and downloads

**The app contains only sample songs, and it has no link to a place that offers songs.** They are 16
public domain carols and one song made for this project, and one tap installs them. People add their
own packages. The remote's pages, which the machine serves, link each song to a YouTube search. The app
contains:

| Work | License | Where the text is |
|---|---|---|
| GeneralUser GS 2.0.3 by S. Christian Collins, the sound bank | GeneralUser GS License v2.0 | `soundfont/LICENSE.txt` in the app's assets |
| Seven photographs, the default wallpapers | CC0 1.0 | `wallpapers/CREDITS.md` in the app's assets, with each photographer |
| ffmpeg, as separate shared libraries | LGPL 2.1 or later | `ffmpeg-COPYING.LGPLv2.1.txt` in the app's assets |
| SDL3 and SDL3_ttf, with FreeType and HarfBuzz | zlib; FreeType License; MIT | on the Licenses page |
| hls.js, htmx and jsQR, for the pages the machine serves | Apache 2.0; Zero-Clause BSD; Apache 2.0 | beside each file, and served with it |
| Rust crates | the licenses that [`deny.toml`](../../../deny.toml) allows | on the Licenses page |

There is no font in it: the app draws with the device's own fonts.

The Licenses page shows the text of each license: open the setup page, **This machine**, then
**Licenses** beside the version.

**It downloads sound banks, and nothing else that it keeps.** Each is a separate file, and each is
downloaded only when somebody asks for it.

- **ColomboGMGS2 Vanilla** 17.11 by Duwindu Tharinda Perera is the recommended bank. Its archive gives
  the license as CC BY-SA 4.0. The app asks once whether to download it, 238 MB, and shows the name,
  size and license. The **Sound** tab offers it later too. The file is an unchanged copy on a GitHub
  release of this project's author. It is not in the app.
- The development console, which is off, can download the other banks of the survey. Their addresses
  and licenses are in [`tools/setup/soundfont-banks.conf`](../../../tools/setup/soundfont-banks.conf).

## What Android's backup keeps

Android copies the app's files to the owner's Google account, and to a new device. The rules in
`res/xml/data_extraction_rules.xml`, and in `backup_rules.xml` for Android 11 and earlier, leave out
the codes, the kept evening, a library's copy, and what the app unpacks or downloads. The settings, the
catalog and pictures stay in. Song packages and the owner's own sound banks are left out of the
backup, because Android refuses one over 25 MB whole. The copy to a new device keeps them on Android
12 and later. The decision is `Android's backup leaves out the codes and what can be made again`
in [`docs/decisions/distribution.md`](../../../docs/decisions/distribution.md).

To try it, use Android's local transport on an emulator. It needs no account:

```sh
adb shell bmgr enable true
adb shell bmgr transport com.android.localtransport/.LocalTransport
adb shell settings put secure backup_local_transport_parameters is_encrypted=true
adb shell bmgr backupnow com.rrgmc.karaokemachine
adb uninstall com.rrgmc.karaokemachine
adb install app-flat-release.apk
```

The install restores the backup.

## What is copied from SDL, and what is ours

The Java under `app/src/main/java/org/libsdl/app/` is **SDL's, verbatim** from the `android-project`
template in the vendored SDL source (zlib license). It is not to be edited — if it needs changing,
the SDL version has moved and it should be re-copied.

Ours:

| File | Why it differs from SDL's template |
|---|---|
| `MainActivity.java` | Names the libraries to load, in order: `SDL3`, `SDL3_ttf`, `km_app`. SDL's default would look for `main`. Also stages an opened or picked `.kmpkg`, and lets `PhoneShell` take Back first. |
| `Loopback.java` | The machine's address on this device, read from its `settings.json`. Both flavours' WebViews use it. Java, because the `flat` APK compiles no Kotlin. |
| `PhoneShell.java` | The embedded WebView for the owner's setup page (`/admin`) and the bridge to the system package picker, triggered from the SDL bottom toolbar's Settings cog. Shared by both `flat` (phones and tablets) and `headset` (Meta Quest), and skipped on televisions. Plain views in the activity's window, because a second window takes the focus and SDL parks its thread. |
| `AndroidManifest.xml` | `INTERNET` and `CHANGE_WIFI_MULTICAST_STATE` for the API and mDNS; `screenOrientation="userLandscape"`, so a rotation cannot rebuild the GL surface mid-song — but see below, because **the manifest does not settle this on its own**; touch marked `required="false"`, so the app installs on a television that has none. |
| `app/build.gradle` | No native build. `minSdk 26`, ABI filters matching what cargo actually builds, and the staging check. |

### The manifest's landscape lock needs the SDL hint beside it

`SDLActivity.setOrientationBis` ends every path in an unconditional `setRequestedOrientation(...)`,
called from `Android_CreateWindow`, so **SDL replaces whatever the manifest asked for**. With no
`SDL_HINT_ORIENTATIONS` set it chooses by *resizability*, not by width and height, and our window is
resizable. It therefore picked `SCREEN_ORIENTATION_FULL_USER`, and a Galaxy S23 started portrait at
1080x2340, with the manifest saying landscape all along.

`crates/machine/karaokemachine/src/display.rs` therefore sets that hint to `LandscapeLeft
LandscapeRight` before `SDL_Init`, which yields `SCREEN_ORIENTATION_USER_LANDSCAPE`, the manifest's
own value. **Neither half is redundant.** Delete the hint and a phone rotates again; delete the
manifest attribute and the activity is unlocked for the moment before the window exists. A television
cannot show you either mistake, having one fixed landscape mode and no rotation sensor.

### The screen staying on is SDL's, and the manifest must not claim it

`SDL_VideoInit` disables the screensaver unless `SDL_HINT_VIDEO_ALLOW_SCREENSAVER` says otherwise,
and the hint defaults to false. Its own comment is that "most things using SDL are games or media
players". On Android that reaches `Android_JNI_SuspendScreenSaver` →
`window.addFlags(FLAG_KEEP_SCREEN_ON)`. Verified on a Streamer: the app's window reports
`fl=KEEP_SCREEN_ON`. **We ask for none of this and need not.**

**Do not put `android:keepScreenOn="true"` in the manifest.** It does nothing. `keepScreenOn` is a
`View` attribute and an `<activity>` element has no such thing, so Android ignores it silently while
SDL does the job. A line that appears to cause the behavior it is merely adjacent to is worse than no
line. The next person to change the screensaver hint would edit the manifest and watch nothing
happen.

**Note the contrast with orientation above**, which is the same shape and the opposite outcome. There
SDL overrules the manifest into the *wrong* answer and has to be told; here it arrives at the right
one unaided. In both cases SDL, not the manifest, is what decides.

## Why `minSdk 26`

`libaaudio.so` does not exist below API 26 and the audio backend links against it. Recorded as a
decision in `docs/decisions/`.

## Known: the JDK version

Gradle 8.12 cannot run on **JDK 25**. It fails with `Unsupported class file major version 69` while
parsing the build script, because its bundled Groovy predates that class file format. Every JetBrains
JBR shipped with a current Android Studio is JDK 25, so a JDK **17 or 21** has to arrive separately:

```sh
winget install Microsoft.OpenJDK.21
JAVA_HOME=/c/"Program Files"/Microsoft/jdk-21* ./gradlew assembleDebug
```

A Gradle *toolchain* does not solve this. The failure is in the daemon JVM that compiles the build
script, not in what compiles the app, and a toolchain only governs the latter.

## What the hardware has done

A Galaxy S23 (arm64, API 36) has played all three song kinds out of one package. MIDI, a real MP3+G
pair, and a 1080p30 H.264 video. **The Google TV Streamer has done the same**, over `armeabi-v7a`,
and had its remote pressed by hand. What follows is how much of it the box can afford:

- **`armeabi-v7a` decodes video on a Streamer.** That is the ABI where the 32-bit surprises live, the
  `LIBC_N` link and the Vulkan stub's 64-bit size assertion. It fails neither at load nor at play. A
  Streamer has played several H.264 songs end to end, presenting an exact 60 fps with no dropped
  vsync.
- **Decode headroom on the Streamer's 32-bit Cortex-A55 is measured, and software decode wins.**
  1080p30 H.264 High at 926 kbps costs **80% of one core** single-threaded. That is the whole margin
  against a 250 ms ring, and a 273-second song stalls: 871 ms of silence and a ~4.5 s frozen picture.
  **Frame threading is what answers it.** The same file, on the same device, reports
  `threads=5 kind=Frame` and plays all 273 seconds with `starved_ms` **0**.

  The numbers and the method are in
  [`docs/architecture/video.md`](../../../docs/architecture/video.md). The shipped build therefore
  stays on software decode, `h264_mediacodec` stays unselected, and nothing measured since argues
  otherwise.

  **A phone settles nothing here.** A Snapdragon 8 Gen 2 does not notice 1080p30, and reading its
  success as evidence about the television would miss the whole point. The **synthesizer** on that
  same A55 is measured too, in
  [`docs/architecture/audio.md`](../../../docs/architecture/audio.md). It peaks near 82% of one core,
  so decode does not arrive on an idle machine.
- **An MP3+G pair has now played on the television too**, so every song kind has run on this device.
  It is the cheapest of the three to draw, at 0.3 ms a frame against the lyric ladder's few. A CD+G
  plane is a texture upload with no text shaped at all.
- **The physical remote has now been pressed, and nothing here is unverified any more.** Arrows move
  the highlight, OK activates it, BACK stops a playing song and then leaves from idle, and no
  joystick device is ever added. A real press found two things injection could not. The first D-pad
  press after the strip fades is swallowed waking it. The idle number pad had to come back on for
  every Android — see [`The on-screen number
  pad`](../../../docs/decisions/interface.md#the-on-screen-number-pad).
