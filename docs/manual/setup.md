# Setting it up from a browser

The owner of the machine sets it up on one page, from any browser on the network. Open the machine's
address and add `/admin`. The remote that the machine serves
also links to this page, with **Set up this machine** at the
bottom of its **Setup** tab. On a machine that shows a Menu, press **Menu** at the top of the
screen, then **Set up the machine**. On Windows and macOS this opens the page in the browser. A
phone or tablet shows it over the lyrics.

The singer's remote is a different page. It offers only search, the queue, and the controls the
current permissions allow, and nothing on it can delete songs.

## Sign in with the password on the screen

**The machine shows its password on its own screen.** It creates a six-digit PIN the first time it
starts, and shows it next to its address. Anyone in the room can read it, and nobody outside the
room can.

Change it on **This machine**, in the **Access** pane. Until you do, every tab shows a link to it.

## The five tabs

| Tab | What you do there |
|---|---|
| **This machine** | Five panes: **General**, **Access**, **Singers and queue**, **Playback** and **Developer**. General starts with the machine's name and its address. |
| **Songs** | Choose where the songs come from: this machine's own packages or a [song library](song-library.md). See the packages, how many songs each one has, and the block of numbers it uses. Add or remove a package. Choose whether to allow linked packages, and the folder they play from. When the machine uses a library, the tab lists only the library's packages, and they are changed on the library. |
| **Pictures** | See the pictures in the slideshow and the one on screen, and add more. Your own pictures replace the default pictures. |
| **Sound** | Choose the sound bank and the audio output, download the recommended sound bank, and add a `.sf2` file. |
| **Problems** | See packages the machine could not load, and any other problems, each with the control that fixes it. The tab shows how many problems there are. |

**The tabs are on the left, or across the top on a phone.** Each setting is on its own row, with
its control on the right. **A switch is saved as soon as you press it.** A section with several
settings has one **Save** button at the bottom. After you save, the page stays where you were, and a
line at the bottom says what changed.

**This machine has five panes of settings.**

| Pane | What you set there |
|---|---|
| **General** | The machine's name and addresses, the language of its screen, whether a Windows or macOS window shows its Menu, and restart or shut down |
| **Access** | The password, what each phone can do, and signing out all phones and browsers |
| **Singers and queue** | The queue order, what the machine requires from singers, and what happens to the queue after a restart |
| **Playback** | The announcement before each song, demo mode, whether to skip the silence at the end of a song, and whether recorded songs can change key and tempo |
| **Developer** | Debugging, the development console and the frame statistics |

**The Songs tab shows whether linked packages are allowed.** The **Linked packages** section has one
switch, **Allow linked packages**, which is off by default, and the folder their songs play from.
[Adding songs](songs.md#linked-packages) explains what a linked package is.

## Decide what a guest's phone can do

**The Access pane controls what each phone can do.** Its **Permissions** section sets what a phone
can do without a code, in **Without a code**:

| Without a code | A phone with no code can |
|---|---|
| View only | Browse the songs and see the queue and what is playing. |
| Request songs | Also request a song. The song is placed according to the **Queue order** in the **Singers** section. |
| Request songs, add songs out of turn, change key and tempo | Also add a song without a singer, which does not use a turn. Also change the key, tempo, volume and guide melody. |
| All of the above, plus skip and play now | Also skip, play a song immediately, use the other playback buttons, and move or remove anyone's song. This is the default. |

**At the default level, every guest's phone is a full remote.** This suits a home, where everyone in
the room is trusted. Only the admin password can change the machine's settings. At a party where
guests do not know each other, choose **Request songs**. A guest then cannot skip, or change the key
or the tempo of another singer's song. [Running a public night](venue.md) covers the rest.

**Three codes give a single phone more permissions than the level above.** All three are in the
**Permissions** section of the Access pane:

- **Code for adding songs out of turn** lets a phone add a song without a singer and change the key
  and tempo.
- **Code for skip and play now, as well as adding out of turn** also lets it skip and play songs
  immediately.
- **Code for the host's tab** also shows the Host tab. No phone shows the Host tab without it.

**Give each code only to the person who needs it.** They enter it on the remote's **Setup** tab,
which then shows what that phone can do.

Clearing or changing a code removes that permission from every phone that used it.

**The Singers and queue pane sets what the machine requires from singers.** Its **Singers** section
has four settings:

| Setting | What it does |
|---|---|
| Queue order | **In the order requested**, the default, adds every song to the end of the queue when it is requested. **Singers take turns** keeps one song per singer in the queue, and a singer's next song waits until their current one starts. Choose turns when guests who do not know each other share the machine. |
| Require a singer name | A phone must enter a name before its first song. Turn this on when a host calls each singer by name. |
| Singers per phone | The maximum number of singers one phone can add. Leave it empty for no limit, which suits a home where one phone is passed around. |
| Songs waiting per singer | When singers take turns, the maximum number of songs a singer can have waiting behind the one in the queue. The default is 10. |

**A change to the queue order takes effect immediately.** If you change it to **In the order
requested**, every waiting song is added to the queue, in the order the songs were requested.

**The same pane sets whether the machine keeps the evening after a restart.** The **After a
restart** section has one switch, **Keep the queue and the singers**, which is off by default. When
it is on, the machine starts with the queue, the singers and the waiting songs it had. Nothing plays
until someone presses Play. [Running a public night](venue.md#after-a-power-cut-or-a-restart)
explains what the host does next.
