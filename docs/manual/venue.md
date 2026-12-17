# Running a public night

A bar, a hall or a party where guests do not know each other uses the same machine as a living
room. Guests request songs from their own phones, and the owner sets singers to take turns. A host
can correct the queue when needed.

**No other program or account is needed.** Guests do not install anything, and the machine removes
the singers when the host starts a new evening.

**A venue's machine can keep the evening through a power cut.** Turn on
**Keep the queue and the singers**, and a restart loses nothing. See
[After a power cut or a restart](#after-a-power-cut-or-a-restart).

## Set up the machine once

**The owner sets eight things before the venue opens.** All eight are on the **This machine** tab of
the setup page, in the **Access** and **Singers and queue** panes. See
[Setting it up from a browser](setup.md#decide-what-a-guests-phone-can-do).

| Setting | At a venue | Why |
|---|---|---|
| The admin password | Set your own, and keep it private | The machine shows its first password on its own screen, where every guest can read it |
| Without a code | **Request songs** | Each table requests songs from a phone. The default lets every phone skip songs |
| Queue order | **Singers take turns** | Each singer gets a turn. The default plays songs in the order they are requested, so one table could fill the queue |
| Code for the host's tab | Set one, and give it to the host | It opens the Host tab |
| Code for skip and play now, as well as adding out of turn | Leave it unset | The host code can also skip |
| Code for adding songs out of turn | Leave it unset, or keep it | It adds a song out of turn, and it can change the key of any singer's song |
| Require a singer name | On | The host can call each singer by the name on the screen |
| Songs waiting per singer | A low number, such as 2 | One table cannot fill the list of waiting songs |
| Keep the queue and the singers | On | A power cut does not end the evening |

**Choose View only if the host enters every song.** Guests can then see the queue on their phones
and request songs at the desk. The host adds each song on the Host tab.

**A host for one evening needs only the host code.** The admin password stays with the owner,
because a host does not change any settings.

## Play a large collection from its own folder

**A venue's collection can stay in the folders it is already in.** A normal package contains a copy
of every song file. For a collection of thousands of songs, that copy doubles the disk space it
uses. A *linked package* does not contain song files. It refers to each file by its path, and the
machine plays the file from where it is.

1. **Keep the collection in one folder on the machine's disk**, or on a drive the machine can reach.
2. **Build a linked package for each part of it.** Each packaging tool has an option for this. See
   [Linked packages](packaging.md#linked-packages).
3. **Allow linked packages on the machine.** Set the folder and turn on the switch, both on the
   **Songs** tab. See [Linked packages](songs.md#linked-packages).
4. **Install each package** the same way as any other package.

**Guests see no difference.** Songs from a linked package are searched, numbered and queued like any
others.

**Do not move or rename the song files after you build the package.** A song whose file is missing
does not play, and the machine moves to the next song in the queue. If the whole folder of a package
is missing, the package is not installed. The **Problems** tab names it, so check that tab before
the venue opens.

**To add a new song to the folder, rebuild its package.** The machine plays only the files that the
package lists.

## What a guest does

1. **Open the remote.** Scan the QR code on the machine's idle screen with the phone's camera.
2. **Enter a name** in **Singing as** on the **Setup** tab.
3. **Tap + on a song.** Request as many as the machine allows.
4. **Check the Queue tab.** **Your songs** shows whether each song is waiting for your turn, in the
   queue, or playing now. A song is removed from the list when it ends. A song in the queue shows
   about how long until it starts. Below the queue, **Waiting for a turn** lists every singer's
   waiting songs. Tap it to open the list.

**When singers take turns, the machine keeps one song per singer in the queue.** A singer's second
song waits until the first one starts, and then goes to the end of the queue. So a table that
requests five songs sings one, and then waits until every other singer has had a turn.

**A guest's phone cannot change another singer's song.** With **Request songs**, a phone cannot
change the key, the tempo or the volume, and it cannot skip.

## What the room sees

**The machine announces each singer before the song.** For five seconds the screen shows the title,
the artist and the singer's name. Demo songs are not announced.

**While a song plays, the line under its title shows the next song and its singer.** The singer's
name is shown in blue, so the next singer can see it from across the room.

**The queue on the machine's screen shows the waiting time next to each song.** Press `Ctrl+L` or
`F6` on the machine to show it, so the room can see who is next. Its top line also shows how many
songs are waiting for a turn. See [The keyboard](keyboard.md).

## What the host does

**The host enters the host code on the remote's Setup tab.** Tap **Enter a code**, enter the code,
and tap **Use**. The remote then shows the Host tab, which is the tab with the check-box icon in the
tab bar. The controls are at the top, and two tabs below them show the queue and the singers.

<p align="center"><img src="../images/remote-host.png" width="720" alt="The Host tab on a tablet:
the playing song with play, restart, skip and stop buttons, then the Queue tab with six songs by
place, title, artist and singer, each with its wait and buttons to move it up, move it down or take
it out, and beside them the list of songs waiting for a turn"></p>

**The machine runs the queue, and the host makes corrections.** The host can add a song for a guest
without a phone, add a waiting song to the queue early, or decline one. The host can also move a
singer to another phone, combine two names that belong to one person, and remove a singer who has
left. [The remotes](remotes.md#the-remote-the-machine-serves) lists each action and its button.

**Each singer's name has its own color on every phone.** The host can find one singer's songs in
the queue at a glance. On the Songs tab, **👤** on a song opens it on the Host tab, ready to add for
a singer.

**The evening runs without anyone at the desk.** If the host steps away, nobody can make
corrections, but singers still take turns.

**Near the end, tap Stop accepting requests.** Phones then show that song requests are closed. Songs
that are already waiting still play, and the host can still add songs.

**For the next evening, open Start a new evening and tap Clear everything.** This clears the queue,
the waiting songs and the singers. The machine does not restart.

## After a power cut or a restart

**With the setting on, the machine starts with the evening it had.** The queue, the singers and the
waiting songs are all restored. Each guest's phone still has its singer, so nobody has to enter a
name again. The song that was playing is first in the queue, and it starts from the beginning.

**Nothing plays until someone chooses what to do.** The machine's screen says that an earlier
evening was restored, and how many songs and singers it has. The Host tab shows the same message at
the top. Guests can still request songs, and those songs wait with the others.

| To | At the machine | On the Host tab |
|---|---|---|
| Continue the evening | Press `Space` or `F1` | Tap **Continue this evening** |
| Clear an evening from another day | Press `N` or `F4`, and press it again when the screen asks | Tap **Start a new evening** |

**The machine keeps a saved evening until someone clears it.** It does not clear an evening because
it is old, so the host on the next day should clear it before the venue opens.

**The machine loses at most one second of the evening.** It also keeps a copy from about a minute
earlier. If a power cut damages the newest save, the machine starts from that copy.

**With the setting off, the machine always starts empty.** This is the usual choice for a home.

## Two network limits

**Every phone must be able to reach the machine over the venue's network.** Some guest networks
isolate each device from every other device. Such a network also blocks phones from reaching the
machine, so turn that isolation off, or use another network.

**Anyone on that network can request a song.** There is no code that gives a single phone only the
**Request songs** level. If a venue wants only its own guests to request songs, it should keep
other people off the network, or set **Without a code** to **View only**.

## What the machine leaves to the venue

**The machine does not handle the rights to perform songs in public.** The venue arranges that
itself, as it does for any other music it plays.

**The machine does not rate singers**, and it keeps no record of who sang after a new evening
starts. A new evening also removes the saved evening that the machine kept for a restart.
