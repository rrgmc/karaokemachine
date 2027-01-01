# KaraokeMachine on the App Store

What the owner needs to create the app in App Store Connect: the texts and pictures of its page, and
suggested answers for its forms. The app entry was created on January 1, 2027 with these texts and
pictures, so a change here also has to be made there. How to build the app is in
[the README of the iOS machine](../README.md).

## Texts

They are in [`listing/`](listing), one folder per language, each text in a file of its own.

| Field | File | Limit |
|---|---|---|
| Name | `name.txt` | 30 characters |
| Subtitle | `subtitle.txt` | 30 characters |
| Promotional text | `promotional-text.txt` | 170 characters |
| Description | `description.txt` | 4,000 characters |
| Keywords | `keywords.txt` | 100 bytes, so an accented letter counts as two |
| Notes for the reviewer | `listing/review-notes.txt`, in English only | 4,000 bytes |

To check the lengths after a change, from this folder:

```sh
python3 - <<'PY'
import pathlib
limits = {"name": 30, "subtitle": 30, "promotional-text": 170, "description": 4000,
          "keywords": 100, "review-notes": 4000}
in_bytes = {"keywords", "review-notes"}
for path in sorted(pathlib.Path("listing").rglob("*.txt")):
    text = path.read_text(encoding="utf-8").strip()
    length = len(text.encode()) if path.stem in in_bytes else len(text)
    print(path, length, "OK" if length <= limits[path.stem] else "TOO LONG")
PY
```

Rules the texts follow, from Apple's
[review guidelines](https://developer.apple.com/app-store/review/guidelines/):

- The description says that the app starts without songs, and how to get some.
- They name no other mobile platform and no price.
- The name is longer than the app's own, because another app in the store already uses "KaraokeMachine".
- The notes for the reviewer say how to install the sample songs, because the app starts empty.

## Pictures

| Device | Size | Folder |
|---|---|---|
| iPhone, 6.9 inches | 2736 × 1260 | `screenshots/<language>/iphone/` |
| iPad, 13 inches | 2752 × 2064 | `screenshots/<language>/ipad/` |

The iPhone has no picture of the song list, because its narrow columns cut most titles off.

They show the real app in the simulators iPhone Air and iPad Pro 13-inch (M5), with the sample songs
and invented singers. The address on the start screen is invented too: a local build put it in place
of the real one, in `to_display` of `crates/machine/karaokemachine/src/connect.rs`, and the change was
not committed. To take them again:

- Turn off the debug label, and choose the language, in the machine's settings.
- `simctl` saves the iPad's pictures in portrait. Turn them by 90 degrees.
- Save them as JPEG, or remove the transparency channel of a PNG. Apple refuses transparency.

## App information

| Field | Value |
|---|---|
| Bundle ID | `com.rrgmc.karaokemachine` |
| Main language | English (U.S.) |
| Category | Music, and Entertainment as the second one |
| Price | Free |
| Countries | All except France and mainland China. France asks for a declaration about encryption, and mainland China for more declarations |
| Website | <https://rrgmc.github.io/karaokemachine/> |
| Support | <https://github.com/rrgmc/karaokemachine/issues> |
| Privacy policy | <https://rrgmc.github.io/karaokemachine/docs/privacy.html>, and [in Portuguese](https://rrgmc.github.io/karaokemachine/docs/privacy-pt-BR.html) |

## Suggested answers

The owner gives these answers to Apple, and has to agree with each one.

| Form | Suggestion | Reason |
|---|---|---|
| App privacy | No data collected. | The developer receives nothing. Singers' names and requests stay on the device and the local network. |
| Age rating | No to every question. | The app has no such content of its own, no contact between people and no browser of its own. |
| Content rights | The owner decides. "Yes, and I have the rights" is the careful answer. | The app contains a sound bank, photographs and carols by others, under licenses that allow it or in the public domain. It also plays the songs that people add. |
| Encryption | Standard algorithms other than Apple's, and not available in France. | The downloads, the zip files and ffmpeg each bring their own. |
| Sign-in for the reviewer | Not needed. | There are no accounts. |
