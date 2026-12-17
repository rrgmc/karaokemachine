# The remotes

A phone works as the machine's remote. A singer uses it to search the catalog, queue a song, and see
what is playing. There are two remotes: a web page that the machine serves itself, and a separate
program that works while the machine is turned off.

## The remote the machine serves

**The machine serves a remote at its own address**, and any phone on the network can open it. No
app needs to be installed.

**To open it, scan the QR code on the idle screen with a phone's camera.** The screen also shows the
address, so nobody needs to type an IP address. During a song, `Ctrl+J` shows the address and the
code. `Ctrl+I` opens the same page in a browser on the computer the machine runs on. See
[The keyboard](keyboard.md). On Windows and macOS, you can also move the mouse over the machine's
window and press **Menu**, then **Choose songs**.

<p align="center">
<img src="../images/screen-idle-connect.png" width="90%"
     alt="The idle screen: a partly typed song number in blue, a disc in the corner counting the
songs waiting, and a panel giving the machine's address on the network beside a QR code">
<br><sub><b>The idle screen.</b> Scan the code with a phone to open the remote.</sub>
</p>

The remote has a tab for each thing a singer does: finding a song, following the song that is
playing, and seeing who is next.

<table>
<tr>
<td width="33%"><img src="../images/remote-browse.png" alt="The singer's remote on a phone: mode
buttons for songs, artists and a printed book, a search box, a language filter, and a list of songs
with artist, duration and number, each with a button to look it up on YouTube and a button to add it
to the queue"></td>
<td width="33%"><img src="../images/remote-now.png" alt="The remote's now-playing page: the song,
the singer it was queued for, a progress bar, and steppers for key and tempo, a music volume slider
and a guide-melody toggle"></td>
<td width="33%"><img src="../images/remote-queue.png" alt="The remote's queue page: the song playing across the top, then six queued songs by position, title, artist and the singer who requested each, in that singer's color, with about how long until each starts"></td>
</tr>
<tr>
<td><sub><b>Search for a song and request it</b> from any phone. No app to install.</sub></td>
<td><sub><b>The song that is playing</b>, with its key, tempo, guide melody and music volume.</sub></td>
<td><sub><b>Who is next</b>, and about how long until each song starts. Each singer has their own
color.</sub></td>
</tr>
</table>

**Each queued song shows about how long until it starts.** The **Queue** tab shows `~4 min` or
`< 1 min` next to each song, and the time counts down while the current song plays. The queue on the
machine's screen shows the same time.

**Tap + on as many songs as you like.** By default each song goes to the end of the queue. The
**Queue** tab lists **Your songs** and shows whether each one is waiting for your turn, in the
queue, or playing now. A song is removed from the list when it ends. To cancel a song, tap **✕**
next to it.

**If the owner has chosen turns, the machine keeps one song per singer in the queue.** Your next
song is added when your current one starts. Below the queue, **Waiting for a turn** lists every
singer's waiting songs. Tap it to open the list.

**Your name is optional.** Enter it in **Singing as** on the **Setup** tab, and the queue shows it.
After it is saved, the box is hidden, and **Change** shows it again. Two singers cannot use the same
name on the same evening. If several people share a phone, add each of them with **Add another
singer on this phone**, and then choose who is singing. **Who is singing** appears on the **Setup**
tab and above the list on the **Songs** tab.

**If someone has already requested a song, you are asked first.** When you tap **+** on a song that
is already in the queue, the row says so. Tap **Ask anyway** to request it, or **Leave it** to
cancel.

**A phone with the host code shows a Host tab.** It is the tab with the check-box icon in the tab
bar. A host uses it to run the evening:

| To | On the Host tab |
|---|---|
| Add a song for a guest without a phone | Enter the guest's name, search for the song, and tap **+** |
| Add a song you found on the Songs tab | Tap **👤** on the song, choose the singer, and tap **+** |
| Add a waiting song to the queue early | Tap **↑** to play it next, or **+** to add it to the end of the queue |
| Decline a waiting song | Tap **✕** next to it |
| Move a singer to another phone | Open the singer and tap **Move to another phone**. The guest then enters that name on the new phone |
| Combine two names that belong to one person | Open one singer, choose the other, and tap **Merge into** |
| Remove a singer who has left | Open the singer and tap **Remove** |
| Stop taking new songs near the end of the evening | Tap **Stop accepting requests**. Songs that are already waiting still play |
| Clear everything for another evening | Open **Start a new evening** and tap **Clear everything** |
| Continue after a restart, when the machine kept the evening | Tap **Continue this evening** at the top |
| Clear an evening that the machine kept | Tap **Start a new evening** at the top |

**A bar or a hall runs an evening the same way.** See [Running a public night](venue.md) for the
settings to use.

**The owner decides what a guest's phone can do.** By default, anyone in the room can request a
song. See [Setting it up from a browser](setup.md#decide-what-a-guests-phone-can-do).

**A phone or tablet running the machine can show this remote over its own screen**, on Android,
iPhone and iPad. Press **Menu** at the top of the screen, then **Choose songs**. The song keeps
playing behind it. Press **Close**, on the right, to return to the lyrics. On Android, Back does the
same. If you switch to another app, the machine loses the screen and pauses.

## The offline remote

**The offline remote is a separate program**, `km-remote`. It keeps its own copy of a machine's
catalog, so browsing, searching and favorites work **while the machine is turned off**. You can
choose your songs before the machine is on.

It finds a machine on the network and remembers it. It also adds two features that the served
remote does not have: favorites, and an A–Z picker.

<p align="center">
<img src="../images/remote-offline.png" width="33%"
     alt="The offline remote showing its song list, with a favorites mode, an A to Z picker, and a
star beside each song for filing it as a favorite">
<br><sub><b>The offline remote</b>, with its favorites mode and its A–Z picker.</sub>
</p>

It has its own download for every platform it runs on. See [Installing](installing.md).
