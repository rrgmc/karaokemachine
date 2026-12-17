//! Keys to actions.
//!
//! Kept as a pure mapping so the bindings are testable and stated in one place rather than buried in
//! an event loop. The machine is meant to be driven by a numeric remote, so digits and enter carry
//! the weight. **No bare letter is bound here**: a letter is the start of a song search on every
//! platform, which the event loop decides before this table is asked, and every command a letter
//! used to press is on `Ctrl` with a letter instead.

use sdl3::keyboard::Keycode;

/// How far one press or one key moves the position within a song, in seconds.
///
/// Ten seconds is a verse-ish jump: long enough to be worth pressing, short enough that two presses
/// are still a correction rather than a guess. A karaoke song is three minutes, so this is a
/// twentieth of it.
pub const SEEK_STEP_SECS: i32 = 10;

/// How far one press of a volume key moves the music volume, in percent of full.
///
/// The phone's remote shows the volume as a percentage, so a step is a round number there: twenty
/// presses cover the range, and a held key crosses it in about a second at a keyboard's repeat
/// rate.
pub const VOLUME_STEP_PERCENT: u8 = 5;

/// Something the user asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayAction {
    /// A digit was typed on the keypad.
    Digit(char),
    /// Queue whatever number has been typed.
    Submit,
    /// Delete the last digit.
    Backspace,
    /// Clear the keypad.
    Clear,
    /// Start or pause playback.
    TogglePause,
    /// Start or resume playback, and never pause it. A remote's own Play key, where Play and Pause
    /// are two keys: a toggle there would pause the song somebody pressed Play on.
    Play,
    /// Pause playback, and never start it. A remote's own Pause key.
    Pause,
    /// Stop the song and unload it. A remote's Stop key, and nothing on a keyboard.
    Stop,
    /// Leave the current song, and let the machine choose what follows.
    ///
    /// **What follows is the machine's to decide, and a queue is only its most ordinary answer.**
    /// This crate cannot see one, so naming the next song here would be a claim it has no way to
    /// make.
    Skip,
    /// Restart the current song.
    Restart,
    /// Move the position within the current song, in seconds, forwards or back.
    ///
    /// Not a *skip*: `Skip` leaves the song and this stays in it. The distinction matters on the
    /// transport strip, where a key labeled ambiguously would lose somebody the rest of their song
    /// mid-verse. The caller clamps to the song's length — the display knows the delta, and only the
    /// machine knows where the song ends.
    SeekBy(i32),
    /// Raise the key by a semitone.
    TransposeUp,
    /// Lower the key by a semitone.
    TransposeDown,
    /// Reset the key to the written one.
    ///
    /// `Ctrl+0`, the way a browser resets its zoom: `+` and `-` move the key and `Ctrl+0` puts it
    /// back. Not a bare letter, which starts a search, and not a bare `0`,
    /// which is a song number.
    TransposeReset,
    /// Turn the guide melody on or off.
    ToggleMelody,
    /// Raise the music volume by [`VOLUME_STEP_PERCENT`]. A remote's or a keyboard's volume key.
    ///
    /// **The machine's own music volume, the one a phone's remote shows, and not the room's.** The
    /// amplifier the room hears through has no control the machine can reach, and the sound card's
    /// level is installation configuration set once when the room is balanced. On Windows the
    /// operating system moves its own volume on the same press as well, as it does with the launch
    /// keys.
    VolumeUp,
    /// Lower the music volume by [`VOLUME_STEP_PERCENT`].
    VolumeDown,
    /// Turn the music off, or back on at the volume it had. A remote's mute key.
    ToggleMute,
    /// Move to the next wallpaper now.
    NextWallpaper,
    /// Show or hide the connect panel.
    ToggleConnect,
    /// Show or hide the queue.
    ToggleQueue,
    /// Open the Songs search panel with the search field focused: `/`, `Ctrl+F` or `Home`, a
    /// keyboard's Find, or a remote's search key.
    OpenSongs,
    /// Turn demo mode on or off, and ask for a song when it goes on.
    ///
    /// **`Ctrl+D`, a letter, because the function row has nothing left and nothing to pair with.**
    /// Demo mode pairs with none of `F10`, `F11` or `F12`, so a `Ctrl+F<n>` would be an arbitrary
    /// number sitting beside an unrelated key. It was a bare `D` until every bare letter became
    /// the start of a song search.
    ///
    /// **Turning it on asks for a song immediately**, which is the caller's job and the reason this
    /// is one action rather than two. The machine's own clock counts *idleness*, so a
    /// press that only flipped the switch would leave a silent room silent for another whole delay
    /// and read as a key that does nothing.
    ///
    /// No platform gate, as with [`Self::TogglePerformance`]: there is nothing outside the machine
    /// to reach, and a build with no keyboard simply cannot press it.
    ToggleDemo,
    /// Move the on-screen keypad's focus.
    ///
    /// The arrow keys, which on a television are the remote's D-pad: SDL translates
    /// `AKEYCODE_DPAD_UP` and friends into exactly these, and `DPAD_CENTER` into Return. So a TV
    /// remote needs no handling of its own — it arrives here as arrows and [`Self::Submit`].
    Focus(Direction),
    /// Enter or leave fullscreen.
    ///
    /// `F11`, the fullscreen key almost everywhere, and `Alt+Enter`, the other common one. The
    /// second spelling is for macOS, whose window server takes `F11` for *Show Desktop* before an
    /// application is offered it.
    ///
    /// Desktop only in effect: an appliance build has nothing to return to, so it refuses this.
    ToggleFullscreen,
    /// Close what is open, or leave fullscreen. Never quit: `Ctrl+Q` does that.
    Escape,
    /// Show the packages folder in the operating system's file manager.
    ///
    /// The one binding here that reaches outside the machine. It answers *where do I put my songs?*
    /// from in front of the machine rather than from a command line: every other route to that
    /// folder — `--show-paths`, a `POST` — assumes somebody who has
    /// already found it, and the fourth, dragging a package onto the window, assumes they have the
    /// file in hand.
    ///
    /// **Desktop only in effect**, and decided by the caller rather than here: this crate knows
    /// nothing about where packages live, and a mapping that changed shape per platform would be a
    /// worse table than one that always says what the key means. `km-app`'s `FILE_MANAGER` is what
    /// declines it where there is nothing to open a folder in.
    ///
    /// `F10`, because it is the first key past the strip's nine.
    OpenPackagesFolder,
    /// Open the singer's remote in whatever this computer uses for web pages.
    ///
    /// The second binding here that reaches outside the machine, and the same shape as
    /// [`Self::OpenPackagesFolder`]: this crate knows nothing about where the remote is, so the
    /// caller decides both the address and whether there is a browser to send it to.
    ///
    /// It answers the question the connect panel raises and cannot finish. `Ctrl+J` puts the
    /// address and a QR code on the television, which is the right answer for somebody holding a
    /// phone and no answer at all for somebody sitting at the machine — who would have to read a
    /// URL off a screen and type it into a browser on the same box. One key does it.
    ///
    /// **`Ctrl+I`**, the same key on every platform, so the panel names one spelling everywhere. It
    /// was `F11` until fullscreen took that key back, and the panel was a bare `I` beside it until
    /// every bare letter became the start of a song search.
    OpenRemote,
    /// Show or hide what the frame meter has been measuring.
    ///
    /// `F12`, and a diagnostic rather than a product control — it states nothing, changes nothing
    /// and reports only what the machine is already doing, which is what keeps it clear of
    /// `Front end scope`.
    ///
    /// **Drawing is not logging.** `--frame-stats` asks for a line a second in the log and this
    /// asks for a panel on the screen; turning one on must not turn the other on. Somebody
    /// diagnosing a stutter from the sofa wants the numbers where the stutter is, and should not
    /// have to discover afterwards that they have been writing to the journal all evening.
    ///
    /// No platform gate, unlike the two above: there is nothing outside the machine to reach, and a
    /// build with no keyboard simply cannot press it.
    TogglePerformance,
    /// Read the packages folders again, so a file copied in by hand takes effect now.
    ///
    /// **`Ctrl+F10`, beside the key that opens the folder**: `F10` shows you where songs go,
    /// `Ctrl+F10` picks up what you put there. A modifier rather than a key of its own because
    /// there is no bare function key left — the strip owns `F1`…`F9`, `F10` is the folder, `F11`
    /// is fullscreen and `F12` the performance overlay.
    ///
    /// **The pairing is the point, not the digit.** This was written as `Ctrl+F12` against a keymap
    /// where `F12` opened the folder, and moved when that key did; if the function row is
    /// rearranged again it should follow the folder rather than the number.
    ///
    /// Dropping a `.kmpkg` on the window already installs one without a restart. This is for the
    /// file that arrived some other way — copied in with a file manager, pushed to a device, or put
    /// there by a deploy — where the folder is right and only the machine has not looked yet.
    ///
    /// **The work must not run on the display thread.** Installing holds the library's mutex for
    /// seconds per package, and a rescan is that once per package in the folders; the caller hands
    /// it to the same worker a drop goes to.
    RescanPackages,
    /// Close or cancel what is on screen, and never end a song.
    ///
    /// A television remote's BACK button, and a phone's back gesture. Unbound, it leaves the Android
    /// app with **no way out at all** — no window chrome, no Escape, no on-screen key — so where
    /// the window is the whole screen it also leaves the app from an empty idle screen.
    ///
    /// **Which key that is depends on the hardware, not on SDL's table.** SDL maps Android's
    /// `AKEYCODE_BACK` to `AC_BACK`, and a phone's gesture arrives that way — but a real Google TV
    /// remote sends `Escape` instead. Both are mapped here, and `km-app` turns Escape into this action
    /// on an appliance build where there is no fullscreen for Escape to leave.
    ///
    /// Deliberately not a plain quit, and no longer a stop either. Android's TV quality guidelines
    /// require that back exits without a confirmation prompt, which removes the obvious guard
    /// against a stray press. Back is the button pressed most on a remote, and it used to stop the
    /// song on the way out, so a stray press ended somebody's song. Now a song is never a level:
    /// what each press closes is decided by the caller, which is the only place that knows what is
    /// on screen.
    Back,
    /// Bring the transport bar up during a song with Play/Pause highlighted, or put it away again.
    ///
    /// A launch key that means "open the media player", which some remotes carry on a button of
    /// its own: the song's own controls are the media player a karaoke machine has. Nothing while no
    /// song plays, when the bar has no position to show and the D-pad moves on the number pad.
    ShowBar,
    /// Keep the window in front of every other application, or let it fall back into the stack.
    ///
    /// `Ctrl+T`, a letter. A modified function key was the alternative and is the wrong shelf: the
    /// `Ctrl+F<n>` row is where the debugging controls live, and this is a product control an owner
    /// is meant to reach for.
    ///
    /// It exists for the machine that shares a screen with something else. A karaoke machine on a
    /// television owns the whole panel and never needs this; one on a desk beside a browser and a
    /// chat window is behind them the moment somebody clicks, and the words go with it. Fullscreen
    /// is not the same answer, because the point is to keep the other windows *usable*.
    ///
    /// **A window property rather than a drawing one**, so the caller applies it to the window and
    /// this crate never learns whether it took. Where there are no windows there is nothing to
    /// raise, and the caller is the only place that knows.
    ToggleAlwaysOnTop,
    /// Show or hide the mouse pointer, in the mode the window is in. `Ctrl+P`, for pointer:
    /// `Ctrl+C` copies.
    ///
    /// A window shows the pointer and fullscreen hides it until this is pressed there. A window
    /// property like [`Self::ToggleAlwaysOnTop`], so the caller applies it.
    ToggleCursor,
    /// Hold the transport strip on screen, or give it back its timer.
    ///
    /// `Ctrl+F12`, beside the frame meter: `F12` draws the diagnostic panel and `Ctrl+F12` stops
    /// the strip disappearing while somebody works on it. Both are diagnostics, and the modified
    /// function keys are where the diagnostics are.
    ///
    /// **The strip's six seconds are the feature**, and that is what this is for. It sits over the
    /// lyrics, so it goes away — which leaves anybody changing its layout, its labels or its
    /// hit-testing pressing a key every six seconds to look at the thing they are working on, and
    /// measuring a button they can only see for as long as it takes to reach the mouse.
    ///
    /// **Nothing is written down.** A pinned strip that survived a restart would be a bank of
    /// buttons somebody left over the words for a month, and a `settings.json` entry would make it
    /// a setting rather than the diagnostic it is. The same property [`Self::TogglePerformance`]
    /// rests on.
    ToggleStripPin,
    /// Play through a numbered SoundFont slot from now on.
    ///
    /// `Alt+1`…`Alt+9`, and the reason [`Held`] carries Alt. The bare digits are the song-number
    /// keypad, so an unmodified `1` must go on meaning `Digit('1')`; `Ctrl` with a digit is the
    /// key reset, `Ctrl+0`, and a row where `Ctrl+0` reset the key and `Ctrl+1` changed the bank
    /// would be two unrelated jobs on one modifier. It was `Ctrl+1`…`Ctrl+9` until then.
    ///
    /// **The caller reads the digit from the unmodified key.** macOS's Option types a different
    /// character (`Option+1` is `¡`), and SDL hands that character over as the keycode.
    ///
    /// **A debugging control, and not a product one.** Slot 1 is the bank the machine resolved for
    /// itself and the rest come from `debug.soundfonts`; where that is empty the caller does nothing
    /// at all. This crate knows none of that, in keeping with the rest of the table: a mapping says
    /// what a key means, and whether it means anything today is the caller's business.
    SelectSoundFont(u8),
    /// Quit.
    Quit,
}

/// Which way focus moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Up.
    Up,
    /// Down.
    Down,
    /// Left.
    Left,
    /// Right.
    Right,
}

/// One command on the transport strip: what it says, which function key reaches it, and what it
/// does.
///
/// **This is the one place the strip is written down.** [`TRANSPORT_COMMANDS`] feeds three things
/// that would otherwise have to be kept in step by hand — the strip's own layout
/// (`Keypad::playing`), the function-key bindings in [`action_for`], and the hint drawn on each key
/// — and a table that three consumers read cannot disagree with itself about which key does what.
/// A hint that named a key bound to something else is worse than no hint at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransportCommand {
    /// The message id for what is drawn on the key. See [`crate::keypad::Label`].
    pub label_id: &'static str,
    /// The function key that reaches it, as it is written on a keyboard: `"F1"`.
    pub hint: &'static str,
    /// What pressing it means.
    pub action: DisplayAction,
    /// Whether the command exists only for a song that declares a melody channel.
    pub needs_melody: bool,
}

/// The transport strip, left to right, and the function keys that reach it.
///
/// **Fixed per command rather than positional.** `MELODY` is absent from the strip for a song that
/// declares no melody channel, so a key numbered by what happens to be on screen would mean one
/// thing during one song and another during the next — and would mean nothing at all while the
/// strip is timed out, which is most of the time. Numbering the *table* instead costs one dead key
/// (`F9`, where there is no melody) and buys a keyboard whose keys never move.
pub const TRANSPORT_COMMANDS: &[TransportCommand] = &[
    TransportCommand {
        label_id: "transport-pause",
        hint: "F1",
        action: DisplayAction::TogglePause,
        needs_melody: false,
    },
    TransportCommand {
        label_id: "transport-back",
        hint: "F2",
        action: DisplayAction::SeekBy(-SEEK_STEP_SECS),
        needs_melody: false,
    },
    TransportCommand {
        label_id: "transport-forward",
        hint: "F3",
        action: DisplayAction::SeekBy(SEEK_STEP_SECS),
        needs_melody: false,
    },
    TransportCommand {
        label_id: "transport-next",
        hint: "F4",
        action: DisplayAction::Skip,
        needs_melody: false,
    },
    TransportCommand {
        label_id: "transport-again",
        hint: "F5",
        action: DisplayAction::Restart,
        needs_melody: false,
    },
    TransportCommand {
        label_id: "transport-queue",
        hint: "F6",
        action: DisplayAction::ToggleQueue,
        needs_melody: false,
    },
    TransportCommand {
        label_id: "transport-key-down",
        hint: "F7",
        action: DisplayAction::TransposeDown,
        needs_melody: false,
    },
    TransportCommand {
        label_id: "transport-key-up",
        hint: "F8",
        action: DisplayAction::TransposeUp,
        needs_melody: false,
    },
    TransportCommand {
        label_id: "transport-melody",
        hint: "F9",
        action: DisplayAction::ToggleMelody,
        needs_melody: true,
    },
];

/// Looks up the [`TRANSPORT_COMMANDS`] entry for `action`, if one exists.
///
/// Used by both the transport bar and its tooltips so labels and key hints stay bound to the same
/// table that drives the function-key mappings in [`action_for`].
#[must_use]
pub fn transport_command(action: DisplayAction) -> Option<&'static TransportCommand> {
    TRANSPORT_COMMANDS
        .iter()
        .find(|command| command.action == action)
}

/// Which entry of [`TRANSPORT_COMMANDS`] a function key names, if it names one.
///
/// `F1` is the first, and the run stops where the table does — `F10` and beyond are unbound rather
/// than wrapping round, so a key that does nothing goes on doing nothing when the strip grows.
fn transport_command_for(key: Keycode) -> Option<&'static TransportCommand> {
    use Keycode as K;
    let index = match key {
        K::F1 => 0,
        K::F2 => 1,
        K::F3 => 2,
        K::F4 => 3,
        K::F5 => 4,
        K::F6 => 5,
        K::F7 => 6,
        K::F8 => 7,
        K::F9 => 8,
        _ => return None,
    };
    TRANSPORT_COMMANDS.get(index)
}

/// Which modifier keys were held, as far as any binding here cares.
///
/// Two flags rather than SDL's modifier bitflags, because Control and Alt are the only modifiers
/// any binding consults. Shift is spoken for by the layout — `Plus` and `Less` arrive here as
/// themselves — and this table would be a worse place to decide that than the keyboard is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Held {
    /// Either Control key.
    pub ctrl: bool,
    /// Either Alt key, Option on a Mac.
    pub alt: bool,
}

impl Held {
    /// No modifier.
    pub const NONE: Self = Self {
        ctrl: false,
        alt: false,
    };
    /// Control alone.
    pub const CTRL: Self = Self {
        ctrl: true,
        alt: false,
    };
    /// Alt alone.
    pub const ALT: Self = Self {
        ctrl: false,
        alt: true,
    };
}

/// Linux's `KEY_CONFIG`, which a remote sends for HID consumer usage `0x0C0183`, *Consumer Control
/// Configuration*. SDL has no keycode or scancode for it.
pub const EVDEV_KEY_CONFIG: u16 = 171;

/// Maps a key SDL could not name to an action, by the Linux input code it arrived with.
///
/// **For a remote's button SDL has no name for.** Such a press reaches the machine as
/// `Keycode::Unknown` with an unknown scancode, and only SDL's `raw` field still says which button it
/// was. That field is platform-defined, and it is the evdev code only where SDL reads the input
/// devices itself, as on the appliance; the caller decides whether that is so here.
///
/// **`KEY_CONFIG` is the guide melody.** A remote measured key by key carries it beside the number
/// pad's `3`, where a singer finds it without looking, and nothing else on the machine claims what a
/// configuration key means.
#[must_use]
pub fn action_for_evdev(code: u16) -> Option<DisplayAction> {
    match code {
        EVDEV_KEY_CONFIG => Some(DisplayAction::ToggleMelody),
        _ => None,
    }
}

/// Maps a key press to an action, or `None` if the key is not bound.
///
/// **The modifiers are read here rather than in the event loop**, deliberately. `Ctrl+0`, `Alt+1`
/// and `1` are different bindings that share a keycode, so something has to decide which wins;
/// doing it in the caller would leave that order implicit and split across two files, where here
/// it is the order of the arms below.
///
/// **Control and Alt together are unbound.** Windows reports AltGr, which types symbols on most
/// European layouts, as Control and Alt at once; reading that as `Ctrl` would make `AltGr+Q` quit.
pub fn action_for(key: Keycode, held: Held) -> Option<DisplayAction> {
    use Keycode as K;
    if held.ctrl && held.alt {
        return None;
    }
    // Above everything, because these keycodes are the keypad's and would otherwise be claimed by
    // it. Nine slots because there are nine digits worth reaching blind; a tenth bank is a bank
    // somebody has to look up, which is what a settings file is for.
    if held.alt {
        return match key {
            K::_1 | K::Kp1 => Some(DisplayAction::SelectSoundFont(1)),
            K::_2 | K::Kp2 => Some(DisplayAction::SelectSoundFont(2)),
            K::_3 | K::Kp3 => Some(DisplayAction::SelectSoundFont(3)),
            K::_4 | K::Kp4 => Some(DisplayAction::SelectSoundFont(4)),
            K::_5 | K::Kp5 => Some(DisplayAction::SelectSoundFont(5)),
            K::_6 | K::Kp6 => Some(DisplayAction::SelectSoundFont(6)),
            K::_7 | K::Kp7 => Some(DisplayAction::SelectSoundFont(7)),
            K::_8 | K::Kp8 => Some(DisplayAction::SelectSoundFont(8)),
            K::_9 | K::Kp9 => Some(DisplayAction::SelectSoundFont(9)),
            // The other common fullscreen key, and the one macOS lets through: its window server
            // takes `F11` for Show Desktop before an application is offered it.
            K::Return | K::Return2 | K::KpEnter => Some(DisplayAction::ToggleFullscreen),
            // Every other key with Alt held is unbound rather than falling through.
            _ => None,
        };
    }
    if held.ctrl {
        return match key {
            // Like a browser's zoom: `+` and `-` move the key, `Ctrl+0` puts it back.
            K::_0 | K::Kp0 => Some(DisplayAction::TransposeReset),
            // Beside the key that opens the folder: F10 shows you where songs go, Ctrl+F10 picks up
            // what you put there.
            K::F10 => Some(DisplayAction::RescanPackages),
            // Opens the remote here, in a browser. The connect panel names this key.
            K::I => Some(DisplayAction::OpenRemote),
            // Beside the frame meter, and a diagnostic like it: F12 draws what the meter measures,
            // Ctrl+F12 stops the strip vanishing from under whoever is working on it.
            K::F12 => Some(DisplayAction::ToggleStripPin),
            // Control-Q is the conventional quit on this platform and is already this project's own
            // spelling for it — `km-tray` puts `⌘/Ctrl+Q` on its Quit item, so the machine agrees
            // with the two tools that have a menu. It is why the queue's glance is `Ctrl+L`.
            K::Q => Some(DisplayAction::Quit),
            // Desktop search: `Ctrl+F` opens the Songs panel with the search field focused.
            K::F => Some(DisplayAction::OpenSongs),
            // **Every command a letter used to press, on `Ctrl` with the same letter.** A bare
            // letter is the start of a song search on every platform, so a command spelled with
            // one is a command nobody can reach. The letter is kept where `Ctrl` leaves it free:
            // `Q` is quit, `I` opens the remote and `C` copies, so the queue, the connect panel and
            // the pointer take the nearest free letter that says what they are.
            K::N => Some(DisplayAction::Skip),
            K::R => Some(DisplayAction::Restart),
            K::M => Some(DisplayAction::ToggleMelody),
            K::W => Some(DisplayAction::NextWallpaper),
            // `L` for the list of who is up next.
            K::L => Some(DisplayAction::ToggleQueue),
            // `J` for joining from a phone: the panel is the address and the QR code.
            K::J => Some(DisplayAction::ToggleConnect),
            K::T => Some(DisplayAction::ToggleAlwaysOnTop),
            // `P` for the pointer.
            K::P => Some(DisplayAction::ToggleCursor),
            K::D => Some(DisplayAction::ToggleDemo),
            // Every other key with Control held is unbound rather than falling through to its
            // unmodified meaning. `Ctrl+Space` pausing the song would be a binding nobody wrote.
            _ => None,
        };
    }
    Some(match key {
        // The keypad. Both the number row and the numeric keypad, because a remote may send either.
        K::_0 | K::Kp0 => DisplayAction::Digit('0'),
        K::_1 | K::Kp1 => DisplayAction::Digit('1'),
        K::_2 | K::Kp2 => DisplayAction::Digit('2'),
        K::_3 | K::Kp3 => DisplayAction::Digit('3'),
        K::_4 | K::Kp4 => DisplayAction::Digit('4'),
        K::_5 | K::Kp5 => DisplayAction::Digit('5'),
        K::_6 | K::Kp6 => DisplayAction::Digit('6'),
        K::_7 | K::Kp7 => DisplayAction::Digit('7'),
        K::_8 | K::Kp8 => DisplayAction::Digit('8'),
        K::_9 | K::Kp9 => DisplayAction::Digit('9'),
        K::Return | K::Return2 | K::KpEnter => DisplayAction::Submit,
        K::Backspace => DisplayAction::Backspace,
        K::Delete => DisplayAction::Clear,

        // Transport. No letter: a bare letter is the start of a song search, and the letters'
        // old commands are on `Ctrl` above.
        K::Space => DisplayAction::TogglePause,
        // Position within the song. `,` and `.` are what every video player uses for frame-stepping
        // and sit under two fingers; the arrows are already the D-pad and cannot be borrowed.
        K::Comma | K::Less => DisplayAction::SeekBy(-SEEK_STEP_SECS),
        K::Period | K::Greater => DisplayAction::SeekBy(SEEK_STEP_SECS),

        // Tone adjustment. Plus and minus on both the main keyboard and the keypad; equals is
        // included because plus needs shift on most layouts and singers reaching for it will miss.
        K::Plus | K::Equals | K::KpPlus => DisplayAction::TransposeUp,
        K::Minus | K::KpMinus => DisplayAction::TransposeDown,

        // The D-pad on a television remote, and the arrow keys on a keyboard: the same events.
        K::Up => DisplayAction::Focus(Direction::Up),
        K::Down => DisplayAction::Focus(Direction::Down),
        K::Left => DisplayAction::Focus(Direction::Left),
        K::Right => DisplayAction::Focus(Direction::Right),

        // Desktop search: `/` opens the Songs panel with the field empty.
        K::Slash => DisplayAction::OpenSongs,
        // A remote's search key, and a keyboard's Find. Android's `KEYCODE_SEARCH` reaches SDL as
        // `AC_SEARCH`, and that is what many remotes' search or microphone buttons send. Standard
        // usages, like the media keys below, so no remote is named to bind them.
        K::AcSearch | K::Find => DisplayAction::OpenSongs,
        // A keyboard's Home, for the job a remote's Home has: the machine's home is choosing a
        // song. A search field being typed in takes the key first and does nothing with it.
        K::Home => DisplayAction::OpenSongs,

        K::Escape => DisplayAction::Escape,
        // A TV remote's BACK button and a phone's back gesture both arrive here. SDL's Android
        // surface consumes the key and forwards it as `AC_BACK` unconditionally, so this needs no
        // hint and no change to SDL's Java.
        K::AcBack => DisplayAction::Back,
        // A remote's Home: a karaoke machine's home is its song list. Never a deeper Back, which
        // walks out of the machine from the top. Android keeps Home for itself, so this is for a
        // desktop and the Linux appliance.
        K::AcHome => DisplayAction::OpenSongs,
        // The keyboard's Menu key: `Application` from a Windows or Linux keyboard, `Menu` from
        // Android's. A remote's ≡ sends it, and ≡ is the picture on the queue's own button. It gives a
        // remote the queue's glance, which `Q` gives up where a remote's keyboard searches.
        K::Application | K::Menu => DisplayAction::ToggleQueue,
        // A launch key, which means "open the media player" and which a karaoke machine has no
        // other use for. Android probably launches its own music app instead.
        K::MediaSelect => DisplayAction::ShowBar,

        // A remote's media keys, and a keyboard's. Previous restarts rather than going back a song,
        // as in every player: the machine keeps no history of what was sung. On a Samsung
        // television these reach the machine only because it grabs them (`tizen/window.rs`).
        //
        // **Next is unbound.** On a remote it is a button among the ones held in a hand all
        // evening, and one stray press ends the song somebody is singing. Skipping is `Ctrl+N`,
        // `F4`, and the Next on the transport bar, each of which somebody has to mean.
        K::MediaPlayPause => DisplayAction::TogglePause,
        K::MediaPlay => DisplayAction::Play,
        K::MediaPause => DisplayAction::Pause,
        K::MediaStop => DisplayAction::Stop,
        K::MediaPreviousTrack => DisplayAction::Restart,
        // The music volume, never the room's: see `VolumeUp`.
        K::VolumeUp => DisplayAction::VolumeUp,
        K::VolumeDown => DisplayAction::VolumeDown,
        K::Mute => DisplayAction::ToggleMute,
        K::MediaRewind => DisplayAction::SeekBy(-SEEK_STEP_SECS),
        K::MediaFastForward => DisplayAction::SeekBy(SEEK_STEP_SECS),

        // The three that are not the strip. Above the fall-through, and deliberately **not** entries
        // in `TRANSPORT_COMMANDS`: that table is the strip drawn over a playing song, numbered from
        // itself and carrying a `needs_melody` axis, and none of these is a transport control or
        // something to draw there. Keeping them out is what leaves `F1`…`F9` a contiguous run of the
        // table and `transport_command_for` unchanged.
        //
        // **The strip cannot grow to a tenth entry**, which is what these three cost. `F10` is
        // taken, so a tenth `TRANSPORT_COMMANDS` row would be a button on the screen that no key
        // presses — which is why the test below asserts the
        // table's length rather than merely asserting that these three keys are not in it.
        K::F10 => DisplayAction::OpenPackagesFolder,
        // Fullscreen, as on nearly every desktop. `Alt+Enter` above is the spelling macOS lets
        // through.
        K::F11 => DisplayAction::ToggleFullscreen,
        K::F12 => DisplayAction::TogglePerformance,

        // The transport strip, by number. Last, so nothing above can be shadowed by the table, and
        // written as a fall-through rather than as nine arms because the strip is defined once in
        // `TRANSPORT_COMMANDS` and this has to follow it.
        //
        // **These work whether or not the strip is on screen.** It is transient by design, so a
        // binding that only applied while it happened to be visible would be a binding that mostly
        // did nothing.
        _ => return transport_command_for(key).map(|command| command.action),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_map_from_both_the_number_row_and_the_keypad() {
        assert_eq!(
            action_for(Keycode::_7, Held::NONE),
            Some(DisplayAction::Digit('7'))
        );
        assert_eq!(
            action_for(Keycode::Kp7, Held::NONE),
            Some(DisplayAction::Digit('7'))
        );
        assert_eq!(
            action_for(Keycode::_0, Held::NONE),
            Some(DisplayAction::Digit('0'))
        );
        assert_eq!(
            action_for(Keycode::Kp0, Held::NONE),
            Some(DisplayAction::Digit('0'))
        );
    }

    #[test]
    fn every_digit_is_bound() {
        let rows = [
            Keycode::_0,
            Keycode::_1,
            Keycode::_2,
            Keycode::_3,
            Keycode::_4,
            Keycode::_5,
            Keycode::_6,
            Keycode::_7,
            Keycode::_8,
            Keycode::_9,
        ];
        for (expected, key) in rows.into_iter().enumerate() {
            let digit = char::from_digit(expected as u32, 10).expect("digit");
            assert_eq!(
                action_for(key, Held::NONE),
                Some(DisplayAction::Digit(digit)),
                "digit {digit} should be bound"
            );
        }
    }

    #[test]
    fn enter_submits_from_either_enter_key() {
        assert_eq!(
            action_for(Keycode::Return, Held::NONE),
            Some(DisplayAction::Submit)
        );
        assert_eq!(
            action_for(Keycode::KpEnter, Held::NONE),
            Some(DisplayAction::Submit)
        );
    }

    #[test]
    fn transpose_up_works_without_holding_shift() {
        // Plus requires shift on most layouts, so equals has to work too or the key control is
        // effectively unreachable for whoever is singing.
        assert_eq!(
            action_for(Keycode::Equals, Held::NONE),
            Some(DisplayAction::TransposeUp)
        );
        assert_eq!(
            action_for(Keycode::Plus, Held::NONE),
            Some(DisplayAction::TransposeUp)
        );
        assert_eq!(
            action_for(Keycode::KpPlus, Held::NONE),
            Some(DisplayAction::TransposeUp)
        );
    }

    #[test]
    fn media_keys_drive_the_transport_and_play_never_pauses() {
        let cases = [
            (Keycode::MediaPlayPause, DisplayAction::TogglePause),
            (Keycode::MediaPlay, DisplayAction::Play),
            (Keycode::MediaPause, DisplayAction::Pause),
            (Keycode::MediaStop, DisplayAction::Stop),
            (Keycode::MediaPreviousTrack, DisplayAction::Restart),
            (Keycode::VolumeUp, DisplayAction::VolumeUp),
            (Keycode::VolumeDown, DisplayAction::VolumeDown),
            (Keycode::Mute, DisplayAction::ToggleMute),
            (Keycode::MediaRewind, DisplayAction::SeekBy(-SEEK_STEP_SECS)),
            (
                Keycode::MediaFastForward,
                DisplayAction::SeekBy(SEEK_STEP_SECS),
            ),
        ];
        for (key, action) in cases {
            assert_eq!(action_for(key, Held::NONE), Some(action), "{key:?}");
        }
        // A stray press on a button held all evening must not end somebody's song.
        assert_eq!(action_for(Keycode::MediaNextTrack, Held::NONE), None);
    }

    #[test]
    fn a_remotes_search_key_and_a_keyboards_find_open_the_songs_panel() {
        for key in [
            Keycode::AcSearch,
            Keycode::Find,
            Keycode::Slash,
            Keycode::Home,
        ] {
            assert_eq!(
                action_for(key, Held::NONE),
                Some(DisplayAction::OpenSongs),
                "{key:?}"
            );
        }
    }

    #[test]
    fn a_remotes_home_searches_its_menu_key_shows_the_queue_and_its_media_key_the_bar() {
        assert_eq!(
            action_for(Keycode::AcHome, Held::NONE),
            Some(DisplayAction::OpenSongs)
        );
        assert_eq!(
            action_for(Keycode::MediaSelect, Held::NONE),
            Some(DisplayAction::ShowBar)
        );
        for menu in [Keycode::Application, Keycode::Menu] {
            assert_eq!(
                action_for(menu, Held::NONE),
                Some(DisplayAction::ToggleQueue)
            );
        }
    }

    #[test]
    fn the_letters_commands_are_on_ctrl() {
        assert_eq!(
            action_for(Keycode::Space, Held::NONE),
            Some(DisplayAction::TogglePause)
        );
        let cases = [
            (Keycode::N, DisplayAction::Skip),
            (Keycode::R, DisplayAction::Restart),
            (Keycode::M, DisplayAction::ToggleMelody),
            (Keycode::W, DisplayAction::NextWallpaper),
            (Keycode::J, DisplayAction::ToggleConnect),
            (Keycode::L, DisplayAction::ToggleQueue),
            (Keycode::T, DisplayAction::ToggleAlwaysOnTop),
            (Keycode::P, DisplayAction::ToggleCursor),
            (Keycode::D, DisplayAction::ToggleDemo),
            (Keycode::I, DisplayAction::OpenRemote),
            (Keycode::F, DisplayAction::OpenSongs),
            (Keycode::Q, DisplayAction::Quit),
        ];
        for (key, action) in cases {
            assert_eq!(action_for(key, Held::CTRL), Some(action), "Ctrl+{key:?}");
        }
        assert_eq!(
            action_for(Keycode::Escape, Held::NONE),
            Some(DisplayAction::Escape)
        );
    }

    /// No bare letter presses anything: a letter is the start of a song search, which the event
    /// loop decides before this table is asked. A letter bound here would be a command reached
    /// only where search is off, and a trap everywhere it is not.
    #[test]
    fn a_remotes_config_key_is_the_melody_and_other_unnamed_keys_are_nothing() {
        assert_eq!(
            action_for_evdev(EVDEV_KEY_CONFIG),
            Some(DisplayAction::ToggleMelody)
        );
        assert_eq!(action_for_evdev(0), None);
        // `KEY_NEXTSONG`: SDL names it, so it never comes this way, and must not become a skip here.
        assert_eq!(action_for_evdev(163), None);
    }

    #[test]
    fn no_bare_letter_is_bound() {
        for letter in 'a'..='z' {
            let key = Keycode::from_name(&letter.to_string()).expect("a letter keycode");
            assert_eq!(action_for(key, Held::NONE), None, "{letter}");
        }
    }

    #[test]
    fn the_back_button_is_bound_and_is_not_the_same_as_escape() {
        // The regression this guards is a serious one: while `AC_BACK` was unbound, the Android
        // build could not be exited at all — there is no window chrome there, Escape never arrives,
        // and no on-screen key quits.
        assert_eq!(
            action_for(Keycode::AcBack, Held::NONE),
            Some(DisplayAction::Back)
        );
        // Distinct on purpose. Escape closes things and leaves fullscreen, a desktop notion, and
        // never quits; Back goes up a level and only leaves from the top.
        assert_ne!(
            action_for(Keycode::AcBack, Held::NONE),
            action_for(Keycode::Escape, Held::NONE)
        );
    }

    #[test]
    fn unbound_keys_are_ignored_rather_than_doing_something_surprising() {
        // A function key past the end of the table, and asserting it stays unbound is what holds
        // `transport_command_for` to stopping rather than wrapping round.
        //
        // `F13` is the only witness left: `F10` goes to the packages folder, `F11` to fullscreen
        // and `F12` to the frame meter, and the run of function keys a keyboard actually has ends
        // here — so there is no fourth binding coming and no second witness to be had.
        assert_eq!(action_for(Keycode::F13, Held::NONE), None);
        assert_eq!(action_for(Keycode::Tab, Held::NONE), None);
        assert_eq!(action_for(Keycode::LShift, Held::NONE), None);
        // `F` and `K` were fullscreen and the key reset; each moved to a key a remote can reach or
        // a desktop expects, and the letters do nothing rather than something left over.
        assert_eq!(action_for(Keycode::F, Held::NONE), None);
        assert_eq!(action_for(Keycode::K, Held::NONE), None);
    }

    #[test]
    fn alt_and_a_digit_selects_a_soundfont_slot() {
        for slot in 1..=9u8 {
            let digit = char::from(b'0' + slot);
            let row = Keycode::from_name(&digit.to_string()).expect("a digit keycode");
            assert_eq!(
                action_for(row, Held::ALT),
                Some(DisplayAction::SelectSoundFont(slot)),
                "Alt+{digit} should select slot {slot}"
            );
            // And Control with the same digit does not, so `Ctrl` with a digit means only the key
            // reset on `Ctrl+0`.
            assert_eq!(action_for(row, Held::CTRL), None, "Ctrl+{digit}");
        }
        // Nine banks, not ten.
        assert_eq!(action_for(Keycode::_0, Held::ALT), None);
    }

    /// `Ctrl+0` puts the song back in its own key, the way a browser resets its zoom, and the bare
    /// `0` stays a song number.
    #[test]
    fn ctrl_0_resets_the_key_beside_plus_and_minus() {
        for zero in [Keycode::_0, Keycode::Kp0] {
            assert_eq!(
                action_for(zero, Held::CTRL),
                Some(DisplayAction::TransposeReset)
            );
            assert_eq!(
                action_for(zero, Held::NONE),
                Some(DisplayAction::Digit('0'))
            );
        }
        assert_eq!(
            action_for(Keycode::Minus, Held::NONE),
            Some(DisplayAction::TransposeDown)
        );
        assert_eq!(
            action_for(Keycode::Plus, Held::NONE),
            Some(DisplayAction::TransposeUp)
        );
    }

    /// `F11` is fullscreen, and `Alt+Enter` is the spelling macOS lets through.
    ///
    /// Asserted together so the two spellings cannot drift apart, and with the bare `Enter` beside
    /// them: `Alt` must not take the keypad's Submit away.
    #[test]
    fn f11_and_alt_enter_are_fullscreen() {
        assert_eq!(
            action_for(Keycode::F11, Held::NONE),
            Some(DisplayAction::ToggleFullscreen)
        );
        for enter in [Keycode::Return, Keycode::KpEnter] {
            assert_eq!(
                action_for(enter, Held::ALT),
                Some(DisplayAction::ToggleFullscreen)
            );
            assert_eq!(action_for(enter, Held::NONE), Some(DisplayAction::Submit));
        }
        assert_eq!(action_for(Keycode::F11, Held::CTRL), None);
    }

    /// Control and Alt together are unbound, because Windows reports AltGr that way.
    ///
    /// AltGr types `/`, `@` and `€` on most European layouts. Read as Control, `AltGr+Q` would quit
    /// the machine and `AltGr+0` reset the key.
    #[test]
    fn altgr_presses_nothing() {
        let altgr = Held {
            ctrl: true,
            alt: true,
        };
        for key in [Keycode::Q, Keycode::F, Keycode::I, Keycode::_0, Keycode::_1] {
            assert_eq!(action_for(key, altgr), None, "{key:?}");
        }
    }

    #[test]
    fn alt_does_not_borrow_the_meaning_of_an_unmodified_key() {
        assert_eq!(action_for(Keycode::Space, Held::ALT), None);
        assert_eq!(action_for(Keycode::N, Held::ALT), None);
        assert_eq!(action_for(Keycode::Q, Held::ALT), None);
        assert_eq!(action_for(Keycode::F4, Held::ALT), None);
    }

    #[test]
    fn a_bare_digit_is_still_a_song_number() {
        // The regression this whole modifier argument exists to prevent. `Alt+1` and `1` share a
        // keycode, and a switcher that claimed the keypad would take the machine's primary input
        // away — on a build where `debug.soundfonts` is empty and the switcher does nothing at all.
        assert_eq!(
            action_for(Keycode::_1, Held::NONE),
            Some(DisplayAction::Digit('1'))
        );
        assert_eq!(
            action_for(Keycode::Kp1, Held::NONE),
            Some(DisplayAction::Digit('1'))
        );
    }

    #[test]
    fn ctrl_does_not_borrow_the_meaning_of_an_unmodified_key() {
        // Holding Control must not pause the song or step the strip. Every key without a Control
        // binding of its own is unbound while it is held, rather than falling through.
        assert_eq!(action_for(Keycode::Space, Held::CTRL), None);
        assert_eq!(action_for(Keycode::F1, Held::CTRL), None);
        assert_eq!(action_for(Keycode::F4, Held::CTRL), None);
        assert_eq!(action_for(Keycode::Return, Held::CTRL), None);
        // `Ctrl+C` copies in the search field, so the pointer is `Ctrl+P` and this is nothing.
        assert_eq!(action_for(Keycode::C, Held::CTRL), None);
        assert_eq!(
            action_for(Keycode::Slash, Held::NONE),
            Some(DisplayAction::OpenSongs)
        );
    }

    #[test]
    fn the_three_keys_past_the_strip_are_bound_and_are_not_transport_commands() {
        assert_eq!(
            action_for(Keycode::F10, Held::NONE),
            Some(DisplayAction::OpenPackagesFolder)
        );
        assert_eq!(
            action_for(Keycode::F11, Held::NONE),
            Some(DisplayAction::ToggleFullscreen)
        );
        assert_eq!(
            action_for(Keycode::F12, Held::NONE),
            Some(DisplayAction::TogglePerformance)
        );
        // The half that is easy to lose, and it stopped being hypothetical when `F10` was taken.
        // All three are bound above the fall-through, so a tenth entry in `TRANSPORT_COMMANDS`
        // could not silently claim one — but it would also never be *reached*, so the strip would
        // draw a `F10` button that no key presses. The table must not be the thing that decides
        // what these three mean, and it can no longer grow at all.
        for key in [Keycode::F10, Keycode::F11, Keycode::F12] {
            assert!(
                transport_command_for(key).is_none(),
                "the strip's table has grown into {key:?}, which is bound to something else"
            );
        }
        assert!(
            TRANSPORT_COMMANDS.len() <= 9,
            "the strip owns F1..=F9 and F10 is the packages folder, so a tenth command would be a              button on screen that no key can press"
        );
    }

    /// `Ctrl+F10` reads the folders again, and the bare key still opens them.
    ///
    /// The pairing is the binding's whole justification — `F10` shows you where songs go,
    /// `Ctrl+F10` picks up what you put there — so both halves are asserted **together**, on the
    /// same key. That is what makes this test the thing that notices if the function row moves
    /// again: it was written for `F12`, when `F12` was the folder, and it moved with it.
    #[test]
    fn ctrl_f10_reads_the_folders_beside_the_key_that_opens_them() {
        assert_eq!(
            action_for(Keycode::F10, Held::CTRL),
            Some(DisplayAction::RescanPackages)
        );
        assert_eq!(
            action_for(Keycode::F10, Held::NONE),
            Some(DisplayAction::OpenPackagesFolder),
            "the modifier must not take the bare key's meaning with it"
        );
    }

    /// `Ctrl+I` opens the remote here, which is the key the connect panel names, and `Ctrl+J` shows
    /// the panel. Two keys, so the panel never names the key that put it on screen.
    #[test]
    fn ctrl_i_opens_the_remote_and_ctrl_j_shows_its_address() {
        assert_eq!(
            action_for(Keycode::I, Held::CTRL),
            Some(DisplayAction::OpenRemote)
        );
        assert_eq!(
            action_for(Keycode::J, Held::CTRL),
            Some(DisplayAction::ToggleConnect)
        );
    }

    /// `Ctrl+F12` pins the strip beside the key that draws the frame meter.
    ///
    /// The same pairing test as `Ctrl+F10`'s, on the same terms: both halves on one key, so the
    /// modifier cannot quietly take the bare key's meaning and so the pairing is what moves if the
    /// function row is rearranged again.
    #[test]
    fn ctrl_f12_pins_the_strip_beside_the_meter_it_sits_under() {
        assert_eq!(
            action_for(Keycode::F12, Held::CTRL),
            Some(DisplayAction::ToggleStripPin)
        );
        assert_eq!(
            action_for(Keycode::F12, Held::NONE),
            Some(DisplayAction::TogglePerformance),
            "the modifier must not take the bare key's meaning with it"
        );
    }

    /// The window keys stay distinct.
    ///
    /// `F11`, `Ctrl+T` and `Ctrl+P` answer different questions about the same window, and a table
    /// that ever answered two with one action would be a machine where asking for one gave you the
    /// other.
    #[test]
    fn the_window_keys_mean_different_things() {
        assert_eq!(
            action_for(Keycode::F11, Held::NONE),
            Some(DisplayAction::ToggleFullscreen)
        );
        assert_eq!(
            action_for(Keycode::T, Held::CTRL),
            Some(DisplayAction::ToggleAlwaysOnTop)
        );
        assert_eq!(
            action_for(Keycode::P, Held::CTRL),
            Some(DisplayAction::ToggleCursor)
        );
    }

    /// Quit and the queue's glance never share a key: somebody glancing at what is next must not
    /// end the evening instead.
    #[test]
    fn quit_and_the_queue_are_two_keys() {
        assert_eq!(
            action_for(Keycode::Q, Held::CTRL),
            Some(DisplayAction::Quit)
        );
        assert_eq!(
            action_for(Keycode::L, Held::CTRL),
            Some(DisplayAction::ToggleQueue)
        );
    }

    #[test]
    fn no_letter_key_is_bound_to_two_different_actions() {
        // Guards against a binding being added twice with different meanings, where the first match
        // silently wins and the second looks broken.
        let mut actions: Vec<DisplayAction> = ('a'..='z')
            .filter_map(|letter| Keycode::from_name(&letter.to_string()))
            .filter_map(|key| action_for(key, Held::CTRL))
            .collect();
        let before = actions.len();
        actions.sort_by_key(|action| format!("{action:?}"));
        actions.dedup();
        assert_eq!(before, actions.len(), "two keys map to the same action");
    }

    #[test]
    fn every_transport_command_has_the_function_key_it_advertises() {
        // The whole point of one table: the hint drawn on a key and the key that presses it cannot
        // disagree, because a wrong hint teaches somebody a binding that does something else.
        for (index, command) in TRANSPORT_COMMANDS.iter().enumerate() {
            let expected = format!("F{}", index + 1);
            assert_eq!(
                command.hint, expected,
                "{} advertises {} but is number {index} on the strip",
                command.label_id, command.hint
            );
        }
    }

    #[test]
    fn the_function_keys_reach_the_strip_in_order() {
        let keys = [
            Keycode::F1,
            Keycode::F2,
            Keycode::F3,
            Keycode::F4,
            Keycode::F5,
            Keycode::F6,
            Keycode::F7,
            Keycode::F8,
            Keycode::F9,
        ];
        assert_eq!(
            keys.len(),
            TRANSPORT_COMMANDS.len(),
            "a command was added to the strip without a function key to reach it"
        );
        for (key, command) in keys.into_iter().zip(TRANSPORT_COMMANDS) {
            assert_eq!(
                action_for(key, Held::NONE),
                Some(command.action),
                "{} should be reached by {}",
                command.label_id,
                command.hint
            );
        }
    }

    #[test]
    fn a_function_key_means_the_same_thing_as_the_letter_that_shares_its_action() {
        // Two ways to the same place, deliberately: the letters are for whoever learned them, the
        // function keys for whoever is reading the strip. Neither may drift from the other.
        assert_eq!(
            action_for(Keycode::F1, Held::NONE),
            action_for(Keycode::Space, Held::NONE)
        );
        assert_eq!(
            action_for(Keycode::F4, Held::NONE),
            action_for(Keycode::N, Held::CTRL)
        );
        assert_eq!(
            action_for(Keycode::F5, Held::NONE),
            action_for(Keycode::R, Held::CTRL)
        );
        assert_eq!(
            action_for(Keycode::F6, Held::NONE),
            action_for(Keycode::L, Held::CTRL)
        );
        assert_eq!(
            action_for(Keycode::F8, Held::NONE),
            action_for(Keycode::Plus, Held::NONE)
        );
        assert_eq!(
            action_for(Keycode::F9, Held::NONE),
            action_for(Keycode::M, Held::CTRL)
        );
    }

    #[test]
    fn only_the_last_command_needs_a_melody_channel() {
        // `MELODY` is appended, so it is the only command that can be absent — which is what makes a
        // fixed numbering possible at all. A second conditional command in the middle would
        // renumber everything after it, and this is what would say so.
        let conditional: Vec<&str> = TRANSPORT_COMMANDS
            .iter()
            .filter(|command| command.needs_melody)
            .map(|command| command.label_id)
            .collect();
        assert_eq!(conditional, ["transport-melody"]);
        assert!(
            TRANSPORT_COMMANDS
                .last()
                .is_some_and(|command| command.needs_melody)
        );
    }

    #[test]
    fn every_label_and_hint_is_drawable_in_every_language() {
        // **`is_ascii()` on the label would mean nothing**: a label is a message id, and an id is
        // ASCII by construction, while the word actually drawn is whatever a translator wrote. So
        // this checks what reaches the screen, in every locale.
        //
        // A hint is a function key's name and is not translated; it stays ASCII by inspection.
        for command in TRANSPORT_COMMANDS {
            assert!(command.hint.is_ascii(), "hint {}", command.hint);
            for locale in sm_locale::Locale::ALL {
                let catalog = crate::words::messages(*locale);
                let label = catalog.msg(command.label_id);
                assert!(
                    catalog.keys().contains(command.label_id),
                    "{locale} has no message called `{}`",
                    command.label_id
                );
                for character in label.chars() {
                    assert!(
                        crate::words::is_drawable(character),
                        "{locale} `{}` = {label:?}: {character:?} has no picture in the bundled font",
                        command.label_id
                    );
                }
            }
        }
    }
}
