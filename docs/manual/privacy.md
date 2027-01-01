# Privacy

**English** | [Português (Brasil)](privacy-pt-BR.md)

This policy covers every KaraokeMachine program, including the KaraokeMachine and KaraokeMachine
Remote apps for Android and iOS. The programs have no accounts and no advertising, and the developer
receives no data from them.

## When a program connects to the internet

**None of the programs send telemetry, crash reports or usage data, and none of them install
updates.** A crash report is saved in a file on the computer. A program connects to the internet
only in the cases listed below.

- **The machine and the remote check for a newer version** once a day, by reading one small file
  from the release page. The request contains only the program's name and version. You can turn
  this off with **Check once a day**, and **Check now** still works. **An app installed from Google
  Play never checks**, because Google Play updates it.
- **The Windows setup program** downloads Microsoft's WebView2 installer if you choose a tool that
  needs WebView2 and the computer does not have it.
- **The machine downloads a sound bank**, a file of instrument sounds, when you ask it to. It also
  downloads one the first time it starts if you left that checkbox checked in the setup program.
  **On Android, Meta Quest, iOS and a Samsung TV**, the app asks once whether to download the
  recommended sound bank, about 240 MB, and shows the bank's name, size and license. It downloads the
  bank only if you agree. You can also start the download later, on the **Sound** tab.
  Sound banks come from public file hosts: GitHub, Hugging Face, the Internet Archive and the Oregon
  State University Open Source Lab.
- **KM Admin downloads a sound bank** when you click **Download**.
- **KM Admin and `km-wallpaper-pack` search Openverse, Pixabay or Pexels** when you search for
  pictures. The search terms are sent to that service, together with the API key you gave it, if
  any. The pictures are then downloaded from the addresses the service returns.

A download sends a plain request with nothing that identifies you. As with any connection, the server
sees your internet address, and its owner's privacy policy applies. A *YouTube* link in a remote or
the package builder opens YouTube in your browser or the YouTube app, with the song's title
and artist as the search, only when you click it.

## On your own network

**The machine serves the remote's pages and the HTTP API to your local network**, and announces its
name and address there over mDNS, the standard way for devices to find each other. The remotes and
tools connect to it directly. Any device on the same network can see the songs and the queue,
including singers' names.

**KaraokeMachine Remote sends what you do to the machine you use it with**: song requests, playback
controls, singers' names, any code you enter, and a random number that lets the machine count the
singers on one device. It sends them to no other device. On Windows and Linux, the remote draws its
pages with a web server of its own. That server accepts connections only from the computer it runs on,
unless you start the remote with the `--lan` option.

**Your system may ask whether the remote may use your local network.** iPhones, iPads and Macs call this
permission *Local Network*, and Android 17 calls it *Nearby devices*. The remote uses it only to find
and control the machine.

## What is saved on your device

- **The machine** saves its settings, and the song packages, pictures and sound banks you add.
- **KaraokeMachine Remote** saves the machine's address, a copy of its song list, your favorites, and
  settings such as the language, the singers' names you entered and the access that a code gave you.
- **The machine saves singers' names to a file only if you turn on keeping the evening.** With that
  setting on, the names and the songs each singer requested are stored in `evening.json` and
  `evening.previous.json`, in the machine's data folder. Starting a new evening deletes both files,
  and so does turning the setting off. Neither file is sent anywhere.

**On Android**, uninstalling an app deletes what it saved in its private storage. If you turned on
Android's backup, Google may keep a copy of the machine app's settings, its list of songs and the
pictures you added in your Google account. The copy leaves out the PIN, the password, the access
codes, the singers' names of a kept evening, the song packages and the sound banks. When you copy your
apps to a new device, Android can also copy the song packages and the sound banks you added. The
rest is left out there too. The remote app is excluded from that backup, so its favorites
leave the device only when you share or back them up yourself.

**On an iPhone or iPad**, deleting an app deletes what it saved. If you back up the device to iCloud or
to a computer, that backup includes the remote's favorites and settings. It leaves out the copy of the
song list.

## Camera

**Only KaraokeMachine Remote uses the camera, and only to read a favorites QR code.** It asks for
permission when you open the scanner. The app reads the image on the device, and does not save it or
send it anywhere. You can refuse and paste the code instead.

The apps do not use the microphone, your location, your contacts or your photos.

## Sharing and backup

When you share a favorites folder as a QR code, the code contains only that folder's name and songs.
When you save a backup of your favorites, the file goes where you choose, such as the device or a
cloud drive. The privacy policy of that service then applies to the file.

## Children

The programs are not directed at children, and they collect no data from anyone.

## Changes and contact

Changes to this policy are published on this page, and the repository keeps its history. For
questions, open an issue at <https://github.com/rrgmc/karaokemachine/issues>.
