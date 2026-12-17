# Installing on an iPhone or iPad

**iOS installs only signed apps, and Apple does not issue a signature that can be shared with other
people.** For this reason both `.ipa` files have `unsigned` in their names, and you sign them
yourself. It takes about five minutes and a computer, once for each app.

You need an Apple ID. The one on your phone is fine. You also need a free signing tool:
**[Sideloadly](https://sideloadly.io)** on macOS or Windows, or **[AltStore](https://altstore.io)**.

1. Download `karaokemachine-<version>-ios-unsigned.ipa`, or
   `km-remote-<version>-ios-unsigned.ipa` for the remote only.
2. Connect the iPhone or iPad to the computer and unlock it.
3. Open Sideloadly, drag the `.ipa` file onto it, enter your Apple ID and press **Start**. It signs
   the app for your devices and installs it.
4. On the device, open **Settings → General → VPN & Device Management**, tap your Apple ID under
   *Developer App*, and tap **Trust**. The app does not open until you do this.
5. Open the app once while connected to the network. iOS checks the certificate the first time it
   runs.

These four limits are set by Apple:

- **A free Apple ID signs an app for seven days.** After that, the app does not open until you
  repeat step 3. Your songs, settings and catalog stay on the device. A paid developer account signs
  for a year, and AltStore can renew the signature in the background.
- **A free Apple ID can sign three apps at a time.** The machine and the remote count as two.
- **The machine does not announce itself on the network**, because Apple grants that permission
  (the multicast entitlement) only after a review. The iOS remote finds it anyway. The Android remote
  and a browser need the address shown on the idle screen.
- **When nothing is playing, the machine stops responding in the background**, because iOS suspends
  apps that are not playing audio. A song that is playing keeps playing with the screen off.

**Most people only need the remote.** It is small, the last two limits do not apply to it, and it is
what guests use.
