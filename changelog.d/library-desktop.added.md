- **On Windows and macOS the song library lives in the icon bar.** Its icon offers Show window,
  Open in browser and Quit, its window is the library's own page, and closing that window leaves the
  library serving the machines that depend on it. Quit on the icon stops it.
- **The song library can start when you sign in.** `km-library --autostart on` arranges it on
  Windows and macOS and starts it to its icon with no window; `--autostart off` takes it back. The
  first start on macOS asks once. On Linux the library starts with the computer instead, through
  `systemctl enable`.
