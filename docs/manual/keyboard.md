# The keyboard

A keyboard connected to the machine does everything a singer needs: choose a song by its number, and
control the song that is playing. A phone can do the same from across the room. See
[The remotes](remotes.md).

**Typing a letter always starts a search.** It opens the song search with that letter already
entered. All other keyboard commands use a function key, a symbol, or `Ctrl` with a letter.

During a song, pressing a key shows a row of buttons along the bottom of the screen. **Each button
shows its function key.** The function keys also work when the row is hidden. A television or a
phone shows the same buttons without the key names.

## Choosing a song

Enter the song's number and press `Enter`. You can find the number with the remote's search or in
[the song book](song-book.md).

| Key | What it does |
|---|---|
| `0`–`9` | Enter a song number, on the number row or the keypad |
| `Enter` | Add the song to the queue |
| `Backspace` | Correct the song number |
| `Delete` | Clear the song number |
| `↑` `↓` `←` `→` | Move around the on-screen number pad, where one is shown |

<table>
<tr>
<td width="50%"><img src="../images/screen-idle-connect.png" alt="The idle screen: a partly typed
song number in blue, a disc in the corner counting the songs waiting, and a panel giving the
machine's address on the network beside a QR code"></td>
<td width="50%"><img src="../images/screen-queue.png" alt="The queue overlay drawn over a dimmed
playing screen, listing four waiting songs by place and title with the singer who requested each in
blue at the right"></td>
</tr>
<tr>
<td><sub><b>A partly entered song number.</b> <code>Enter</code> queues it, and <code>Ctrl+J</code>
shows the address and QR code.</sub></td>
<td><sub><b>The queue</b>, which <code>F6</code> or <code>Ctrl+L</code> shows over the song.</sub></td>
</tr>
</table>

## During a song

| Key | Or | What it does |
|---|---|---|
| `F1` | `Space` | Pause and resume |
| `F2` | `,` | Go back ten seconds |
| `F3` | `.` | Go forward ten seconds |
| `F4` | `Ctrl+N` | Skip to the next song |
| `F5` | `Ctrl+R` | Start the song again |
| `F6` | `Ctrl+L` | Show the queue |
| `F7` | `-` | Lower the key |
| `F8` | `+` | Raise the key |
| `F9` | `Ctrl+M` | Turn the guide melody on and off, for a song that has one |
| `Ctrl+0` | | Reset the song to its original key |

The media keys on a remote or a keyboard also work during a song:

| Key | What it does |
|---|---|
| Play/Pause | Pause and resume |
| Play, Pause | Separate Play and Pause keys only play or only pause |
| Stop | Stop the song |
| Previous | Start the song again |
| Rewind, Fast-forward | Go back or forward ten seconds |
| Volume up, Volume down | Turn the music up or down by 5% |
| Mute | Mute the music, and unmute it at the same volume |
| Config, on Linux | Turn the guide melody on or off |

**Config** is a button that some remotes have next to the `3` key. It works like `Ctrl+M`.

**The Next key does nothing**, so pressing it by accident on a remote cannot end the song. To skip,
use `F4`, `Ctrl+N` or **NEXT** on the row of buttons.

**The volume keys change the music volume**, the same one shown on a phone's remote, and the screen
shows the new level. They do not change the amplifier's volume. On Windows the same keys also change
the Windows volume.

## Searching for a song

Type a letter, and the song search opens with that letter entered. `/`, `Ctrl+F` or `Home` open it
empty, and so does a remote's search key or a keyboard's Find key. When the search is open, the
search key switches between the search box and the list of songs. In the list, the arrow keys, Page
Up and Page Down move through the songs, and OK queues the highlighted one.

`Delete` clears the search box. `Back` or `Esc` first clears the box, then leaves it, then closes
the search. Closing the search clears what was typed, so the next person starts with the full list.

## A remote's other buttons

A remote that connects to the computer through a small USB receiver works like a keyboard, and its
buttons do the following:

| Button | What it does |
|---|---|
| Home | Open the song search, and close it again |
| ≡, the menu button | Show the queue |
| A media or film button | During a song, show the row of song controls with Pause highlighted. Press it again to hide them |
| Page Up, Page Down | Move a page through the songs or the queue |
| Back | Close or cancel what is on screen. It never stops the song |

Which buttons a remote has, and which symbol each one shows, depends on the remote. On an Android
box, Home always goes to the Android home screen. On Windows, the search, Home and media buttons also
open Windows search, the browser or the music player, and the machine cannot prevent this.

**A remote with letter keys searches as you type**, like any keyboard. When you press a button that
does nothing, the machine writes its name in the log, so that it can be given a function later.

## The screen and the window

| Key | What it does |
|---|---|
| `Ctrl+W` | Show the next wallpaper |
| `Ctrl+J` | Show the address and QR code |
| `F11`, or `Alt+Enter` | Fill the screen |
| `Ctrl+T` | Keep the window in front of everything else |
| `Ctrl+P` | Show or hide the mouse pointer |
| `Esc` | Close what is open, and exit full screen. It never stops the machine |
| `Back`, on a remote or a phone | Close or cancel what is open. On a television or a phone, pressing it on the idle screen when nothing is open exits the machine |
| `F12` | Show frame statistics |
| `Ctrl+F12` | Keep the row of buttons from hiding automatically |

**`F11`** switches to full screen, and pressing it again switches back to a window. On a Mac, `F11`
is used by the system, so use `Alt+Enter` (`Option+Return`) instead.

**`Ctrl+T`** is useful when the machine shares a screen with other windows. The setting is saved.
Some Linux desktops do not let an application position its own window, and there the key does
nothing.

**`Ctrl+P`** shows or hides the mouse pointer. By default the pointer is shown in a window and hidden
in full screen, and `Ctrl+P` changes only the mode you are in. The pointer is always shown while the
Menu is open. Both settings are saved.

**`F12`** shows frames per second, the time each frame took, and any sound or video that ran short.
It writes nothing to the log. `F12` and `Ctrl+F12` are reset when the machine closes.

## The machine itself

| Key | What it does |
|---|---|
| `Ctrl+D` | Turn demo mode on and off |
| `F10` | Open the packages folder |
| `Ctrl+F10` | Reload the packages folder |
| `Ctrl+I` | Open the remote in this computer's browser |
| `Ctrl+Q` | Stop the machine |
| `Alt+1`–`Alt+9` | Switch to another SoundFont bank listed in `debug.soundfonts`, to compare them |

**If the machine kept the queue and singers through a restart, it waits for one of two keys.** The
screen says so, and nothing plays until you press one.

| Key | Or | What it does |
|---|---|---|
| `F1` | `Space` | Continue the evening, from the first song in the queue |
| `F4`, twice | `N` or `Ctrl+N`, twice | Start a new evening, with an empty queue and no singers |

Press the key the second time within eight seconds. Any other key keeps the evening. While the
screen is asking, `N` on its own answers the question instead of starting a search, so a remote
without `Ctrl` can answer too. The setting is described in
[Running a public night](venue.md#after-a-power-cut-or-a-restart).

**`Ctrl+D`** starts a song immediately and then keeps playing songs automatically. If a song is
playing or queued, demo mode starts when the queue is empty. When you turn it off, the current song
finishes. It stays on until the machine closes. To keep it on after a restart, use the `/admin/`
page. While it is on, `Ctrl+N` starts the next song when nothing is playing.

**`Ctrl+F10`** makes a package you just copied into the folder playable without a restart.

**`Ctrl+I`** opens the same page that a phone opens. `Ctrl+J` shows its address.

**`Ctrl+Q`** closes the application. On the Linux appliance it turns the computer off, like its power
button. On a computer set up to run other services too, it does nothing.
