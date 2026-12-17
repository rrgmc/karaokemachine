# Watching in another room

Normally the machine shows its picture on the television it is connected to. If you want to sing in
a room that has a television but no machine, you can stream the screen there instead. The machine
sends its picture and sound over your network, and the other television plays them in a browser or
a media player.

## Start the stream

**Every install includes a second launcher that starts the machine in streaming mode**, with nothing
to type. Its icon has a broadcast badge in the corner.

| Platform | Where the launcher is |
|---|---|
| Windows | A Start Menu entry |
| Linux | An action in the desktop menu |
| macOS | `KM Stream.app` |

From a command line, `karaokemachine --stream` does the same. The option applies to that run only,
and it cannot be combined with `--headless`.

A streaming machine opens no window, because it sends the screen to a video encoder instead of a
television. On Windows it shows an icon in the notification area, and on macOS in the menu bar. The
icon shows the address a phone can use, and it updates that address when the network changes. Its
**Remote**, **Watch** and **Setup** menu items open the three pages the machine serves.

## Open it on the other television

There are two ways to watch, and both use the machine's address.

- **In a browser**, open `http://<the machine>/watch/`. The page is less than half a second behind
  the machine.
- **In a media player**, open `http://<the machine>/stream/live.m3u8`. A television's own player,
  VLC, Kodi or a set-top box can play it. A player is three or four seconds behind.

The page has less delay because it receives the stream over a WebSocket when the browser supports
it. When the browser does not, the page plays the playlist instead. A machine that is not streaming
does not serve either address.

Queue songs from a phone as usual. See [The remotes](remotes.md).

## Limitations of streaming

- **The stream is behind the machine.** When you press pause, the music continues for that long
  before it stops.
- **It contains only the backing track.** The microphones are connected to a hardware mixer and
  never reach the machine, so no voices are in the stream.

## If the picture stops to buffer

An older television may stop to buffer. The fix depends on how you are watching.

- **On the page**, open `/watch/?hls` to play the playlist instead.
- **In a media player**, set `stream.segment_seconds` to `2` in `settings.json`. The stream then
  plays smoothly, but a few seconds further behind.
