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

Each of these installs the full machine on its platform. **Every file**, below, describes each
download, including the portable copies and the standalone remote.

## What changed

- **KM Remote is a new app on Android, iPhone, iPad and Mac.** It does what the earlier one did, with
  each system's own controls, in light and dark colors. On Windows and Linux it does not change.
- **Updating keeps your favorites**, the machine you use, your name, the access code and the language.
- **You can drag a song to its place in the queue**, after pressing **⋯** on the Queue tab.
- **KM Remote now needs iOS 17, iPadOS 17 or macOS 14.** An older device keeps the version it has.
- **The `km-remote` command is gone on the Mac.** Open KM Remote from the Applications folder instead.

## Every file

| File | For |
|---|---|
| `karaokemachine-setup-@VERSION@-windows-x86_64.exe` | Windows 10 or 11, 64-bit. One installer for every program, with a checkbox for each one. It installs for your account only and does not ask for an administrator password. |
| `karaokemachine-setup-@VERSION@-macos-aarch64.pkg` | macOS on Apple Silicon. Every program, including the song library, each with its own checkbox. Applications are installed in `/Applications` and the command-line tools in `/usr/local/bin`. It asks for your administrator password once and downloads nothing. KM Remote needs macOS 14; on an older macOS the installer leaves it out and keeps the one you have. |
| `km-remote-setup-@VERSION@-windows-x86_64.exe` | Windows 10 or 11, 64-bit. **The remote only**, for a computer that is not the karaoke machine. About 5 MB. The full installer above already includes it; use this one on a computer that needs only the remote. |
| `karaokemachine-portable-@VERSION@-windows-x86_64.zip` | Windows 10 or 11, 64-bit. **A portable copy**: unzip it anywhere and run it. It includes every program, and each one keeps its settings and songs in the `data` folder inside. It does not read or write anything in your user profile, so it can run alongside an installed copy without affecting it. |
| `km-remote-setup-@VERSION@-macos-aarch64.pkg` | macOS on Apple Silicon. **The remote only**, for macOS 14 or later. KM Remote is installed in `/Applications`, and nothing is added to your `PATH`. |
| `karaokemachine_@VERSION@-1_amd64.deb` | Debian 13 or later, amd64. Install it with `sudo apt install ./karaokemachine_@VERSION@-1_amd64.deb`. |
| `karaokemachine_@VERSION@-1_arm64.deb` | Raspberry Pi OS based on Debian 13, or Debian 13 or later on arm64. Install it with `sudo apt install ./karaokemachine_@VERSION@-1_arm64.deb`. |
| `karaokemachine-tools_@VERSION@-1_amd64.deb` | The package builder, the offline remote and KaraokeMachine Admin (pictures and instrument banks), for the same Debian versions. Download it together with the file above and install both at once: `sudo apt install ./karaokemachine_@VERSION@-1_amd64.deb ./karaokemachine-tools_@VERSION@-1_amd64.deb`. A computer used only to play songs on a television needs just the machine. |
| `karaokemachine-tools_@VERSION@-1_arm64.deb` | The same tools for arm64. Install both at once: `sudo apt install ./karaokemachine_@VERSION@-1_arm64.deb ./karaokemachine-tools_@VERSION@-1_arm64.deb`. |
| `karaokemachine-library_@VERSION@-1_amd64.deb` | The song library, for a Debian computer that stores the songs for every machine in the house. It needs no other package: install it with `sudo apt install ./karaokemachine-library_@VERSION@-1_amd64.deb`, then run `sudo systemctl enable --now km-library` to start it now and at every boot. |
| `karaokemachine-library_@VERSION@-1_arm64.deb` | The same library for arm64, including the Raspberry Pi. |
| `karaokemachine-@VERSION@-x86_64-unknown-linux-gnu.tar.gz` | Any other 64-bit Linux. Unpack it anywhere and run it. It includes the libraries it needs, and the song library as well as the machine. |
| `karaokemachine-@VERSION@-aarch64-unknown-linux-gnu.tar.gz` | Any other 64-bit Linux on ARM. Unpack it anywhere and run it. It includes the libraries it needs, and the song library as well as the machine. |
| `karaokemachine-portable-@VERSION@-linux-x86_64.tar.gz` | Any 64-bit Linux. **A portable copy**: unpack it anywhere and run it. It includes the machine and every tool, and each one keeps its settings and songs in the `data` folder inside. It does not read or write anything in your home directory. |
| `karaokemachine-portable-@VERSION@-linux-aarch64.tar.gz` | Any 64-bit Linux on ARM. **A portable copy**, with the same contents as the one above. |
| `karaokemachine-@VERSION@-android.apk` | The machine on Android and Google TV. One file covers 32-bit and 64-bit ARM. |
| `km-remote-@VERSION@-android.apk` | The remote, for a phone or a tablet with Android 8 or later. It also works when the machine cannot be reached. One file covers both ARM architectures. |
| `karaokemachine-@VERSION@-android.aab` | The machine as an Android App Bundle, the format Google Play uses. It cannot be installed on a device directly; use the `.apk`. |
| `km-remote-@VERSION@-android.aab` | The remote as an Android App Bundle, for Google Play in the same way. |
| `karaokemachine-@VERSION@-quest.apk` | The machine on a Meta Quest, on a screen placed in your room, with the room still visible around it. It installs alongside the Android APK instead of replacing it. |
| `karaokemachine-@VERSION@-ios-unsigned.ipa` | The machine on an iPhone or iPad. Sign it before installing it; see **Before you install** below. |
| `km-remote-@VERSION@-ios-unsigned.ipa` | The remote on an iPhone or iPad with iOS 17 or iPadOS 17, or later. Sign it the same way. |
| `karaokemachine-@VERSION@-tizen.tpk` | The machine as an app on a Samsung television. Tested on a 2025 television with Tizen 10. [Apps2Samsung](https://github.com/Apps2Samsung/Apps2Samsung) signs it for your television and installs it; see **Before you install** below. |
| `karaokemachine-@VERSION@-webos.ipk` | The machine as an app on an LG television, **unofficially**. Tested on a 2020 television with webOS 5. It can only be installed in Developer Mode, and the television removes it when the Developer Mode session expires; see **Before you install** below. |

`@CAROLS@` is a song package, downloaded separately. It contains sixteen public-domain Christmas
carols from the Open Hymnal Project. To install it, put it in the folder that
`karaokemachine --show-paths` lists as `packages` and press `Ctrl+F10`, or send it to the machine
from the package builder. The phone and tablet apps can install the same carols with **Add sample
songs**. A new installation has no songs.

## Before you install

<!-- platform: windows -->
- **Windows** shows *"Windows protected your PC"*. Click **More info**, then **Run anyway**.
<!-- /platform -->
<!-- platform: linux-arm64 -->
- **The arm64 files have not been tested on a Raspberry Pi.** The release build installs and unpacks
  them in Debian 13 arm64 containers and checks that the programs start. Picture, sound and
  performance on a real Raspberry Pi are untested.
<!-- /platform -->
<!-- platform: ios -->
- **Both `.ipa` files are unsigned, and you sign them yourself** with your own Apple ID. It takes
  about five minutes and a computer. The manual has the steps in
  [On an iPhone or an iPad](https://rrgmc.github.io/karaokemachine/docs/ios.html).
<!-- /platform -->
<!-- platform: tizen -->
- **The `.tpk` is not signed for any particular television.** [Apps2Samsung](https://github.com/Apps2Samsung/Apps2Samsung) signs it for yours while
  installing it, using a free Samsung account, with the television in Developer mode. The manual has
  the steps in
  [On a Samsung television](https://rrgmc.github.io/karaokemachine/docs/samsung-tv.html).
<!-- /platform -->
<!-- platform: webos -->
- **The `.ipk` is for people comfortable with LG's Developer Mode.** It installs from a computer
  with [webOS Dev Manager](https://github.com/webosbrew/dev-manager-desktop) or LG's developer tools, and **the television removes it, with its songs, when Developer Mode
  expires**, about six weeks after the last extension. The manual has the steps and the limits in
  [On an LG television](https://rrgmc.github.io/karaokemachine/docs/lg-tv.html).
<!-- /platform -->

The manual's
[Installing](https://rrgmc.github.io/karaokemachine/docs/installing.html#what-each-system-asks)
chapter lists what each system asks during installation.

Everything here is built from the sources in this repository, at tag `v@VERSION@`.
