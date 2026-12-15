A karaoke machine that plays MIDI files, video files, MP3+G pairs, and UltraStar and LRC songs. It
highlights the words in time with the music, takes song requests from a phone, and has an HTTP API
for search, queueing and control.

## Download

| File | For |
|---|---|
| [`karaokemachine-setup-@VERSION@-windows-x86_64.exe`](https://github.com/rrgmc/karaokemachine/releases/download/v@VERSION@/karaokemachine-setup-@VERSION@-windows-x86_64.exe) | Windows |
| [`karaokemachine-setup-@VERSION@-macos-aarch64.pkg`](https://github.com/rrgmc/karaokemachine/releases/download/v@VERSION@/karaokemachine-setup-@VERSION@-macos-aarch64.pkg) | macOS on Apple Silicon |
| [`karaokemachine_@VERSION@-1_amd64.deb`](https://github.com/rrgmc/karaokemachine/releases/download/v@VERSION@/karaokemachine_@VERSION@-1_amd64.deb) | Debian and Ubuntu |
| [`karaokemachine_@VERSION@-1_arm64.deb`](https://github.com/rrgmc/karaokemachine/releases/download/v@VERSION@/karaokemachine_@VERSION@-1_arm64.deb) | Raspberry Pi OS, and Debian on arm64 |
| [`karaokemachine-@VERSION@-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/rrgmc/karaokemachine/releases/download/v@VERSION@/karaokemachine-@VERSION@-x86_64-unknown-linux-gnu.tar.gz) | Any other Linux |
| [`karaokemachine-@VERSION@-android.apk`](https://github.com/rrgmc/karaokemachine/releases/download/v@VERSION@/karaokemachine-@VERSION@-android.apk) | Android and Google TV |
| [`karaokemachine-@VERSION@-quest.apk`](https://github.com/rrgmc/karaokemachine/releases/download/v@VERSION@/karaokemachine-@VERSION@-quest.apk) | Meta Quest |
| [`karaokemachine-@VERSION@-ios-unsigned.ipa`](https://github.com/rrgmc/karaokemachine/releases/download/v@VERSION@/karaokemachine-@VERSION@-ios-unsigned.ipa) | iPhone and iPad |
| [`karaokemachine-@VERSION@-tizen.tpk`](https://github.com/rrgmc/karaokemachine/releases/download/v@VERSION@/karaokemachine-@VERSION@-tizen.tpk) | Samsung televisions |
| [`karaokemachine-@VERSION@-webos.ipk`](https://github.com/rrgmc/karaokemachine/releases/download/v@VERSION@/karaokemachine-@VERSION@-webos.ipk) | LG televisions, unofficially |

Each of these is the whole machine for its platform. **Every file** below describes them, and has
the portable copies and the remote on its own.

## What changed

- **A song library, KM Library, holds the household's songs and pictures for every machine.** Put
  packages and wallpaper packs on one computer, and each machine in the house takes its songs from
  there. It comes with the Windows and macOS setup programs, and as a Debian package of its own.
- **A machine switches to the library on its owner's page**, and back to its own songs with one
  button, keeping the songs, numbers and queue it had.
- **A library can ask for a password before it serves songs**, set on its own Library tab.
- **With a mouse, clicking a song in the Songs list queues it**, and pressing *Queue* again on the
  song just queued takes it back out.
- **On a phone the toolbar and the Songs and Queue panels are sized for a finger.**

## Every file

| File | For |
|---|---|
| `karaokemachine-setup-@VERSION@-windows-x86_64.exe` | Windows 10 or 11, 64-bit. One installer for every program, with a checkbox per part. It installs for your account only and does not ask for an administrator password. |
| `karaokemachine-setup-@VERSION@-macos-aarch64.pkg` | macOS on Apple Silicon. Every program, the song library included, behind checkboxes. Applications go to `/Applications` and the command-line tools to `/usr/local/bin`. It asks for your administrator password once and downloads nothing. |
| `km-remote-setup-@VERSION@-windows-x86_64.exe` | Windows 10 or 11, 64-bit — **the remote on its own**, for a computer that is not the karaoke machine. About 5 MB. The installer above already contains it; this one is for a computer that wants nothing else. |
| `karaokemachine-portable-@VERSION@-windows-x86_64.zip` | Windows 10 or 11, 64-bit — **a portable copy**. Unzip it anywhere and run it. Every program is in it, and each keeps its settings and songs in the `data` folder inside. It reads and writes nothing in your user profile, so it runs beside an installed copy without touching it. |
| `km-remote-setup-@VERSION@-macos-aarch64.pkg` | macOS on Apple Silicon — **the remote on its own**. KM Remote goes to `/Applications` and nothing is put on your `PATH`. |
| `karaokemachine_@VERSION@-1_amd64.deb` | Debian 13 or later, amd64. Install it with `sudo apt install ./karaokemachine_@VERSION@-1_amd64.deb`. |
| `karaokemachine_@VERSION@-1_arm64.deb` | Raspberry Pi OS based on Debian 13, or Debian 13 or later on arm64. Install it with `sudo apt install ./karaokemachine_@VERSION@-1_arm64.deb`. |
| `karaokemachine-tools_@VERSION@-1_amd64.deb` | The package builder, the offline remote and the picture-and-bank tool, for the same Debian. Download it beside the one above and install both at once: `sudo apt install ./karaokemachine_@VERSION@-1_amd64.deb ./karaokemachine-tools_@VERSION@-1_amd64.deb`. A box under a television needs only the machine. |
| `karaokemachine-tools_@VERSION@-1_arm64.deb` | The same tools for arm64. Install both at once: `sudo apt install ./karaokemachine_@VERSION@-1_arm64.deb ./karaokemachine-tools_@VERSION@-1_arm64.deb`. |
| `karaokemachine-library_@VERSION@-1_amd64.deb` | The song library, for a Debian box that holds the household's songs for every machine. It needs nothing else: `sudo apt install ./karaokemachine-library_@VERSION@-1_amd64.deb`, then `sudo systemctl enable --now km-library` to start it now and at every boot. |
| `karaokemachine-library_@VERSION@-1_arm64.deb` | The same library for arm64, a Raspberry Pi included. |
| `karaokemachine-@VERSION@-x86_64-unknown-linux-gnu.tar.gz` | Any other 64-bit Linux. Unpack it anywhere and run it. It includes the libraries it needs, and the song library beside the machine. |
| `karaokemachine-@VERSION@-aarch64-unknown-linux-gnu.tar.gz` | Any other 64-bit Linux on ARM. Unpack it anywhere and run it. It includes the libraries it needs, and the song library beside the machine. |
| `karaokemachine-portable-@VERSION@-linux-x86_64.tar.gz` | Any 64-bit Linux — **a portable copy**. Unpack it anywhere and run it. It holds the machine and every tool, and each keeps its settings and songs in the `data` folder inside. It reads and writes nothing in your home directory. |
| `karaokemachine-portable-@VERSION@-linux-aarch64.tar.gz` | Any 64-bit Linux on ARM — **a portable copy**, with the same contents as the one above. |
| `karaokemachine-@VERSION@-android.apk` | The machine on Android and Google TV. One file covers 32-bit and 64-bit ARM. |
| `km-remote-@VERSION@-android.apk` | The remote, for a phone. It works when the machine is not reachable. One file covers both ARM architectures. |
| `karaokemachine-@VERSION@-quest.apk` | The machine on a Meta Quest, on a screen that hangs in the room with the room still behind it. It installs beside the Android APK rather than over it. |
| `karaokemachine-@VERSION@-ios-unsigned.ipa` | The machine on an iPhone or iPad. Sign it before installing it; see **Before you install** below. |
| `km-remote-@VERSION@-ios-unsigned.ipa` | The remote on an iPhone or iPad. Sign it the same way. |
| `karaokemachine-@VERSION@-tizen.tpk` | The machine as an app on a Samsung television. It has run on a 2025 television on Tizen 10. [Apps2Samsung](https://github.com/Apps2Samsung/Apps2Samsung) signs it for your television and installs it; see **Before you install** below. |
| `karaokemachine-@VERSION@-webos.ipk` | The machine as an app on an LG television, **unofficially**. It has run on a 2020 television on webOS 5. It installs only in Developer Mode, which removes it when the session lapses; see **Before you install** below. |

`@CAROLS@` is a song package and a separate download. It holds sixteen public-domain Christmas
carols from the Open Hymnal Project. Put it in the folder that `karaokemachine --show-paths` calls
`packages` and press `Ctrl+F10`, or send it to the machine from the curation tool. A new install has
an empty catalog.

## Before you install

<!-- platform: windows -->
- **Windows** shows *"Windows protected your PC"*. Click **More info**, then **Run anyway**.
<!-- /platform -->
<!-- platform: linux-arm64 -->
- **The arm64 files have not run on a Raspberry Pi.** The release build installs and unpacks them
  in Debian 13 arm64 containers and checks that the programs start. Picture, sound and speed on a
  board are untested.
<!-- /platform -->
<!-- platform: ios -->
- **Both `.ipa` files are unsigned, and you sign them yourself** with your own Apple ID. It takes
  about five minutes and a computer. The manual has the steps in
  [On an iPhone or an iPad](https://rrgmc.github.io/karaokemachine/docs/ios.html).
<!-- /platform -->
<!-- platform: tizen -->
- **The `.tpk` is signed for no particular television**, and [Apps2Samsung](https://github.com/Apps2Samsung/Apps2Samsung) signs it for yours as it
  installs it, with a free Samsung account and the television in Developer mode. The manual has the
  steps in
  [On a Samsung television](https://rrgmc.github.io/karaokemachine/docs/samsung-tv.html).
<!-- /platform -->
<!-- platform: webos -->
- **The `.ipk` is for people comfortable with LG's Developer Mode.** It installs from a computer
  with [webOS Dev Manager](https://github.com/webosbrew/dev-manager-desktop) or LG's developer tools, and **the television removes it, with its songs, when Developer Mode
  lapses**, about six weeks after the last extension. The manual has the steps and the limits in
  [On an LG television](https://rrgmc.github.io/karaokemachine/docs/lg-tv.html).
<!-- /platform -->

The manual's
[Installing](https://rrgmc.github.io/karaokemachine/docs/installing.html#what-each-system-asks)
chapter says what every system asks when you install.

Everything here is built from the sources in this repository, at tag `v@VERSION@`.
