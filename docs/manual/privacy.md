# Privacy

**None of the programs send telemetry, crash reports or usage data, and none of them install
updates.** A crash report is saved in a file on the computer. A program connects to the internet
only in the cases listed below.

- **The machine and the remote check for a newer version** once a day, by reading one small file
  from the release page. The request contains only the program's name and version. You can turn
  this off with **Check once a day**, and **Check now** still works.
- **The Windows setup program** downloads Microsoft's WebView2 installer if you choose a tool that
  needs WebView2 and the computer does not have it.
- **The machine downloads a sound bank** when you ask it to. It also downloads one the first time it
  starts if you left that checkbox checked in the setup program.
- **KM Admin downloads a sound bank** when you click **Download**.
- **KM Admin and `km-wallpaper-pack` search Openverse, Pixabay or Pexels** when you search for
  pictures. The search terms are sent to that service, together with the API key you gave it, if
  any. The pictures are then downloaded from the addresses the service returns.

**The machine saves singers' names to a file only if you turn on keeping the evening.** With that
setting on, the names and the songs each singer requested are stored in `evening.json` and
`evening.previous.json`, in the machine's data folder. Starting a new evening deletes both files,
and so does turning the setting off. Neither file is sent anywhere.

A download sends a plain request with nothing that identifies you. **On your own network**, the
machine serves the HTTP API and announces itself over mDNS, and the remotes and tools connect to it
there. A *YouTube* link in a remote or the package builder opens your browser only when you click
it.
