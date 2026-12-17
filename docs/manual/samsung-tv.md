# Installing on a Samsung TV

**A Samsung television installs an app from outside its store only when the app is signed for that
television.** The `.tpk` file on the release page is not signed for your television, so the
installer signs it. It takes about ten minutes the first time, and a computer on the same network as
the television.

**Supported televisions:** it has been tested on a 2025 Samsung television with Tizen 10. A 2024
model with Tizen 8 will probably work, but has not been tested. Older models are not supported.

You need a free Samsung account, and **[Apps2Samsung](https://github.com/Apps2Samsung/Apps2Samsung)**
on Windows, macOS or Linux.

1. Download `karaokemachine-<version>-tizen.tpk`.
2. On the television, open **Apps**, then enter **1 2 3 4 5** with the remote's number pad. Turn
   **Developer mode** on, enter the computer's address as **Host PC IP**, and restart the
   television. Apps2Samsung shows the address to enter.
3. In Apps2Samsung, choose the television, then install the `.tpk` as a local file. The first time,
   it opens a Samsung sign-in page to create a certificate for your television.
4. On the television, start **Karaoke Machine** from **Apps**. It shows its name for a second, then
   the idle screen.

**Add songs from a browser.** The idle screen shows the machine's address and the PIN to sign in
with. Open that address on a computer or a phone, go to the setup page, and upload a song package
there. See [Adding songs](songs.md).

These four limits are set by the television:

- **Developer mode may expire after about a week.** It is not yet known whether the app still
  starts after that. If it stops starting, repeat steps 2 and 3.
- **The remote has no number keys**, so you enter song numbers on the number pad that the machine
  shows on the idle screen. Use the remote's arrow keys to move around it. Its Play/Pause, Stop and
  Next keys work during a song.
- **The picture is 1080p**, because the television does not give apps a larger picture. Video songs
  in 4K or in HEVC are not supported.
- **Installing a new version over an old one does not always replace it.** If the new version
  behaves like the old one, remove Karaoke Machine from the television and install it again.
  Removing it also removes its songs and settings.
