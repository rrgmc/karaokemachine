# Installing

**The downloads are on the [release page](https://github.com/rrgmc/karaokemachine/releases/latest)**, one
file per platform. The carol package is a separate download beside them. To build from source, see
[`BUILDING.md`](https://github.com/rrgmc/karaokemachine/blob/master/BUILDING.md).

| Platform | What you get |
|---|---|
| **Windows** | A setup program, `karaokemachine-setup-<version>-windows-x86_64.exe`, where you choose which programs to install, including the [song library](song-library.md). It installs **per-user** into `%LOCALAPPDATA%\Programs` with no UAC prompt, and can add itself to `PATH` and open `.kmbuild` files. There is also a **portable folder**: unzip it and run it. |
| **macOS** | An installer package, `karaokemachine-setup-<version>-macos-<arch>.pkg`, with the same programs, the song library included. Applications go to `/Applications`, and command-line tools to `/usr/local/karaokemachine` with symlinks in `/usr/local/bin`. KM Remote is an application only, and needs macOS 14. It asks for your administrator password once. `Karaoke Machine.app` is also available on its own. |
| **Windows or macOS, the remote alone** | `km-remote-setup-<version>-windows-x86_64.exe` or `km-remote-setup-<version>-macos-<arch>.pkg`. It installs only KM Remote, for a computer that will not play songs. It can be installed alongside the full install. |
| **Debian, Ubuntu** | A `.deb` package that lists ffmpeg and fonts as dependencies. It installs a menu entry, an icon, the `karaokemachine` command, and the appliance service, which is turned off. A second `.deb`, `karaokemachine-tools`, contains the two package builders, the offline remote and the picture and sound bank tool. To install both, name both files in one `apt install` command. A third, `karaokemachine-library`, is the [song library](song-library.md), and can be installed on its own. For a **Raspberry Pi**, use the `_arm64.deb` files on Raspberry Pi OS based on Debian 13. They have not been tested on a Raspberry Pi. |
| **Any Linux** | A `.tar.gz` file. Unpack it anywhere and run it, with no root access and no package manager. It includes its own ffmpeg, and the song library, `km-library`, next to the machine. A second file, `karaokemachine-portable-<version>-linux-x86_64.tar.gz`, is a **portable copy**: the machine and every tool, each storing its settings and songs in the `data` folder inside it. Both are also available as `aarch64` files for 64-bit ARM. |
| **Android, Google TV** | An APK for the machine that works on both phones and televisions, and a second APK for KM Remote, for phones and tablets. |
| **Meta Quest** | A separate APK. The machine appears as a screen in your room, with the room still visible around it. The screen starts on your wall, and you can move and resize it by hand. The queue appears next to it. When the queue is empty, a button switches to an ordinary system window and back. |
| **iPhone, iPad** | An `.ipa` for the machine and one for the remote, both **unsigned**. You sign them yourself with your own Apple ID. |
| **Samsung television** | A `.tpk`, the machine as an app on the television itself. [Apps2Samsung](https://github.com/Apps2Samsung/Apps2Samsung) signs it for your television and installs it. It has been tested on a 2025 television with Tizen 10. |
| **LG television, unofficially** | An `.ipk`, the machine as an app on the television itself, installed in Developer Mode with LG's developer tools. The television removes it when Developer Mode expires. It has been tested on a 2020 television with webOS 5. |

<p align="center">
<img src="../images/headset-room.webp" width="90%"
     alt="The machine inside a Meta Quest: the playing screen hanging on a bare wall with the room
still visible around it, and beside it a second panel showing the queue of six waiting songs with
the singer who requested each">
<br><sub><b>In a Meta Quest</b>, the screen appears on your wall, with the queue next to it.</sub>
</p>

**Every install also includes a second launcher that starts the machine in streaming mode.** See
[Watching in another room](streaming.md).

## Which systems KM Remote needs

| System | Oldest version |
|---|---|
| Android phone or tablet | Android 8 |
| iPhone, iPad | iOS 17 or iPadOS 17 |
| Mac | macOS 14 |
| Windows | Windows 10 |
| Linux | The same as the machine's download |

**An older iPhone, iPad or Mac keeps the KM Remote it has**, and gets no newer one. On an older Mac, the
installer does not install KM Remote, and leaves an earlier copy in place. Any device can also use
[the remote that the machine serves](remotes.md#the-remote-the-machine-serves), with nothing to
install.

## What each system asks

- **Windows** shows *"Windows protected your PC"* when you open a setup program, because the Windows
  downloads are not signed. Click **More info**, then **Run anyway**.
- **macOS** shows no warning. Both packages are signed and notarized by Apple, so double-clicking one
  opens Installer.
- **Android** asks you to allow installation from this source. Both APKs are signed with the
  project's own key, so each new version installs over the previous one. **If the device has an APK
  signed with a different key, uninstall it first**, or Android refuses to install the new one.
  Before you uninstall the remote, save its favorites with **Backup** on its Setup tab, and restore
  them afterwards.
- **A Meta Quest** lists the app under *Unknown Sources* and shows no name next to its icon. The
  name comes from Meta's store, and a sideloaded app has no entry there. Add songs the same way as on
  a phone: open a `.kmpkg` file in the Files app, or copy one over a cable.
- **Debian and Ubuntu** report that a `.deb` file installed from a path is unsigned. The `.tar.gz`
  files are not signed either.
- **An iPhone or iPad** does not install unsigned apps. You sign both `.ipa` files yourself. See
  [Installing on an iPhone or iPad](ios.md) for the steps.
- **A Samsung television** installs apps from outside its store only in Developer mode, and only
  when the app is signed for that television.
  [Apps2Samsung](https://github.com/Apps2Samsung/Apps2Samsung) does both. See
  [Installing on a Samsung TV](samsung-tv.md) for the steps.
- **An LG television** installs apps from outside its store only in Developer Mode, and removes them
  when Developer Mode expires. See [Installing on an LG TV](lg-tv.md) for the steps and the limits.
