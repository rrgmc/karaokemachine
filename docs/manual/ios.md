# Installing on an iPhone or iPad

**iOS installs only signed apps, and Apple does not issue a signature that can be shared with other
people.** For this reason both `.ipa` files have `unsigned` in their names, and you sign them
yourself. It takes about five minutes and a computer, once for each app.

You need an Apple ID. The one on your phone is fine. You also need a free signing tool:
**[Sideloadly](https://sideloadly.io)** on macOS or Windows, or **[AltStore](https://altstore.io)**.

**The remote needs iOS 17 or iPadOS 17.** An older iPhone or iPad keeps the version of the remote that
it has. It can also use [the remote that the machine serves](remotes.md#the-remote-the-machine-serves)
in its browser.

1. Download `karaokemachine-<version>-ios-unsigned.ipa`, or
   `km-remote-<version>-ios-unsigned.ipa` for the remote only.
2. Connect the iPhone or iPad to the computer and unlock it.
3. Open Sideloadly, drag the `.ipa` file onto it, enter your Apple ID and press **Start**. It signs
   the app for your devices and installs it.
4. On the device, open **Settings → General → VPN & Device Management**, tap your Apple ID under
   *Developer App*, and tap **Trust**. The app does not open until you do this.
5. Open the app once while connected to the network. iOS checks the certificate the first time it
   runs.
6. The remote then asks to find devices on your local network. Tap **Allow**, or it cannot find the
   machine. You can change this later in the system settings, under the app's name.

These four limits are set by Apple:

- **A free Apple ID signs an app for seven days.** After that, the app does not open until you
  repeat step 3. Your songs, settings and catalog stay on the device. A paid developer account signs
  for a year, and AltStore can renew the signature in the background.
- **A free Apple ID can sign three apps at a time.** The machine and the remote count as two.
- **The machine does not announce itself on the network**, because Apple grants that permission
  (the multicast entitlement) only after a review. The iOS remote finds it anyway. On another
  system, the remote and a browser need the address shown on the idle screen.
- **The machine works only while it is on the screen.** When you leave the app or turn the screen off,
  a song that is playing pauses, and phones cannot reach the machine.

**Most people only need the remote.** It is small, the last two limits do not apply to it, and it is
what guests use.
