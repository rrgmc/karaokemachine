# Running it as an appliance on Debian

An appliance is a device that does one thing. Connect it to a television and turn it on, and it is a
karaoke machine, with no desktop and no login. The `.deb` package can turn a Debian computer into
one.

## Turn it on

**The `.deb` package includes a systemd service, which is turned off by default.** When you enable
it, the computer starts the machine every time it is powered on.

```sh
sudo systemctl enable --now karaokemachine
```

To turn it off again, run `sudo systemctl disable --now karaokemachine`.

## Choose the right computer

**Use a computer with no desktop installed**, not your laptop. The service takes over `tty1` and
draws directly from that text console. If a login screen such as GDM, LightDM or SDDM is running, it
holds the graphics device and the television stays black.

## Where files are stored

**The service runs as a system user called `karaoke`**, so its songs, settings and catalog are
stored under `/var/lib/karaoke`.

| To | Use |
|---|---|
| Add a package | `/var/lib/karaoke/.local/share/karaokemachine/packages` |
| Check whether it is running | `sudo systemctl status karaokemachine` |
| See its log | `sudo journalctl -t karaokemachine` |

On the appliance, `Ctrl+Q` turns the computer off, like its power button. If the computer is set up
to run other services as well, `Ctrl+Q` does nothing, and the setup page offers **Restart the
application** but not **Shut down the machine**.
