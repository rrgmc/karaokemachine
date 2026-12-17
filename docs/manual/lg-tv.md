# Installing on an LG TV (unofficial)

**The `.ipk` file is an unofficial build, for people who are comfortable with developer tools.** An
LG television installs apps from outside LG's store only in Developer Mode, and **when Developer
Mode expires, the television removes the app together with its songs and settings.** If you want a
television setup that simply keeps working, use an Android or Google TV box with the Android APK
instead.

**Supported televisions:** it has been tested on a 2020 LG television with webOS 5. Other webOS
versions have not been tested.

You need a free LG developer account, a computer on the same network as the television, and
[**webOS Dev Manager**](https://github.com/webosbrew/dev-manager-desktop/releases/latest), a free
desktop program from the webOS Homebrew project for Windows, macOS and Linux. It is not made by LG,
and it is not part of Karaoke Machine.

1. Download `karaokemachine-<version>-webos.ipk`, and install webOS Dev Manager on the computer.
2. On the television, install **Developer Mode** from the LG Content Store and sign in with your LG
   developer account. Turn **Dev Mode Status** on and let the television restart. Then open
   Developer Mode again and turn **Key Server** on. Leave it open, because it shows the television's
   address and a passphrase.
3. In webOS Dev Manager, add the television using the address and passphrase that Developer Mode
   shows.
4. Open **Apps** and install `karaokemachine-<version>-webos.ipk` from the file.
5. On the television, start **Karaoke Machine** from the app list. It shows the idle screen.

**LG's own command-line tools also work**, if you already use them:
`npm install -g @webos-tools/cli`, then `ares-setup-device` with the address, port `9922` and user
`prisoner`, `ares-novacom --device tv --getkey` with the passphrase, and
`ares-install --device tv karaokemachine-<version>-webos.ipk`.

**Add songs from a browser.** The idle screen shows the machine's address and the PIN to sign in
with. Open that address on a computer or a phone, go to the setup page, and upload a song package
there. See [Adding songs](songs.md).

These limits are set by the television:

- **Developer Mode lasts 1,000 hours, about six weeks.** To reset the count, press **Extend** in the
  Developer Mode app while the television is online. webOS Dev Manager shows the time left on the
  television's information page and renews it with **Renew session**. **Renew automatically** creates
  a script that a computer can run on a schedule to keep renewing it. If Developer Mode expires, the
  app and its songs are removed, and you need to install again from step 2. Developer Mode is also
  turned off after ten restarts without a network connection.
- **Installing a new version over an old one keeps the songs and settings**, and so does turning
  the television off and on.
- **There is little space for songs.** All apps share about 700 MB. MIDI songs take almost no
  space, but an MP3+G song takes 6 to 8 MB and a video song much more, so a few hundred of those fill
  it. A large sound bank takes both storage and memory. The television can play a 275 MB bank, but
  only just.
- **The picture is 1080p.** Video songs in H.264 play at 720p and 1080p.
- **The remote's Back key goes back**, and its number keys enter song numbers.
