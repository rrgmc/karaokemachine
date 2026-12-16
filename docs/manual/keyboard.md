# The keyboard

A keyboard plugged into the machine does everything a singer needs: pick a song by number, and
control the song that plays. A phone does the same from the sofa. See [The remotes](remotes.md).

**A letter always searches.** Typing a letter opens the song search with that letter typed, on every
machine. Everything else the keyboard does is a function key, a symbol, or `Ctrl` with a letter.

Mid-song, a key press shows a strip of buttons along the bottom. **Each button names its function
key.** The function keys work without the strip. A television or a phone shows the same buttons
without the key hints.

## Choosing a song

Type the song's number and press `Enter`. The number comes from the remote's search or from
[the song book](song-book.md).

| Key | What it does |
|---|---|
| `0`–`9` | Type a song number, on the number row or the keypad |
| `Enter` | Queue the song number |
| `Backspace` | Correct the song number |
| `Delete` | Clear the song number |
| `↑` `↓` `←` `→` | Move around the on-screen number pad, where one is drawn |

<table>
<tr>
<td width="50%"><img src="../images/screen-idle-connect.png" alt="The idle screen: a partly typed
song number in blue, a disc in the corner counting the songs waiting, and a panel giving the
machine's address on the network beside a QR code"></td>
<td width="50%"><img src="../images/screen-queue.png" alt="The queue overlay drawn over a dimmed
playing screen, listing four waiting songs by place and title with the singer who asked for each in
blue at the right"></td>
</tr>
<tr>
<td><sub><b>A song number, part typed.</b> <code>Enter</code> queues it, and <code>Ctrl+J</code>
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
| `Ctrl+0` | | Put the song back in its own key |

A remote's media keys, or a keyboard's, work during a song too:

| Key | What it does |
|---|---|
| Play/Pause | Pause and resume |
| Play, Pause | Play, or pause, and never the other |
| Stop | Stop the song |
| Previous | Start the song again |
| Rewind, Fast-forward | Go back or forward ten seconds |
| Volume up, Volume down | Turn the music up or down by 5% |
| Mute | Turn the music off, and back on at the same volume |
| Config, on Linux | Turn the guide melody on or off |

**Config** is a button some remotes have beside the number pad's `3`. It does the job of `Ctrl+M`.

**Next does nothing**, so a stray press on a remote cannot end the song being sung. Skip with `F4`,
`Ctrl+N` or the bar's Next.

**The volume keys move the music's own volume**, the one a phone's remote shows, and the screen says
where it went. The room's amplifier keeps its own volume. On Windows the same keys also move
Windows' volume.

## Searching for a song

Type a letter, and the song search opens with it typed. `/`, `Ctrl+F` or `Home` open it empty, and
so does a remote's search key, or a keyboard's Find key. Once the search is open, the search key
jumps between the box you type in and the list of songs, where the arrows, Page Up and Page Down
move through it and OK queues the one that is lit.

`Delete` empties the box in one press. `Back` or `Esc` empties it too, then leaves the box, then
closes the search. Closing the search forgets what was typed, so the next person starts from the
whole list.

## A remote's other buttons

A remote that plugs into the computer or the box through a small USB receiver works like a
keyboard, and its buttons do what their keys mean:

| Button | What it does |
|---|---|
| Home | Open the song search, and close it again |
| ≡, the menu button | Show the queue |
| A media or film button | During a song, bring up the bar of song controls with Pause lit; again to put it away |
| Page Up, Page Down | Move a page through the songs or the queue |
| Back | Close or cancel what is on screen. It never stops the song |

Which buttons a remote has, and which picture each one carries, depends on the remote. On an
Android box, Home always goes to Android's own home screen. On Windows, the search, Home and media
buttons also open Windows' search, the browser or the music player, which the machine cannot stop.

**A remote with letter keys searches as you type**, like any keyboard. A button that does nothing is
named in the machine's log, so it can be given a job.

## The screen and the window

| Key | What it does |
|---|---|
| `Ctrl+W` | Show the next wallpaper |
| `Ctrl+J` | Show the address and QR code |
| `F11`, or `Alt+Enter` | Fill the screen |
| `Ctrl+T` | Keep the window in front of everything else |
| `Ctrl+P` | Show or hide the mouse pointer |
| `Esc` | Close what is open, and leave full screen. It never stops the machine |
| `Back`, on a remote or a phone | Close or cancel what is open. On a television or a phone, leave the machine from an empty first screen |
| `F12` | Show how the picture is doing |
| `Ctrl+F12` | Stop the strip of buttons timing out |

**`F11`** fills the screen, and pressing it again goes back to a window. A Mac keeps `F11` for
itself, so use `Alt+Enter` (`Option+Return`) there.

**`Ctrl+T`** is for a machine that shares a screen with other windows. The machine remembers the
setting. Some Linux desktops do not let an application place itself, and there the key does nothing.

**`Ctrl+P`** shows or hides the mouse pointer. A window shows it and full screen hides it to begin
with, and `Ctrl+P` changes only the one you are in. The pointer comes back while the Menu is up. The machine
remembers both.

**`F12`** shows frames a second, the time each frame took, and any sound or video that ran short. It
writes nothing to the log. The machine forgets `F12` and `Ctrl+F12` when it closes.

## The machine itself

| Key | What it does |
|---|---|
| `Ctrl+D` | Turn demo mode on and off |
| `F10` | Open the packages folder |
| `Ctrl+F10` | Read the packages folder again |
| `Ctrl+I` | Open the remote in this computer's browser |
| `Ctrl+Q` | Stop the machine |
| `Alt+1`–`Alt+9` | Change to another SoundFont bank that `debug.soundfonts` names, to compare them |

**A machine that kept its evening through a restart waits for one of two keys.** The screen says
so, and it plays nothing until then.

| Key | Or | What it does |
|---|---|---|
| `F1` | `Space` | Go on with the evening, from the first song in the queue |
| `F4`, twice | `N` or `Ctrl+N`, twice | Start a new evening, with an empty queue and no singers |

The second press must follow within eight seconds. Any other key keeps the evening. While the
screen asks, a bare `N` answers it rather than searching, so a remote without `Ctrl` can too.
[Running a public night](venue.md#after-a-power-cut-or-a-restart) has the setting.

**`Ctrl+D`** starts a song at once and then plays songs by itself. If a song plays or waits in the
queue, demo mode takes over when the queue is empty. Turning it off lets the current song finish. It
lasts until the machine closes, and the `/admin/` page makes it permanent. With it on, `Ctrl+N` on a
quiet machine starts the next song.

**`Ctrl+F10`** lets a package you just copied in play without a restart.

**`Ctrl+I`** opens the page a phone gets. `Ctrl+J` shows its address.

**`Ctrl+Q`** closes the application. On the Linux appliance it switches the box off, as its power
button does. On a box set up to run other services too, it does nothing.
