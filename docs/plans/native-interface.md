# Plan: the machine's own interface

**What.** A song search, a queue, and a transport drawn by the machine itself with SDL, so the
machine can be used without a phone wherever its screen can be reached or a remote control is in
hand: a laptop on the table, a tablet that *is* the machine, a television with its own remote, or a
headset. The phone remote stays, and stays the way guests use the machine. This adds a second way
in; it does not replace the first.

**Built from** `sm-text` and `sm-ui` in [songmachine-lib](https://github.com/rrgmc/songmachine-lib).
Both crates exist in `v0.7.3` with caller-provided `Theme`, `Scale` (`Mouse`, `Touch`, `Tv`),
`Layer`, `SidePanel`, and D-pad focus, and `km-display` already uses `sm-text`. Before panel work
starts here, `sm-ui` needs shared primitives for text input, scrollable lists, a draggable slider,
tooltips, and popup pickers (milestone 1).

## What the person sees

| Piece | Where | What it holds |
|---|---|---|
| **Songs panel** | Pulls down from the top, stopping above `Theme::lyric_row_top` (~40% height) while a song plays so lyrics stay uncovered; full safe height when idle | Search field, filters (package, language, A–Z of title and artist), rows with number, title, artist, and length, and per row *Queue*, *Next*, and *Now*. The song plays on under it. |
| **Queue panel** | Pulls down from the top, stopping above `Theme::lyric_row_top` (~40% height) while a song plays so lyrics stay uncovered; full safe height when idle | The queue as [the queue overlay](../architecture/display.md#the-queue-overlay) draws it (place, song, singer, wait), plus move up, move down, and remove. Requests waiting for the host, with accept and decline. |
| **Transport bar** | Along the bottom, shown on pointer movement or touch, fading 3 s after, kept while paused | Restart, Play/Pause (the largest), draggable seek bar, Next, Key −/+, Tempo, Melody. Tooltips name the keys, as the strip's labels do now. |
| **Menu** | Top center, as now | *Set up the machine* and *Install packages* stay. *Choose songs* opens the Songs panel instead of the browser or the WebView. |

**Settings stay on the owner's page.** The machine draws no settings of its own. Duplicating the
setup page natively would be the expensive mistake, and the page already works on every platform
that has the Menu.

**The number pad stays** as the way to dial a song by its number, on every platform where it is
drawn now.

**The `Q` queue overlay stays** as the lightweight mid-song glance. The Queue panel is for editing
the queue and answering requests, and both share one row layout.

## How each platform reaches it

| Platform | Input | Opens with |
|---|---|---|
| Windows, macOS | Mouse | The Menu, or `/` / `Ctrl+F` on the idle or playing screen |
| Linux | Mouse, only after a pointer moves | The same, once pointer movement shows a desktop rather than a mouseless appliance |
| Android and iOS phones and tablets | Touch | The Menu; a swipe down from the top edge |
| Android TV / Google TV | D-pad | Up from the number pad on the idle screen; OK while a song plays brings the bar |
| Tizen, webOS | D-pad | The same, after milestone 8 |
| Meta Quest | Controller ray, as a pointer | Its Horizon OS Compose side panel is folded onto the SDL panels at milestone 6 |

**Desktop search uses `/` or `Ctrl+F`, not bare letters.** Single-letter hotkeys (`F`, `T`, `C`,
`I`, `Q`, `N`, `R`, `M`) stay intact on the idle and playing screens.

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
- **`library.sqlite` carries an indexed `initial` column**, and `SearchQuery` gains `initial` and
  single-package filters. Because `library.sqlite` is derived and rebuilt on a schema bump, adding
  the folded initial is cheap and unlocks A–Z filtering for both the native Songs panel (including
  the TV letter rail) and the machine's online web remote.
- **Layout with no drawing**, as `menu.rs` and `keypad.rs` already are. A panel is laid out into an
  `sm_ui::Layer`, which draws it and answers hits and focus from the same layout, and its tests run
  with no display.
- **Opaque/scrimmed panels over photographs.** `sm_ui::Theme` draws flat text over `Theme::panel`
  backdrops rather than ringed text, keeping legibility over any wallpaper. `km-display` bridges
  `sm_text::Text` (3-size) for `sm-ui` widgets alongside its existing `Fonts` ladder for lyrics and
  ambient HUD.
- **The app owns the state**: query, filter, scroll, focus, and which panel is open. `km-display`
  only lays out and draws them.
- **The safe area holds, and playing panels stay above the lyrics.** Panels are laid out inside
  [the safe area](../architecture/display.md#the-safe-area-and-the-room-inside-it), and nothing
  is drawn under a notch or past a television's edge. While a song is playing, every interactive
  panel (Songs, Queue, and any future mid-song panel) stops above `Theme::lyric_row_top` (~40% of
  screen height) so the singing words underneath are never covered; when idle, panels expand to the
  full safe height.
- **The screen is still drawn only when it changes.** A panel that slides or a caret that blinks
  asks for frames while it moves; at rest it asks for none
  ([`A screen that has not changed is not drawn again`](../decisions/interface.md#a-screen-that-has-not-changed-is-not-drawn-again)).
- **Who a song is for.** A song queued from the screen carries the origin the number pad's songs
  carry now, with no singer. Picking a singer from the screen is left out for now.
- **Who may do what, and venue lockdown.** Whoever stands at the machine can already dial and skip
  with the pad and the strip, so when panels are enabled the screen acts as the host: it accepts
  requests and reorders the queue without a code. **`display.panels`** (default on, exposed on the
  owner's page) turns interactive panels off for a hosted public night
  ([`A hosted public night is served`](../decisions/foundations.md#a-hosted-public-night-is-served))
  where guests can reach the screen or mouse and host actions must stay behind the host code.

## Milestones

### 0. The decision

- [x] Amend [`Front end scope`](../decisions/foundations.md#front-end-scope): SDL also searches,
      queues, and drives the transport, wherever a pointer, touch, or a remote's D-pad can reach it.
      Settings stay off the screen. Record the reason: the phone remote assumes a screen across
      the room, and on a laptop, a tablet, a headset, or a TV with its own remote, a second device
      is a detour.
- [x] Entries in `docs/decisions/interface.md` for the panels, the transport bar, `/` and `Ctrl+F`,
      keeping the `Q` overlay, Linux pointer detection, and `display.panels` for hosted public
      nights.
- [x] Amend [`Two remotes, and which is the smaller one`](../decisions/remotes.md#two-remotes-and-which-is-the-smaller-one)
      and [`The A–Z picker covers artists, on both remotes`](../decisions/remotes.md#the-az-picker-covers-artists-on-both-remotes)
      for A–Z moving into `library.sqlite`.
- [x] Amend [`On Windows and macOS, the window has a Menu`](../decisions/remotes.md#on-windows-and-macos-the-window-has-a-menu)
      and [`On a phone, the machine shows its own remote over the screen`](../decisions/remotes.md#on-a-phone-the-machine-shows-its-own-remote-over-the-screen)
      for what *Choose songs* opens.
- [x] Amend [`What the machine *is*, on a headset`](../decisions/distribution.md#what-the-machine-is-on-a-headset)
      for folding the Quest's side panel into the SDL panels.

### 1. Shared widget primitives in `songmachine-lib` (`sm-ui`)

Build the missing interactive primitives in `sm-ui` so both KaraokeMachine and PianoMachine share
them, then tag a new `songmachine-lib` release:

- [x] **Text input**: editable buffer, caret with blink timer, backspace/delete/cursor movement,
      placeholder text, and focus/activation hooks for `SDL_StartTextInput`.
- [x] **Scrollable list / viewport**: clip rect, wheel and touch-drag scrolling, scrollbar thumb,
      and auto-scroll to keep the D-pad-focused row in view.
- [x] **Slider / seek bar**: track, progress fill, draggable handle, and D-pad left/right step.
- [x] **Tooltip**: hover/focus callout for key hints on desktop.
- [x] **Popup picker**: compact choice list for dropdown filters (language, package) with pointer,
      touch, and D-pad support.

### 2. `km-display` on `sm-ui`

- [x] Bump `songmachine-lib` to the tag carrying milestone 1 and add `sm-ui` to `km-display`
      (`sm-text` is already in place).
- [x] KaraokeMachine's `sm_ui::Theme` value (dark scrimmed panels, amber accent) and `sm_text::Text`
      bridge alongside `Fonts`.
- [x] Redraw `menu.rs` with `sm-ui` widgets, as the first consumer and to prove the integration.
- [x] Add `display.panels` to settings and the owner's page.
- [x] Add a `widgets` example to `km-display` that draws every panel into a picture, at mouse,
      touch, and TV scale, so a reviewer sees each one.

### 3. The transport bar

- [x] `Bar` laid out into an `sm_ui::Layer`: the commands of `input::TRANSPORT_COMMANDS`, so the
      bar, the keys, and the tooltips stay one table.
- [x] Replaces the strip on pointer and touch platforms (and on Linux once a pointer moves). The
      strip stays on D-pad platforms until milestone 7.
- [x] The seek bar drags; `ops::transport` does the seeking.

### 4. Catalog A–Z, search in `ops`, and the Songs panel

- [x] Add an indexed folded `initial` column to `library.sqlite` (schema bump, auto-rebuilt) and add
      `initial` and single-package filters to `SearchQuery`. Enable A–Z in the online web remote.
- [x] Move search, artists, and letters into `km_api::ops`, with `handlers.rs` calling them.
- [x] The Songs panel for pointer and touch: field, filters, rows, *Queue*, *Next*, *Now*.
      Stays in the top band above `Theme::lyric_row_top` while a song plays (full safe height when
      idle). `/` or `Ctrl+F` on a desktop opens it with the field focused. On touch, the keyboard
      rises only after a tap on the field.
- [x] Results load off the frame thread (`ops::off_runtime`); the panel shows the last results
      until new ones arrive, never an empty list in between.

### 5. The Queue panel

- [x] The queue with move and remove, through `ops::move_entry` and `ops::dequeue`, staying in the
      top band above `Theme::lyric_row_top` while a song plays (full safe height when idle).
- [x] Requests with accept and decline, through `ops::accept_request` and `ops::decline_request`,
      shown only while the room takes requests.
- [x] The `Q` queue overlay's rows and the Queue panel's rows are laid out by one function.

### 6. Phones, tablets, and the headset

- [x] *Choose songs* opens the Songs panel on Android and iOS. The WebView stays for *Set up the
      machine* only.
- [x] The swipe down from the top edge.
- [x] The headset's Compose side panel moves onto the same SDL panels, with the controller ray as
      the pointer.

### 7. The television's remote

- [x] Focus in every panel and the bar, with arrows, OK, and Back. Focus order follows layout order,
      so each panel is checked by pressing through it.
- [x] The TV scale: larger targets and text, read from a sofa.
- [x] The letter rail in the Songs panel.
- [x] The system keyboard on Android TV through `SDL_StartTextInput`. Nothing in the machine calls
      it yet, so try it on the Streamer before building on it.
- [x] Up from the number pad opens the Songs panel. OK during a song brings the bar, which then
      replaces the strip here too.

### 8. Tizen and webOS

- [ ] Find whether each set's system keyboard rises for an SDL text input. Where it does not, the
      letter rail and the number pad are the way in, which fits Tizen's remote-only control.
- [ ] Check that the Samsung key grab still lets the panels have the keys they need.
