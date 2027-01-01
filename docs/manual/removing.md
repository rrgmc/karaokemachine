# Removing it

**On a computer, your songs, settings and catalog are not deleted**, and the uninstaller shows the
folders where they are stored.

- **Windows**: uninstall it like any other program. The remote on its own has its own entry,
  **KM Remote**.
- **macOS**: open `/usr/local/karaokemachine` and double-click **Uninstall KaraokeMachine**. It lists
  what it will remove, asks you to confirm, and then asks for your password. From a terminal, run
  `sudo /usr/local/karaokemachine/uninstall.sh`, or add `--dry-run` to only see the list. The remote
  on its own uses `/usr/local/km-remote` and **Uninstall KM Remote**.
- **Debian**: run `sudo apt remove karaokemachine`, which first stops and disables the appliance
  service. `/var/lib/karaoke` is kept even with `purge`. To remove it, run `sudo userdel -r karaoke`.
- **Any Linux**: delete the folder. If you ran its `install.sh` to add a menu entry,
  `./install.sh --uninstall` removes that entry.
- **Android, iPhone and iPad**: delete the app like any other. **This also deletes what it saved.** To
  keep the favorites of KM Remote, first save them with **Backup** on its **Setup** tab.

Removing the machine does not remove the remote, and removing the remote does not remove the
machine.
