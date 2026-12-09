# Plan: the machine's own interface

**What.** A song search, a queue and a transport drawn by the machine itself with SDL, so the
machine can be used without a phone wherever its screen can be reached or a remote control is in
hand: a laptop on the table, a tablet that *is* the machine, a television with its own remote. The
phone remote stays, and stays the way guests use the machine. This adds a second way in; it does
not replace the first.

**Built from** `sm-text` and `sm-ui` in [songmachine-lib](https://github.com/rrgmc/songmachine-lib),
which come from PianoMachine's `pm-ui` (milestone 2 of that repository's `docs/plans/crate-layout.md`).
Nothing here starts before those two crates exist with the theme passed in, D-pad focus and a TV
scale.

## What the person sees

| Piece | Where | What it holds |
|---|---|---|
| **Songs panel** | Pulls down from the top | Search field, the filters the web remote has (package, language, A–Z of title and artist), rows with number, title, artist and length, and per row *Queue*, *Next* and *Now*. The song plays on under it. |
| **Queue panel** | Slides in from the right, as a card over the screen | The queue as [the queue overlay](../architecture/display.md#the-queue-overlay) draws it (place, song, singer, wait), plus move up, move down and remove. Requests waiting for the host, with accept and decline. |
| **Transport bar** | Along the bottom, shown on pointer movement or touch, fading 3 s after, kept while paused | Restart, Play/Pause (the largest), the seek bar, Next, Key −/+, Tempo, Melody. Tooltips name the keys, as the strip's labels do now. |
| **Menu** | Top centre, as now | *Set up the machine* and *Install packages* stay. *Choose songs* opens the Songs panel instead of the browser or the WebView. |

**Settings stay on the owner's page.** The machine draws no settings of its own. Duplicating the
setup page natively would be the expensive mistake, and the page already works on every platform
that has the Menu.

**The number pad stays** as the way to dial a song by its number, on every platform where it is
drawn now.

## How each platform reaches it

| Platform | Input | Opens with |
|---|---|---|
| Windows, macOS | Mouse | The Menu, or typing on the idle or playing screen (a letter starts a search) |
| Android and iOS phones and tablets | Touch | The Menu; a swipe down from the top edge |
| Android TV / Google TV | D-pad | Up from the number pad on the idle screen; OK while a song plays brings the bar |
| Tizen, webOS | D-pad | The same, after milestone 7 |
| Linux | Mouse, if one moves | Open question below |
| Meta Quest | Controller ray, as a pointer | Its queue panel already exists; folded in at milestone 5 |

**On a D-pad**, focus moves by arrows inside the open panel and does not leave it. OK presses what
is focused, and Back closes the panel before it does anything else. Typing is slow there, so the
Songs panel carries a **column of letters** down its edge (the A–Z picker as a rail), and the search
field still raises the system keyboard. On Google TV that keyboard has a voice mic.

**On a touch screen** the on-screen keyboard rises only after the search field is tapped, as
PianoMachine does: it covers half a landscape tablet.

## How it is built

- **Every action goes through `km_api::ops`**, as
  [`One implementation of each operation`](../decisions/remotes.md#one-implementation-of-each-operation)
  requires, so each open phone sees a song queued from the screen. Search is in `handlers.rs`
  today (`search_songs` over `Catalog::search`), not in `ops`; it moves there first, with the
  artists and letters queries.
- **Layout with no drawing**, as `menu.rs` and `keypad.rs` already are. A panel is laid out into an
  `sm_ui::Layer`, which draws it and answers hits and focus from the same layout, and its tests run
  with no display.
- **The app owns the state**: query, filter, scroll, focus and which panel is open. `km-display`
  only lays out and draws them.
- **The safe area holds.** Panels are laid out inside
  [the safe area](../architecture/display.md#the-safe-area-and-the-room-inside-it), and nothing
  is drawn under a notch or past a television's edge.
- **The screen is still drawn only when it changes.** A panel that slides or a caret that blinks
  asks for frames while it moves; at rest it asks for none
  ([`A screen that has not changed is not drawn again`](../decisions/interface.md#a-screen-that-has-not-changed-is-not-drawn-again)).
- **Text goes through `sm-text`**, which is `km-display`'s own text moved out: the outline ring,
  the bounded texture cache, the CJK fallbacks. `km-display` switches to it in milestone 1.
- **Who a song is for.** A song queued from the screen carries the origin the number pad's songs
  carry now, with no singer. Choosing a singer from the screen is left for later.
- **Who may do what.** Whoever stands at the machine can already dial and skip with the pad and the
  strip, so the screen acts as the host: it accepts requests and reorders the queue without a
  code. A hosted public night ([`A hosted public night is served`](../decisions/foundations.md#a-hosted-public-night-is-served))
  has to say whether the panels show at all.

## Milestones

### 0. The decision

- [ ] Amend [`Front end scope`](../decisions/foundations.md#front-end-scope): SDL also searches,
      queues and drives the transport, wherever a pointer, touch or a remote's D-pad can reach it.
      Settings stay off the screen. Record the reason: the phone remote assumes a screen across
      the room, and on a laptop, a tablet or a TV with its own remote, a second device is a detour.
- [ ] Entries in `docs/decisions/interface.md` for the panels, the bar, how each platform opens
      them, and the screen acting as the host.
- [ ] Amend [`On Windows and macOS, the window has a Menu`](../decisions/remotes.md#on-windows-and-macos-the-window-has-a-menu)
      and [`On a phone, the machine shows its own remote over the screen`](../decisions/remotes.md#on-a-phone-the-machine-shows-its-own-remote-over-the-screen)
      for what *Choose songs* opens.

### 1. `km-display` on the shared crates

- [ ] Depend on `sm-text` and `sm-ui` by tag. Replace `km-display/src/text.rs` with `sm-text`.
      Every screenshot stays the same pixel for pixel.
- [ ] KaraokeMachine's theme as an `sm_ui` theme value: legibility over a photograph, the amber
      accent, the ring on every face.
- [ ] Redraw `menu.rs` with `sm-ui` widgets, as the first consumer and to prove it.
- [ ] Add a `widgets` example to `km-display` that draws every panel into a picture, at mouse,
      touch and TV scale, so a reviewer sees each one.

### 2. The transport bar

- [ ] `Bar` laid out into a layer: the commands of `input::TRANSPORT_COMMANDS`, so the bar, the
      keys and the tooltips stay one table.
- [ ] Replaces the strip on pointer and touch platforms. The strip stays on D-pad platforms until
      milestone 6.
- [ ] The seek bar drags; `ops::transport` does the seeking.

### 3. Search in `ops`, and the Songs panel

- [ ] Move search, artists and the letters into `km_api::ops`, with the handlers calling them.
- [ ] The Songs panel for pointer and touch: field, filters, rows, *Queue*, *Next*, *Now*.
      Typing on a desktop opens it with the letters typed. On touch, the keyboard rises only after
      a tap on the field.
- [ ] Results load off the frame thread (`ops::off_runtime`); the panel shows the last results
      until new ones arrive, never an empty list in between.

### 4. The Queue panel

- [ ] The queue with move and remove, through `ops::move_entry` and `ops::dequeue`.
- [ ] Requests with accept and decline, through `ops::accept_request` and `ops::decline_request`,
      shown only while the room takes requests.
- [ ] The queue overlay's rows and the panel's are laid out by one function.

### 5. Phones, tablets and the headset

- [ ] *Choose songs* opens the Songs panel on Android and iOS. The WebView stays for *Set up the
      machine* only.
- [ ] The swipe down from the top edge.
- [ ] The headset's queue panel moves onto the same panels, with the controller ray as the pointer.

### 6. The television's remote

- [ ] Focus in every panel and the bar, with arrows, OK and Back. Focus order follows layout order,
      so each panel is checked by pressing through it.
- [ ] The TV scale: larger targets and text, read from a sofa.
- [ ] The letter rail in the Songs panel.
- [ ] The system keyboard on Android TV through `SDL_StartTextInput`. Nothing in the machine calls
      it yet, so try it on the Streamer before building on it.
- [ ] Up from the number pad opens the Songs panel. OK during a song brings the bar, which then
      replaces the strip here too.

### 7. Tizen and webOS

- [ ] Find whether each set's system keyboard rises for an SDL text input. Where it does not, the
      letter rail and the number pad are the way in, which fits Tizen's remote-only control.
- [ ] Check that the Samsung key grab still lets the panels have the keys they need.

## Open questions

- **Linux.** The Menu is off there because a Linux desktop cannot be told from the appliance. The
  appliance has no mouse, so showing the panels only once a pointer moves might be enough to tell
  them apart. Decide before milestone 2 ships on Linux.
- **The queue overlay.** Once the Queue panel exists, does the overlay stay as the glance during a
  song, with the panel as the place to change things, or does the panel replace it?
- **A singer for a song queued from the screen.** Left out above. If it is wanted, it is a list of
  the evening's singers in the row's *Queue* action.
