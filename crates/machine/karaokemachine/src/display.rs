//! The window, and the loop that drives it.
//!
//! Deferred out of M4 so the drawing could be built and reviewed headlessly first. What is here is
//! only the parts that genuinely need a screen: creating the window, turning decoded images into
//! textures, pumping SDL events, and calling [`km_display::draw::draw_live`] for each frame that
//! [`crate::pacing`] says to draw. Every decision about *what* to show was settled in `km-display`
//! and is unit-tested there.
//!
//! Three rules the loop obeys:
//!
//! * **No blocking work on this thread.** Images are decoded and downscaled by the loader thread;
//!   this thread only uploads. A 4K JPEG must never be opened here.
//! * **No locks held across a draw.** Machine state is copied into a snapshot at the top of the
//!   frame, so a slow HTTP request cannot stutter the display.
//! * **SDL stays on the thread that created it.** This runs on the main thread, which macOS
//!   requires, so everything else in the process is a worker.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use km_api::ApiState;
use km_catalog::search::SearchQuery;
use km_display::draw::{Background, Frame, Screen, SongInfo, draw_live};
use km_display::lyrics::LyricView;
use km_display::numbers::{NumberAction, NumberEntry};
use km_display::text::Fonts;
use km_display::theme::Theme;
use km_display::wallpaper::{Fit, Loader, Playlist, Schedule, Shuffle, WallpaperConfig};
use km_display::{
    DisplayAction, Held, action_for, action_for_evdev, pixel_density, window_to_pixels,
};
use km_queue::Transport;
use sdl3::event::Event as SdlEvent;
use sdl3::keyboard::Mod;
use sdl3::mouse::MouseUtil;
use sdl3::pixels::PixelFormat;
use sdl3::rect::Rect;
use sdl3::render::{Canvas, ScaleMode, Texture, TextureCreator};
use sdl3::video::{FullscreenType, Window, WindowFlags, WindowPos};

use km_songcode::SongCode;

use crate::dropped::{DropInstaller, DropStatus};
use crate::machine::{CatalogCounts, Keyed, Machine, SongPreviewLookup};
use crate::settings::WindowRect;
use km_api::machine::{Controller as _, NowPlaying, SettingsPatch, TransportCommand};

/// Which build this is, as the idle screen's corner says it.
///
/// **Resolved here rather than in `km-display`.** One version number covers the whole repository, so
/// that crate reading its own `CARGO_PKG_VERSION` would print the same six characters — and it would
/// be the wrong crate to ask, the way it is the wrong crate to know what a SoundFont bank or a demo
/// is. What the screen states is a fact about this program.
///
/// **The `v` is part of the string and not a label beside it.** There is no room in that corner for
/// a word, and a bare `1.8.0` under a wallpaper is a number with nothing saying what it counts. It
/// is not a catalog string either: a product name and a number are the same in every language, which
/// `Every program says which build it is` in docs/decisions/interface.md already settles for the
/// three programs that print it in their chrome.
pub(crate) const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

/// How long the connect panel shows itself after startup without being asked.
///
/// The address is useless if nobody sees it, and somebody switching the machine on is exactly who
/// needs it. Eight seconds is long enough to read a URL and point a phone at a QR code.
const CONNECT_GREETING: Duration = Duration::from_secs(8);

/// What the playing screen says while the machine is singing to itself.
///
/// **Two things, and the second is the one that has to be there.** Saying `DEMO` alone explains why
/// music is playing with an empty queue, a state otherwise indistinguishable from something stuck. But it leaves somebody waiting for a song to end so they
/// can have their turn, and a demo song has no queue entry to run out: the next one starts
/// immediately. Queueing is the way through, and nothing else on the screen says so.
///
/// **`QUEUE` and not `SKIP`.** A queue during a demo takes the deck by itself, so naming the skip
/// asks for a press the machine does not need. In capitals because it names an act somebody performs
/// on a keypad or a phone rather than describing one.
///
/// **Short because the television is the narrow screen, which is not the obvious way round.** The
/// row fits 29 characters at the bound `km-display`'s `the_whole_instruction_fits_on_every_screen`
/// measures, so the longer sentence — the one that says the song starts straight away — lives on
/// the remote, where there is room for it and where the queueing actually happens. This is the half
/// that cannot be worked out from anywhere else.
pub(crate) const DEMO_LABEL: &str = "DEMO · QUEUE to sing next";

/// Frame budget for a display that will not pace the loop itself.
///
/// **Vsync is requested now — see [`request_vsync`] — so on any ordinary display this is inert**, and
/// that is the point of it. `present()` blocks until the next refresh, which is a better clock than
/// any constant here could be: it is the display's own rate rather than a guess at it, and it follows
/// a screen that is 50, 60 or 120 Hz without being told.
///
/// This remains for the case the doc has always claimed and never had: a driver that refuses vsync, a
/// software renderer, a headless compositor. Then nothing else limits the loop, and 8 ms keeps it
/// from spinning at four thousand frames a second heating the room.
///
/// **The history is worth one line, because the comment here was wrong for years.** It said vsync was
/// requested when nothing called `SDL_SetRenderVSync`, which was nearly true at idle — a frame costs
/// about 15 ms on the appliance, so the loop settled near 65 fps by itself — and quite false under a
/// video song, where the draw drops to about 5.5 ms and this floor ran the loop at **118 fps into a
/// 60 Hz screen**, the compositor discarding half of it for about a third of a Cortex-A55.
#[cfg(not(feature = "tizen"))]
const MIN_FRAME: Duration = Duration::from_millis(8);

/// The room the window's safe area leaves in a `width` by `height` backbuffer.
///
/// What SDL reports is a phone's notch, island and home indicator; on a computer and a television it
/// is the whole window, and so is a failure to say. See `km_display::Room`.
fn safe_room(canvas: &Canvas<Window>, width: u32, height: u32) -> km_display::Room {
    let window = canvas.window();
    match window.safe_area() {
        Ok(safe) => km_display::Room::from_safe_area(
            (safe.x(), safe.y(), safe.width(), safe.height()),
            window.size(),
            (width, height),
        ),
        Err(_) => km_display::Room::whole(width, height),
    }
}

/// Asks the renderer to present on the display's refresh, and reports whether it agreed.
///
/// **`sdl3` 0.23 wraps no vsync setting for a renderer**, which is why this is FFI rather than a
/// method call. `SwapInterval` in that crate is `SDL_GL_SetSwapInterval` and governs a GL context
/// this code does not own; SDL3 dropped SDL2's `SDL_RENDERER_PRESENTVSYNC` creation flag, and the
/// replacement is either this call or renderer-creation properties the crate does not expose either.
///
/// **`1` rather than `SDL_RENDERER_VSYNC_ADAPTIVE`.** Adaptive vsync tears instead of waiting when a
/// frame runs late, and on a television showing words over a picture a torn frame is worse than a
/// repeated one — the singer is reading. It is also the less widely supported value, and this asks
/// for the one every driver understands.
///
/// **A refusal is not an error.** SDL's own contract is that not every value works on every driver,
/// so this reports what happened and lets [`MIN_FRAME`] do the pacing, which is the fallback that
/// constant exists for. Returning the answer rather than logging it here keeps it on the same line as
/// the backend name, where somebody debugging will read both at once.
#[expect(
    unsafe_code,
    reason = "one FFI call to SDL to set renderer vsync; sdl3-rs wraps only the GL swap interval"
)]
pub(crate) fn request_vsync(canvas: &Canvas<Window>) -> bool {
    // SAFETY: `canvas.raw()` is the live `SDL_Renderer` this canvas owns, valid for as long as the
    // canvas is; the call takes it and an int by value, returns a plain bool, and borrows nothing.
    let granted = unsafe { sdl3::sys::render::SDL_SetRenderVSync(canvas.raw(), 1) };
    if !granted {
        // At `warn` because it silently costs a third of a core on the appliance and the machine will
        // look fine — the sort of fault nobody finds without being told.
        tracing::warn!(
            error = %sdl3::get_error(),
            "the renderer would not take vsync; falling back to the frame budget"
        );
    }
    granted
}

/// Whether the loop skips the frames that would draw what is already on the screen.
///
/// **Not on the television**, whose frames are Ecore's to pace (see `tizen::window`): that loop
/// waits on Ecore rather than on SDL, so an SDL wait there would stall the host's UI thread.
const PACED: bool = !cfg!(feature = "tizen");

/// How often a quiet loop polls for input where SDL cannot wait for it.
///
/// About a frame, which is how often the loop polled when it drew every frame.
const POLL_EVERY: Duration = Duration::from_millis(16);

/// What another thread pushes to end a quiet loop's wait. It carries nothing: the loop looks at the
/// machine itself, as on every other frame.
struct Wake;

/// Ends a quiet loop's wait whenever the machine publishes a change to its remotes.
///
/// **This is how a song queued from a phone reaches a screen that is not drawing.** Whatever the
/// machine tells the remotes — the queue, a song starting or ending, the settings, the wallpaper — is
/// also a change on this screen, and without this the loop would see it only at its next look.
///
/// A thread rather than a poll, because a broadcast receiver blocks and an SDL wait cannot also wait
/// on it. At most one [`Wake`] is ever queued: the flag stays up until the loop takes it, so a burst
/// of changes is one wake rather than a queue of them.
struct Waker {
    /// Whether a [`Wake`] is in the queue that the loop has not taken.
    queued: Arc<AtomicBool>,
    /// Cleared when the loop ends, so the thread leaves at the next change rather than waking a
    /// display that has gone.
    open: Arc<AtomicBool>,
}

impl Waker {
    fn start(events: &km_api::events::Events, sender: sdl3::event::EventSender) -> Self {
        use km_api::events::Event;
        use tokio::sync::broadcast::error::RecvError;

        let queued = Arc::new(AtomicBool::new(false));
        let open = Arc::new(AtomicBool::new(true));
        let mut changes = events.subscribe();
        let (thread_queued, thread_open) = (Arc::clone(&queued), Arc::clone(&open));
        let started = std::thread::Builder::new()
            .name("display-wake".to_owned())
            .spawn(move || {
                loop {
                    match changes.blocking_recv() {
                        // The heartbeat goes out four times a second whatever happens, and a lyric
                        // line only while a song plays, when every frame is drawn anyway.
                        Ok(Event::State { .. } | Event::LyricLine { .. }) => continue,
                        Ok(_) | Err(RecvError::Lagged(_)) => {}
                        Err(RecvError::Closed) => return,
                    }
                    if !thread_open.load(Ordering::Acquire) {
                        return;
                    }
                    if thread_queued.swap(true, Ordering::AcqRel) {
                        continue;
                    }
                    // Fails once SDL has shut down, which is the display gone.
                    if sender.push_custom_event(Wake).is_err() {
                        return;
                    }
                }
            });
        if let Err(error) = started {
            // The loop still looks every `LOOK_EVERY`, so a change is late rather than lost.
            tracing::warn!(%error, "no thread to wake the display on a change");
        }
        Self { queued, open }
    }

    /// The loop has taken the [`Wake`], so the next change may queue another.
    fn taken(&self) {
        self.queued.store(false, Ordering::Release);
    }
}

impl Drop for Waker {
    fn drop(&mut self) {
        self.open.store(false, Ordering::Release);
    }
}

/// The next event, or `None` once `timeout` has passed without one.
///
/// **`native` is whether SDL's video driver can sleep until an event arrives.** Where it cannot —
/// kmsdrm on the appliance, UIKit — SDL's own wait polls every millisecond, so this polls every
/// [`POLL_EVERY`] instead, which is what drawing every frame did.
fn wait_for_event(
    event_pump: &mut sdl3::EventPump,
    timeout: Duration,
    native: bool,
) -> Option<SdlEvent> {
    if native {
        return event_pump.wait_event_timeout(timeout);
    }
    let until = Instant::now() + timeout;
    loop {
        if let Some(event) = event_pump.poll_event() {
            return Some(event);
        }
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return None;
        }
        std::thread::sleep(left.min(POLL_EVERY));
    }
}

/// Whether SDL's video driver sleeps until an event arrives rather than polling for one.
///
/// The drivers SDL 3.4 gives a `WaitEventTimeout`, and Android, which SDL waits on with the looper.
fn waits_natively(driver: &str) -> bool {
    matches!(driver, "windows" | "cocoa" | "x11" | "wayland" | "android")
}

/// How long the transport strip stays on screen after being touched.
///
/// The screen is showing lyrics; a permanent bank of buttons over them would be worse than reaching
/// for a remote. Long enough to press two things in a row, short enough to get out of the way.
const STRIP_LINGER: Duration = Duration::from_secs(6);

/// How long the bottom toolbar stays on screen after pointer movement or touch stops.
const BAR_LINGER: Duration = Duration::from_secs(3);

/// One step of tempo adjustment on the transport bar (5%, matching the web remote).
const TEMPO_STEP: f32 = 0.05;

/// How long the position bar stays on screen after somebody asks for it.
///
/// How far through the song it is is what somebody who has just pressed a transport key is asking.
/// The bar is a visitor rather than a fixture, because the row it takes is a row of the song's words
/// over a picture and a row a room reads past over the machine's own screen.
///
/// Its own constant beside [`STRIP_LINGER`] rather than the same one: one answers a touch and the
/// other answers a key, and either may move without the other.
const POSITION_LINGER: Duration = Duration::from_secs(6);

/// How much of each end of a song has the position bar drawn with nobody asking.
///
/// A song's length is what a room wants to know as one begins and how much is left is what it wants
/// to know as one ends, so the bar visits both ends and the words have the screen between them.
///
/// **Milliseconds rather than a [`Duration`], because this measures song position and not wall
/// clock.** [`STRIP_LINGER`] and [`POSITION_LINGER`] are added to an [`Instant`] to make a deadline;
/// this is compared against how far into the song the audio has reached, which is the only clock
/// that can answer *how much is left*.
const POSITION_WINDOW_MS: u32 = 30_000;

/// The same window over a song that brought its own words.
///
/// The row the bar takes there is a row of that song's words, and its author chose what goes in it,
/// so the visit is as short as the one a key press buys.
///
/// Its own constant beside [`POSITION_WINDOW_MS`] rather than a fraction of it: the two answer the
/// two screens, and either may move without the other.
const POSITION_WINDOW_PICTURE_MS: u32 = 6_000;

/// Whether the window is allowed to leave fullscreen.
///
/// Android is a fixed-function appliance. The activity is fullscreen by theme (`styles.xml`), and
/// `run` starts it fullscreen whatever `display.fullscreen` says. There is no desktop to return to,
/// and a remote that dropped the television out of fullscreen would leave nobody a way back. "The appliance is always fullscreen" is a decision rather than an
/// accident of the keycode table, so it is compiled out rather than merely unreachable.
///
/// **iOS answers the same way for the nearer half of that reason.** An application owns the screen
/// and there is no desktop behind it to come back to, so a window that stopped being fullscreen
/// would have nowhere to go. `UIRequiresFullScreen` says the same thing to the system.
///
/// This says nothing about *leaving* the app, which is a separate question that has twice had the
/// wrong answer. First the Android build could not be exited at all. Then `AC_BACK` was bound — but a
/// real Google TV remote sends **`Escape`**, not `AC_BACK`, so it kept quitting on one press. Both
/// keys now mean [`DisplayAction::Back`], and where this constant is set Escape has no fullscreen step
/// to take first.
const FULLSCREEN_IS_FIXED: bool = cfg!(any(
    target_os = "android",
    target_os = "ios",
    feature = "tizen",
    feature = "webos"
));

/// Whether the transport strip says which function key presses each of its buttons.
///
/// **Desktop only.** The hints exist to be *acted on*: `F1` under `PAUSE` is worth a line of text
/// because there is an `F1` within reach, and the strip is transient, so without the hints nobody
/// standing at the machine ever learns those keys are there. On Android there is no keyboard, so the
/// same line would name a key that does not exist and spend a third of every button saying so.
///
/// Compiled out rather than settable, unlike `display.number_pad` next door — and the two are not
/// inconsistent. That setting exists because a pad is the *only* way to type on a device without a
/// keyboard, so getting the platform guess wrong there leaves somebody unable to enter a number at
/// all; getting this one wrong costs a hint on a button that goes on working exactly as it did.
///
/// **iOS is the platform that makes that asymmetry worth having.** An iPad may well have a keyboard
/// attached and mostly has none, so this is a guess rather than a fact — and it is a guess whose
/// cost is one line of text on a button nobody loses.
const KEY_HINTS: bool = !cfg!(any(
    target_os = "android",
    target_os = "ios",
    feature = "tizen",
    feature = "webos"
));

/// Whether a package can be installed by dragging it onto the window.
///
/// A separate question from [`KEY_HINTS`] with the same answer today, and named separately because
/// the questions really are different: that one asks whether there is a keyboard, this asks whether
/// there is a file manager to drag out of. Android is windowed and has neither, but a future device
/// could easily have one and not the other.
///
/// The arm compiles everywhere; this exists so that the empty-catalog message does not *offer* the
/// route on a device where it cannot be taken.
///
/// **iOS is where the arm and the constant come apart, and it is worth knowing which is which.**
/// SDL's UIKit delegate turns `application:openURL:` into the very drop event this constant is
/// named after, so a package opened from the Files app arrives at that arm and is installed. What
/// there is no such thing as on a phone is *dragging a file onto a window*, so the message must not
/// suggest it. The constant governs the sentence, never the handler, which is why one is false here
/// and the other still runs. `dropped_path` below is the other half of that route.
pub(crate) const DRAG_AND_DROP: bool = !cfg!(any(
    target_os = "android",
    target_os = "ios",
    feature = "tizen",
    feature = "webos"
));

/// The path SDL means by a dropped file.
///
/// **On iOS the payload is a URL, and on every other platform it is a path.** SDL's UIKit delegate
/// answers `application:openURL:` by sending a drop event carrying `url.absoluteString`, so a
/// package reaching the machine through *Open in* arrives as `file:///private/var/…/song.kmpkg`
/// rather than as `/private/var/…/song.kmpkg`. `PathBuf::from` on that produces a relative path
/// beginning `file:` that resolves to nothing, and the install is refused as "not a package" — a
/// message that describes the file rather than the fault.
///
/// Written generically rather than behind a `cfg` because nothing else can reach this branch: no
/// filesystem path starts with `file://`. The percent-decoding matters as much as the prefix, since
/// a person's package is quite likely to have a space in its name.
fn dropped_path(filename: &str) -> PathBuf {
    let Some(rest) = filename.strip_prefix("file://") else {
        return PathBuf::from(filename);
    };
    // The authority component, which for a local file URL is empty or `localhost`. Anything else is
    // a remote address this cannot open, and is left to fail as the path it appears to be.
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    // Decoded as bytes rather than as characters, because an escape is one *byte* of UTF-8: a name
    // with an accent in it arrives as two escapes that only mean something together.
    let src = rest.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(src.len());
    let mut at = 0;
    while at < src.len() {
        // A stray or truncated `%` is kept as itself. A name containing one is likelier than a
        // malformed URL, and dropping it would change the path without saying so.
        if src[at] == b'%' && at + 2 < src.len() {
            let hi = char::from(src[at + 1]).to_digit(16);
            let lo = char::from(src[at + 2]).to_digit(16);
            if let (Some(hi), Some(lo)) = (hi, lo) {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "two hex digits are one byte by construction"
                )]
                out.push((hi * 16 + lo) as u8);
                at += 3;
                continue;
            }
        }
        out.push(src[at]);
        at += 1;
    }
    PathBuf::from(String::from_utf8_lossy(&out).into_owned())
}

/// Whether `F10` shows the packages folder in a file manager.
///
/// **A third question, not a third spelling of the same one.** [`KEY_HINTS`] asks whether there is a
/// keyboard, [`DRAG_AND_DROP`] whether there is somewhere to drag a file *from*, and this asks
/// whether there is a file manager to show a folder *in*. They share an answer today and are named
/// apart because a device could easily change one of them without changing the others — Android is
/// windowed and has none of the three, but a tablet with a keyboard and a Files app would have two.
///
/// Compiled out rather than settable, on the same argument [`KEY_HINTS`] makes: a wrong guess here
/// costs one key, where a wrong guess about the on-screen number pad leaves somebody unable to enter
/// a song number at all. On Android the folder is also the wrong thing to offer — songs reach a
/// device through the *public* directory, and there is no application there that would show it.
///
/// **The Debian appliance is not excluded by this and does not need to be.** A box under a
/// television has no desktop, so it has no `xdg-open` either, and the press comes back with a
/// `NotFound` that goes on the screen. That is the honest answer and a better one than a prediction
/// this constant cannot make: it cannot tell a bare TTY from a Linux desktop, and a machine that
/// refused a key it could actually have honored would be the worse failure of the two.
///
/// **iOS has a Files app and still answers no**, which is the case that shows this is a question
/// about *revealing a folder* rather than about file managers existing. Nothing on the platform
/// takes a directory and shows it to somebody; the container's `Documents` is reachable because the
/// bundle asks for it to be listed, not because an application can be pointed at it.
const FILE_MANAGER: bool = !cfg!(any(
    target_os = "android",
    target_os = "ios",
    feature = "tizen",
    feature = "webos"
));

/// Whether `Ctrl+I` opens the singer's remote in a browser.
///
/// **The fourth question in this family, not a fourth spelling of the same one.** [`KEY_HINTS`] asks
/// whether there is a keyboard, [`DRAG_AND_DROP`] whether there is somewhere to drag a file *from*,
/// [`FILE_MANAGER`] whether there is a file manager to show a folder *in*, and this asks whether
/// there is a browser to hand a URL to.
///
/// It shares its answer with the two above and is named apart for their reason. The mechanism is the
/// same as `FILE_MANAGER`'s and so is the honesty about it: `sm_osopen`'s non-Windows, non-macOS arm
/// is `xdg-open`, which Android has not got, so the press would come back `NotFound`. On Android the
/// browser is also the wrong thing to offer — it would open over the full-screen window the machine
/// *is*, on the one platform where the remote and the machine are the same screen.
///
/// **The Debian appliance is not excluded and does not need to be**, exactly as `FILE_MANAGER`
/// records: a box with no desktop has no `xdg-open`, the press comes back with the reason, and that
/// is a better answer than a constant that cannot tell a bare TTY from a Linux desktop pretending
/// otherwise.
///
/// **iOS falls into that same `xdg-open` arm**, which it has not got either, so the press would come
/// back `NotFound`. Android's second reason applies here too and is the stronger of the two: a
/// browser opened over the machine would cover the one screen the machine *is*.
const WEB_BROWSER: bool = !cfg!(any(
    target_os = "android",
    target_os = "ios",
    feature = "tizen",
    feature = "webos"
));
/// Whether the connect panel says `Ctrl+I` opens the remote here.
/// Which key the connect panel says out loud opens the remote here, if any.
///
/// **The sixth question in this family and the one that is not [`WEB_BROWSER`]**, which is worth
/// saying plainly because the two look like they should be one constant and are not. That one asks
/// whether the press is worth *attempting*, and the honest answer on a Linux box is yes: a desktop
/// opens the page, and a box without `xdg-open` comes back with the reason on the screen. This asks
/// whether to put the offer on the television **before** anybody presses anything, and a line the
/// appliance cannot honor is a line the appliance should not carry.
///
/// The constant cannot tell a bare TTY from a Linux desktop — [`FILE_MANAGER`] records that and
/// [`WEB_BROWSER`] leans on it — so Linux is left out of the promise rather than given one that
/// half of its installations break. Windows and macOS are the two where the press always lands:
/// `sm_osopen` reaches `ShellExecute` and `open`, neither of which can be missing.
///
/// **A failed press explains itself and an absent line does not**, which is why the asymmetry runs
/// this way round rather than the other.
pub(crate) const BROWSER_KEY_HINT: bool = cfg!(any(target_os = "windows", target_os = "macos"));

/// Whether `T` can hold the window in front of the other applications.
///
/// **The fifth question in this family, and the one nearest [`FULLSCREEN_IS_FIXED`] without being
/// it.** That constant asks whether the window may stop being fullscreen; this asks whether there
/// are other windows for it to stand in front of. Android has one application on the screen at a
/// time, so there is no stack to climb and nothing the key could do.
///
/// Named apart from `FULLSCREEN_IS_FIXED` even though they answer together today, because they are
/// answering about different things: a platform could easily fix the window at the full screen and
/// still stack it against something else.
///
/// **iOS answers no for Android's reason.** One application owns the screen, so there is no stack
/// to climb. Split View puts two of them side by side rather than in front of one another, and this
/// machine asks for `UIRequiresFullScreen` in any case.
const WINDOW_STACKS: bool = !cfg!(any(
    target_os = "android",
    target_os = "ios",
    feature = "tizen",
    feature = "webos"
));

/// Whether the window carries a Menu button with *Choose songs* and *Install packages*.
///
/// **Windows and macOS only, for [`BROWSER_KEY_HINT`]'s reason.** *Choose songs* opens a browser,
/// and those two are where that always lands. A Linux box cannot tell a desktop from the appliance,
/// and the appliance has no mouse to move. Android and iOS draw their own Menu in the shell.
pub(crate) const WINDOW_MENU: bool = cfg!(any(target_os = "windows", target_os = "macos"));

/// Whether there is a mouse pointer for `C` to hide.
///
/// Every desktop, Linux included: an appliance with a mouse plugged in has a pointer over the
/// lyrics as much as a desktop does. Android and iOS draw none.
const POINTER: bool = !cfg!(any(
    target_os = "android",
    target_os = "ios",
    feature = "tizen",
    feature = "webos"
));

/// How long an install report stays on screen after it finishes.
///
/// Long enough to look up from a file manager and read one line. It has to outlast the install's own
/// `installing …`, which it replaces, or a small package would report itself in a flicker.
const FLASH_DONE: Duration = Duration::from_secs(6);

/// How long a refused drop stays on screen.
///
/// Longer than [`FLASH_DONE`], because it is the only account anybody gets of why the songs are not
/// there and it carries a reason to read rather than a result to notice.
const FLASH_FAILED: Duration = Duration::from_secs(12);

/// How long the screen waits for the second press that starts a new evening.
///
/// Long enough to read one line and press the key again. The question then goes, so a key
/// pressed by accident ends no evening a minute later.
const NEW_EVENING_CONFIRM: Duration = Duration::from_secs(8);

/// The question a machine asks before a key empties an evening it kept.
///
/// **Two presses of the skip key start a new evening, and one press starts none.** A machine that
/// kept an evening across a restart waits for somebody to choose. Play continues the evening.
/// The skip key empties it, and that key does nothing else on an idle machine. One press by
/// accident would end a night, so the first press asks and the second answers.
///
/// Pure state, as [`NumberEntry`] is. The caller hands in the time.
#[derive(Debug, Default)]
struct NewEveningQuestion {
    /// When the question goes, or `None` while nobody has asked.
    until: Option<Instant>,
}

/// What a key did to [`NewEveningQuestion`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NewEveningAnswer {
    /// The key is no part of the question, and does what it always does.
    Other,
    /// The question is on the screen, and the key did nothing else.
    Asked,
    /// The second press: start the new evening.
    Confirmed,
}

impl NewEveningQuestion {
    /// Whether the question is on the screen.
    fn asked(&self, now: Instant) -> bool {
        self.until.is_some_and(|until| now < until)
    }

    /// Takes a key while a kept evening waits.
    ///
    /// A held key repeats, and a repeat must not answer the question its first press asked. Any
    /// other key withdraws the question and keeps the evening.
    fn press(&mut self, action: &DisplayAction, repeat: bool, now: Instant) -> NewEveningAnswer {
        if !matches!(action, DisplayAction::Skip) {
            self.until = None;
            return NewEveningAnswer::Other;
        }
        if repeat {
            return NewEveningAnswer::Asked;
        }
        if self.asked(now) {
            self.until = None;
            return NewEveningAnswer::Confirmed;
        }
        self.until = Some(now + NEW_EVENING_CONFIRM);
        NewEveningAnswer::Asked
    }

    /// Withdraws the question, because no kept evening waits.
    fn withdraw(&mut self) {
        self.until = None;
    }
}

/// How the question about the recommended bank is laid out before anybody touched the machine.
///
/// Android and iOS say how dense the screen is, so the touch size is right for a phone and for a
/// television on Android alike. A Samsung television takes the size for the sofa.
const QUESTION_MODE: km_display::UiMode = if cfg!(any(target_os = "android", target_os = "ios")) {
    km_display::UiMode::Touch
} else {
    km_display::UiMode::Tv
};

/// Carries out an answer to the question about the recommended bank, and says what a *Not now*
/// leaves open. The download says how it goes by itself.
fn answer_bank_question(machine: &Machine, answer: km_display::BankAnswer) -> Option<Flashed> {
    let (text, kind, lasts) = match answer {
        km_display::BankAnswer::Download => match machine.download_recommended_soundfont() {
            Ok(()) => return None,
            Err(error) => (
                error.to_string(),
                km_display::FlashKind::Failed,
                FLASH_FAILED,
            ),
        },
        km_display::BankAnswer::NotNow => {
            machine.close_soundfont_question();
            (
                km_display::words::messages(machine.locale())
                    .msg(km_display::words::BANK_QUESTION_LATER)
                    .into_owned(),
                km_display::FlashKind::Done,
                FLASH_DONE,
            )
        }
    };
    Some(Flashed {
        text,
        kind,
        until: Some(Instant::now() + lasts),
    })
}

/// Hands the sample songs to the installer, and says what went wrong where something did. The
/// installer says how it goes by itself.
fn add_sample_songs(machine: &Machine, installer: &mut DropInstaller) -> Option<Flashed> {
    match crate::samples::package(machine.paths()) {
        Ok(package) => installer.submit(package).map(Flashed::from),
        Err(reason) => Some(Flashed::from(DropStatus::Failed(reason))),
    }
}

/// The line a machine shows while it holds a kept evening and waits for somebody to choose.
fn kept_evening_line(songs: usize, singers: usize, asked: bool) -> String {
    if asked {
        return "press N again to start a new evening · any other key to cancel".to_owned();
    }
    let songs = match songs {
        1 => "1 song".to_owned(),
        songs => format!("{songs} songs"),
    };
    let singers = match singers {
        1 => "1 singer".to_owned(),
        singers => format!("{singers} singers"),
    };
    format!("previous evening found: {songs}, {singers} · SPACE to continue · N to start a new one")
}

/// `SDL_TOUCH_MOUSEID`: the `which` on a mouse event SDL invented from a touch.
///
/// SDL delivers **both** for one tap. `SDL_HINT_TOUCH_MOUSE_EVENTS` defaults on, so a finger produces
/// a `FingerDown` *and* a synthetic `MouseButtonDown` at the same point, which this loop handled in
/// two arms and counted twice — every digit on the on-screen keypad arrived doubled on a phone.
///
/// Filtering by id rather than turning the hint off, because the hint is global and useful: it is what
/// lets a touch drive anything that only understands a mouse. What is wrong here is handling the same
/// press through two paths, not the synthesis.
const TOUCH_MOUSEID: u32 = u32::MAX;

/// `SDL_MOUSE_TOUCHID`: the `touch_id` on a touch event SDL invented from a mouse.
///
/// The mirror image of the above, from `SDL_HINT_MOUSE_TOUCH_EVENTS`. Off by default everywhere we
/// run, and filtered anyway: the double-counting would be identical, and a one-line guard is cheaper
/// than rediscovering this from a bug report.
const MOUSE_TOUCHID: u64 = u64::MAX;

/// Tracks a downward touch swipe starting near the top edge of the screen to open the Songs panel
/// on phones, tablets, and touchscreens.
#[derive(Debug, Default)]
struct TopEdgeSwipe {
    active: Option<(u64, f32, f32)>,
}

impl TopEdgeSwipe {
    /// Top band (in room coordinates) where a swipe-down gesture may begin.
    ///
    /// Negative `y` values fall inside the top safe-area inset (notch/status bar) and are accepted
    /// too, while the 15% band inside the safe area lets a finger start clear of the OS
    /// notification-shade pull-down.
    fn top_zone(room_h: f32) -> f32 {
        (room_h * 0.15).max(80.0)
    }

    /// Minimum downward travel (in room pixels) required to trigger the gesture.
    fn threshold(room_h: f32) -> f32 {
        (room_h * 0.08).max(48.0)
    }

    fn begin(&mut self, finger_id: u64, x: f32, y: f32, room_h: f32) {
        if y <= Self::top_zone(room_h) {
            self.active = Some((finger_id, x, y));
        } else {
            self.active = None;
        }
    }

    /// Advances the active swipe. Returns `true` once when downward travel crosses the threshold
    /// and the gesture is predominantly vertical.
    fn motion(&mut self, finger_id: u64, x: f32, y: f32, room_h: f32) -> bool {
        let Some((id, start_x, start_y)) = self.active else {
            return false;
        };
        if id != finger_id {
            return false;
        }
        let dy = y - start_y;
        let dx = (x - start_x).abs();
        if dy >= Self::threshold(room_h) && dy > dx * 1.5 {
            self.active = None;
            return true;
        }
        false
    }

    fn end(&mut self, finger_id: u64) {
        if self.active.is_some_and(|(id, _, _)| id == finger_id) {
            self.active = None;
        }
    }

    fn cancel(&mut self) {
        self.active = None;
    }
}

/// Goes fullscreen or comes back, and shows the cursor only when there is a window to point at.
///
/// Reported rather than fatal: a machine that will not start because a compositor refused fullscreen
/// is worse than one running in a window.
///
/// **`windowed` is the rect to come back *to*, and it has to be applied by hand.** The obvious
/// reading is that SDL restores the windowed size itself, and it does — but the window this machine
/// creates when it starts fullscreen is created at the *display's* mode (see `run`), so SDL's idea of
/// the windowed size is the whole screen. Without the resize below, leaving fullscreen produces a
/// window exactly the size of the panel and `F11` looks like a dead key. The outward trip needs the
/// display's mode and the return trip needs the windowed rect; they are two different numbers.
fn apply_fullscreen(
    canvas: &mut Canvas<Window>,
    mouse: &MouseUtil,
    on: bool,
    windowed: WindowRect,
) {
    if let Err(error) = canvas.window_mut().set_fullscreen(on) {
        tracing::warn!(%error, on, "could not change fullscreen; leaving the window as it is");
    }
    if !on {
        // `SDL_SetWindowFullscreen` is asynchronous wherever a window manager has to agree, and a
        // size set before the change lands is overwritten by it. `SDL_SyncWindow` waits for it.
        canvas.window().sync();
        let WindowRect {
            position,
            width,
            height,
        } = windowed;
        let window = canvas.window_mut();
        if let Err(error) = window.set_size(width, height) {
            tracing::warn!(%error, width, height, "could not restore the windowed size");
        }
        // Where the window was before it went fullscreen, or centered where it has never been
        // anywhere. A window restored to the top-left of a screen it no longer fills reads as a
        // glitch rather than as a window.
        let (x, y) = position.map_or((WindowPos::Centered, WindowPos::Centered), |(x, y)| {
            (WindowPos::Positioned(x), WindowPos::Positioned(y))
        });
        window.set_position(x, y);
    }
    mouse.show_cursor(!on);
}

/// The window's rect right now, or `None` where it is not an ordinary window.
///
/// **Fullscreen, maximized and minimized are all skipped**, because none of them is a rect somebody
/// chose: a maximized window closed and reopened at the size of the screen can no longer be
/// un-maximized to anything, and a minimized one reports a place off the desktop on Windows.
fn plain_window_rect(canvas: &Canvas<Window>) -> Option<WindowRect> {
    let window = canvas.window();
    if is_fullscreen(canvas) || window.is_maximized() || window.is_minimized() {
        return None;
    }
    let (width, height) = window.size();
    Some(WindowRect {
        position: Some(window.position()),
        width,
        height,
    })
}

/// How much of a saved window's top edge must land on a display for the position to be used.
///
/// The title bar is what a window is dragged by, so a window whose title bar is off every screen
/// cannot be brought back without a keyboard trick most people do not know.
const REACHABLE_STRIP: (u32, u32) = (100, 32);

/// The saved position, if it would put the window's title bar on a display that is still there.
///
/// **A monitor unplugged since the last close is the case this exists for.** The position was
/// real when it was written; opened on a desk with one screen fewer, it is a window nobody can
/// see. Centered is the answer there, and so is a position with no displays to test it against.
fn reachable_position(rect: WindowRect, displays: &[Rect]) -> Option<(i32, i32)> {
    let (x, y) = rect.position?;
    let strip = Rect::new(
        x,
        y,
        rect.width.max(1),
        REACHABLE_STRIP.1.min(rect.height.max(1)),
    );
    let wanted = REACHABLE_STRIP.0.min(strip.width());
    displays
        .iter()
        .any(|display| {
            display
                .intersection(strip)
                .is_some_and(|shared| shared.width() >= wanted)
        })
        .then_some((x, y))
}

/// What a closing display should write back about where the window was, or `None` for nothing.
///
/// **Only a window closed in a window writes its rect.** One closed fullscreen keeps the rect it
/// had before, which is also the one `F11` would have returned it to. There is no flag half, unlike
/// [`fullscreen_to_remember`]: `--fullscreen` and `--windowed` say how the window starts, not where
/// it sits. Android is excluded for [`fullscreen_to_remember`]'s platform reason.
fn window_rect_to_remember(closed_fullscreen: bool, windowed: WindowRect) -> Option<WindowRect> {
    (!FULLSCREEN_IS_FIXED && !closed_fullscreen).then_some(windowed)
}

/// Holds the window in front of the other applications, or lets it back into the stack.
///
/// Reported rather than fatal, on `apply_fullscreen`'s argument: a machine that will not start
/// because a compositor declined to raise it is worse than one behind a browser. Wayland is the
/// case that declines — a client there does not get to place itself in the stack — and the honest
/// outcome is a key that does nothing on that desktop rather than a machine that will not run on
/// it.
///
/// **One FFI call, because sdl3-rs wraps this only as a creation flag.** `WindowFlags::ALWAYS_ON_TOP`
/// can be asked for when the window is built and `PopupWindowBuilder` can set it; neither reaches a
/// window that already exists, and doing it at creation would leave the key with no way to undo
/// itself. `request_vsync` above is the same shape for the same reason.
#[expect(
    unsafe_code,
    reason = "one FFI call to SDL to restack a live window; sdl3-rs wraps only the creation flag"
)]
fn apply_always_on_top(canvas: &mut Canvas<Window>, on: bool) {
    // SAFETY: `window.raw()` is the live `SDL_Window` this canvas owns, valid for as long as the
    // canvas is; the call takes it and a bool by value, returns a plain bool, and borrows nothing.
    let applied =
        unsafe { sdl3::sys::video::SDL_SetWindowAlwaysOnTop(canvas.window_mut().raw(), on) };
    if !applied {
        tracing::warn!(
            error = %sdl3::get_error(),
            on,
            "the window manager would not restack the window; leaving it where it is"
        );
    }
}

/// Whether the window is in front of everything else right now.
///
/// Asked of SDL rather than tracked, exactly as [`is_fullscreen`] is and for its reason: a
/// compositor that refused the change must not leave this out of step with what is on screen. On
/// Wayland that is not a hypothetical.
fn is_always_on_top(canvas: &Canvas<Window>) -> bool {
    WindowFlags::from(canvas.window().window_flags()).contains(WindowFlags::ALWAYS_ON_TOP)
}

/// What a closing display should write back, or `None` for a run that must write nothing.
///
/// **Two rules, and the second is a platform fact rather than a preference.** A run told
/// `--fullscreen` or `--windowed` moves one process and writes nothing down, which is what
/// [`DisplayConfig::remember_fullscreen`] carries. And on Android the window is fullscreen whatever
/// settings say — [`FULLSCREEN_IS_FIXED`] — so writing that back would turn "this platform has no
/// windows" into a preference that then follows the data directory onto one that does.
///
/// A closure rather than a `bool`, so the window is not asked in the cases where the answer is
/// thrown away — and so this is testable, which asking a `Canvas` would not be.
fn fullscreen_to_remember(remember: bool, live: impl FnOnce() -> bool) -> Option<bool> {
    (remember && !FULLSCREEN_IS_FIXED).then(live)
}

/// What a closing display should write back about the window's place in the stack.
///
/// One rule where [`fullscreen_to_remember`] has two, and the missing one is the point: no flag
/// declares a run temporary here, so every run may speak for the machine. What remains is the
/// platform fact — where the window cannot stack, writing an answer back would turn "this platform
/// has one application on the screen" into a preference that then follows the data directory onto
/// one that has windows.
///
/// A closure for [`fullscreen_to_remember`]'s reasons: the window is not asked where the answer is
/// thrown away, and a `Canvas` could not be built in a test.
fn always_on_top_to_remember(live: impl FnOnce() -> bool) -> Option<bool> {
    WINDOW_STACKS.then(live)
}

/// Whether the window is fullscreen right now.
///
/// Asked of SDL rather than tracked, so a compositor that refused a change cannot leave this out of
/// step with what is on screen. `FullscreenType::Desktop` is an SDL2 leftover whose discriminant is
/// `SDL_WINDOW_MODAL` under SDL3, so anything-but-`Off` is the honest test.
fn is_fullscreen(canvas: &Canvas<Window>) -> bool {
    canvas.window().fullscreen_state() != FullscreenType::Off
}

/// Whether the window title has anything new to say.
///
/// The two names rather than the composed title, so the frame that answers *no* — which is every
/// frame but the handful where a song starts or ends — neither allocates nor formats.
fn title_changed(titled: &Option<(String, Option<String>)>, now: Option<&NowPlaying>) -> bool {
    match (titled, now) {
        (None, None) => false,
        (Some((title, artist)), Some(now)) => title != &now.title || artist != &now.artist,
        _ => true,
    }
}

/// What the window says while a song is up.
///
/// **Title, then artist, then the program**, which is the order `km_queue::QueueEntry::label` and
/// the queue overlay already put a song in, so the three surfaces naming one song name it the same
/// way. `base` is the product and its version, and it goes last because a taskbar button and an
/// alt-tab entry truncate from the right: the song is what somebody glancing at the bar is asking
/// for, and the version is what they go looking for deliberately.
///
/// An artist that is present but empty is an artist nobody named — the package builder writes one
/// for a file whose own metadata was junk — so it is dropped rather than drawn as a separator with
/// nothing after it.
fn song_window_title(title: &str, artist: Option<&str>, base: &str) -> String {
    match artist.map(str::trim).filter(|artist| !artist.is_empty()) {
        Some(artist) => format!("{title} — {artist} — {base}"),
        None => format!("{title} — {base}"),
    }
}

/// How long an announcement's card takes to fade in, and again to fade out.
///
/// A quarter of a second. Long enough that the card arrives and leaves as a layer, and short
/// enough that a five-second card is fully readable for four and a half of them.
const ANNOUNCE_FADE: Duration = Duration::from_millis(250);

/// How opaque an announcement's card is, `elapsed` into its `total` time on the screen.
///
/// It rises over [`ANNOUNCE_FADE`], holds, and falls over the same time. A card too short for both
/// ramps splits its time between them, so it still reaches its peak at the middle.
pub(crate) fn announce_alpha(elapsed: Duration, total: Duration) -> f32 {
    if elapsed >= total {
        return 0.0;
    }
    let ramp = ANNOUNCE_FADE.min(total / 2).as_secs_f32();
    if ramp <= 0.0 {
        return 1.0;
    }
    let rising = elapsed.as_secs_f32() / ramp;
    let falling = (total - elapsed).as_secs_f32() / ramp;
    rising.min(falling).clamp(0.0, 1.0)
}

/// The card `km-display` draws for the machine's announcement.
///
/// Shared by the television and the streamed screen, so both fade the same card the same way.
pub(crate) fn announcement_for(
    view: &crate::machine::AnnouncementView,
) -> km_display::Announcement<'_> {
    km_display::Announcement {
        title: &view.title,
        artist: view.artist.as_deref(),
        singer: view.singer.as_deref(),
        alpha: announce_alpha(view.elapsed, view.total),
    }
}

/// Every point size a screen of this height asks for.
///
/// Compared rather than the height itself: most of the resize events a drag produces round to the
/// same sizes, and reopening the font files for those would stutter the loop for nothing.
///
/// **Every face `Fonts::load` opens has to be listed here**, both narrow ladders included, or a
/// height change would leave those at the old screen's size. Width is deliberately absent and stays
/// so: the ladder's sizes come from the height like every other face, and only the *choice* between
/// them is about width — which `Fonts::fit_lyric` makes per line, per frame, opening nothing.
/// `touch_growth` is [`km_display::touch_growth`] for the screen: one everywhere but a phone, and a
/// program with no touch panels passes one.
pub(crate) fn font_sizes_for(theme: &Theme, height: u32, touch_growth: f32) -> FontSizes {
    FontSizes {
        touch_ui: (f32::from(theme.text_px(height)) * touch_growth).round() as u16,
        lyric: theme.lyric_px(height),
        lyric_narrow: theme.lyric_fallback_px(height),
        announce: theme.announce_px(height),
        announce_narrow: theme.announce_fallback_px(height),
        text: theme.text_px(height),
        small: theme.small_px(height),
    }
}

/// What [`font_sizes_for`] answers: one point size per face, and nothing reads a field.
///
/// The two loops that hold one only ask whether it changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FontSizes {
    touch_ui: u16,
    lyric: u16,
    lyric_narrow: [u16; 3],
    announce: u16,
    announce_narrow: [u16; 3],
    text: u16,
    small: u16,
}

/// [`km_display::touch_growth`] for a room `height` pixels tall.
fn touch_growth(height: u32, display_scale: f32) -> f32 {
    km_display::touch_growth(height as f32, display_scale)
}

/// Smooths a counter the audio thread only updates once per callback.
///
/// `km_audio::audio` stores both `position_ms` and `position_ticks` from inside the device callback,
/// so what the display reads is a staircase whose tread is the device's period — 170 ms on the
/// appliance, a clock ticking six times a second behind a renderer measured at a locked sixty. The
/// lyric wipe steps instead of gliding, and a video holds one picture for ten frames and jumps.
///
/// **The step is measured, not calculated**, and that is what makes one type serve both counters.
/// Ticks per callback depends on the song's tempo map and the tempo ratio, and milliseconds per
/// callback depends on the tempo ratio too; deriving either invites getting the arithmetic wrong in a
/// place with no test. Instead the difference between two consecutive reports *is* the step, whatever
/// units it is in and whatever the tempo is doing.
///
/// **It sweeps centered on the report, not forward from it:**
///
/// ```text
///   shown(t) = reported - step/2 + step * (t - t_report)/period
/// ```
///
/// Two properties follow, and both were bought the hard way.
///
/// *It does not move the timing.* The staircase showed `reported` for a whole period, so its mean was
/// `reported`; this sweeps from half a step below to half above, whose mean is also `reported`. The
/// lyric offset judged by eye against a real television stays valid — which matters, because the
/// first attempt at this swept *forward* from `reported` and drew up to a full period early, on top
/// of a report that already leads the sound because it describes the end of a buffer not yet heard.
/// It was reported from the sofa as "maybe a little worse", and it was.
///
/// *It joins up.* At `t_report + period` this shows `reported + step/2`, and the report arriving then
/// is `reported + step`, whose starting value is `reported + step/2` — the same number. No seam at
/// the step it exists to hide.
///
/// **The device's output latency is applied after this, not inside it.** [`heard_position_ms`] and
/// [`lyric_shift_ms`] move the smoothed value back by what the device reports — CoreAudio's 194 ms
/// beside an 11 ms period, WASAPI's, Bluetooth's — so the wipe follows the sound rather than the
/// rendering. This type stays about the staircase alone: the reports it measures its step from
/// are the engine's, untouched, so a lag that settles over a few callbacks cannot read as a seek.
///
/// On ALSA and Android that lag is 0 by decision. The appliance's timing was judged by ear with ALSA's delay
/// uncorrected, and what this preserves is that judgement. See `km_audio::latency::APPLIED`.
pub(crate) struct StepSmoother {
    /// The last value the engine reported, and when this loop first saw it.
    anchor: Option<(u32, Instant)>,
    /// How far the last report moved. Zero until two have been seen, which shows the report as-is.
    step: u32,
}

impl StepSmoother {
    pub(crate) fn new() -> Self {
        Self {
            anchor: None,
            step: 0,
        }
    }

    /// `period` is the engine's callback size; zero means no stream has run and nothing is smoothed.
    pub(crate) fn smooth(
        &mut self,
        reported: u32,
        period_ms: u32,
        playing: bool,
        now: Instant,
    ) -> u32 {
        // Nothing is moving, so inventing movement would be a lie anyone can see. Dropping the anchor
        // is also what stops a pause being counted as song time when play resumes.
        if !playing || period_ms == 0 {
            self.anchor = None;
            self.step = 0;
            return reported;
        }
        match self.anchor {
            Some((at, _)) if at != reported => {
                // A fresh report. The distance it moved is the step from here on -- unless it is not
                // a step at all but a seek, which must land exactly rather than be swept towards.
                self.step = match reported.checked_sub(at) {
                    // Backwards is always a seek. Playback does not run in reverse.
                    None => 0,
                    // Judged against the step already established rather than a constant, because
                    // the unit differs between the two counters this serves: milliseconds for one,
                    // MIDI ticks for the other, and ticks per callback depends on the tempo and the
                    // song's division. A multiple of what this stream has actually been doing is
                    // meaningful in both; a fixed number is meaningful in neither, and let a
                    // 3,830-unit jump through as a step in the test that found this.
                    Some(moved)
                        if self.step != 0
                            && moved > self.step.saturating_mul(Self::SEEK_FACTOR) =>
                    {
                        0
                    }
                    Some(moved) => moved,
                };
                self.anchor = Some((reported, now));
            }
            None => {
                self.anchor = Some((reported, now));
                self.step = 0;
            }
            Some(_) => {}
        }
        let (at, seen) = match self.anchor {
            Some(anchor) => anchor,
            None => return reported,
        };
        let half = self.step / 2;
        let elapsed = now
            .duration_since(seen)
            .as_millis()
            .min(u128::from(period_ms));
        // Integer throughout: the values are milliseconds and MIDI ticks, and a fractional tick is
        // not a thing the lyric view can use.
        let swept = (u64::from(self.step) * elapsed as u64 / u64::from(period_ms)) as u32;
        at.saturating_sub(half).saturating_add(swept)
    }

    /// How many times the established step a report may jump before it is read as a seek.
    ///
    /// Four rather than two, because the step genuinely varies: a tempo change moves ticks per
    /// callback, and the device can hand over a short block. The first delta of a stream is accepted
    /// whatever it is -- there is nothing to compare it against, and the cost of being wrong is one
    /// period of slightly wrong position that the next report corrects.
    const SEEK_FACTOR: u32 = 4;
}

/// The song position the room is hearing, from the one the engine reports.
///
/// `heard_lag_ms` is wall time and the position is song time, so the tempo the song plays at is the
/// exchange rate, as it is for the lyric offset: at 1.25x, 200 ms of latency is 250 ms of song.
/// **At a lag of 0 this is the position bit for bit**, which is what keeps every machine whose
/// device reports nothing — and every ALSA one — drawing exactly as it did.
///
/// Applied while paused as well as while playing. Paused, the wipe stops a lag short of where the
/// sound stopped. Applied only while playing, it would jump forward by the lag at every pause and
/// back at every resume; applied throughout, a resumed wipe reaches the pause point as the sound
/// starts.
pub(crate) fn heard_position_ms(position_ms: u32, heard_lag_ms: u32, tempo_ratio: f32) -> u32 {
    if heard_lag_ms == 0 {
        return position_ms;
    }
    let lag = heard_lag_ms.min(km_audio::latency::MAX_OUTPUT_LATENCY_MS);
    // Bounded as `shift_ticks` bounds it: a hand-edited settings file can hold any ratio, and a NaN
    // falls through `clamp` to a cast that makes it 0.
    let ratio = tempo_ratio.clamp(0.0, km_queue::MAX_TEMPO_RATIO);
    let behind = (f64::from(lag) * f64::from(ratio)).round() as u32;
    position_ms.saturating_sub(behind)
}

/// What [`km_display::lyrics::shift_ticks`] moves a MIDI song's tick by: the room's lyric offset,
/// less the output latency.
///
/// Folded into one shift because a MIDI song's words ride the engine's tick, not the position
/// [`heard_position_ms`] moves, and one tick → µs → tick round trip is better than two. 0 and 0 is 0,
/// which `shift_ticks` returns early on.
pub(crate) fn lyric_shift_ms(lyric_offset_ms: i16, heard_lag_ms: u32) -> i32 {
    let lag = heard_lag_ms.min(km_audio::latency::MAX_OUTPUT_LATENCY_MS);
    i32::from(lyric_offset_ms) - lag as i32
}

/// Rolling frame statistics, reported once a second when they were asked for.
///
/// **Only built when `--frame-stats` (or `KM_FRAME_STATS`) says so**, and then reported at `info`
/// rather than `debug`. A `debug!` here would ride the default filter, which raises `km_app` to
/// debug — so every shipped build would write this line to its console or its journal once a second
/// forever. A diagnostic is something you ask for by name; it should not be something
/// you discover you have been collecting. And having asked, you should not then have to work out
/// which log level it hides behind — hence `info`.
///
/// Exists because "the screen looks choppy" was reported from a sofa and nothing in this crate could
/// say whether it was true. It reports three different times on purpose:
///
/// * **draw** — how long a frame took to *build*, up to but not including `present`. This is what
///   says whether the machine can keep up: as it approaches the frame interval, it cannot.
/// * **present** — how long `present` took, which under vsync is the wait for the next refresh and
///   therefore the **slack** in the frame. Draw and present together fill one interval, so watching
///   present fall towards zero is watching the machine run out of room.
/// * **interval** — the wall time between frames, which is the other two plus any `MIN_FRAME`
///   padding. `1000 / interval` is the rate somebody watching would count.
///
/// **Draw excluded `present` only from the day vsync was asked for**, and that correction is the
/// reason there are three numbers rather than two. While `present` returned immediately the two were
/// interchangeable; once it blocks, a combined figure sits at the frame interval on every healthy
/// frame and reads exactly like a machine that cannot keep up. A metric whose alarming value is also
/// its resting value cannot report anything.
///
/// The worst of each is carried as well as the mean, because a stutter is a tail property: thirty
/// good frames and one 200 ms frame average out to something that looks fine and is not.
struct FrameMeter {
    window_started: Instant,
    frames: u32,
    draw_total: Duration,
    draw_worst: Duration,
    present_total: Duration,
    present_worst: Duration,
    interval_total: Duration,
    interval_worst: Duration,
    /// The decoder's side of the same second, as cumulative readings differenced per window.
    ///
    /// Here because `draw` and `interval` between them cannot tell a hesitation from a healthy
    /// second: both measure the display, and on the machine this was written for the display was
    /// keeping 60 fps exactly while the picture stopped. What stops is the decoder, and these are
    /// the three ways that shows — the sound running dry, pictures thrown away before anything could
    /// draw them, and pictures arriving after their moment had passed.
    ///
    /// Zero on every MIDI and CD+G song, and on a build without the `video` feature, in which case
    /// the three fields are simply always 0 rather than absent: a log line whose shape depends on
    /// the build is a log line nothing can parse.
    decode: DecodeCounts,
    /// Whether to write the line as well as keep the numbers.
    ///
    /// **This is what `--frame-stats` now means, and it is a narrowing.** The flag used to decide
    /// whether the meter existed at all; `F12` needs the numbers without the log, so the meter is
    /// built whenever *either* asks and this says which of them did. Turning the panel on must not
    /// start writing to somebody's journal, and asking for the log must go on working with nothing
    /// on screen.
    logging: bool,
    /// The last completed window, kept so the screen has something to draw between reports.
    ///
    /// Carried across the reset, like [`Self::decode`] and unlike everything else here: the reset
    /// clears a window's accumulators, and this is the finished answer the window produced. `None`
    /// until the first second has closed, which the panel draws as `measuring...`.
    last: Option<km_display::FrameStats>,
}

/// Cumulative decode-side readings, differenced into a per-window delta.
///
/// Every field is a total-for-the-song rather than a rate, which is why the meter keeps the previous
/// reading rather than a running sum. A song change resets all three at the source, so a window that
/// straddles one sees a negative delta — [`DecodeCounts::since`] saturates it to zero rather than
/// reporting a wrapped number for the one second a song ends in.
#[derive(Clone, Copy, Default)]
struct DecodeCounts {
    starved_ms: u32,
    dropped: u32,
    skipped: u32,
    /// Device underruns, which is the **only** one of these a MIDI song can move.
    ///
    /// The other three all describe a decoder feeding the player from another thread, and a MIDI
    /// song has none — `rustysynth` renders inside the audio callback. So a MIDI song that cannot
    /// hold its deadline shows up here and nowhere else, and on the appliance it has less headroom
    /// than the video decoder did: 82% of one core against a 117 ms period, on a thread that cannot
    /// be given more cores.
    xruns: u32,
}

/// What the machine did to the loaded song, gathered from the two places that know.
///
/// **The levelling and the corrections come from the machine, and everything else from the parsed
/// song the loop already holds.** That split is not arbitrary: a gain is a decision the machine took
/// about this playback, where a truncated track is a fact about the file, and the second kind costs
/// nothing to read because `current_song` was called at the top of the frame anyway.
///
/// `song` being `None` is also what says the loaded song is not a MIDI one, so no song kind has to
/// travel to `km-display` to be asked about. A video and an MP3+G song are told apart by asking the
/// machine for the second, which is the only other thing a non-MIDI song can be.
/// The key and tempo in force: the settings for a song that changes them, and none for one that
/// does not.
///
/// `adjustable` is [`km_api::machine::NowPlaying::adjustable`], and true with nothing playing. A
/// recorded song without a stretcher plays at its own key and tempo whatever the settings hold, and
/// a badge reading "key +2" over one would be a plain lie.
pub(crate) fn drawn_adjustments(
    adjustable: bool,
    settings: &km_api::machine::Settings,
) -> (i8, f32) {
    if adjustable {
        (settings.transpose, settings.tempo_ratio)
    } else {
        (0, 1.0)
    }
}

fn song_stats(
    machine: &Machine,
    kind: Option<km_catalog::SongKind>,
    song: Option<&km_song::Song>,
) -> Option<km_display::SongStats> {
    let (gain, gain_source, bank_ignored, muted) = machine.song_levelling()?;
    let is_midi = kind.is_some_and(|kind| kind.is_midi());
    let midi = song.filter(|_| is_midi).map(|song| km_display::SongStats {
        kind: km_display::SongMedia::Midi,
        gain,
        gain_source,
        bank_ignored,
        muted,
        flavor: Some(song.flavor),
        dialect: Some(song.dialect),
        tracks: song.track_count,
        truncated_tracks: song.truncated_tracks.len(),
        missing_tracks: song.missing_tracks,
        repaired_notes: song.repaired_notes,
    });
    Some(midi.unwrap_or(km_display::SongStats {
        kind: if kind.is_some_and(|kind| kind.is_ultrastar()) {
            km_display::SongMedia::UltraStar
        } else if kind.is_some_and(|kind| kind.is_lrc()) {
            km_display::SongMedia::Lrc
        } else if machine.current_cdg().is_some() {
            km_display::SongMedia::Cdg
        } else {
            km_display::SongMedia::Video
        },
        gain,
        gain_source,
        bank_ignored: 0,
        muted: 0,
        flavor: None,
        dialect: None,
        tracks: 0,
        truncated_tracks: 0,
        missing_tracks: 0,
        repaired_notes: 0,
    }))
}

/// What the decoder has done to this song so far.
///
/// Two bodies rather than a `#[cfg]` inside one, for the reason [`crate::video`] gives for its two
/// `mod imp` blocks: the caller then has no `#[cfg]` of its own, and a build without video reads a
/// structure of zeroes rather than a differently shaped log line.
#[cfg(feature = "video")]
fn decode_counts(machine: &Machine) -> DecodeCounts {
    let (dropped, skipped) = machine.current_video().map_or((0, 0), |song| {
        let frames = song.frames();
        let counters = frames.counters();
        (counters.dropped(), counters.skipped())
    });
    DecodeCounts {
        starved_ms: machine.starved_ms(),
        dropped,
        skipped,
        xruns: machine.xruns(),
    }
}

/// The same, in a build that cannot decode video.
///
/// `starved_ms` is still asked for rather than written as 0: it is a `km-audio` reading and
/// `km-audio` has no video feature, so the honest thing is to report what it says. What it says is
/// always 0 here, because only a video song plays from a feed that can run dry.
#[cfg(not(feature = "video"))]
fn decode_counts(machine: &Machine) -> DecodeCounts {
    DecodeCounts {
        starved_ms: machine.starved_ms(),
        xruns: machine.xruns(),
        ..DecodeCounts::default()
    }
}

impl DecodeCounts {
    /// This reading minus the previous one, floored at zero across a song change.
    fn since(self, previous: Self) -> Self {
        Self {
            starved_ms: self.starved_ms.saturating_sub(previous.starved_ms),
            dropped: self.dropped.saturating_sub(previous.dropped),
            skipped: self.skipped.saturating_sub(previous.skipped),
            xruns: self.xruns.saturating_sub(previous.xruns),
        }
    }
}

impl FrameMeter {
    const REPORT_EVERY: Duration = Duration::from_secs(1);

    fn new(logging: bool) -> Self {
        Self {
            window_started: Instant::now(),
            frames: 0,
            draw_total: Duration::ZERO,
            draw_worst: Duration::ZERO,
            present_total: Duration::ZERO,
            present_worst: Duration::ZERO,
            interval_total: Duration::ZERO,
            interval_worst: Duration::ZERO,
            decode: DecodeCounts::default(),
            logging,
            last: None,
        }
    }

    /// The last completed window, or an empty one while the first is still open.
    ///
    /// [`km_display::FrameStats::frames`] is 0 in the second case and the panel draws that as
    /// `measuring...`, which is why this can hand back a default rather than an `Option` the caller
    /// would have to decide about.
    fn snapshot(&self) -> km_display::FrameStats {
        self.last.unwrap_or_default()
    }

    fn record(
        &mut self,
        draw: Duration,
        present: Duration,
        interval: Duration,
        decode: DecodeCounts,
    ) {
        self.frames += 1;
        self.draw_total += draw;
        self.draw_worst = self.draw_worst.max(draw);
        self.present_total += present;
        self.present_worst = self.present_worst.max(present);
        self.interval_total += interval;
        self.interval_worst = self.interval_worst.max(interval);

        if self.window_started.elapsed() < Self::REPORT_EVERY {
            return;
        }
        // Guarded rather than assumed: a window can in principle close on zero frames, and dividing
        // by that would take the display down over a diagnostic.
        let finished = (self.frames > 0).then(|| {
            let elapsed = self.window_started.elapsed();
            let per = f32::from(u16::try_from(self.frames.min(u32::from(u16::MAX))).unwrap_or(1));
            let ms = |d: Duration| d.as_secs_f32() * 1000.0;
            let delta = decode.since(self.decode);
            km_display::FrameStats {
                frames: self.frames,
                fps: per / elapsed.as_secs_f32(),
                draw_ms: ms(self.draw_total) / per,
                draw_worst_ms: ms(self.draw_worst),
                present_ms: ms(self.present_total) / per,
                present_worst_ms: ms(self.present_worst),
                interval_ms: ms(self.interval_total) / per,
                interval_worst_ms: ms(self.interval_worst),
                starved_ms: delta.starved_ms,
                dropped: delta.dropped,
                late: delta.skipped,
                xruns: delta.xruns,
            }
        });

        // **The window is measured whatever happens to it, and only the writing is optional.** The
        // panel and the log read the same numbers, taken the same way over the same second, which is
        // what lets somebody diagnose from the sofa and then ask for the log without wondering
        // whether the two agree.
        if let Some(stats) = finished
            && self.logging
        {
            tracing::info!(
                fps = format_args!("{:.1}", stats.fps),
                draw_ms = format_args!("{:.1}", stats.draw_ms),
                draw_worst_ms = format_args!("{:.1}", stats.draw_worst_ms),
                present_ms = format_args!("{:.1}", stats.present_ms),
                present_worst_ms = format_args!("{:.1}", stats.present_worst_ms),
                interval_ms = format_args!("{:.1}", stats.interval_ms),
                interval_worst_ms = format_args!("{:.1}", stats.interval_worst_ms),
                starved_ms = stats.starved_ms,
                pictures_dropped = stats.dropped,
                pictures_late = stats.late,
                xruns = stats.xruns,
                "frames"
            );
        }

        let logging = self.logging;
        // Kept rather than cleared when a window closes on no frames at all: the previous second is
        // a better thing to leave on screen than a panel that blinks back to `measuring...`.
        let last = finished.or(self.last);
        *self = Self::new(logging);
        // Carried across the reset, unlike everything else here: these are cumulative readings, and
        // a window that started from zero would report the whole song again every second.
        self.decode = decode;
        self.last = last;
    }
}

/// The message across the top of the screen, and when it stops being there.
///
/// **The clock lives here rather than in `km-display`**, which is handed a string and a color once
/// a frame and owns no state at all. It is one of five deadlines of this shape in this loop, beside
/// `CONNECT_GREETING`, `strip_until`, `position_until` and the keypad line's own, and it works the
/// same way: a value
/// compared against `Instant::now()` while the frame is being built, never a timer and never a
/// thread. The keypad's is the one exception and is a countdown rather than a deadline, because it
/// lives in `NumberEntry`, which is pure state that no test may hand a clock.
struct Flashed {
    text: String,
    kind: km_display::FlashKind,
    /// When it goes away, or `None` while the work is still going.
    ///
    /// Work in progress is replaced by its own result rather than timed out. An install of four
    /// thousand songs takes seconds and could take longer on a slow disk, and an `installing …` that
    /// vanished halfway would leave the machine looking as though it had quietly dropped the file.
    until: Option<Instant>,
}

impl Flashed {
    /// Whether it has been on screen long enough.
    fn expired(&self) -> bool {
        self.until.is_some_and(|until| Instant::now() >= until)
    }
}

impl From<DropStatus> for Flashed {
    fn from(status: DropStatus) -> Self {
        match status {
            DropStatus::Working(text) => Self {
                text,
                kind: km_display::FlashKind::Working,
                until: None,
            },
            DropStatus::Done(text) => Self {
                text,
                kind: km_display::FlashKind::Done,
                until: Some(Instant::now() + FLASH_DONE),
            },
            DropStatus::Failed(text) => Self {
                text,
                kind: km_display::FlashKind::Failed,
                until: Some(Instant::now() + FLASH_FAILED),
            },
        }
    }
}

/// The other thing that arrives while somebody is watching: a bank a setup program was asked to
/// fetch, downloading on the first start after an install.
///
/// Drawn exactly like a dropped package and deliberately not folded into [`DropStatus`] — see
/// [`crate::firstrun::Notice`]. The `Working` arm has no deadline for the same reason that one does
/// not: a percentage that vanished halfway would leave the machine looking as though it had given
/// up, and 261.8 MiB takes a while.
impl From<crate::firstrun::Notice> for Flashed {
    fn from(notice: crate::firstrun::Notice) -> Self {
        match notice {
            crate::firstrun::Notice::Working(text) => Self {
                text,
                kind: km_display::FlashKind::Working,
                until: None,
            },
            crate::firstrun::Notice::Done(text) => Self {
                text,
                kind: km_display::FlashKind::Done,
                until: Some(Instant::now() + FLASH_DONE),
            },
            crate::firstrun::Notice::Failed(text) => Self {
                text,
                kind: km_display::FlashKind::Failed,
                until: Some(Instant::now() + FLASH_FAILED),
            },
        }
    }
}

/// The keypad, rebuilt only when something it depends on changes.
///
/// Laying it out is cheap, but it allocates, and a display loop that allocates twelve keys sixty
/// times a second for no reason is the sort of thing that shows up later as jitter.
struct KeypadCache {
    keypad: km_display::Keypad,
    width: u32,
    height: u32,
    playing: bool,
    melody_available: bool,
    visible: bool,
}

/// The idle screen's catalog summary, recomputed only when the catalog moves.
///
/// The same bargain [`KeypadCache`] makes, against a different cost. Counting rows is cheap, but it
/// takes the library mutex, and this is the display thread — so the read is a `try_lock` through
/// [`Machine::catalog_counts`], and the answer is kept between frames rather than asked for again.
/// What decides whether to re-count is `catalog_version`, one indexed row from `meta` that moves if
/// and only if a package was installed or uninstalled.
///
/// **A busy library keeps the last answer on screen.** That is the point of holding it: an install
/// is the one moment the counts are both changing and unreadable, and blanking the line for its
/// duration would draw attention to the one second nobody should be looking at.
pub(crate) struct SummaryCache {
    /// The catalog version the counts below were taken at.
    version: Option<u64>,
    /// The last answer, or `None` before the first successful read.
    summary: Option<km_display::CatalogSummary>,
}

impl SummaryCache {
    pub(crate) fn new() -> Self {
        Self {
            version: None,
            summary: None,
        }
    }

    /// The summary to draw, re-counting only if the catalog changed.
    pub(crate) fn get(&mut self, machine: &Machine) -> Option<km_display::CatalogSummary> {
        match machine.catalog_counts(self.version) {
            CatalogCounts::Counted {
                version,
                songs,
                packages,
            } => {
                self.version = Some(version);
                self.summary = Some(km_display::CatalogSummary::new(songs, packages));
            }
            // Nothing to do for either: `Unchanged` means what is held is still right, and `Busy`
            // means nothing was learned. Neither is a reason to stop drawing what is on screen.
            CatalogCounts::Unchanged | CatalogCounts::Busy => {}
        }
        self.summary
    }

    /// The last answer, reading nothing.
    pub(crate) fn held(&self) -> Option<km_display::CatalogSummary> {
        self.summary
    }
}

impl KeypadCache {
    pub(crate) fn new() -> Self {
        Self {
            keypad: km_display::Keypad::empty(),
            width: 0,
            height: 0,
            playing: false,
            melody_available: false,
            visible: false,
        }
    }

    /// The keypad as last laid out.
    ///
    /// What an event handler must hit-test against: it is what was actually *drawn* on the frame the
    /// user was looking at when they pressed. Rebuilding first would test against a layout nobody
    /// has seen yet.
    fn keypad(&self) -> &km_display::Keypad {
        &self.keypad
    }

    /// Moves the D-pad highlight. Returns whether it moved.
    fn move_focus(&mut self, direction: km_display::Direction) -> bool {
        self.keypad.move_focus(direction)
    }

    /// Drops the D-pad highlight.
    ///
    /// Called when somebody touches or clicks: the highlight then shows where the *remote* is, which
    /// is no longer where the attention is, and a stale highlight is worse than none.
    fn clear_focus(&mut self) {
        self.keypad.restore_focus(None);
    }

    /// Returns the keypad for these conditions, rebuilding it only if they changed.
    ///
    /// `theme` is not among the conditions because it is fixed for the run: the reserve the number
    /// pad leaves for the build number under it is a function of the theme and the size, and only
    /// the size can move while the machine is on.
    fn get(
        &mut self,
        theme: &Theme,
        width: u32,
        height: u32,
        playing: bool,
        melody_available: bool,
        visible: bool,
    ) -> &km_display::Keypad {
        let same = self.width == width
            && self.height == height
            && self.playing == playing
            && self.melody_available == melody_available
            && self.visible == visible;
        if !same {
            // Carried across the rebuild. Losing the D-pad's position on a resize, or when a song
            // starts, would be maddening with a remote in your hand; `restore_focus` drops it only
            // if the new layout is too small to hold it.
            let focus = self.keypad.focus();
            self.keypad = match (visible, playing) {
                (false, _) => km_display::Keypad::empty(),
                (true, false) => km_display::Keypad::idle(
                    width as f32,
                    height as f32,
                    km_display::version_reserve(theme, width as f32, height as f32),
                ),
                (true, true) => km_display::Keypad::playing(
                    width as f32,
                    height as f32,
                    melody_available,
                    KEY_HINTS,
                    km_display::position_reserve(height as f32),
                ),
            };
            self.keypad.restore_focus(focus);
            self.width = width;
            self.height = height;
            self.playing = playing;
            self.melody_available = melody_available;
            self.visible = visible;
        }
        &self.keypad
    }
}

/// How the window is set up.
#[derive(Debug, Clone)]
pub struct DisplayConfig {
    /// Start fullscreen.
    pub fullscreen: bool,
    /// Whether to write the window's fullscreen state back to settings when the display closes.
    ///
    /// **False for a run that was told what to do.** `F11` and `Escape` toggle fullscreen at the
    /// machine, and a person who leaves it one way means it — losing that at every restart is the
    /// bug this closes. But `--fullscreen` and `--windowed` are documented as moving one process and
    /// writing nothing down, and that is worth keeping: a debugging run against an appliance's own
    /// `--data-dir` must not turn its television into a window from then on.
    ///
    /// So the flag decides whether this run is a statement about the machine or only about itself,
    /// and [`crate::run`] sets this from whether one was given. Android never sets it: fullscreen is
    /// fixed there, and there is nothing to remember.
    pub remember_fullscreen: bool,
    /// Start in front of the other applications.
    ///
    /// No `remember_` counterpart, because no flag sets this: the write-back at close is
    /// unconditional wherever the window stacks at all. See [`always_on_top_to_remember`].
    pub always_on_top: bool,
    /// Whether the mouse pointer shows in a window. `C` toggles it there, and the close writes it
    /// back.
    pub cursor_windowed: bool,
    /// Whether the mouse pointer shows in fullscreen. `C` toggles it there.
    pub cursor_fullscreen: bool,
    /// Where the window goes when it is not fullscreen, and where it came back to last time.
    ///
    /// Written back at close whenever the window closed in a window, on any run. See
    /// [`window_rect_to_remember`].
    pub window: WindowRect,
    /// A font file to prefer.
    pub font: Option<PathBuf>,
    /// The bundled font, if this install has one. Tried after `font` and before system fonts.
    pub bundled_font: Option<PathBuf>,
    /// A font to stand behind the others for Han, Kana and Hangul.
    ///
    /// For a platform `km_display::text::find_cjk_fonts`'s list does not cover. Named alone when it
    /// is given: an answer plus guesses is not a better answer. See
    /// [`crate::settings::DisplaySettings::font_cjk`].
    pub font_cjk: Option<PathBuf>,
    /// Whether to show the on-screen keypad at all — both the number pad and the transport strip.
    ///
    /// On a touch device this is the only way to work the machine, so it defaults on. An owner
    /// driving it entirely from a keyboard or a phone can turn it off, and then a press lands
    /// nowhere. See [`crate::settings::DisplaySettings::keypad`].
    pub keypad: bool,
    /// Whether the idle screen carries the number pad. On by default only on Android.
    ///
    /// Subordinate to [`Self::keypad`]: this narrows what is drawn, it does not turn anything on.
    /// See [`crate::settings::DisplaySettings::number_pad`] for why the platform decides it.
    pub number_pad: bool,
    /// The wallpaper cycle.
    pub wallpaper: WallpaperConfig,
    /// **Write** frame statistics to the log once a second. Off unless somebody asked.
    ///
    /// See [`FrameMeter`]. This says only whether the meter *writes a line*: `F12` draws the same
    /// numbers on screen, so the meter is built whenever either of the two asks for it. Asking for the panel must not start filling somebody's journal, and
    /// asking for the log must go on working with nothing on screen.
    pub frame_stats: bool,
    /// Whether `Ctrl+I` has a singer's remote to open.
    ///
    /// From `api.serve_remote`, which is the same value that decides whether `km-remote-pages` is
    /// merged at `/`. Carried here rather than asked of the API because the API cannot answer it:
    /// the router was built before the display started, and a machine serving the landing page looks
    /// from the outside exactly like one serving the remote.
    pub remote_served: bool,
}

/// One wallpaper, as a texture plus the name to report.
struct Wall {
    texture: Texture,
    name: String,
}

/// Frees a wallpaper's texture.
///
/// Explicit for the same reason as in `km_display::text`: the `unsafe_textures` feature is what lets
/// this struct hold a `Texture` at all without a lifetime tying it to the `TextureCreator`, and the
/// price is that dropping a `Wall` frees the `String` and leaks the texture. A wallpaper is only a few
/// megabytes and only changes every thirty seconds, so this leaks far more slowly than the per-frame
/// text did — slowly enough to have gone unnoticed, which is the reason to name it here.
#[expect(
    unsafe_code,
    reason = "Texture::destroy is unsafe only because it must precede its Canvas, and the render \
              loop that owns the canvas is what calls this"
)]
fn retire(wall: Option<Wall>) {
    if let Some(wall) = wall {
        // SAFETY: only ever called from the render loop, which holds the canvas that owns this
        // texture, so the renderer is alive — the single condition `destroy` requires.
        unsafe { wall.texture.destroy() }
    }
}

/// The video picture on screen, as a streaming texture.
///
/// One texture per song rather than per frame: `update_yuv` writes the decoder's three planes into
/// it in place, and the GPU does the YUV to RGB conversion while it draws. That is the whole reason
/// frames are never converted on the CPU — see `km_video::Frame`.
/// Shared by both kinds of song that put a picture where the wallpaper goes: a video's `IYUV`
/// planes, and an MP3+G song's `ARGB8888` CD+G surface. Only the format and the upload call differ.
struct PictureTexture {
    texture: Texture,
    width: u32,
    height: u32,
}

/// Frees a picture texture, for the same reason and under the same conditions as [`retire`].
///
/// **Not optional bookkeeping**: M8 found a GPU texture leak here that affected every platform, and
/// this is the lesson that came out of it.
#[expect(
    unsafe_code,
    reason = "Texture::destroy is unsafe only because it must precede its Canvas, and the render \
              loop that owns the canvas is what calls this"
)]
fn retire_picture(picture: Option<PictureTexture>) {
    if let Some(picture) = picture {
        // SAFETY: only ever called from the render loop, which holds the canvas that owns this
        // texture, so the renderer is alive — the single condition `destroy` requires.
        unsafe { picture.texture.destroy() }
    }
}

/// Which folder the wallpapers should be coming from, asked again.
///
/// The same question `WallpaperSettings::to_config` answers at startup, and asked the same way, so
/// the two cannot drift: an explicit `wallpaper.dir` in settings wins outright, and otherwise
/// `Paths::wallpaper_dir` chooses by contents between the owner's folder, an overlay and the shipped
/// set.
///
/// **It exists because that choice is not stable for the life of a run.** Adding the first picture
/// to an empty owner folder changes the answer, which is exactly what an upload does, and a display
/// holding the startup answer would watch the shipped folder for ever with the new picture sitting
/// unread in another one.
fn settings_wallpaper_dir(machine: &Machine) -> PathBuf {
    let settings = machine.settings();
    settings
        .wallpaper
        .dir
        .clone()
        .unwrap_or_else(|| machine.paths().wallpaper_dir().0)
}

/// The wallpaper cycle's state on the render thread.
struct Walls {
    playlist: Playlist,
    schedule: Schedule,
    loader: Loader,
    current: Option<Wall>,
    outgoing: Option<Wall>,
    /// The next picture, still being sent to the GPU.
    uploading: Option<Upload>,
    /// A request is in flight, or its picture is still being sent, so the cycle does not ask twice
    /// for the same image.
    pending: bool,
    fit: Fit,
    dim: f32,
}

/// A seed for the wallpaper order, from the OS.
///
/// **The randomness is drawn here rather than in `km-display`**, which is the seam that crate keeps
/// on purpose: a display type that reached for entropy itself would be one no test could pin to an
/// order. `getrandom` is this workspace's entropy source everywhere else, and an evening that opened
/// on the same photograph as the last one is the whole of what a bad seed costs — so a failure is
/// worth a fixed number and a warning rather than a machine that will not start.
fn seed() -> u64 {
    let mut bytes = [0u8; 8];
    if let Err(error) = getrandom::fill(&mut bytes) {
        tracing::warn!(%error, "no entropy for the wallpaper order; using a fixed one");
        return 0x9E37_79B9_7F4A_7C15;
    }
    u64::from_ne_bytes(bytes)
}

impl Walls {
    fn start(config: &WallpaperConfig) -> Self {
        let mut playlist = Playlist::scan(&config.dir, &config.extra);
        if config.shuffle {
            playlist = playlist.shuffled(Shuffle::seeded(seed()));
        }
        tracing::info!(
            dir = %config.dir.display(),
            images = playlist.len(),
            shuffle = config.shuffle,
            "wallpaper folder"
        );
        Self {
            playlist,
            schedule: Schedule::new(config.interval, config.crossfade),
            loader: Loader::start(),
            current: None,
            outgoing: None,
            uploading: None,
            pending: false,
            fit: config.fit,
            dim: config.dim,
        }
    }

    /// Asks the loader for whatever should be shown next.
    ///
    /// Returns whether an image is actually on its way. `false` is an empty folder or a loader that
    /// has stopped: no result will arrive, so nothing will call `start_crossfade`, and a caller
    /// that is waiting on one has to stop waiting itself. A request already in flight answers
    /// `true` — its result is what ends the wait, and asking twice would spend two images on one
    /// change.
    fn request(&mut self, width: u32, height: u32) -> bool {
        if self.pending {
            return true;
        }
        let Some(source) = self.playlist.current().cloned() else {
            return false;
        };
        self.pending = self.loader.request(source, width, height, self.fit);
        self.pending
    }

    /// A problem worth putting on screen, when there is one.
    fn problem(&self) -> Option<String> {
        if self.playlist.is_empty() {
            Some("no images in the wallpaper folder".to_owned())
        } else {
            None
        }
    }
}

/// The wallpaper folder's rescan, made on a thread of its own.
///
/// **A song starting or stopping asks for the next picture, and the change reads the disk first.**
/// The folder choice looks at what each candidate folder holds, and the scan opens every zip in
/// the one that wins. On the render thread that was 11 to 19 ms inside one frame on an A10 iPad, at
/// every song change. Here the render thread asks, and takes the answer on a later frame.
///
/// **The folder *choice* is re-made at every rescan, not only its contents read.**
/// `Paths::wallpaper_dir` picks between the owner's folder, the checkout overlay and the bundled
/// set **by contents**. Asked once at startup, a machine whose owner's folder was empty then would
/// go on scanning the shipped set after a picture was dropped in. It also has to be able to move
/// *back*, because `Where the owner's own wallpapers live` promises that emptying the folder
/// returns the shipped set.
struct Rescan {
    /// Each request carries the `debug.wallpapers` list, read on the render thread under the
    /// settings lock.
    requests: std::sync::mpsc::Sender<Vec<PathBuf>>,
    results: std::sync::mpsc::Receiver<Rescanned>,
    /// A rescan is on its way, so a second change joins it rather than asking again.
    busy: bool,
}

/// What one rescan found.
struct Rescanned {
    dir: PathBuf,
    source: crate::settings::WallpaperSource,
    extra: Vec<PathBuf>,
    playlist: Playlist,
}

impl Rescan {
    /// Starts the thread. It ends when this is dropped.
    fn start(machine: Arc<Machine>) -> Self {
        let (request_tx, request_rx) = std::sync::mpsc::channel::<Vec<PathBuf>>();
        let (result_tx, result_rx) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("wallpaper-rescan".to_owned())
            .spawn(move || {
                while let Ok(extra) = request_rx.recv() {
                    let (dir, source) = machine.wallpaper_folder();
                    let playlist = Playlist::scan(&dir, &extra);
                    let rescanned = Rescanned {
                        dir,
                        source,
                        extra,
                        playlist,
                    };
                    if result_tx.send(rescanned).is_err() {
                        break;
                    }
                }
            })
            // As for the wallpaper loader: without it the render thread would read the disk at
            // every song change, so failing to spawn is worth knowing about.
            .expect("the wallpaper rescan thread should start");
        Self {
            requests: request_tx,
            results: result_rx,
            busy: false,
        }
    }

    /// Asks for a rescan. Returns whether an answer is coming; `false` is a thread that has
    /// stopped.
    fn ask(&mut self, extra: Vec<PathBuf>) -> bool {
        if !self.busy {
            self.busy = self.requests.send(extra).is_ok();
        }
        self.busy
    }

    /// The answer, once it has arrived. `Err` is a thread that stopped before answering, so no
    /// answer will come and the caller stops waiting.
    fn take(&mut self) -> Option<Result<Rescanned, ()>> {
        if !self.busy {
            return None;
        }
        match self.results.try_recv() {
            Ok(rescanned) => {
                self.busy = false;
                Some(Ok(rescanned))
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.busy = false;
                Some(Err(()))
            }
        }
    }
}

/// Why the display did not run.
///
/// **Two kinds, because only one of them is worth trying again.** [`DisplayError::Unavailable`]
/// means there was no screen to draw on *at that moment* — on the appliance that is a television
/// switched off at the wall, or a connector i915 has not finished probing. [`DisplayError::Failed`]
/// is everything else: no usable font, SDL_ttf missing, a renderer that would not create. Retrying
/// the second is a loop that never ends and a log that never stops.
///
/// **A type rather than a look at the message text**, so the boundary is structural: a `?` added
/// inside the body later cannot accidentally become retryable, because everything past the video
/// subsystem lives in a function that cannot return `Unavailable` at all.
#[derive(Debug, thiserror::Error)]
pub enum DisplayError {
    /// There is no video device. Nothing has been built, so trying again later costs one probe.
    #[error("no video device: {0}")]
    Unavailable(String),
    /// Something that will not fix itself by waiting.
    #[error(transparent)]
    Failed(#[from] anyhow::Error),
}

/// Tells SDL what this program is called, before `SDL_Init`, which is where SDL asks for it.
///
/// **The identifier is `karaokemachine` and not a reverse-domain id**, because on Linux it *is* the
/// window's Wayland `app_id` and its X11 class, and both have to name `karaokemachine.desktop` for a
/// desktop to find the icon and the name. Unset, SDL fell back to the executable's own name, which
/// matched only while nobody renamed the file. The name is the one a person reads: macOS titles its
/// application menu with it when no bundle does.
pub(crate) fn set_app_metadata() {
    if let Err(error) = sdl3::set_app_metadata(
        Some("KaraokeMachine"),
        Some(env!("CARGO_PKG_VERSION")),
        Some(crate::settings::APP_NAME),
    ) {
        tracing::debug!(%error, "SDL would not take the application metadata");
    }
}

/// Runs the display until the user quits or `shutdown` is set.
///
/// Setting `shutdown` on the way out is deliberate: closing the window is how somebody stops the
/// machine, and the rest of the process has to hear about it.
///
/// Returning [`DisplayError::Unavailable`] is not a failure of the machine — the caller keeps the
/// API, the queue and the audio running and asks again later. See the retry loop in [`crate::run`].
pub fn run(
    machine: Arc<Machine>,
    api: ApiState,
    config: DisplayConfig,
    shutdown: Arc<AtomicBool>,
    runtime: tokio::runtime::Handle,
) -> Result<(), DisplayError> {
    // **This is what actually holds the machine in landscape, and the manifest is not.**
    //
    // `AndroidManifest.xml` says `screenOrientation="userLandscape"`, and it is obeyed right up until
    // SDL creates the window: `Android_CreateWindow` calls `setOrientation(w, h, resizable,
    // SDL_GetHint(SDL_HINT_ORIENTATIONS))`, and `SDLActivity.setOrientationBis` ends every path with
    // an unconditional `setRequestedOrientation(...)` that replaces the manifest value for the life
    // of the activity. With no hint set, the branch it takes is chosen by **resizability, not by
    // width and height** — and our window is `.resizable()` below — so it lands on
    // `SCREEN_ORIENTATION_FULL_USER`: every orientation allowed, subject only to the device's
    // rotation lock. A Galaxy S23 duly came up 1080x2340, portrait, reporting
    // `requestedOrientation=13 resizable=true hint=`.
    //
    // **A television hides this completely.** A Google TV Streamer has one fixed landscape mode and
    // no rotation sensor, so `FULL_USER` is indistinguishable there from being locked — which is why
    // this survived being run on one.
    //
    // Naming both landscapes gives SDL `SCREEN_ORIENTATION_USER_LANDSCAPE`, which is the manifest's
    // own value: landscape either way up, never portrait. Set before `SDL_Init` because the hint's
    // documentation asks for that, and read by the Android and iOS backends alone — inert
    // everywhere else, so it needs no `cfg`.
    sdl3::hint::set(
        sdl3::hint::names::ORIENTATIONS,
        "LandscapeLeft LandscapeRight",
    );
    // The click that brings the window to the front also acts. SDL drops it by default on every
    // desktop (Windows, macOS, X11 and Wayland), so the Menu clicked while another window was in
    // front did nothing the first time. Not in the sync editor, whose clicks time words.
    sdl3::hint::set("SDL_MOUSE_FOCUS_CLICKTHROUGH", "1");
    set_app_metadata();

    // The television's SDL draws on the host's Wayland connection, which it must be told of before
    // its video subsystem starts.
    #[cfg(feature = "tizen")]
    crate::tizen::window::prepare()?;

    // `SDL_Init` with no subsystem flags touches no video driver at all, so a failure here is not a
    // display that is merely absent — it is SDL itself refusing, and no amount of waiting mends it.
    let sdl = sdl3::init().map_err(|error| anyhow::anyhow!("SDL would not start: {error}"))?;
    // **This is the appliance's race, and the only retryable line in the whole function.** SDL's
    // kmsdrm backend needs a connector that is connected *and* has a mode; during the second or so
    // that i915 takes to finish probing, and for as long as the television is switched off, there is
    // none and this is what it says.
    let video = sdl
        .video()
        .map_err(|error| DisplayError::Unavailable(error.to_string()))?;
    run_with(sdl, video, machine, api, config, shutdown, runtime).map_err(DisplayError::Failed)
}

/// Everything from the moment a display exists.
///
/// Split out so that the retryable boundary is a *signature* and not a convention: nothing reachable
/// from here can return [`DisplayError::Unavailable`], so nothing here can accidentally be retried
/// for ever.
///
/// # Why this is one long function
///
/// It is ~190 lines of setup and a ~780-line frame loop over 27 `let mut` bindings, which is the
/// largest single scope in the workspace and looks exactly like something that wants a `Screen`
/// struct with a `fn frame(&mut self)`. **The borrows permit that**:
/// [`km_display::text::TextCache`] owns its texture creator, and `canvas.texture_creator()` hands
/// out an independent handle to the same context, so one struct may hold the canvas and the cache
/// together in safe Rust. [`km_display::Offscreen`] is such a struct, for the windowless path.
///
/// What holds this shape is the 27 bindings rather than the borrow checker. [`StepSmoother`],
/// [`FrameMeter`], [`KeypadCache`], [`SummaryCache`] and [`Walls`] are separate types already, and
/// what remains in scope is per-frame state that a `Screen` would hold as fields without making any
/// of it easier to follow. Extracting phases as free functions is no better — every one of them
/// would take a dozen parameters out of this scope.
fn run_with(
    sdl: sdl3::Sdl,
    video: sdl3::VideoSubsystem,
    machine: Arc<Machine>,
    api: ApiState,
    // `mut` only for the wallpaper folder, which is re-resolved at each rescan rather than frozen
    // at startup. Everything else in here is read once and never written.
    mut config: DisplayConfig,
    shutdown: Arc<AtomicBool>,
    runtime: tokio::runtime::Handle,
) -> anyhow::Result<()> {
    let ttf =
        sdl3::ttf::init().map_err(|error| anyhow::anyhow!("SDL_ttf would not start: {error}"))?;

    // The rect this window comes back to from fullscreen, and the one written down at close. The
    // saved position is tested against the displays that are connected now, before anything is
    // placed with it. Kept up to date as the window is moved and resized.
    let mut windowed = {
        let displays: Vec<Rect> = video
            .displays()
            .map(|all| all.iter().filter_map(|d| d.get_bounds().ok()).collect())
            .unwrap_or_default();
        let position = reachable_position(config.window, &displays);
        if config.window.position.is_some() && position.is_none() {
            tracing::info!(
                rect = ?config.window,
                "the saved window position is on no connected display; centering it"
            );
        }
        WindowRect {
            position,
            ..config.window
        }
    };

    // **Where fullscreen is fixed, the machine starts fullscreen whatever the settings say.** The
    // theme alone does not hold it. SDL answers `set_fullscreen(false)` by clearing the theme's flag
    // and showing the status and navigation bars, and `display.fullscreen` defaults to off.
    let fullscreen = FULLSCREEN_IS_FIXED || config.fullscreen;

    // A window that is about to go fullscreen is created at the *display's* size, not at
    // `config.window` -- that describes the windowed rect and nothing else.
    //
    // This is not cosmetic. On kmsdrm there is no desktop for "fullscreen desktop" to mean anything,
    // so SDL sets a video mode near the window's own size. A window at the windowed size therefore
    // drives the screen at that size: a 4K television runs at 720p and upscales, and a screen whose
    // aspect ratio is not 16:9 stretches on top of that. The first costs sharpness and the second
    // costs shape, and neither is visible on the 16:9 desktop most testing happens on. `modetest`
    // reports the mode the CRTC is actually scanning out, which is what settles it.
    //
    // `Display::get_mode` is SDL_GetDesktopDisplayMode, which on kmsdrm reports the connector's
    // preferred mode. Falling back to the configured size keeps a headless or odd video backend
    // working rather than refusing to open at all.
    #[cfg(not(any(feature = "tizen", feature = "webos")))]
    let (window_width, window_height) = if fullscreen {
        match video.get_primary_display().and_then(|d| d.get_mode()) {
            Ok(mode) if mode.w > 0 && mode.h > 0 => {
                let (w, h) = (mode.w as u32, mode.h as u32);
                tracing::debug!(
                    width = w,
                    height = h,
                    "sizing the window to the display's mode"
                );
                (w, h)
            }
            Ok(_) => (config.window.width, config.window.height),
            Err(error) => {
                tracing::warn!(%error, "could not read the display mode; using the configured size");
                (config.window.width, config.window.height)
            }
        }
    } else {
        (config.window.width, config.window.height)
    };

    // **The version is on the window and in the idle screen's corner**, and the two are for two
    // different people. This is the surface an operator working at the box already looks at, and it
    // is the one that is not the show — so it carries the number in full, beside the product's name.
    // The corner is for the hosts with no window at all: an Android television and the appliance on
    // a bare TTY draw no taskbar, no dock and no title, and on those the screen is the only place a
    // build number can be read from. See `VERSION` and `Every program says which build it is` in
    // docs/decisions/interface.md.
    //
    // **This is the whole title while nothing is playing, and the tail of it while something is** —
    // see [`song_window_title`] for which way round the two go and why. The window opens on an idle
    // machine, so the bare form is what it opens with.
    let base_title = format!("KaraokeMachine {}", env!("CARGO_PKG_VERSION"));
    #[cfg(not(any(feature = "tizen", feature = "webos")))]
    let mut builder = video.window(&base_title, window_width, window_height);
    // Where it was left, when that is still on a screen. A fullscreen start is centered whatever
    // was saved: the display's mode is the size, and the saved corner belongs to the smaller rect.
    #[cfg(not(any(feature = "tizen", feature = "webos")))]
    match windowed.position {
        Some((x, y)) if !fullscreen => builder.position(x, y),
        _ => builder.position_centered(),
    };
    #[cfg(not(any(feature = "tizen", feature = "webos")))]
    let mut window = builder
        .resizable()
        // Ask for the real pixels. Without this a Retina panel renders the whole display at
        // logical resolution and upscales it, which costs nothing but looks soft. Inert on
        // Android and Windows, whose window coordinates are physical pixels already.
        .high_pixel_density()
        .build()?;
    // **On the television SDL's window lives inside the host's**, made from properties no builder
    // reaches, at the host's size. See `tizen::window`.
    #[cfg(feature = "tizen")]
    let window = crate::tizen::window::create_window(&video, &base_title)?;
    // On webOS too SDL cannot give the window a shell of its own; see `webos`.
    #[cfg(feature = "webos")]
    let window = crate::webos::create_window(&video, &base_title)?;

    // Before the canvas takes the window: the taskbar, the dock and the alt-tab switcher all read
    // this, and none of them is reached by the icon an installer writes to disk. Inert on Android,
    // which has no window furniture to put one in.
    #[cfg(not(any(feature = "tizen", feature = "webos")))]
    km_display::set_window_icon(&mut window);

    let mut canvas = window.into_canvas();
    // Before the first present: the window has to be a subsurface of the host's by then.
    #[cfg(feature = "tizen")]
    let mut tizen_frames = crate::tizen::window::Frames::attach(&canvas)?;
    // Which backend SDL actually chose and whether it will pace us, said once and together. Both are
    // decided by probing at run time, so the only way to know is to ask -- and they are the first two
    // questions any "why is this choppy?" has to answer: a software renderer is slow, and a renderer
    // that would not take vsync is drawing frames the screen will never show. On the appliance this
    // should say `opengles2`, which is what kmsdrm reaches through EGL/GBM.
    // The television's frames are paced by an Ecore animator, with vsync off.
    #[cfg(not(feature = "tizen"))]
    let vsync = request_vsync(&canvas);
    #[cfg(feature = "tizen")]
    let vsync = false;
    // Asked here because `video` is about to be shadowed by the video song's texture.
    let native_wait = waits_natively(video.current_video_driver());
    tracing::info!(
        renderer = %canvas.renderer_name,
        vsync,
        driver = video.current_video_driver(),
        native_wait,
        "the SDL renderer backend"
    );
    // After the canvas, because creating the renderer replaces the view the controls would sit on.
    #[cfg(target_os = "ios")]
    crate::ioscfg::attach_shell(canvas.window());
    let creator = canvas.texture_creator();
    // **Text rendered once and kept, rather than rebuilt sixty times a second.** Profiled on the
    // appliance, making text textures was about 38% of the app's CPU — two thirds of that the upload
    // into the GPU, not the glyph rasterising. It lives out here because a cache inside the frame
    // would be a cache of nothing.
    let mut text_cache = km_display::text::TextCache::new(canvas.texture_creator());
    // The television's window is always the host's whole screen, and a custom-role surface has no
    // fullscreen for SDL to change.
    #[cfg(not(any(feature = "tizen", feature = "webos")))]
    apply_fullscreen(&mut canvas, &sdl.mouse(), fullscreen, windowed);
    #[cfg(any(feature = "tizen", feature = "webos"))]
    sdl.mouse().show_cursor(!fullscreen);
    // After the window exists rather than as a creation flag, so that starting in front and being
    // put there by `T` are one code path. Skipped where it would mean nothing, so a platform with
    // no window stack does not log a refusal every start.
    if WINDOW_STACKS && config.always_on_top {
        apply_always_on_top(&mut canvas, true);
    }
    let (mut width, mut height) = canvas
        .output_size()
        .unwrap_or((config.window.width, config.window.height));
    // Window coordinates to backbuffer pixels. Everything laid out below is in pixels; a mouse
    // event is not, on a display where these differ.
    let mut density = pixel_density(canvas.window().pixel_density());
    // The part of the window text and controls are laid out in, clear of a phone's notch and home
    // indicator, in pixels; the whole window everywhere else. Read again every frame, because a
    // rotation moves it without resizing anything. See `km_display::Room`.
    let mut room = safe_room(&canvas, width, height);
    // Pixels the platform spends on a point: the Android density, the iOS and macOS backing scale.
    // Touch lays out at no smaller a point than this; see `km_display::ui_scale`. Read again every
    // frame with the room, because a move to another display changes it.
    let mut display_scale = canvas.window().display_scale();

    let theme = Theme::default();
    // **Without CJK faces to start with**, whatever this machine's catalog holds. Opening them is
    // twelve more `TTF_Font`s over files of 8 to 20 MB, and the corpus scan puts CJK at 0.3% of it —
    // so the machine that pays for them should be the one that has just been asked to draw one. The
    // rebuild below is what does that, and it is the same seam a resize already goes through.
    let mut with_cjk = false;
    let mut fonts = Fonts::discover(
        &ttf,
        config.font.as_deref(),
        config.bundled_font.as_deref(),
        config.font_cjk.as_deref(),
        with_cjk,
        &theme,
        room.h,
    )
    .and_then(|fonts| fonts.with_touch_growth(&ttf, touch_growth(room.h, display_scale)))
    .map_err(|error| {
        anyhow::anyhow!("no usable font: {error}. Set display.font in settings.json")
    })?;
    // What `fonts` was built for, in the room's height. Compared once a frame so the common case — a
    // drag that moves the height without moving any rounded point size — does no work.
    let mut font_sizes = font_sizes_for(&theme, room.h, touch_growth(room.h, display_scale));

    let mut walls = Walls::start(&config.wallpaper);
    let mut rescan = Rescan::start(Arc::clone(&machine));
    // **Which folder the wallpapers come from is not fixed for the run.**
    // `Paths::wallpaper_dir` chooses between the owner's folder, an overlay and the shipped set *by
    // contents*, and `to_config` resolves it once — so on a machine whose `wallpapers/` is empty at
    // boot, which is every machine before its first upload, this loop would watch the shipped
    // folder and go on watching it. `take_wallpaper_dir_stale` is what asks for the
    // question to be put again.
    let mut wallpaper_dir = config.wallpaper.dir.clone();
    // Captured before `video` is shadowed by the decoded picture texture under `--features video`.
    let text_util = video.text_input();
    // The search field's copy, cut and paste; taken here because `video` names a picture below.
    let clipboard = video.clipboard();
    #[cfg(feature = "video")]
    let mut video: Option<PictureTexture> = None;
    // No `cfg`: an MP3+G song draws in every build.
    let mut cdg: Option<PictureTexture> = None;
    walls.request(width, height);
    // Which of the four rules produced the folder in use. Held in the loop rather than asked for at
    // each report, because it is re-decided at the rescan seam below and both reporters have to
    // agree with what that decided.
    let mut wall_source = machine.wallpaper_folder().1;
    machine.set_wallpaper_state(None, walls.playlist.len(), walls.problem(), wall_source);

    let mut event_pump = sdl
        .event_pump()
        .map_err(|error| anyhow::anyhow!("no event pump: {error}"))?;

    // **A watch rather than an arm in the loop below, and it has to be.** On Android the activity
    // stopping is what parks this very thread: SDL's Java calls `pauseNativeThread()`, and
    // `poll_iter()` does not run again until the app comes back — so an `AppWillEnterBackground`
    // arm in the `match` would be read on return, minutes after it mattered, which is exactly no
    // use. A watch is called synchronously on the thread that pushed the event, before the parking
    // takes effect, which is why SDL documents this as the way to handle these four.
    //
    // That thread is Android's UI thread, so the callback may not block: `set_foreground` is an
    // atomic store and deliberately nothing else, and [`Machine::poll`] on the watchdog thread does
    // the work fifty milliseconds later.
    //
    // Both are bound to locals for the life of the loop, and neither binding is tidiness:
    // `EventWatch` deregisters when it drops, and the subsystem it came from should outlive it.
    // A `let _ = ...` here would drop the watch on the spot and remove it again.
    let event_subsystem = sdl
        .event()
        .map_err(|error| anyhow::anyhow!("no event subsystem: {error}"))?;
    let _visibility_watch = {
        let machine = Arc::clone(&machine);
        event_subsystem.add_event_watch(move |event| match event {
            SdlEvent::AppWillEnterBackground { .. } => machine.set_foreground(false),
            SdlEvent::AppDidEnterForeground { .. } => machine.set_foreground(true),
            _ => {}
        })
    };
    // Registered once a process: a display opened again after one closed is told the type is known
    // already, and SDL never gives the number it was given then to anything else.
    if let Err(error) = event_subsystem.register_custom_event::<Wake>() {
        tracing::debug!(%error, "the display's wake event");
    }
    let waker = Waker::start(api.events(), event_subsystem.event_sender());

    let mut entry = NumberEntry::new();
    let mut view = LyricView::default();
    // The song's lines with any too wide for the screen broken in two. Worked out once per song and
    // screen size, not per frame.
    let mut shown_lyrics = km_display::ShownLyrics::default();
    let mut show_connect = false;
    let mut show_queue = false;
    let started = Instant::now();
    let mut last_frame = Instant::now();
    // **Once, before the loop, and that is not laziness.** Both switches behind this take effect at
    // the next start — what they change is which routes get mounted — so the *running* answer cannot
    // move for the life of this process. The pages draw the stored value, and say which is which.
    let developer_mode = developer_mode(api.config());

    // Built when *either* the flag or the key asks for it. `F12` turns it on and off below; the
    // flag is what decides whether it also writes a line.
    let mut frames = config.frame_stats.then(|| FrameMeter::new(true));
    // **`show_perf` was a `bool` this loop owned and is now the machine's**, read fresh inside the
    // loop rather than carried across iterations. Three pages can move it — the two admin surfaces
    // and `/dev/` — because the appliance has no keyboard to press `F12` on, which is the machine
    // this diagnostic is most for. A local that persisted and a flag would be two answers.
    let mut ms_clock = StepSmoother::new();
    let mut tick_clock = StepSmoother::new();
    let mut loaded_beat_us = 0_u64;
    let mut keypad_cache = KeypadCache::new();
    let mut summary_cache = SummaryCache::new();
    // When the transport strip stops showing. `None` means it is not up.
    let mut strip_until: Option<Instant> = None;
    // Whether the bottom toolbar's Settings cog popup menu is open, and where the mouse last was
    // in backbuffer pixels.
    let mut settings_open = false;
    let mut pointer: Option<(f32, f32)> = None;
    // On Linux a desktop and a mouseless appliance share one binary; pointer movement flips this on
    // so the Menu and transport bar appear only where a mouse is actually used.
    let mut pointer_seen = WINDOW_MENU;
    // Interaction mode for the sm-ui transport bar. `None` on D-pad platforms until a pointer or
    // touch arrives (the transport strip stays on D-pad platforms until milestone 7).
    let mut bar_mode: Option<km_display::UiMode> = if WINDOW_MENU {
        Some(km_display::UiMode::Mouse)
    } else if cfg!(target_os = "ios") {
        Some(km_display::UiMode::Touch)
    } else {
        None
    };
    let mut bar_until: Option<Instant> = None;
    let mut bar_focus: Option<usize> = None;
    let mut bar_seek_active = false;
    let mut seek_drag: Option<u32> = None;
    let mut bar_tooltip: km_display::TooltipDelay<km_display::BarHit> =
        km_display::TooltipDelay::default();
    let mut last_bar: Option<km_display::TransportBar> = None;
    let mut songs = crate::songs_panel::SongsController::new();
    let mut last_songs_panel: Option<km_display::SongsPanel> = None;
    let mut songs_touch_down: Option<(f32, f32)> = None;
    let mut queue_panel = crate::queue_panel::QueueController::new();
    let mut last_queue_panel: Option<km_display::QueuePanel> = None;
    let mut queue_touch_down: Option<(f32, f32)> = None;
    let mut top_swipe = TopEdgeSwipe::default();
    let mut text_input_host = km_display::TextInputHost::new();
    let mut last_duration_ms: u32 = 0;
    let mut last_playing = false;
    let mut last_loop_at = Instant::now();
    // Whether the mouse pointer shows in a window and in fullscreen. `C` flips the one for the mode
    // the window is in. Written back at close, as `T` is.
    let mut cursor_windowed = config.cursor_windowed;
    let mut cursor_fullscreen = config.cursor_fullscreen;
    // Whether the file browser *Install packages* opened is still up, so a second click does not
    // open a second one. Shared with SDL's callback, which runs on a thread of its own on Windows.
    let choosing = Arc::new(AtomicBool::new(false));
    // Whether `Ctrl+F12` has taken the timer away. A local, and one that dies with the process:
    // see `DisplayAction::ToggleStripPin`, whose whole argument is that nothing is written down.
    let mut strip_pinned = false;
    // When the position bar stops standing over a song that brought its own words. `None` means it
    // is waiting for somebody to want it, which over such a song is most of the song.
    //
    // **A second deadline rather than `strip_until` read again**, because the two answer different
    // presses. Only a D-pad move and a touch raise the strip, so a desktop keyboard raises it never
    // and a bar that followed it would be absent from the machine the owner is sitting at.
    let mut position_until: Option<Instant> = None;
    // The position the audio reported on the frame a song loaded, until the device reports the new
    // song. See `position_is_fresh`.
    let mut stale_position: Option<u32> = None;
    // Packages dragged onto the window, installed off this thread, and whatever the last one had to
    // say. Started whether or not anything is ever dropped: one idle worker costs nothing, and the
    // alternative is deciding on the first drop whether the machine is somewhere drops happen.
    let mut installer = DropInstaller::spawn(Arc::clone(&machine));
    let mut flash: Option<Flashed> = None;
    // The music volume a mute key took away, in percent, so the next press puts it back.
    let mut muted_from: Option<u32> = None;
    // The question before a key empties an evening the machine kept across a restart.
    let mut new_evening = NewEveningQuestion::default();
    // The question about the recommended bank: the button the arrow keys are on, and the card the
    // last frame drew, which is what a press is tested against. No card is no question on screen.
    let mut bank_answer = km_display::BankAnswer::default();
    let mut last_bank_question: Option<km_display::BankQuestion> = None;
    // Whether this app carries sample songs for this device, which does not change while it runs.
    let samples_offered = crate::samples::offered(machine.paths());
    let mut last_sample_songs: Option<km_display::SampleSongs> = None;
    // What the window title was last built from, rather than the title itself. `SDL_SetWindowTitle`
    // is a round trip to the window manager, so it is worth making only when the song changes —
    // and comparing the two names a song is drawn from costs nothing, where composing the string to
    // compare it would allocate on every one of sixty frames a second. A local of `run_with` and
    // not a field, because [`run`] opens a second window after a display goes away.
    let mut titled: Option<(String, Option<String>)> = None;
    // What `F10` had to say, which is only ever a failure -- see [`show_packages_folder`]. A channel
    // rather than a return value because the opener is not run on this thread, and one channel for
    // the life of the loop rather than one per press because a `Receiver` has to outlive the frame
    // the press happened in.
    let (opened_tx, opened_rx) = std::sync::mpsc::channel::<String>();
    // Whether this frame is drawn, and the event a quiet wait ended on, handled first next time.
    let mut pacing = crate::pacing::Pacing::default();
    let mut waited: Option<SdlEvent> = None;

    // `width`/`height` are backbuffer pixels, so on a high-density screen they are larger than the
    // window: 1280x720 at density 2 logs 2560x1440. Worth printing, because a click landing in the
    // wrong place is almost always this number being unexpected.
    tracing::info!(width, height, density, "the display is up");

    'running: loop {
        if shutdown.load(Ordering::Acquire) {
            break;
        }

        // **The television says when the app is hidden, and SDL does not.** Its Wayland driver has
        // no `AppWillEnterBackground` to raise, so the watch above never fires there, and the
        // host's pause and Ecore's visibility reach the machine through `tizen::window` instead.
        // `set_foreground` is the same call either way, so a song pauses on Home as it does on
        // Android. While hidden nothing is drawn: the frame is Ecore's wait and nothing else.
        #[cfg(feature = "tizen")]
        {
            if let Some(visible) = tizen_frames.take_visibility_change() {
                machine.set_foreground(visible);
            }
            if !tizen_frames.visible() {
                if !tizen_frames.wait() {
                    break 'running;
                }
                // So the first frame back does not animate across the whole time away.
                last_frame = Instant::now();
                continue 'running;
            }
        }

        // **The panel's flag, reconciled once per frame rather than on the keypress.** `F12` is no
        // longer the only thing that can move it, so the meter has to be built and dropped where
        // *any* change is noticed. One atomic load per frame, which is what `foreground` already
        // costs and is nothing beside a frame.
        //
        // The meter is dropped again unless `--frame-stats` asked for it, so a machine nobody is
        // diagnosing goes back to doing no arithmetic per frame -- and one that *was* asked for the
        // log keeps writing it.
        let show_perf = machine.performance_overlay_on();
        if show_perf && frames.is_none() {
            frames = Some(FrameMeter::new(false));
        } else if !show_perf && !config.frame_stats {
            frames = None;
        }

        // Whether anything arrived from the person in front of the machine, or from the window.
        let mut had_events = false;
        for event in waited.take().into_iter().chain(event_pump.poll_iter()) {
            // A change the machine published. Not an event in the sense above: whether it changed
            // anything on this screen is the fingerprint's to say.
            if event.is_user_event() {
                waker.taken();
                continue;
            }
            had_events = true;
            // The webOS remote's Back arrives as a key SDL has no name for. See `webos::remap_event`.
            #[cfg(feature = "webos")]
            let event = crate::webos::remap_event(event);
            match event {
                SdlEvent::Quit { .. } => {
                    // Worth naming, because "the display is closing" alone does not say who asked.
                    // On Android this is the system having finished the activity — a BACK that SDL's
                    // Java passed to `super.onBackPressed()` rather than delivering to us as a key.
                    tracing::debug!(
                        "SDL delivered a quit event; something outside asked us to stop"
                    );
                    break 'running;
                }
                // Follows the window as it is dragged and resized, so both the return from
                // fullscreen and the write at close have the rect somebody last chose. Asked of the
                // window rather than taken from the event, because the event may describe a
                // maximize or a fullscreen change that has already landed.
                SdlEvent::Window {
                    win_event:
                        sdl3::event::WindowEvent::Moved(..) | sdl3::event::WindowEvent::Resized(..),
                    ..
                } => {
                    if let Some(rect) = plain_window_rect(&canvas) {
                        windowed = rect;
                    }
                }
                SdlEvent::Window {
                    win_event: sdl3::event::WindowEvent::PixelSizeChanged(new_width, new_height),
                    ..
                } => {
                    width = new_width.max(1) as u32;
                    height = new_height.max(1) as u32;
                    // A move to a display of a different density changes this, not just a resize.
                    density = pixel_density(canvas.window().pixel_density());
                    // The images on screen were downscaled for the old size, so ask again.
                    walls.request(width, height);
                    // The fonts follow at the next frame, from the room that frame reads.
                }
                SdlEvent::TextInput { text, .. } => {
                    if songs.handle_text_input(&text, &api, &runtime) {
                        continue;
                    }
                }
                // A key SDL has no name for: a remote's vendor button, say. Named in the log for the
                // reason an unbound key is below, since it is otherwise a button that does nothing.
                SdlEvent::KeyDown {
                    keycode: None,
                    scancode,
                    repeat: false,
                    ..
                } => {
                    tracing::info!(?scancode, "a key with no name");
                }
                SdlEvent::KeyDown {
                    keycode: Some(key),
                    scancode,
                    keymod,
                    repeat,
                    raw,
                    ..
                } => {
                    // The question about the recommended bank takes its own keys first: the arrows,
                    // Enter and the two ways out. Every other key does what it always does.
                    if last_bank_question.is_some() {
                        let bound = action_for(key, Held::NONE);
                        let answer = match bound {
                            Some(DisplayAction::Focus(direction)) => {
                                bank_answer = bank_answer.moved(direction);
                                continue;
                            }
                            Some(DisplayAction::Submit) => Some(bank_answer),
                            Some(DisplayAction::Escape | DisplayAction::Back) => {
                                Some(km_display::BankAnswer::NotNow)
                            }
                            _ => None,
                        };
                        if let Some(answer) = answer {
                            // A held key must not answer a question that came up under it.
                            if !repeat {
                                last_bank_question = None;
                                flash = answer_bank_question(&machine, answer).or(flash);
                            }
                            continue;
                        }
                    }
                    // Copy, cut and paste in the search field. `sm-ui`'s field has no clipboard of
                    // its own, and only this loop holds SDL's.
                    if let Some(op) = crate::songs_panel::clipboard_key(key, keymod)
                        && let Some(text) = songs.active_search_text()
                    {
                        use crate::songs_panel::ClipboardKey;
                        match op {
                            ClipboardKey::Paste => {
                                if let Ok(pasted) = clipboard.clipboard_text() {
                                    songs.paste(&pasted, &api, &runtime);
                                }
                            }
                            ClipboardKey::Copy | ClipboardKey::Cut => {
                                let copied =
                                    !text.is_empty() && clipboard.set_clipboard_text(text).is_ok();
                                if copied && op == ClipboardKey::Cut {
                                    songs.clear_search(&api, &runtime);
                                }
                            }
                        }
                        pacing.redraw();
                        continue;
                    }
                    if songs.is_open() {
                        match songs.handle_key_down(
                            key,
                            keymod,
                            last_songs_panel.as_ref(),
                            &api,
                            &runtime,
                        ) {
                            crate::songs_panel::SongsKeyOutcome::Consumed => continue,
                            crate::songs_panel::SongsKeyOutcome::OpenQueue { dpad } => {
                                show_queue = false;
                                if dpad {
                                    queue_panel.open_dpad();
                                } else {
                                    queue_panel.open();
                                }
                                continue;
                            }
                            crate::songs_panel::SongsKeyOutcome::Ignored => {}
                        }
                    }
                    if queue_panel.is_open() {
                        match queue_panel.handle_key_down(
                            key,
                            last_queue_panel.as_ref(),
                            &api,
                            &runtime,
                        ) {
                            crate::queue_panel::QueueKeyOutcome::Consumed => continue,
                            crate::queue_panel::QueueKeyOutcome::OpenSongs { dpad } => {
                                if dpad {
                                    songs.open_dpad(&api, &runtime);
                                } else {
                                    songs.open(&api, &runtime, true);
                                }
                                continue;
                            }
                            crate::queue_panel::QueueKeyOutcome::Ignored => {}
                        }
                    }
                    // A bare letter is the start of a song search on every platform, never a
                    // shortcut: the commands are on `Ctrl`. After both panels, so an open field
                    // takes its own typing. One exception: while a kept evening waits, its question
                    // names `N`, and a remote with no `Ctrl` key must still be able to answer it.
                    let letter = crate::songs_panel::search_letter(key, keymod);
                    let answers_evening = machine.kept_evening_waiting().is_some()
                        && key == sdl3::keyboard::Keycode::N
                        && letter.is_some();
                    if !answers_evening
                        && machine.display_panels()
                        && let Some(letter) = letter
                    {
                        settings_open = false;
                        show_queue = false;
                        queue_panel.close();
                        bar_mode = Some(keyboard_songs_mode(bar_mode));
                        songs.type_letter(letter, &api, &runtime);
                        pacing.redraw();
                        continue;
                    }
                    // Either Control key, and either Alt. SDL has no combined constants, and the
                    // two of each are the same key as far as any binding here is concerned.
                    let held = Held {
                        ctrl: keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD),
                        alt: keymod.intersects(Mod::LALTMOD | Mod::RALTMOD),
                    };
                    // **With Alt held, the key is read from where it sits, not from what it
                    // types.** macOS's Option types another character (`Option+1` is `¡`) and SDL
                    // hands that character over as the keycode, so `Alt+1` would never reach slot
                    // 1 there.
                    let bound = if held.alt {
                        scancode
                            .and_then(|scancode| {
                                sdl3::keyboard::Keycode::from_scancode(scancode, Mod::NOMOD, true)
                            })
                            .unwrap_or(key)
                    } else {
                        key
                    };
                    let bound_action = if answers_evening {
                        Some(DisplayAction::Skip)
                    } else {
                        action_for(bound, held)
                            // A remote button SDL cannot name, by its Linux input code. `raw` is
                            // that code only under SDL's own evdev and Wayland back ends, which
                            // is what a Linux machine runs on; elsewhere it means something else.
                            .or_else(|| {
                                (cfg!(target_os = "linux")
                                    && key == sdl3::keyboard::Keycode::Unknown)
                                    .then(|| action_for_evdev(raw))
                                    .flatten()
                            })
                    };
                    let Some(action) = bound_action else {
                        // Named rather than silently dropped: a remote whose button arrives as an
                        // unexpected keycode is indistinguishable from a dead button otherwise, and
                        // that is exactly the confusion the TV's BACK caused. At info, so the
                        // journal of a box nobody turned debugging on for still names it: a new
                        // remote's buttons are read off one press each.
                        tracing::info!(?key, ?scancode, "no binding for this key");
                        continue;
                    };
                    // And a bound key too, so a remote's button can be followed to what it did:
                    // a panel that closed is otherwise indistinguishable from one that was shut.
                    tracing::debug!(?key, ?action, repeat, "key");
                    // Auto-repeat is for a key somebody means to hold. None of these is: a held
                    // `F11` toggles fullscreen at the repeat rate and lands on whichever parity it
                    // stopped on -- often the one it started from, which looks exactly like the key
                    // not working -- and a held BACK walks past the leave-fullscreen step into
                    // `break 'running`, ending the evening. A held `F10` is the same fault with the
                    // loudest symptom of the four: thirty file-manager windows, none of which this
                    // process can close again. A held `Ctrl+F10` is the quietest and the most
                    // expensive: thirty rescans queued behind one another, each re-indexing every
                    // package in the folders, and the cap then refusing the one the owner meant.
                    // A held `D` is the fullscreen fault with a worse ending than a wrong parity:
                    // each repeat that lands on "on" also asks for a song, so a catalog would be
                    // drawn from thirty times and the mode would settle wherever the key was let
                    // go. A held `Alt+2` is worse than any of them: each repeat drops the audio
                    // stream and rebuilds the synthesizer, so the song would stutter for as long as
                    // the key was down and might not survive it -- three failed opens and the
                    // engine gives up on the song altogether. Every other binding is either
                    // idempotent or worth repeating, so this stays a short list rather than a
                    // blanket filter.
                    if repeat
                        && matches!(
                            action,
                            DisplayAction::ToggleFullscreen
                                // A held `T` and a held `Ctrl+F12` are the fullscreen fault
                                // exactly: both toggle at the repeat rate and settle on whichever
                                // parity the key was let go on, which is most often the one it
                                // started from — a key that looks broken.
                                | DisplayAction::ToggleAlwaysOnTop
                                | DisplayAction::ToggleCursor
                                | DisplayAction::ToggleStripPin
                                | DisplayAction::Escape
                                | DisplayAction::Back
                                | DisplayAction::OpenPackagesFolder
                                | DisplayAction::OpenRemote
                                | DisplayAction::OpenSongs
                                | DisplayAction::TogglePerformance
                                | DisplayAction::RescanPackages
                                | DisplayAction::SelectSoundFont(_)
                                | DisplayAction::ToggleDemo
                                // A held mute is the fullscreen fault again: sound off and on at
                                // the repeat rate, settling on whichever the key was let go on.
                                | DisplayAction::ToggleMute
                                // Held `Ctrl+Q` would ask to shut down once per repeat. The first
                                // one is the only one that can mean anything and the rest arrive at
                                // an operating system already going down.
                                | DisplayAction::Quit
                        )
                    {
                        continue;
                    }
                    // **Any bound key means somebody is standing there**, so the position bar comes
                    // back over a song that brought its own words. Here rather than on the transport
                    // actions alone: every key on this machine is somebody working it, and a bar
                    // that appeared for `PAUSE` and not for `KEY +` would be a rule nobody could
                    // learn. Before the `match` below, because several of its arms `continue`.
                    position_until = Some(Instant::now() + POSITION_LINGER);
                    // A machine that kept an evening waits for one of two keys. Play continues the
                    // evening by the road it always takes, and the skip key asks before it empties
                    // it. Before the `match` below, because the skip key must not reach `handle`.
                    if machine.kept_evening_waiting().is_some() {
                        match new_evening.press(&action, repeat, Instant::now()) {
                            NewEveningAnswer::Other => {}
                            NewEveningAnswer::Asked => continue,
                            NewEveningAnswer::Confirmed => {
                                machine.start_new_evening();
                                flash = Some(Flashed {
                                    text: "a new evening started".to_owned(),
                                    kind: km_display::FlashKind::Done,
                                    until: Some(Instant::now() + FLASH_DONE),
                                });
                                continue;
                            }
                        }
                    }
                    // A television remote's D-pad arrives here as arrow keys, and its OK button as
                    // Return — SDL translates both. So the remote needs no handling of its own; it
                    // needs the arrows to move a highlight and Return to press what is highlighted.
                    let action = match action {
                        DisplayAction::Focus(direction) => {
                            if last_playing && machine.display_panels() {
                                // While a song plays with interactive panels enabled, the D-pad
                                // drives the bottom transport bar (replacing the old strip on TV).
                                if let Some(bar) = last_bar.as_ref() {
                                    bar_until = Some(Instant::now() + STRIP_LINGER);
                                    if bar_seek_active {
                                        match direction {
                                            km_display::Direction::Left => {
                                                handle_bar_hit(
                                                    &api,
                                                    &machine,
                                                    &mut entry,
                                                    &mut show_queue,
                                                    km_display::BarHit::Command(
                                                        DisplayAction::SeekBy(
                                                            -km_display::input::SEEK_STEP_SECS,
                                                        ),
                                                    ),
                                                );
                                            }
                                            km_display::Direction::Right => {
                                                handle_bar_hit(
                                                    &api,
                                                    &machine,
                                                    &mut entry,
                                                    &mut show_queue,
                                                    km_display::BarHit::Command(
                                                        DisplayAction::SeekBy(
                                                            km_display::input::SEEK_STEP_SECS,
                                                        ),
                                                    ),
                                                );
                                            }
                                            km_display::Direction::Up
                                            | km_display::Direction::Down => {
                                                bar_seek_active = false;
                                            }
                                        }
                                    } else {
                                        let words = km_display::words::messages(machine.locale());
                                        bar_focus = if bar_focus.is_none() {
                                            Some(bar.play_pause_focus_index())
                                        } else {
                                            let ui_dir = match direction {
                                                km_display::Direction::Up => {
                                                    km_display::UiDirection::Up
                                                }
                                                km_display::Direction::Down => {
                                                    km_display::UiDirection::Down
                                                }
                                                km_display::Direction::Left => {
                                                    km_display::UiDirection::Left
                                                }
                                                km_display::Direction::Right => {
                                                    km_display::UiDirection::Right
                                                }
                                            };
                                            bar.move_focus(ui_dir, words, theme.ui())
                                        };
                                    }
                                } else {
                                    // Reveal-then-act: first press brings the bar up at TV scale
                                    // with Play/Pause highlighted.
                                    bar_mode.get_or_insert(km_display::UiMode::Tv);
                                    bar_until = Some(Instant::now() + STRIP_LINGER);
                                    bar_focus = Some(1);
                                }
                                continue;
                            }

                            // Idle screen (or panels disabled): move focus on the keypad. Pressing
                            // Up past the top row of the number pad opens the Songs panel at TV
                            // scale.
                            let had_focus = keypad_cache.keypad().focus().is_some();
                            let has_pad = !keypad_cache.keypad().is_empty();
                            let moved = keypad_cache.move_focus(direction);
                            if !moved
                                && !last_playing
                                && direction == km_display::Direction::Up
                                && had_focus
                                && has_pad
                                && machine.display_panels()
                            {
                                keypad_cache.clear_focus();
                                show_queue = false;
                                queue_panel.close();
                                bar_mode.get_or_insert(km_display::UiMode::Tv);
                                songs.open_dpad(&api, &runtime);
                                continue;
                            }
                            // Moving the highlight is the whole action. Also wake the transport
                            // strip when panels are disabled.
                            strip_until = Some(Instant::now() + STRIP_LINGER);
                            continue;
                        }
                        // With something highlighted, OK presses it. During a song with panels
                        // enabled, OK reveals the transport bar (replacing the strip) and then
                        // activates its focused control. With nothing highlighted on a desktop,
                        // Return still submits the number that was typed.
                        DisplayAction::Submit => {
                            if last_playing && machine.display_panels() {
                                if let Some(bar) = last_bar.as_ref()
                                    && bar_focus.is_some()
                                {
                                    bar_until = Some(Instant::now() + STRIP_LINGER);
                                    if bar_seek_active {
                                        bar_seek_active = false;
                                    } else {
                                        let words = km_display::words::messages(machine.locale());
                                        if let Some(hit) = bar.focused_hit(words, theme.ui()) {
                                            if hit == km_display::BarHit::Seek {
                                                bar_seek_active = true;
                                            } else if hit
                                                == km_display::BarHit::Command(
                                                    DisplayAction::ToggleQueue,
                                                )
                                            {
                                                bar_focus = None;
                                                bar_until = None;
                                                settings_open = false;
                                                show_queue = false;
                                                queue_panel.open_dpad();
                                            } else if hit == km_display::BarHit::Songs {
                                                bar_focus = None;
                                                bar_until = None;
                                                settings_open = false;
                                                show_queue = false;
                                                queue_panel.close();
                                                songs.open_dpad(&api, &runtime);
                                            } else if hit == km_display::BarHit::Settings {
                                                settings_open = !settings_open;
                                            } else {
                                                handle_bar_hit(
                                                    &api,
                                                    &machine,
                                                    &mut entry,
                                                    &mut show_queue,
                                                    hit,
                                                );
                                            }
                                        }
                                    }
                                    continue;
                                }
                                if last_bar.is_none()
                                    && entry.digits().is_empty()
                                    && keypad_cache.keypad().focus().is_none()
                                {
                                    bar_mode.get_or_insert(km_display::UiMode::Tv);
                                    bar_until = Some(Instant::now() + STRIP_LINGER);
                                    bar_focus = Some(1);
                                    continue;
                                }
                            }
                            keypad_cache.keypad().activate().unwrap_or(action)
                        }
                        // Needs the window, like the two below it and for the same reason.
                        DisplayAction::ToggleAlwaysOnTop => {
                            if WINDOW_STACKS {
                                let on = is_always_on_top(&canvas);
                                apply_always_on_top(&mut canvas, !on);
                            } else {
                                tracing::debug!("this build has no window stack to climb");
                            }
                            continue;
                        }
                        // The pointer itself is shown or hidden once a frame, below, where the
                        // Menu is weighed with it. `C` flips the switch for the mode the window is
                        // in, so a window and a fullscreen machine each keep their own answer.
                        DisplayAction::ToggleCursor => {
                            if POINTER {
                                let fullscreen = is_fullscreen(&canvas);
                                let shown = if fullscreen {
                                    &mut cursor_fullscreen
                                } else {
                                    &mut cursor_windowed
                                };
                                *shown = !*shown;
                                tracing::debug!(
                                    fullscreen,
                                    shown = *shown,
                                    "the mouse pointer was switched"
                                );
                            } else {
                                tracing::debug!("this build has no mouse pointer to hide");
                            }
                            continue;
                        }
                        // **Pinning is the loop's own business and nothing else's.** The flag lives
                        // here rather than on the machine — unlike the frame overlay's, which
                        // `/admin/` can also move — because the strip is drawn by this loop, is
                        // reached from the keyboard in front of it, and is a diagnostic that
                        // deliberately does not outlive the process.
                        DisplayAction::ToggleStripPin => {
                            strip_pinned = !strip_pinned;
                            tracing::debug!(strip_pinned, "the transport strip's timer");
                            continue;
                        }
                        // Both of these need the window, which `handle` has no access to.
                        DisplayAction::ToggleFullscreen => {
                            if FULLSCREEN_IS_FIXED {
                                tracing::debug!("this build is always fullscreen");
                            } else {
                                let on = is_fullscreen(&canvas);
                                // Read on the way out rather than trusting the last move event,
                                // which may still be in the queue behind this key.
                                if let Some(rect) = plain_window_rect(&canvas) {
                                    windowed = rect;
                                }
                                apply_fullscreen(&mut canvas, &sdl.mouse(), !on, windowed);
                            }
                            continue;
                        }
                        // The escape hatch: out of fullscreen, and never out of the machine, so one
                        // keypress cannot end a song by accident.
                        //
                        // On an appliance there is no fullscreen to leave, and Escape quitting was
                        // once exactly the fault there.
                        // **A Google TV remote's BACK button arrives here as `Escape`, not as
                        // `AC_BACK`**, so Escape was quitting outright on the first press, mid-song,
                        // with none of `Back`'s level logic. Verified on the device: an injected
                        // `KEYCODE_ESCAPE` reproduces the exact log signature a real BACK press
                        // leaves. So where fullscreen is fixed, Escape *is* the remote's back button
                        // and must mean the same thing.
                        //
                        // **Back closes and cancels, and never ends a song.** Each press takes away
                        // one thing on screen, in this order and then `handle`'s, and a song is not
                        // one of them: a stray press on the remote's most-pressed button used to
                        // stop whoever was singing.
                        DisplayAction::Back => {
                            if settings_open {
                                settings_open = false;
                                continue;
                            }
                            if songs.is_open() {
                                songs.close();
                                continue;
                            }
                            if queue_panel.is_open() {
                                queue_panel.close();
                                continue;
                            }
                            if show_connect {
                                show_connect = false;
                                continue;
                            }
                            if bar_seek_active {
                                bar_seek_active = false;
                                continue;
                            }
                            if bar_focus.is_some() {
                                bar_focus = None;
                                bar_until = None;
                                continue;
                            }
                            let now = Instant::now();
                            if strip_until.is_some_and(|until| now < until) {
                                strip_until = None;
                                continue;
                            }
                            DisplayAction::Back
                        }
                        // The D-pad's first press during a song, as its own key, and a second
                        // press puts the bar away rather than waiting out the linger.
                        DisplayAction::ShowBar => {
                            if last_playing && machine.display_panels() {
                                let up = bar_focus.is_some()
                                    && bar_until.is_some_and(|until| Instant::now() < until);
                                bar_seek_active = false;
                                if up {
                                    bar_focus = None;
                                    bar_until = None;
                                } else {
                                    bar_mode = Some(keyboard_songs_mode(bar_mode));
                                    bar_until = Some(Instant::now() + STRIP_LINGER);
                                    bar_focus = Some(
                                        last_bar
                                            .as_ref()
                                            .map_or(1, |bar| bar.play_pause_focus_index()),
                                    );
                                }
                                pacing.redraw();
                            }
                            continue;
                        }
                        DisplayAction::ToggleQueue => {
                            if queue_panel.is_open() {
                                queue_panel.close();
                            }
                            if songs.is_open() {
                                songs.close();
                            }
                            DisplayAction::ToggleQueue
                        }
                        DisplayAction::Escape => {
                            // An open Settings popup closes first, as a menu does everywhere.
                            if settings_open {
                                settings_open = false;
                                continue;
                            }
                            if bar_seek_active {
                                bar_seek_active = false;
                                continue;
                            }
                            if FULLSCREEN_IS_FIXED && bar_focus.is_some() {
                                bar_focus = None;
                                bar_until = None;
                                continue;
                            }
                            // **A window is where Escape stops, and it never quits.** One stray
                            // press would end the evening, and `Ctrl+Q` already says quit.
                            if !FULLSCREEN_IS_FIXED {
                                if is_fullscreen(&canvas) {
                                    apply_fullscreen(&mut canvas, &sdl.mouse(), false, windowed);
                                }
                                continue;
                            }
                            DisplayAction::Back
                        }
                        // **`Ctrl+Q` means two different things and they are the same intention.**
                        // On a desktop it ends the application, which is what quit means where
                        // there is a desktop to go back to. On the appliance there is not one: the
                        // machine *is* the box, so ending the application would leave a television
                        // showing a console for the two seconds it takes `Restart=always` to bring
                        // it back — a quit that visibly does not quit. There, it turns the box off,
                        // which is what somebody at the keyboard meant.
                        //
                        // Which of the two is not a `cfg`: `FULLSCREEN_IS_FIXED` is Android, not
                        // Linux, and there is no compile-time notion of "appliance" here. It is the
                        // same runtime capability the admin page reads, so a `cargo run` on a Linux
                        // desktop quits and does not switch the developer's machine off.
                        //
                        // **It does not also break the loop.** Asking logind to power off ends this
                        // process the ordinary way, through the SIGTERM systemd sends — one exit
                        // rather than a race between two. The same reasoning as the API route's.
                        //
                        // **On a box that hosts other services (`KM_QUIT=none`) it does nothing.**
                        // Powering off would take those services down, and quitting would only be
                        // the console flash above. Restart stays on the owner's page.
                        DisplayAction::Quit => {
                            if let Some(power) = api.power() {
                                if !power.can_shut_down() {
                                    tracing::debug!(
                                        "Ctrl+Q ignored: this box is set not to power off"
                                    );
                                    continue;
                                }
                                if let Err(error) = power.shut_down() {
                                    // The operating system's own sentence, on the band the rest of
                                    // this loop reports refusals on: the machine is still up, so
                                    // there is a screen to put it on.
                                    tracing::error!(%error, "the machine could not shut down");
                                    flash =
                                        Some(Flashed::from(DropStatus::Failed(error.to_string())));
                                }
                                continue;
                            }
                            break 'running;
                        }
                        // Needs the machine's paths and the loop's own `flash`, neither of which
                        // `handle` is given -- the same reason the two arms above are here.
                        DisplayAction::OpenPackagesFolder => {
                            show_packages_folder(&machine, &opened_tx);
                            continue;
                        }
                        // Needs the meter, which is this loop's own and is deliberately not shared:
                        // it is written once a frame from here and read nowhere else.
                        // Needs the API and the settings flag, neither of which `handle` is given.
                        DisplayAction::OpenRemote => {
                            show_remote(&api, config.remote_served, &opened_tx);
                            continue;
                        }
                        DisplayAction::OpenSongs => {
                            if machine.display_panels() {
                                settings_open = false;
                                show_queue = false;
                                queue_panel.close();
                                bar_mode = Some(keyboard_songs_mode(bar_mode));
                                songs.open(&api, &runtime, true);
                            }
                            continue;
                        }
                        // Handed to the installer's worker rather than run here: a rescan holds the
                        // library's mutex for as long as installing every package in the folders
                        // takes, which on the display thread is the picture stopping. Same queue as
                        // a drop, so the two cannot run into each other's transaction.
                        DisplayAction::RescanPackages => {
                            // A refusal comes straight back, as a drop's does, so that it is on
                            // screen rather than waiting behind the queue it was refused for.
                            if let Some(refused) = installer.rescan() {
                                flash = Some(Flashed::from(refused));
                            }
                            continue;
                        }
                        // Needs the loop's own `flash`, which `handle` is not given -- the same
                        // reason `RescanPackages` above is here.
                        //
                        // **The flash band rather than `NumberEntry::show_message`, and that is
                        // not a style choice.** That line is failures only, painted `theme.alert`
                        // with no kind to choose by, so good news sent through it arrives in the
                        // color of bad news, which is why a queued song's title
                        // does not go through it.
                        //
                        // It also needs a band at all, where a queued song does not. The usual
                        // answer here is that a success has the screen itself to speak with, and
                        // for a *song* that is true: it starts. A *mode* has nothing to show.
                        // `DEMO · QUEUE to sing next` is drawn for the length of any demo song
                        // whether the mode is on or off, so the screen cannot say which -- and
                        // switching it off mid-demo changes nothing visible whatsoever.
                        DisplayAction::ToggleDemo => {
                            flash = Some(toggle_demo(machine.as_ref()));
                            continue;
                        }
                        // Answered on the flash band too, since nothing else on screen shows the
                        // volume, and mute's memory is this loop's own.
                        DisplayAction::VolumeUp
                        | DisplayAction::VolumeDown
                        | DisplayAction::ToggleMute => {
                            flash = Some(change_volume(machine.as_ref(), &mut muted_from, action));
                            pacing.redraw();
                            continue;
                        }
                        // **The key sets the flag and nothing else.** Building and dropping the
                        // meter happens once per frame below, where it also catches a page having
                        // moved the same flag -- which is the whole reason this stopped being a
                        // `bool` the loop owned.
                        DisplayAction::TogglePerformance => {
                            machine.set_performance_overlay(!machine.performance_overlay_on());
                            continue;
                        }
                        other => other,
                    };
                    if handle(
                        &machine,
                        &mut entry,
                        &mut walls,
                        &mut show_connect,
                        &mut show_queue,
                        action,
                    ) {
                        break 'running;
                    }
                }
                // The keypad is laid out in backbuffer pixels, and every path into it has to arrive
                // in that space. Mouse coordinates are window coordinates, which are pixels only
                // where the density is 1 — so on a Retina screen an unscaled click lands at half
                // the height it looks like and misses the pad entirely...
                // `which` filtered so a tap is not also counted as a click; see `TOUCH_MOUSEID`.
                // The mouse moving over a desktop window brings the Menu button and transport bar up,
                // unless turned off. On Linux this is also how a desktop reveals itself apart from a
                // mouseless appliance.
                SdlEvent::MouseMotion { x, y, which, .. } if which != TOUCH_MOUSEID => {
                    let (x, y) = window_to_pixels(x, y, density);
                    let (rx, ry) = room.to_room(x, y);
                    pointer = Some((rx, ry));
                    pointer_seen = true;
                    bar_mode = Some(pointer_mode(
                        bar_mode,
                        songs.is_open() || queue_panel.is_open(),
                    ));
                    bar_until = Some(Instant::now() + BAR_LINGER);
                    if let Some(panel) = last_songs_panel.as_ref() {
                        let b = panel.bounds();
                        if rx >= b.x && rx < b.x + b.w && ry >= b.y && ry < b.y + b.h {
                            songs.note_activity();
                        }
                    }
                    if songs.is_thumb_dragging()
                        && let Some(panel) = last_songs_panel.as_ref()
                    {
                        songs.drag_thumb(ry, panel);
                    } else if queue_panel.is_thumb_dragging()
                        && let Some(panel) = last_queue_panel.as_ref()
                    {
                        queue_panel.drag_thumb(ry, panel);
                    } else if seek_drag.is_some()
                        && let Some(bar) = last_bar.as_ref()
                        && last_duration_ms > 0
                    {
                        seek_drag = Some(seek_ms_for(bar, rx, last_duration_ms));
                        bar_tooltip.clear();
                    } else if settings_open {
                        bar_tooltip.clear();
                    } else {
                        let hovered = last_bar.as_ref().and_then(|bar| bar.hit(rx, ry));
                        bar_tooltip.set_hovered(hovered);
                    }
                }
                // A pointer that has left the window is over nothing in it, so the Menu's hover goes
                // out with it. No motion event says so: the last one was inside. Being an event, it
                // also draws the next frame.
                SdlEvent::Window {
                    win_event: sdl3::event::WindowEvent::MouseLeave,
                    ..
                } => {
                    pointer = None;
                    bar_tooltip.clear();
                }
                SdlEvent::MouseWheel { y, .. } => {
                    if let Some(panel) = last_songs_panel.as_ref() {
                        let words = km_display::words::messages(machine.locale());
                        let popup_max = panel
                            .popup(fonts.ui_for(panel.scale()), words, theme.ui())
                            .map(|p| p.max_scroll());
                        songs.handle_wheel(y, panel, popup_max);
                        continue;
                    }
                    if let Some(panel) = last_queue_panel.as_ref() {
                        queue_panel.handle_wheel(y, panel);
                        continue;
                    }
                }
                SdlEvent::MouseButtonDown {
                    x,
                    y,
                    which,
                    mouse_btn,
                    ..
                } if which != TOUCH_MOUSEID => {
                    // ...and then into the room, which is where the pad and toolbar were laid out
                    // and is the whole window everywhere but a phone.
                    let (x, y) = window_to_pixels(x, y, density);
                    let (x, y) = room.to_room(x, y);
                    pointer = Some((x, y));
                    pointer_seen = true;
                    if let Some(question) = last_bank_question.as_ref() {
                        if let Some(answer) = question.hit(x, y) {
                            last_bank_question = None;
                            flash = answer_bank_question(&machine, answer).or(flash);
                        }
                        continue;
                    }
                    if last_sample_songs
                        .take_if(|button| button.hit(x, y))
                        .is_some()
                    {
                        flash = add_sample_songs(&machine, &mut installer).or(flash);
                        continue;
                    }
                    bar_mode = Some(pointer_mode(
                        bar_mode,
                        songs.is_open() || queue_panel.is_open(),
                    ));
                    // Right-click anywhere in a desktop window toggles the Songs panel directly.
                    if mouse_btn == sdl3::mouse::MouseButton::Right && machine.display_panels() {
                        settings_open = false;
                        if songs.is_open() {
                            songs.close();
                        } else {
                            show_queue = false;
                            queue_panel.close();
                            songs.open(&api, &runtime, true);
                        }
                        continue;
                    }
                    // An open Settings popup menu on the bottom toolbar takes the click first.
                    if settings_open && let Some(bar) = last_bar.as_ref() {
                        let words = km_display::words::messages(machine.locale());
                        bar_until = Some(Instant::now() + BAR_LINGER);
                        match bar.hit_with_text(x, y, fonts.ui_for(bar.scale()), words, theme.ui())
                        {
                            Some(km_display::BarHit::InstallPackage) => {
                                settings_open = false;
                                trigger_install_package(canvas.window(), &choosing, &opened_tx);
                            }
                            Some(km_display::BarHit::SetUp) => {
                                settings_open = false;
                                trigger_open_setup(&api, &opened_tx);
                            }
                            _ => {
                                settings_open = false;
                            }
                        }
                        continue;
                    }
                    // The Songs panel takes clicks while open, ahead of the bar and keypad.
                    if let Some(panel) = last_songs_panel.as_ref() {
                        songs.clear_focus();
                        let words = km_display::words::messages(machine.locale());
                        if let Some(hit) = panel.hit_with_text(
                            x,
                            y,
                            fonts.ui_for(panel.scale()),
                            words,
                            theme.ui(),
                        ) {
                            if songs.handle_hit(hit, y, panel, &api, &runtime) {
                                show_queue = false;
                                queue_panel.open();
                            }
                            continue;
                        }
                        let b = panel.bounds();
                        if x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h {
                            continue;
                        }
                    }
                    // The Queue panel takes clicks while open, ahead of the bar and keypad.
                    if let Some(panel) = last_queue_panel.as_ref() {
                        queue_panel.clear_focus();
                        let words = km_display::words::messages(machine.locale());
                        if let Some(hit) = panel.hit(x, y, words, theme.ui()) {
                            if queue_panel.handle_hit(hit, y, panel, &api, &runtime)
                                == crate::queue_panel::QueueAction::OpenSongs
                            {
                                songs.open(&api, &runtime, true);
                            }
                            continue;
                        }
                        let b = panel.bounds();
                        if x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h {
                            continue;
                        }
                    }
                    // The bottom toolbar takes clicks when visible (playing or idle).
                    if let Some(bar) = last_bar.as_ref() {
                        bar_focus = None;
                        bar_seek_active = false;
                        bar_until = Some(Instant::now() + BAR_LINGER);
                        let words = km_display::words::messages(machine.locale());
                        if let Some(hit) =
                            bar.hit_with_text(x, y, fonts.ui_for(bar.scale()), words, theme.ui())
                        {
                            bar_tooltip.clear();
                            match hit {
                                km_display::BarHit::Seek => {
                                    if last_duration_ms > 0 {
                                        seek_drag = Some(seek_ms_for(bar, x, last_duration_ms));
                                    }
                                }
                                km_display::BarHit::Command(DisplayAction::ToggleQueue) => {
                                    settings_open = false;
                                    if queue_panel.is_open() {
                                        queue_panel.close();
                                    } else {
                                        songs.close();
                                        show_queue = false;
                                        queue_panel.open();
                                    }
                                }
                                km_display::BarHit::Songs => {
                                    settings_open = false;
                                    if songs.is_open() {
                                        songs.close();
                                    } else if machine.display_panels() {
                                        show_queue = false;
                                        queue_panel.close();
                                        songs.open(&api, &runtime, true);
                                    }
                                }
                                km_display::BarHit::Settings => {
                                    settings_open = !settings_open;
                                }
                                km_display::BarHit::InstallPackage => {
                                    settings_open = false;
                                    trigger_install_package(canvas.window(), &choosing, &opened_tx);
                                }
                                km_display::BarHit::SetUp => {
                                    settings_open = false;
                                    trigger_open_setup(&api, &opened_tx);
                                }
                                km_display::BarHit::SettingsClose => {
                                    settings_open = false;
                                }
                                _ => {
                                    handle_bar_hit(
                                        &api,
                                        &machine,
                                        &mut entry,
                                        &mut show_queue,
                                        hit,
                                    );
                                }
                            }
                            continue;
                        }
                        if bar.contains(x, y) {
                            continue;
                        }
                    }
                    // Somebody at the machine, whether or not the press lands on a touch target —
                    // so the position bar comes back even where `display.keypad` has left `press`
                    // nothing to hit.
                    position_until = Some(Instant::now() + POSITION_LINGER);
                    if let Some(action) =
                        press(keypad_cache.keypad(), x, y, &mut strip_until, config.keypad)
                        && handle(
                            &machine,
                            &mut entry,
                            &mut walls,
                            &mut show_connect,
                            &mut show_queue,
                            action,
                        )
                    {
                        break 'running;
                    }
                }
                SdlEvent::MouseButtonUp { x, y, which, .. } if which != TOUCH_MOUSEID => {
                    if songs.is_thumb_dragging() {
                        songs.end_thumb_drag();
                    }
                    if queue_panel.is_thumb_dragging() {
                        queue_panel.end_thumb_drag();
                    }
                    if let Some(ms) = seek_drag.take() {
                        let target_ms = if let Some(bar) = last_bar.as_ref()
                            && last_duration_ms > 0
                        {
                            let (px, py) = window_to_pixels(x, y, density);
                            let (rx, _) = room.to_room(px, py);
                            seek_ms_for(bar, rx, last_duration_ms)
                        } else {
                            ms
                        };
                        commit_seek(&api, &mut entry, target_ms);
                        bar_until = Some(Instant::now() + BAR_LINGER);
                    }
                }
                // ...while touch coordinates are normalized 0..1 instead, which is the whole reason
                // these are two arms. Treating a finger's x as a pixel would put every touch in the
                // top-left corner, and on Android touch is the only input there is.
                SdlEvent::FingerDown {
                    x,
                    y,
                    touch_id,
                    finger_id,
                    ..
                } if touch_id != MOUSE_TOUCHID => {
                    keypad_cache.clear_focus();
                    songs.clear_focus();
                    queue_panel.clear_focus();
                    bar_focus = None;
                    bar_seek_active = false;
                    bar_mode = Some(km_display::UiMode::Touch);
                    // The mouse arm's reasoning, one input over.
                    position_until = Some(Instant::now() + POSITION_LINGER);
                    // Into the room, as the mouse's press is, after the scale to pixels.
                    let (x, y) = room.to_room(x * width as f32, y * height as f32);
                    if let Some(question) = last_bank_question.as_ref() {
                        top_swipe.cancel();
                        if let Some(answer) = question.hit(x, y) {
                            last_bank_question = None;
                            flash = answer_bank_question(&machine, answer).or(flash);
                        }
                        continue;
                    }
                    if last_sample_songs
                        .take_if(|button| button.hit(x, y))
                        .is_some()
                    {
                        top_swipe.cancel();
                        flash = add_sample_songs(&machine, &mut installer).or(flash);
                        continue;
                    }
                    if last_songs_panel.is_none()
                        && last_queue_panel.is_none()
                        && machine.display_panels()
                    {
                        top_swipe.begin(finger_id, x, y, room.h as f32);
                    } else {
                        top_swipe.cancel();
                    }
                    if let Some(panel) = last_songs_panel.as_ref() {
                        let words = km_display::words::messages(machine.locale());
                        if let Some(popup) =
                            panel.popup(fonts.ui_for(panel.scale()), words, theme.ui())
                        {
                            if let Some(hit) = popup.hit(x, y) {
                                let _ = songs.handle_hit(hit, y, panel, &api, &runtime);
                            }
                            continue;
                        }
                        let vp = panel.viewport();
                        if x >= vp.x && x < vp.x + vp.w && y >= vp.y && y < vp.y + vp.h {
                            songs.begin_touch(y, panel);
                            songs_touch_down = Some((x, y));
                            continue;
                        }
                        if let Some(hit) = panel.hit(x, y, words, theme.ui()) {
                            if songs.handle_hit(hit, y, panel, &api, &runtime) {
                                show_queue = false;
                                queue_panel.open();
                            }
                            continue;
                        }
                        let b = panel.bounds();
                        if x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h {
                            continue;
                        }
                    }
                    if let Some(panel) = last_queue_panel.as_ref() {
                        let words = km_display::words::messages(machine.locale());
                        let vp = panel.viewport();
                        if x >= vp.x && x < vp.x + vp.w && y >= vp.y && y < vp.y + vp.h {
                            queue_panel.begin_touch(y, panel);
                            queue_touch_down = Some((x, y));
                            continue;
                        }
                        if let Some(hit) = panel.hit(x, y, words, theme.ui()) {
                            if queue_panel.handle_hit(hit, y, panel, &api, &runtime)
                                == crate::queue_panel::QueueAction::OpenSongs
                            {
                                songs.open(&api, &runtime, false);
                            }
                            continue;
                        }
                        let b = panel.bounds();
                        if x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h {
                            continue;
                        }
                    }
                    if let Some(bar) = last_bar.as_ref() {
                        bar_until = Some(Instant::now() + BAR_LINGER);
                        let words = km_display::words::messages(machine.locale());
                        if let Some(hit) =
                            bar.hit_with_text(x, y, fonts.ui_for(bar.scale()), words, theme.ui())
                        {
                            match hit {
                                km_display::BarHit::Seek => {
                                    if last_duration_ms > 0 {
                                        seek_drag = Some(seek_ms_for(bar, x, last_duration_ms));
                                    }
                                }
                                km_display::BarHit::Command(DisplayAction::ToggleQueue) => {
                                    settings_open = false;
                                    if queue_panel.is_open() {
                                        queue_panel.close();
                                    } else {
                                        songs.close();
                                        show_queue = false;
                                        queue_panel.open();
                                    }
                                }
                                km_display::BarHit::Songs => {
                                    settings_open = false;
                                    if songs.is_open() {
                                        songs.close();
                                    } else if machine.display_panels() {
                                        show_queue = false;
                                        queue_panel.close();
                                        songs.open(&api, &runtime, false);
                                    }
                                }
                                km_display::BarHit::Settings => {
                                    settings_open = !settings_open;
                                }
                                km_display::BarHit::InstallPackage => {
                                    settings_open = false;
                                    trigger_install_package(canvas.window(), &choosing, &opened_tx);
                                }
                                km_display::BarHit::SetUp => {
                                    settings_open = false;
                                    trigger_open_setup(&api, &opened_tx);
                                }
                                km_display::BarHit::SettingsClose => {
                                    settings_open = false;
                                }
                                _ => {
                                    handle_bar_hit(
                                        &api,
                                        &machine,
                                        &mut entry,
                                        &mut show_queue,
                                        hit,
                                    );
                                }
                            }
                            continue;
                        }
                        if bar.contains(x, y) {
                            continue;
                        }
                    } else if last_playing && machine.display_panels() {
                        // First tap over a playing song reveals the transport bar.
                        bar_until = Some(Instant::now() + BAR_LINGER);
                        continue;
                    }
                    if let Some(action) =
                        press(keypad_cache.keypad(), x, y, &mut strip_until, config.keypad)
                    {
                        if handle(
                            &machine,
                            &mut entry,
                            &mut walls,
                            &mut show_connect,
                            &mut show_queue,
                            action,
                        ) {
                            break 'running;
                        }
                    } else if !last_playing && machine.display_panels() {
                        // Tapping empty space on the idle screen reveals the compact bottom toolbar
                        // (Songs, Queue, Settings cog).
                        bar_until = Some(Instant::now() + BAR_LINGER);
                    }
                }
                SdlEvent::FingerMotion {
                    x,
                    y,
                    touch_id,
                    finger_id,
                    ..
                } if touch_id != MOUSE_TOUCHID => {
                    if !songs.is_open() && !queue_panel.is_open() && machine.display_panels() {
                        let (rx, ry) = room.to_room(x * width as f32, y * height as f32);
                        if top_swipe.motion(finger_id, rx, ry, room.h as f32) {
                            bar_mode = Some(km_display::UiMode::Touch);
                            show_queue = false;
                            queue_panel.close();
                            songs.open(&api, &runtime, false);
                            continue;
                        }
                    }
                    if songs_touch_down.is_some()
                        && let Some(panel) = last_songs_panel.as_ref()
                    {
                        let (_, ry) = room.to_room(x * width as f32, y * height as f32);
                        songs.move_touch(ry, panel);
                        continue;
                    }
                    if queue_touch_down.is_some()
                        && let Some(panel) = last_queue_panel.as_ref()
                    {
                        let (_, ry) = room.to_room(x * width as f32, y * height as f32);
                        queue_panel.move_touch(ry, panel);
                        continue;
                    }
                    if seek_drag.is_some()
                        && let Some(bar) = last_bar.as_ref()
                        && last_duration_ms > 0
                    {
                        let (rx, _) = room.to_room(x * width as f32, y * height as f32);
                        seek_drag = Some(seek_ms_for(bar, rx, last_duration_ms));
                        bar_until = Some(Instant::now() + BAR_LINGER);
                    }
                }
                SdlEvent::FingerUp {
                    x,
                    y,
                    touch_id,
                    finger_id,
                    ..
                } if touch_id != MOUSE_TOUCHID => {
                    top_swipe.end(finger_id);
                    if let Some((tx, ty)) = songs_touch_down.take() {
                        let was_drag = songs.end_touch();
                        if !was_drag && let Some(panel) = last_songs_panel.as_ref() {
                            let words = km_display::words::messages(machine.locale());
                            if let Some(hit) = panel.hit(tx, ty, words, theme.ui())
                                && songs.handle_hit(hit, ty, panel, &api, &runtime)
                            {
                                show_queue = false;
                                queue_panel.open();
                            }
                        }
                        continue;
                    }
                    if let Some((tx, ty)) = queue_touch_down.take() {
                        let was_drag = queue_panel.end_touch();
                        if !was_drag && let Some(panel) = last_queue_panel.as_ref() {
                            let words = km_display::words::messages(machine.locale());
                            if let Some(hit) = panel.hit(tx, ty, words, theme.ui())
                                && queue_panel.handle_hit(hit, ty, panel, &api, &runtime)
                                    == crate::queue_panel::QueueAction::OpenSongs
                            {
                                songs.open(&api, &runtime, false);
                            }
                        }
                        continue;
                    }
                    if let Some(ms) = seek_drag.take() {
                        let target_ms = if let Some(bar) = last_bar.as_ref()
                            && last_duration_ms > 0
                        {
                            let (rx, _) = room.to_room(x * width as f32, y * height as f32);
                            seek_ms_for(bar, rx, last_duration_ms)
                        } else {
                            ms
                        };
                        commit_seek(&api, &mut entry, target_ms);
                        bar_until = Some(Instant::now() + BAR_LINGER);
                    }
                }
                // A package dragged onto the window. SDL sends one of these per file, bracketed by
                // `DropBegin` and `DropComplete`, and neither bracket is needed here: each file is
                // handled on its own and the worker takes them in order.
                //
                // Nothing is installed on this thread. `Catalog::install` holds the library's
                // mutex for a whole transaction, which is seconds for a large package — long enough
                // to stop the picture mid-song. The worker does the work and this loop reads what it
                // has to say once a frame.
                SdlEvent::DropFile { filename, .. } => {
                    let path = dropped_path(&filename);
                    tracing::info!(path = %path.display(), "a file was dropped on the window");
                    // A refusal comes straight back — a file that is not a package, or too many at
                    // once — so that it is on screen before the queue ahead of it has moved.
                    if let Some(refused) = installer.submit(path) {
                        flash = Some(Flashed::from(refused));
                    }
                }
                _ => {}
            }
        }

        // A package chosen in a file browser takes the dropped file's route: the iOS shell's, or the
        // one the window's Menu opens on Windows and macOS.
        for path in crate::opened::take_opened() {
            if let Some(refused) = installer.submit(path) {
                flash = Some(Flashed::from(refused));
            }
        }

        // The Android, iOS, or headset shell asked to open the native Songs panel.
        if crate::opened::take_open_songs() && machine.display_panels() {
            top_swipe.cancel();
            show_queue = false;
            queue_panel.close();
            bar_mode.get_or_insert(km_display::UiMode::Touch);
            songs.open(&api, &runtime, false);
        }

        // -- packages dropped on the window --------------------------------------------------------
        //
        // Drained rather than read once: an install reports twice (started, then finished) and a
        // burst of drops reports twice each, and only the newest is worth screen space. Never blocks
        // — `poll` is a `try_recv`.
        while let Some(status) = installer.poll() {
            flash = Some(Flashed::from(status));
        }

        // -- and the bank a setup program asked for -----------------------------------------------
        //
        // At most one sentence per frame and usually none: the machine's poll loop leaves the newest
        // here and this takes it. Only ever set on the first start after an install where somebody
        // ticked the box, so on every other run this is one lock and nothing.
        if let Some(notice) = machine.take_first_run_notice() {
            flash = Some(Flashed::from(notice));
        }

        // -- and a song library that stopped answering --------------------------------------------
        //
        // A song that ended early or was skipped because of it. One atomic, and on the machine's own
        // songs never anything else.
        // A number typed on the keypad, fetched from the library on a thread of its own: said while
        // it fetches, and its refusal shown where it was typed once the library answers. The flash
        // is renewed each frame, so it goes within a moment of the fetch ending. It takes the place
        // of nothing but itself: work still under way holds its flash with no end, and a result
        // stays up for its time.
        if let Some(number) = machine.keypad_fetching()
            && flash.as_ref().is_none_or(|shown| {
                shown.kind == km_display::FlashKind::Working && shown.until.is_some()
            })
        {
            let words = km_display::words::messages(machine.locale());
            flash = Some(Flashed {
                text: words
                    .msg_with(
                        km_display::words::LIBRARY_FETCHING,
                        &[("number", number.to_string().into())],
                    )
                    .into_owned(),
                kind: km_display::FlashKind::Working,
                until: Some(Instant::now() + Duration::from_millis(400)),
            });
        }
        if let Some(refusal) = machine.take_keypad_refusal() {
            entry.show_message(refusal);
        }

        if machine.take_library_notice() {
            let words = km_display::words::messages(machine.locale());
            flash = Some(Flashed {
                text: words
                    .msg(km_display::words::LIBRARY_STOPPED_ANSWERING)
                    .into_owned(),
                kind: km_display::FlashKind::Failed,
                until: Some(Instant::now() + FLASH_FAILED),
            });
        }

        // -- and F10 ------------------------------------------------------------------------------
        //
        // Only failures arrive here: a folder that opened is a file manager window in front of the
        // machine, which says it better than a line of text could. `try_recv` in a loop, for the
        // same reason the drain above is one -- and never `recv`, which would park the display
        // thread for the length of a song.
        while let Ok(reason) = opened_rx.try_recv() {
            flash = Some(Flashed {
                text: reason,
                kind: km_display::FlashKind::Failed,
                until: Some(Instant::now() + FLASH_FAILED),
            });
        }

        if flash.as_ref().is_some_and(Flashed::expired) {
            flash = None;
        }

        // -- the Settings popup, and the pointer --------------------------------------------------
        let menu_active = WINDOW_MENU || (cfg!(target_os = "linux") && pointer_seen);
        let settings_allowed = (menu_active && machine.window_menu())
            || cfg!(any(target_os = "android", target_os = "ios"));
        if settings_open && !settings_allowed {
            settings_open = false;
        }
        // The pointer follows the switch for the mode the window is in, and shows while the bottom
        // toolbar or an interactive panel is up whatever that says, because a control nobody can
        // point at is no control.
        if POINTER {
            let mouse = sdl.mouse();
            let switch = if is_fullscreen(&canvas) {
                cursor_fullscreen
            } else {
                cursor_windowed
            };
            let now_cursor = Instant::now();
            let bar_up = machine.display_panels()
                && bar_mode == Some(km_display::UiMode::Mouse)
                && (strip_pinned
                    || seek_drag.is_some()
                    || settings_open
                    || bar_until.is_some_and(|until| now_cursor < until));
            let cursor = cursor_shown(switch, bar_up || songs.is_open() || queue_panel.is_open());
            if mouse.is_cursor_showing() != cursor {
                mouse.show_cursor(cursor);
            }
        }

        // -- wallpaper ---------------------------------------------------------------------------
        // One picture at a time: a result that arrives while another is being sent waits in the
        // loader's channel for the next.
        if walls.uploading.is_none()
            && let Some(result) = walls.loader.poll()
        {
            let begun = result
                .map_err(|error| format!("could not decode a wallpaper: {error}"))
                .and_then(|image| {
                    Upload::begin(&creator, image)
                        .map_err(|error| format!("could not upload a wallpaper: {error}"))
                });
            match begun {
                Ok(upload) => walls.uploading = Some(upload),
                Err(error) => {
                    walls.pending = false;
                    tracing::warn!("{error}");
                    walls.schedule.abandon_change();
                }
            }
        }
        if let Some(upload) = walls.uploading.as_mut() {
            match upload.advance(UPLOAD_SLICE) {
                Ok(false) => {}
                Ok(true) => {
                    walls.pending = false;
                    let upload = walls.uploading.take().expect("an upload in progress");
                    let (texture, image) = upload.finish(config.frame_stats);
                    // Names a zipped image as `archive.zip/photo.jpg`, so the API says where it
                    // came from rather than just what it is called inside its archive.
                    let name = image.source.name();
                    // Whatever was still fading out has had its turn; without this it would be
                    // dropped and its texture left behind.
                    retire(walls.outgoing.take());
                    walls.outgoing = walls.current.take();
                    walls.current = Some(Wall { texture, name });
                    walls.schedule.start_crossfade();
                    machine.set_wallpaper_state(
                        walls.current.as_ref().map(|wall| wall.name.clone()),
                        walls.playlist.len(),
                        walls.problem(),
                        wall_source,
                    );
                }
                Err(error) => {
                    walls.pending = false;
                    tracing::warn!(%error, "could not upload a wallpaper");
                    if let Some(upload) = walls.uploading.take() {
                        upload.abandon();
                    }
                    walls.schedule.abandon_change();
                }
            }
        }

        let now = Instant::now();
        let delta = now.duration_since(last_frame);
        last_frame = now;

        // The keypad line's own deadline, and the fourth of this shape in this loop. It is a delta
        // rather than an `Instant` because `NumberEntry` is pure state and its tests say so exactly;
        // the wallpaper's schedule below takes the same one. Without it a message stayed until
        // somebody pressed a key that happened to clear it, which is how a refusal about a melody
        // channel was still on an idle screen long after the song it was about had ended.
        entry.tick(delta);

        // Before the tick below rather than inside it: the folder has to be right *before* anything
        // rescans, or the first refresh after an upload reads the old one and the picture appears a
        // cycle late.
        if machine.take_wallpaper_dir_stale() {
            let resolved = settings_wallpaper_dir(&machine);
            if resolved != wallpaper_dir {
                tracing::info!(
                    from = %wallpaper_dir.display(),
                    to = %resolved.display(),
                    "the wallpaper folder changed under the machine"
                );
                wallpaper_dir = resolved;
            }
        }

        // **Both are evaluated, and that is what `||` would not do.** Short-circuiting left the
        // request flag set on any frame the timer had already fired, so the next frame took it and
        // advanced the playlist a second time for one change — rare while only a person could ask,
        // and ordinary now that a song starting asks.
        let asked = machine.take_wallpaper_request();
        // **The slideshow's timer stops while a video or MP3+G picture covers it**, which is the
        // whole background (see `draw_live` below), so a change would be a decode nobody sees. An
        // ask still goes through: a song starting, or somebody pressing Next, wants the picture
        // the song will uncover. See `Schedule::tick_hidden`.
        #[cfg(feature = "video")]
        let covered = video.is_some() || cdg.is_some();
        #[cfg(not(feature = "video"))]
        let covered = cdg.is_some();
        let due = if covered {
            walls.schedule.tick_hidden(delta);
            false
        } else {
            walls.schedule.tick(delta)
        };
        if due || asked {
            // Stops the interval timing for as long as the decode is in flight. `tick` does this
            // for itself when it fires; a request from anywhere else needs telling.
            walls.schedule.change_now();
            // Rescanned each cycle so images can be added while the machine runs, on the rescan
            // thread: see `Rescan`. A change asked for while one is under way joins it.
            if !rescan.ask(machine.debug_wallpapers()) {
                tracing::warn!("the wallpaper rescan thread has stopped");
                walls.schedule.abandon_change();
            }
        }
        match rescan.take() {
            None => {}
            Some(Ok(Rescanned {
                dir,
                source,
                extra,
                playlist,
            })) => {
                // Only the directory, deliberately: `interval` and `crossfade` are baked into
                // `Schedule::new` and `fit`/`dim` into `Walls::start`, so re-reading those here
                // would be a behavior change beyond the bug.
                wall_source = source;
                if dir != config.wallpaper.dir {
                    tracing::info!(
                        from = %config.wallpaper.dir.display(),
                        to = %dir.display(),
                        rule = source.describe(),
                        "the wallpaper folder has changed"
                    );
                    config.wallpaper.dir = dir;
                }
                config.wallpaper.extra = extra;
                walls.playlist.refresh_from(playlist);
                walls.playlist.advance();
                if !walls.request(width, height) {
                    // Nothing was asked for — an empty folder, or a loader that has stopped. No
                    // result is coming, so nothing will end the wait, and the rescan lives on this
                    // same path: images dropped into an empty folder while the machine runs would
                    // never be noticed again.
                    walls.schedule.abandon_change();
                }
            }
            Some(Err(())) => {
                tracing::warn!("the wallpaper rescan thread stopped before it answered");
                walls.schedule.abandon_change();
            }
        }
        let presentation = walls.schedule.presentation();
        if !presentation.crossfading {
            retire(walls.outgoing.take());
        }

        // -- state -------------------------------------------------------------------------------
        // Copied once, at the top of the frame. Nothing below holds a lock.
        let mut snapshot = machine.snapshot();
        // Smoothed here and nowhere else: the engine, the API and the `lyric_line` events go on
        // reporting exactly what the audio has really reached. Same division as the lyric offset.
        let period_ms = machine.period_ms();
        let heard_lag_ms = machine.heard_lag_ms();
        let advancing = snapshot.transport == Transport::Playing;
        // Kept as reported, because the smoothed figure moves on its own between two reports.
        let reported_ms = snapshot.position_ms;
        let song = machine.current_lyric_song();
        let now_kind = snapshot.now_playing.as_ref().map(|now| now.kind);
        let adjustable = snapshot
            .now_playing
            .as_ref()
            .is_none_or(|now| now.adjustable);
        let is_midi = now_kind.is_some_and(|kind| kind.is_midi());
        // The tempo the song's clock runs at, which turns the wall-clock lag and offset into song
        // time. A recorded song with no stretcher runs at its own whatever the settings hold.
        let clock_ratio = if is_midi {
            snapshot.settings.tempo_ratio
        } else {
            drawn_adjustments(adjustable, &snapshot.settings).1
        };
        // Then moved back to what the room is hearing, so the words, a video's picture, an MP3+G
        // disc's picture and the bar all follow the sound rather than the rendering. At a lag of 0
        // -- ALSA, Tizen, a backend that reports nothing -- this is the smoothed position unchanged.
        snapshot.position_ms = heard_position_ms(
            ms_clock.smooth(snapshot.position_ms, period_ms, advancing, now),
            heard_lag_ms,
            clock_ratio,
        );

        // **The window says what is playing**, which is the one thing about this machine an
        // operating system will draw for a program that is behind another window. Pushed from here
        // because the window belongs to this loop and nothing outside it holds a handle.
        if title_changed(&titled, snapshot.now_playing.as_ref()) {
            let wanted = match snapshot.now_playing.as_ref() {
                Some(now) => song_window_title(&now.title, now.artist.as_deref(), &base_title),
                None => base_title.clone(),
            };
            // Warned about rather than propagated, as `set_window_icon` and `apply_fullscreen`
            // treat their own failures: the only way this fails is a title carrying an interior
            // NUL, and a machine that stops singing over its own window furniture is worse than one
            // whose taskbar button is a version behind.
            if let Err(error) = canvas.window_mut().set_title(&wanted) {
                tracing::warn!(%error, "could not put the song on the window title");
            }
            titled = snapshot
                .now_playing
                .as_ref()
                .map(|now| (now.title.clone(), now.artist.clone()));
            // **A song beginning raises the bar, and this raise is what makes the window at the
            // start of a song true.** `now_playing` arrives here from the locked state on the frame
            // a song is loaded, while `position_ms` comes from an atomic the audio callback alone
            // writes — so until the device reports, the frame holds the new song's length beside
            // the position of the song before it, and a window read off that pair answers about
            // neither. Six seconds covers it: a queue advance costs one device period, and a device
            // reopening after an idle gap has four seconds of `OPEN_RETRIES` to get there.
            //
            // `None` where the deck emptied, so a deadline never outlives the song that raised it.
            //
            // Its blind spot is a second song with the same title and artist, whose bar waits for a
            // key press — cheaper than a second notion of *a song changed* in this loop.
            position_until = snapshot
                .now_playing
                .is_some()
                .then(|| Instant::now() + POSITION_LINGER);
            // The same frames, for the queue overlay: a wait read off that pair is wrong for
            // every entry at once.
            stale_position = snapshot.now_playing.is_some().then_some(reported_ms);
        }
        if position_is_fresh(stale_position, reported_ms) {
            stale_position = None;
        }

        let queue = machine.queue();
        let requests_waiting = machine.requests_waiting();
        // The PIN comes from settings rather than from the API's `ConnectInfo`, because it is
        // deliberately not on the wire: `/discover` says only *that* a machine is on a factory
        // password, never which one. The screen is the one place it belongs.
        let factory_pin = machine.factory_pin();
        let connect = crate::connect::to_display(&api.connect_info(), factory_pin.as_deref());

        if let Some(song) = &song
            && song.beat_us() != loaded_beat_us
        {
            // The lyric view's lead-in is measured in beats, so it has to be rebuilt per song.
            loaded_beat_us = song.beat_us();
            view = LyricView::for_beat_us(song.beat_us());
        }

        let info = snapshot.now_playing.as_ref().map(|now| SongInfo {
            number: match &now.origin {
                km_api::machine::Origin::Catalog { number, .. } => Some(*number),
                km_api::machine::Origin::File { .. } => None,
                // Shown, so somebody who likes what the machine picked for itself can write the
                // number down — which is the whole reason a demo names its songs at all.
                km_api::machine::Origin::Demo { number } => Some(*number),
            },
            title: now.title.clone(),
            artist: now.artist.clone(),
            // Turned into a word here rather than in `km-display`, which would otherwise need a
            // dependency on `km-kmpkg` purely to look up a name. A code this build does not know
            // — from a package written by a later one — resolves to `None` and is simply not drawn,
            // which is better than putting `xx` on a television.
            language: now
                .language
                .as_deref()
                .and_then(km_kmpkg::Language::parse)
                .map(|language| language.name().to_owned()),
        });
        let next_song = queue.first().map(km_queue::QueueEntry::song_label);
        // Resolved here rather than in `km-display`, the same seam `language` and the bank label
        // use. The sentence has to carry the instruction as well as the state: a demo song has no
        // queue entry to run out, so waiting for it to end is not the answer and skipping is.
        let demo = snapshot
            .now_playing
            .as_ref()
            .filter(|now| matches!(now.origin, km_api::machine::Origin::Demo { .. }))
            .map(|_| DEMO_LABEL);
        // What the view indexes into and the frame draws from, so the two have to be this one.
        let shown = shown_lyrics.timeline(song.as_ref(), &fonts, theme.lyric_width_px(room.w));
        let lyrics = match (&song, snapshot.transport) {
            (Some(song), Transport::Playing | Transport::Paused) => {
                // The one place the display offset is applied. It shifts the tick this screen draws
                // from and nothing else: the engine's position, the audio and the `lyric_line`
                // events the API publishes all keep the true one. At the default of 0 this is the
                // published tick unchanged.
                // Smoothed for the same reason and by the same means as `position_ms` above: this
                // is the counter the wipe actually rides on, and it steps once per audio callback.
                // An UltraStar song's clock is the audio's, already smoothed and already moved back
                // by the heard lag, which its millisecond tempo map turns into ticks. That clock runs
                // at the song's tempo, so the offset is scaled by the tempo the song is playing at.
                // A MIDI song's tick is the engine's own, so the lag is folded into its shift.
                let (now_us, shift_ms) = if is_midi {
                    let ticks = tick_clock.smooth(
                        machine.engine().position_ticks(),
                        period_ms,
                        advancing,
                        now,
                    );
                    (
                        song.tempo_map.tick_to_us(ticks),
                        lyric_shift_ms(snapshot.settings.lyric_offset_ms, heard_lag_ms),
                    )
                } else {
                    (
                        u64::from(snapshot.position_ms) * 1_000,
                        i32::from(snapshot.settings.lyric_offset_ms),
                    )
                };
                let shifted_us = km_display::lyrics::shift_us(now_us, shift_ms, clock_ratio);
                view.frame(shown.unwrap_or(&song.lyrics), shifted_us)
            }
            _ => Default::default(),
        };

        // The number pad stands on the idle screen the way a front panel does, but only where there
        // is no keyboard to type a number on — Android by default, and anywhere `display.number_pad`
        // asks for it. The transport strip is not conditioned on that and appears on every platform,
        // for a few seconds after a press, because it sits over the lyrics.
        let playing = snapshot.now_playing.is_some();
        // Whether the song brings its own words with it: a video or an MP3+G song, whose words are
        // in its picture. A MIDI or an UltraStar song has a timeline the machine draws instead.
        let has_own_picture = now_kind.is_some_and(|kind| !kind.draws_words());
        let melody_available = snapshot
            .now_playing
            .as_ref()
            .is_some_and(|now| now.melody_channel.is_some());
        // One instant for both deadlines, so a single frame cannot answer two questions from two
        // clocks.
        let deadline_now = Instant::now();
        let strip_visible = strip_visible(strip_pinned, strip_until, deadline_now);
        // Asked each frame rather than hoisted before the loop, because unlike the font paths and
        // `frame_stats` this one changes while the machine runs — that is the whole point of it.
        // `None` on every machine whose `debug.soundfonts` is empty, which costs one uncontended
        // lock and no allocation.
        let soundfont_label = machine.debug_soundfont_label();
        // **Both areas are named at once**, which is what retired the arbitration that used to
        // stand here: the slot held one sentence, so a package problem had to beat a sound one to
        // reach it and a machine with both said only half of what was wrong. A count and a list have
        // room for both.
        //
        // Not drawn with a flash, though. They share the top of the idle screen, and two sentences
        // in one place read as one sentence — the same reason a dialled title is never drawn beside
        // an error. The flash wins because it is the newer of the two and it is about something the
        // person standing there has just done; this line is standing and comes back when the flash
        // goes.
        //
        // It is also the honest ordering for the case that matters most: a package that will not
        // install produces a *flash* saying why, and leaving the standing line above it would put a
        // count and a reason on screen about the same file, in two different voices.
        // A kept evening that waits says so in the same place, and a newer flash wins over it for
        // the same reason. It stands for as long as the machine waits, so it has no deadline.
        let kept_evening = machine.kept_evening_waiting();
        if kept_evening.is_none() {
            new_evening.withdraw();
        }
        let kept_evening_line = kept_evening.map(|(songs, singers)| {
            kept_evening_line(songs, singers, new_evening.asked(Instant::now()))
        });
        let faults = if flash.is_none() && kept_evening_line.is_none() {
            faults(&machine)
        } else {
            km_display::Faults::default()
        };
        // Read only while idle, because that is the only screen it is drawn on: during a song this
        // would be a library read per frame for something nobody can see. A song's frames carry
        // the last answer instead, which reads nothing, so `km-display` can keep the line's texture
        // cached for the idle screen the song ends on.
        let catalog = if playing {
            summary_cache.held()
        } else {
            summary_cache.get(&machine)
        };

        // Asked every frame, because nothing else says when it moved: a phone turned the other way
        // up keeps its size and moves the notch to the other side, and SDL's own event for that
        // reaches this binding as nothing. It is a rect copied out of the window, so it costs no
        // more than reading the size.
        room = safe_room(&canvas, width, height);
        display_scale = canvas.window().display_scale();
        // Rebuilding opens font files, which this thread is otherwise careful never to do — but the
        // room's height moves only on a resize or a rotation, and the guard means a drag does it
        // once rather than per frame. The alternative is visible: leaving fullscreen would draw
        // glyphs sized for the big screen into the small one.
        let wanted = font_sizes_for(&theme, room.h, touch_growth(room.h, display_scale));
        if wanted != font_sizes {
            match Fonts::discover(
                &ttf,
                config.font.as_deref(),
                config.bundled_font.as_deref(),
                config.font_cjk.as_deref(),
                with_cjk,
                &theme,
                room.h,
            )
            .and_then(|fonts| fonts.with_touch_growth(&ttf, touch_growth(room.h, display_scale)))
            {
                Ok(rebuilt) => {
                    fonts = rebuilt;
                    font_sizes = wanted;
                    // **The one thing the cache cannot work out for itself.** Its keys carry the
                    // address of the font that drew each string, and dropping the old faces frees
                    // addresses that the new ones can be handed straight back — so without this the
                    // next frame would draw the old size's glyphs from a stale entry and look almost
                    // right. See `TextCache`'s `Key`.
                    text_cache.clear();
                }
                // Keep the old fonts. Wrongly sized text beats ending the singing. Said once per
                // size rather than once per frame: the sizes it failed for are taken as built.
                Err(error) => {
                    font_sizes = wanted;
                    tracing::warn!(%error, height = room.h, "could not resize the fonts");
                }
            }
        }

        let dt = deadline_now.saturating_duration_since(last_loop_at);
        last_loop_at = deadline_now;
        bar_tooltip.advance(dt);
        if !machine.display_panels() {
            if songs.is_open() {
                songs.close();
            }
            if queue_panel.is_open() {
                queue_panel.close();
            }
        }
        songs.poll();
        songs.check_auto_hide(Instant::now());
        if let Some(err) = songs.take_error() {
            entry.show_message(err);
        }
        queue_panel.poll();
        if let Some(err) = queue_panel.take_error() {
            entry.show_message(err);
        }
        songs.advance_blink(dt);
        songs.sync_text_input(&mut text_input_host, &text_util, canvas.window());

        let use_bar = machine.display_panels() && bar_mode.is_some();
        if !playing || !use_bar {
            seek_drag = None;
        }

        let keypad = keypad_cache.get(
            &theme,
            room.w,
            room.h,
            playing,
            melody_available,
            keypad_visible(
                config.keypad,
                config.number_pad,
                playing,
                !use_bar && strip_visible,
            ),
        );

        // Read once: the bar's own length and the window that decides whether it is drawn are the
        // same fact, and two readings of it could disagree about the song within one frame.
        let duration_ms = snapshot
            .now_playing
            .as_ref()
            .map_or(0, |now| now.duration_ms);
        let adjustments = drawn_adjustments(adjustable, &snapshot.settings);
        // Asked with the frame's one instant, so the card's opacity and the two deadlines above
        // answer from the same clock.
        let announced = machine.announcement_card(deadline_now);
        let show_songs = machine.display_panels();
        let show_settings = settings_allowed && bar_mode != Some(km_display::UiMode::Tv);
        if !show_settings {
            settings_open = false;
        }
        let bar_visible = use_bar
            && announced.is_none()
            && if playing {
                strip_pinned
                    || !advancing
                    || seek_drag.is_some()
                    || bar_seek_active
                    || settings_open
                    || bar_until.is_some_and(|until| deadline_now < until)
            } else {
                !songs.is_open()
                    && !queue_panel.is_open()
                    && (settings_open || bar_until.is_some_and(|until| deadline_now < until))
            };
        if !bar_visible {
            bar_tooltip.clear();
            bar_focus = None;
            bar_seek_active = false;
            settings_open = false;
        }
        let transport_bar = bar_visible.then(|| {
            let mode = bar_mode.unwrap_or(km_display::UiMode::Mouse);
            km_display::TransportBar::with_scale(
                room.w as f32,
                room.h as f32,
                km_display::TransportBarState {
                    has_song: playing,
                    playing: advancing,
                    position_ms: seek_drag.unwrap_or(snapshot.position_ms),
                    duration_ms,
                    seeking: seek_drag.is_some() || bar_seek_active,
                    adjustable,
                    transpose: adjustments.0,
                    tempo_ratio: adjustments.1,
                    melody: snapshot.now_playing.as_ref().and_then(|now| {
                        now.melody_channel.map(|_| snapshot.settings.melody_enabled)
                    }),
                    queue_open: show_queue || queue_panel.is_open(),
                    songs_open: songs.is_open(),
                    show_songs,
                    show_settings,
                    settings_open,
                    key_hints: KEY_HINTS && mode == km_display::UiMode::Mouse,
                    locale: machine.locale(),
                    focus: bar_focus,
                },
                (mode == km_display::UiMode::Mouse)
                    .then_some(pointer)
                    .flatten(),
                (mode == km_display::UiMode::Mouse && seek_drag.is_none() && !settings_open)
                    .then(|| bar_tooltip.visible().copied())
                    .flatten(),
                km_display::ui_scale(room.h as f32, display_scale, mode),
            )
        });
        last_bar = transport_bar.clone();
        let songs_mode = bar_mode.unwrap_or(km_display::UiMode::Mouse);
        let mut queued_codes = std::collections::HashSet::with_capacity(queue.len() + 1);
        if let Some(now) = snapshot.now_playing.as_ref()
            && let km_api::machine::Origin::Catalog { number, .. } = now.origin
        {
            queued_codes.insert(number);
        }
        for q in &queue {
            queued_codes.insert(q.number);
        }
        let songs_panel = songs.build_panel(
            (room.w as f32, room.h as f32),
            playing,
            (songs_mode == km_display::UiMode::Mouse)
                .then_some(pointer)
                .flatten(),
            km_display::ui_scale(room.h as f32, display_scale, songs_mode),
            &queued_codes,
            km_display::words::messages(machine.locale()),
        );
        last_songs_panel = songs_panel.clone();
        let remaining_ms = if playing {
            km_queue::wait::remaining_ms(snapshot.position_ms, duration_ms)
        } else {
            0
        };
        let built_queue_panel = queue_panel.build_panel(
            room.w as f32,
            room.h as f32,
            playing,
            remaining_ms,
            queue.clone(),
            config.remote_served,
            &api,
            (songs_mode == km_display::UiMode::Mouse)
                .then_some(pointer)
                .flatten(),
            km_display::ui_scale(room.h as f32, display_scale, songs_mode),
        );
        last_queue_panel = built_queue_panel.clone();
        last_duration_ms = duration_ms;
        last_playing = playing;

        // The question about the recommended bank: on the idle screen, while nothing else there has
        // the keys. A song, an open panel, a number half typed and a kept evening come first, and
        // it is back after them.
        last_bank_question = machine
            .soundfont_question()
            .filter(|_| {
                !playing
                    && !songs.is_open()
                    && !queue_panel.is_open()
                    && !settings_open
                    && entry.digits().is_empty()
                    && machine.kept_evening_waiting().is_none()
            })
            .map(|bank| {
                let mode = bar_mode.unwrap_or(QUESTION_MODE);
                let scale = km_display::ui_scale(room.h as f32, display_scale, mode);
                km_display::BankQuestion::with_text(
                    (room.w as f32, room.h as f32),
                    scale,
                    &km_display::BankQuestionWords::new(
                        km_display::words::messages(machine.locale()),
                        &crate::soundfont::bank_name(std::path::Path::new(bank.name)),
                        crate::firstrun::download_megabytes(bank),
                        &crate::firstrun::license_name(bank),
                    ),
                    bank_answer,
                    (mode == km_display::UiMode::Mouse)
                        .then_some(pointer)
                        .flatten(),
                    fonts.ui_for(scale),
                )
            });

        // The sample songs: a button on the idle screen of a phone with no songs. The question above
        // comes first, and so does everything that would cover the button or use its place.
        last_sample_songs = (samples_offered
            && summary_cache
                .held()
                .is_some_and(|summary| summary.songs == 0)
            && last_bank_question.is_none()
            && !playing
            && !songs.is_open()
            && !queue_panel.is_open()
            && !settings_open
            && entry.digits().is_empty()
            && entry.message().is_none()
            && !installer.is_busy()
            && *machine.mode() == crate::settings::Mode::Local)
            .then(|| {
                let mode = bar_mode.unwrap_or(QUESTION_MODE);
                let scale = km_display::ui_scale(room.h as f32, display_scale, mode);
                km_display::SampleSongs::with_text(
                    (room.w as f32, room.h as f32),
                    scale,
                    km_display::words::messages(machine.locale()),
                    (mode == km_display::UiMode::Mouse)
                        .then_some(pointer)
                        .flatten(),
                    fonts.ui_for(scale),
                )
            });

        let frame = Frame {
            // Read per frame rather than off `config`, so the /admin/ picker takes effect on the
            // next frame rather than on the next start. `Machine::locale` exists for this.
            locale: machine.locale(),
            screen: if playing {
                Screen::Playing
            } else {
                Screen::Idle
            },
            song: info.as_ref(),
            timeline: shown,
            lyrics,
            picture: has_own_picture,
            // Never under the card, and suppressed while the interactive transport bar is up
            // (the bar already carries the seek slider and timestamps along the bottom).
            show_position: announced.is_none()
                && transport_bar.is_none()
                && position_visible(
                    position_wanted(strip_pinned, position_until, deadline_now),
                    // A song that has stopped keeps its bar for as long as it is stopped: the position
                    // stops advancing with it, so the window cannot answer for it, and a room that
                    // paused to fetch a drink is the room most likely to be asking. Gated on `playing`
                    // so the idle screen is not reported as wanting a bar it has no row for.
                    playing && !advancing,
                    has_own_picture,
                    snapshot.position_ms,
                    duration_ms,
                ),
            position_ms: snapshot.position_ms,
            duration_ms,
            position_fresh: stale_position.is_none(),
            transpose: adjustments.0,
            tempo_ratio: adjustments.1,
            // `None` hides the indicator entirely, which is the point: a melody channel that was
            // never confidently detected must not be presented as a control.
            melody: snapshot
                .now_playing
                .as_ref()
                .and_then(|now| now.melody_channel.map(|_| snapshot.settings.melody_enabled)),
            lyrics_hidden: snapshot
                .now_playing
                .as_ref()
                .is_some_and(|now| now.lyrics_hidden),
            connect: Some(&connect),
            catalog,
            number_entry: &entry,
            next_up: next_song.as_deref().map(|song| km_display::NextUp {
                song,
                singer: queue.first().and_then(|entry| entry.singer.as_deref()),
            }),
            demo,
            show_connect_overlay: show_connect || started.elapsed() < CONNECT_GREETING,
            queue: &queue,
            requests_waiting,
            show_queue_overlay: show_queue,
            faults,
            flash: flash
                .as_ref()
                .map(|flash| km_display::Flash {
                    text: &flash.text,
                    kind: flash.kind,
                })
                .or_else(|| {
                    kept_evening_line.as_deref().map(|text| km_display::Flash {
                        text,
                        kind: km_display::FlashKind::Working,
                    })
                }),
            announcement: announced.as_ref().map(announcement_for),
            keypad: (!keypad.is_empty()).then_some(keypad),
            // The same two switches `keypad_visible` reads for the idle screen, so a song keeps the
            // pad's labels built only on a machine whose idle screen will draw it.
            idle_pad: keypad_visible(config.keypad, config.number_pad, false, false),
            soundfont_label: soundfont_label.as_deref(),
            developer_mode,
            // `unwrap_or_default` rather than `?`, so pressing the key gets a panel immediately:
            // the meter may have been built this very frame and have nothing to report yet, and
            // `frames: 0` is what the panel draws as `measuring...`.
            performance: show_perf.then(|| {
                frames
                    .as_ref()
                    .map_or_else(km_display::FrameStats::default, FrameMeter::snapshot)
            }),
            // **Gated on the key, like the meter beside it**, so the state lock this takes is a cost
            // only a machine somebody is diagnosing pays. `and_then` rather than `then`: the panel
            // goes up on the idle screen too, and there is no song to describe there.
            song_stats: show_perf
                .then(|| song_stats(&machine, now_kind, song.as_deref()))
                .flatten(),
            // Unconditional, because it is true whatever the machine is doing. The idle screen is
            // the only one that draws it.
            version: Some(VERSION),
            menu: None,
            bank_question: last_bank_question.as_ref(),
            sample_songs: last_sample_songs.as_ref(),
            bar: transport_bar.as_ref(),
            songs_panel: songs_panel.as_ref(),
            queue_panel: built_queue_panel.as_ref(),
            room: Some(room),
        };

        // -- picture -----------------------------------------------------------------------------
        // Whichever kind of song puts its own picture where the wallpaper goes. Take the one that
        // belongs at the position the *audio* has reached, and upload it. Nothing here waits: when
        // no new picture is ready the last one stays on screen, which is the ordinary case because
        // the display draws faster than a video's frame rate or a disc's redraws.
        //
        // Whether a new picture went up this frame, which the fingerprint cannot see: the texture is
        // the same one with new pixels in it.
        let mut new_picture = false;
        #[cfg(feature = "video")]
        {
            if let Some(song) = machine.current_video() {
                let frames = song.frames();
                if let Some(picture) = frames.take_frame_for(snapshot.position_ms) {
                    new_picture = true;
                    // A texture per song, remade only if the picture's size changes — which within
                    // one file it does not.
                    if video.as_ref().is_none_or(|held| {
                        held.width != picture.width || held.height != picture.height
                    }) {
                        retire_picture(video.take());
                        // IYUV rather than RGB: this is the decoder's own layout, so the three
                        // planes upload untouched and the GPU converts while it draws.
                        match creator.create_texture_streaming(
                            PixelFormat::IYUV,
                            picture.width,
                            picture.height,
                        ) {
                            Ok(texture) => {
                                video = Some(PictureTexture {
                                    texture,
                                    width: picture.width,
                                    height: picture.height,
                                });
                            }
                            Err(error) => {
                                tracing::error!(%error, "could not make a video texture");
                            }
                        }
                    }
                    if let Some(held) = video.as_mut() {
                        let (y, y_pitch) = picture.y();
                        let (u, u_pitch) = picture.u();
                        let (v, v_pitch) = picture.v();
                        if let Err(error) = held
                            .texture
                            .update_yuv(None, y, y_pitch, u, u_pitch, v, v_pitch)
                        {
                            tracing::warn!(%error, "could not upload a video frame");
                        }
                    }
                    // Straight back to the decoder's pool, so the next picture reuses these buffers.
                    frames.recycle(picture);
                }
            } else {
                // The song ended or was skipped; let go of the picture with it.
                retire_picture(video.take());
            }
        }

        // The MP3+G branch, and **no `#[cfg]` on it**: this is the whole point of rendering CD+G in
        // Rust rather than pre-rendering each pair to an MP4. It draws in a `--no-video` build and
        // on Android, where the block above is compiled out entirely.
        if let Some(song) = machine.current_cdg() {
            let frames = song.frames();
            if let Some(picture) = frames.take_frame_for(snapshot.position_ms) {
                new_picture = true;
                if cdg.as_ref().is_none_or(|held| {
                    held.width != picture.width() || held.height != picture.height()
                }) {
                    retire_picture(cdg.take());
                    // `ARGB8888` rather than the video path's `IYUV`: a CD+G surface is a
                    // sixteen-color palette resolved on the CPU, and the whole picture is 221 KB,
                    // so there is nothing for a GPU color conversion to save.
                    match creator.create_texture_streaming(
                        PixelFormat::ARGB8888,
                        picture.width(),
                        picture.height(),
                    ) {
                        Ok(mut texture) => {
                            // Nearest, against SDL's bilinear default. A karaoke machine's picture
                            // is meant to look blocky; 288x192 smoothed up to a television looks
                            // like a mistake rather than like a disc.
                            texture.set_scale_mode(ScaleMode::Nearest);
                            cdg = Some(PictureTexture {
                                texture,
                                width: picture.width(),
                                height: picture.height(),
                            });
                        }
                        Err(error) => {
                            tracing::error!(%error, "could not make a CD+G texture");
                        }
                    }
                }
                if let Some(held) = cdg.as_mut() {
                    let (pixels, pitch) = picture.pixels();
                    if let Err(error) = held.texture.update(None, pixels, pitch) {
                        tracing::warn!(%error, "could not upload a CD+G picture");
                    }
                }
                frames.recycle(picture);
            }
        } else {
            retire_picture(cdg.take());
        }

        #[cfg(feature = "video")]
        let picture_layer = video
            .as_mut()
            // A video's pixels are square, so its pixel size *is* its shape.
            .map(|held| (&mut held.texture, (held.width, held.height)));
        #[cfg(not(feature = "video"))]
        let picture_layer: Option<(&mut Texture, (u32, u32))> = None;
        // A CD+G picture passes 4:3 and not its 288x192, because its pixels are not square.
        let picture_layer = picture_layer.or_else(|| {
            cdg.as_mut()
                .map(|held| (&mut held.texture, km_cdg::DISPLAY_ASPECT))
        });

        // -- whether to draw it ------------------------------------------------------------------
        //
        // **What `draw` would put on the screen, hashed: the frame and the background.** `draw` reads
        // nothing else that changes, so an unchanged hash is an unchanged picture, and nothing below
        // needs to list the deadlines and timers that move it.
        let shown = {
            use std::hash::{Hash as _, Hasher as _};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            frame.fingerprint().hash(&mut hasher);
            (width, height, picture_layer.is_some()).hash(&mut hasher);
            walls
                .current
                .as_ref()
                .map(|wall| &wall.name)
                .hash(&mut hasher);
            walls.outgoing.is_some().hash(&mut hasher);
            presentation.fade_in.to_bits().hash(&mut hasher);
            walls.dim.to_bits().hash(&mut hasher);
            hasher.finish()
        };
        // Moving, or just touched: drawn every frame. The rest is drawn when `shown` changes.
        let busy = !PACED
            || had_events
            || advancing
            || new_picture
            || presentation.crossfading
            // A picture half sent advances only when the loop comes round, and a quiet screen's
            // wait would hold it for a look interval per band.
            || walls.uploading.is_some()
            || announced.is_some()
            // The meter measures frames, so a machine being measured draws every one.
            || frames.is_some();
        if !pacing.draw(Instant::now(), busy, shown) {
            // Up to the next look, or to the soonest UI/wallpaper deadline if sooner: a crossfade,
            // a fading bar/menu, or a tooltip delay fires on its timer with no event to wake us.
            let now_wait = Instant::now();
            let mut next_wake = walls.schedule.until_next_change();
            if let Some(until) = bar_until
                && until > now_wait
            {
                next_wake = next_wake.min(until.saturating_duration_since(now_wait));
            }
            if let Some(tip_in) = bar_tooltip.next_show_in() {
                next_wake = next_wake.min(tip_in);
            }
            if let Some(songs_in) = songs.next_wake_in(now_wait) {
                next_wake = next_wake.min(songs_in);
            }
            let wait = crate::pacing::quiet_wait(next_wake);
            waited = wait_for_event(&mut event_pump, wait, native_wait);
            continue 'running;
        }

        text_cache.begin_frame();
        let held_back = draw_live(
            &mut canvas,
            &mut text_cache,
            &fonts,
            &theme,
            &frame,
            // A video or MP3+G song's picture *is* the background: it goes exactly where the
            // wallpaper goes, which is why every overlay — the keypad, the queue, the connect panel,
            // the progress bar — keeps working over it with no change at all. No scrim, because the
            // 45% dim exists to keep lyrics legible over an arbitrary photograph and there are no
            // lyrics being drawn here; darkening the words would only make them harder to sing.
            match picture_layer {
                Some((texture, shape)) => Background {
                    current: Some(texture),
                    outgoing: None,
                    fade: 1.0,
                    dim: 0.0,
                    shape: Some(shape),
                },
                None => Background {
                    current: walls.current.as_mut().map(|wall| &mut wall.texture),
                    outgoing: walls.outgoing.as_mut().map(|wall| &mut wall.texture),
                    fade: presentation.fade_in,
                    dim: walls.dim,
                    shape: None,
                },
            },
        );
        // Text still being built was left off this frame. The fingerprint cannot see that, so the
        // next frame is drawn whatever it shows, and draws the text once it is built.
        if held_back {
            pacing.redraw();
        }
        // **The clock stops here, before `present`, and that split is the whole point.** With vsync
        // granted `present` blocks until the next refresh, so a frame that took two milliseconds to
        // build and one that took twelve both come out of it at the same moment. Timed together they
        // would read as one number pinned to the frame interval, which is exactly the reading that
        // says "this machine cannot keep up" -- and it would say so on a machine with nothing wrong.
        let built = Instant::now();
        canvas.present();
        #[cfg(feature = "tizen")]
        tizen_frames.presented();
        let present = built.elapsed();
        let build = built.duration_since(last_frame);

        // **The first Japanese title this machine has ever been asked to draw**, which the cache
        // noticed because every string on screen goes through it. Rebuilding is the only way to
        // answer it: SDL_ttf caches rasterized glyphs per face, so attaching a fallback to the faces
        // already open would return success and go on drawing the boxes it had drawn once.
        //
        // After `present`, so the frame that discovered it is already on screen and the pause lands
        // between frames rather than inside one. That frame shows boxes; the next does not.
        if !with_cjk && text_cache.saw_cjk() {
            with_cjk = true;
            match Fonts::discover(
                &ttf,
                config.font.as_deref(),
                config.bundled_font.as_deref(),
                config.font_cjk.as_deref(),
                with_cjk,
                &theme,
                room.h,
            )
            .and_then(|fonts| fonts.with_touch_growth(&ttf, touch_growth(room.h, display_scale)))
            {
                Ok(rebuilt) => {
                    let found = rebuilt.has_cjk();
                    fonts = rebuilt;
                    // The same obligation the resize rebuild has, for the same reason: the cache's
                    // keys carry the address of the font that drew each string.
                    text_cache.clear();
                    // The same words in new faces, which the fingerprint cannot see, and the frame
                    // on the screen is the one with the boxes.
                    pacing.redraw();
                    if found {
                        tracing::info!(
                            "a song wants CJK glyphs; the fonts now stand on a CJK face"
                        );
                    } else {
                        // `with_cjk` stays true, so this is said once rather than every frame of
                        // every song. Boxes are what the screen shows, and the log is the only place
                        // that can say why.
                        tracing::warn!(
                            "a song wants CJK glyphs and no CJK font was found; \
                             set display.font_cjk in settings.json"
                        );
                    }
                }
                Err(error) => {
                    tracing::warn!(%error, "could not rebuild the fonts with a CJK face");
                }
            }
        }

        // The padding below is decided on both together: the question it asks is whether the whole
        // loop body came in under the floor, and on a display that paces us it never does.
        let spent = build + present;
        if let Some(meter) = frames.as_mut() {
            // Read only when the meter exists, so a build with `--frame-stats` off does not so much
            // as load the atomics. That is the same bargain the meter itself makes.
            meter.record(build, present, delta, decode_counts(&machine));
        }
        #[cfg(not(feature = "tizen"))]
        if spent < MIN_FRAME {
            std::thread::sleep(MIN_FRAME - spent);
        }
        // **On the television the wait for the next frame is Ecore's**, so the host's UI thread,
        // which this is, keeps turning. See `tizen::window`.
        #[cfg(feature = "tizen")]
        {
            let _ = spent;
            if !tizen_frames.wait() {
                break 'running;
            }
        }
    }

    tracing::info!("the display is closing");
    // **Asked of the window rather than tracked**, exactly as `ToggleFullscreen` asks it: a
    // compositor that refused a change must not have us write down the state it declined to enter.
    //
    // Only where this run is entitled to speak for the machine — see
    // `DisplayConfig::remember_fullscreen` — and only when the answer differs from what is already
    // written, so an ordinary close does not rewrite settings.json for nothing. `FULLSCREEN_IS_FIXED`
    // is checked because on Android the window is fullscreen whatever settings say, and writing that
    // back would turn a fact about the platform into a preference that follows the data directory.
    if let Some(state) =
        fullscreen_to_remember(config.remember_fullscreen, || is_fullscreen(&canvas))
    {
        machine.remember_fullscreen(state);
    }
    // And where the window was left in the stack. No flag half here — nothing declares this run
    // temporary — so the only question is whether the platform stacks windows at all.
    if let Some(state) = always_on_top_to_remember(|| is_always_on_top(&canvas)) {
        machine.remember_always_on_top(state);
    }
    // And where `C` left the pointer, in each mode. Only where there is a pointer to show.
    if POINTER {
        machine.remember_cursor(cursor_windowed, cursor_fullscreen);
    }
    // And where the window was, when it closed in a window. Read once more here, for a drag whose
    // last move event never reached the loop.
    if let Some(rect) = plain_window_rect(&canvas) {
        windowed = rect;
    }
    if let Some(rect) = window_rect_to_remember(is_fullscreen(&canvas), windowed) {
        machine.remember_window_rect(rect);
    }
    shutdown.store(true, Ordering::Release);
    Ok(())
}

/// The scale a Songs panel opened from a key is drawn at.
///
/// The television's scale, where the D-pad's highlight and the letter rail are drawn, on a desktop
/// too: a keyboard may be a remote's, across the room, and the machine cannot tell which keyboard it
/// is. The D-pad's panel draws its rows at the mouse's sizes, so a keyboard at the desk loses
/// nothing. Only touch keeps its own scale: a finger on the screen is nearer than either.
fn keyboard_songs_mode(current: Option<km_display::UiMode>) -> km_display::UiMode {
    match current {
        Some(km_display::UiMode::Touch) => km_display::UiMode::Touch,
        _ => km_display::UiMode::Tv,
    }
}

/// The scale a pointer moving or clicking puts the screen in.
///
/// The mouse's, as it always was, but for one case: a Songs or Queue panel already at the
/// television's scale keeps it. A remote that is also an air mouse moves the pointer whenever it
/// is held, so the panel would otherwise flip between the two layouts under the D-pad. The pointer
/// still clicks; it only stops choosing the layout.
fn pointer_mode(current: Option<km_display::UiMode>, panel_open: bool) -> km_display::UiMode {
    match current {
        Some(km_display::UiMode::Tv) if panel_open => km_display::UiMode::Tv,
        _ => km_display::UiMode::Mouse,
    }
}

/// Whether any keypad is drawn this frame — which decides *which* one, since the screen does.
///
/// A named function rather than an expression in the frame loop so that a test can assert the real
/// composition instead of a copy of it. The two conditions are different in kind and that is the
/// whole of it: `number_pad` is a standing platform decision about the idle screen, `strip_visible`
/// is a six-second timer over a song. `keypad` is the master switch over both.
fn keypad_visible(keypad: bool, number_pad: bool, playing: bool, strip_visible: bool) -> bool {
    keypad && if playing { strip_visible } else { number_pad }
}

/// Whether the transport strip is up this frame.
///
/// A named function beside [`keypad_visible`] and for its reason: a test can assert the real
/// composition rather than a copy of it.
///
/// **The pin wins over the timer and does not touch it.** `Ctrl+F12` holds the strip up without
/// clearing `until`, so unpinning hands back whatever the timer had left rather than a strip that
/// vanishes the instant it stops being pinned — and a press while pinned still pushes the deadline
/// out, so the strip that was up stays up for the usual six seconds afterwards.
///
/// `now` is passed rather than read here so the test does not have to wait six seconds.
fn strip_visible(pinned: bool, until: Option<Instant>, now: Instant) -> bool {
    pinned || before(until, now)
}

/// Whether a deadline is still ahead. `None` is a deadline nobody set.
///
/// Shared by [`strip_visible`] and [`position_visible`], so the arithmetic is written once.
fn before(until: Option<Instant>, now: Instant) -> bool {
    until.is_some_and(|until| now < until)
}

/// Whether the mouse pointer shows over the window this frame.
///
/// `switch` is the setting for the mode the window is in. The Menu brings a hidden pointer back
/// while it is up.
fn cursor_shown(switch: bool, menu: bool) -> bool {
    switch || menu
}

/// Opens the system file browser for a `.kmpkg`, from the Menu's *Install packages*.
///
/// **SDL's own dialog, so the machine takes no new dependency.** It is parented to the window. On
/// Windows SDL runs it on a thread of its own, and on macOS it is a sheet on the window, so the loop
/// goes on drawing and the song goes on playing either way.
///
/// The browser takes several files at once. Each goes to [`crate::opened`] in the order the browser
/// gives them, and the loop drains them into the installer a dropped file reaches. A file of any
/// other name is handed over as well, so the installer's refusal says
/// why on the screen. Only a failure to open the browser comes back down `failures`, the channel
/// [`show_remote`] reports on; closing it without a choice is not a failure.
fn choose_package(
    window: &Window,
    choosing: &Arc<AtomicBool>,
    failures: &std::sync::mpsc::Sender<String>,
) {
    if choosing.swap(true, Ordering::AcqRel) {
        tracing::debug!("the file browser is already open");
        return;
    }
    let done = Arc::clone(choosing);
    let reports = failures.clone();
    let filters = [sdl3::dialog::DialogFileFilter {
        name: "KaraokeMachine package",
        pattern: "kmpkg",
    }];
    let shown = sdl3::dialog::show_open_file_dialog(
        &filters,
        None::<&std::path::Path>,
        true,
        window,
        Box::new(move |chosen, _| {
            done.store(false, Ordering::Release);
            match chosen {
                Ok(paths) => paths.into_iter().for_each(crate::opened::open_package),
                Err(sdl3::dialog::DialogError::Canceled) => {
                    tracing::debug!("the file browser was closed without a choice");
                }
                Err(error) => {
                    tracing::warn!(%error, "the file browser failed");
                    // A send that fails means the display has gone, which is the machine closing.
                    let _ = reports.send(format!("could not open a file browser: {error}"));
                }
            }
        }),
    );
    if let Err(error) = shown {
        choosing.store(false, Ordering::Release);
        tracing::warn!(%error, "could not open a file browser");
        let _ = failures.send(format!("could not open a file browser: {error}"));
    }
}

/// How much of each end of a song draws the bar unasked, by which screen the song brings.
fn position_window_ms(picture: bool) -> u32 {
    if picture {
        POSITION_WINDOW_PICTURE_MS
    } else {
        POSITION_WINDOW_MS
    }
}

/// Whether the song is inside the window at one end or the other.
///
/// **A length is required, and that is the whole of what the first term is for.** A bar with no
/// length cannot move, so unasked it would take a row to say nothing; a song reporting zero is a
/// video container that declares no duration, or a MIDI file whose last event is at tick zero.
/// Asking for the bar still gets the empty track, because a key press deserves a visible answer.
///
/// `saturating_sub` because [`Frame::position_ms`] and [`Frame::duration_ms`] can describe two
/// different songs for the first frames of one — see [`position_visible`].
fn within_position_window(picture: bool, position_ms: u32, duration_ms: u32) -> bool {
    let window = position_window_ms(picture);
    duration_ms > 0 && (position_ms < window || duration_ms.saturating_sub(position_ms) <= window)
}

/// Whether somebody is asking for the position bar this instant.
///
/// The same shape as [`strip_visible`] over a *different* deadline, and the difference is the point:
/// only a D-pad move and a touch raise the strip, so a desktop keyboard raises it never and a bar
/// that followed it would be absent from the machine somebody is sitting at.
fn position_wanted(pinned: bool, until: Option<Instant>, now: Instant) -> bool {
    pinned || before(until, now)
}

/// Whether the position bar is drawn this frame.
///
/// A named function beside [`strip_visible`] and [`keypad_visible`], for their reason: a test can
/// assert the real composition rather than a copy of it.
///
/// **The window is the ambient rule and the other two terms are people.** A song draws its bar
/// unasked at either end; between them `wanted` answers somebody standing at the machine, and `held`
/// answers a song that has stopped, where how far through it is is the only thing left to say.
///
/// **The window is decided here rather than in `km-display` because only this loop can tell a fresh
/// position from the previous song's.** `Snapshot` takes `now_playing` from the locked state and
/// `position_ms` from an engine atomic that the audio callback alone writes, so through the frames
/// between a song being loaded and the device reporting, a frame carries one song's position beside
/// another song's length. `position_until` is what covers those frames, which is why the raise on a
/// song change is load-bearing rather than a courtesy.
///
/// **It does not read [`keypad_visible`].** That master switch decides whether this machine has
/// touch targets at all, and a machine with none still has a song whose length the room wants to
/// know. Reading it would take the bar off every appliance with the pad switched off.
fn position_visible(
    wanted: bool,
    held: bool,
    picture: bool,
    position_ms: u32,
    duration_ms: u32,
) -> bool {
    wanted || held || within_position_window(picture, position_ms, duration_ms)
}

/// Whether the reported position belongs to the song on the deck.
///
/// `stale` is the position the audio reported on the frame the song loaded. That figure is the
/// song before's, and it stands still until the device reports the new song. The first report that
/// differs is therefore the new song's. `None` is a song whose position has already moved.
///
/// A new song that reports the very figure the song before stopped at stays stale for one more
/// report, which costs nothing: the overlay then takes the whole length as the time left.
fn position_is_fresh(stale: Option<u32>, reported_ms: u32) -> bool {
    stale != Some(reported_ms)
}

/// Turns a press at a point into an action, and keeps the transport strip alive.
///
/// The reveal-then-press behavior is deliberate and is how every phone video player works: while the
/// strip is hidden, the first touch brings it up and does nothing else. Acting on that touch would
/// mean skipping a song because somebody brushed the screen.
fn press(
    keypad: &km_display::Keypad,
    x: f32,
    y: f32,
    strip_until: &mut Option<Instant>,
    enabled: bool,
) -> Option<DisplayAction> {
    if !enabled {
        return None;
    }
    // Any press means somebody is interacting, so hold the strip open whether they hit a key or not.
    let action = keypad.hit(x, y);
    *strip_until = Some(Instant::now() + STRIP_LINGER);
    action
}

/// Shows the packages folder in the operating system's file manager. `F10`.
///
/// **The folder is the singular [`Paths::packages_dir`](crate::settings::Paths::packages_dir)**, not every entry of `packages_dirs`. That
/// one is the folder [`Paths::create`](crate::settings::Paths::create) makes and `--show-paths` calls the answer to *where do I put
/// my songs?*; the others are Android's public directory — which this build cannot reach anyway, see
/// [`FILE_MANAGER`] — and whatever the owner named in `settings.package_dirs`, and one key opening
/// three windows is a surprise rather than a convenience. Somebody who set those knows where they
/// are.
///
/// **Off the display thread, always.** `sm_osopen::open` waits for the child to exit, and both
/// `xdg-open` consulting a desktop and `cmd /c start` spawning a shell take long enough to drop
/// frames in the middle of a song. `km-package-builder` wraps the identical call in `spawn_blocking`
/// and `km-remote-web` in a thread of its own for exactly this reason; there is no runtime here, so it is
/// a thread. It is not joined: the press is finished as far as this loop is concerned, and what the
/// thread has to say comes back through the channel.
///
/// **Only a failure is sent.** A folder that opened put a window in front of the machine, which says
/// so better than a band across the lyrics would; a failure is the case with nothing else to show
/// for it, and on a machine with no opener at all it is the difference between a key that explains
/// itself and a key that looks dead. Both outcomes are logged, on the standing rule that a press
/// which produces nothing must not also be silent.
/// The folder `F10` shows, made if it is not there.
///
/// **Making it is not belt-and-braces.** `Paths::create` makes it at every start, so the only way it
/// is missing is that somebody deleted it while the machine was running — and it is still the folder
/// the machine scans, so making it again is the answer rather than an error to report.
///
/// It also removes the one Windows failure that would never have reached the screen. **Measured**:
/// `cmd /c start "" <path that does not exist>` puts up a *modal message box* and does not return
/// until somebody dismisses it, so the failure never comes back as an exit code at all — nothing
/// would have flashed, and the thread would have sat there until the dialog was clicked. Cheap
/// either way: `create_dir_all` on a directory that is already there is one syscall.
///
/// Split out from [`show_packages_folder`] so it can be asserted without launching anything, which
/// is the same reason `sm_osopen::command_for` is split from its own caller.
fn folder_to_show(paths: &crate::settings::Paths) -> std::io::Result<PathBuf> {
    let folder = paths.packages_dir();
    std::fs::create_dir_all(&folder)?;
    Ok(folder)
}

fn show_packages_folder(machine: &Machine, failures: &std::sync::mpsc::Sender<String>) {
    if !FILE_MANAGER {
        tracing::debug!("this build has nothing to show a folder in");
        return;
    }
    let folder = match folder_to_show(machine.paths()) {
        Ok(folder) => folder,
        Err(error) => {
            tracing::warn!(%error, "could not make the packages folder");
            let _ = failures.send(format!("could not make the packages folder: {error}"));
            return;
        }
    };
    let failures = failures.clone();
    // Named, because a thread that dies with the receiver already gone should be legible in a log
    // rather than a surprise.
    let spawned = std::thread::Builder::new()
        .name("km-open-folder".into())
        .spawn(move || {
            match sm_osopen::open(&folder) {
                Ok(()) => tracing::debug!(folder = %folder.display(), "opened the packages folder"),
                Err(error) => {
                    tracing::warn!(folder = %folder.display(), %error, "could not open the packages folder");
                    // A send that fails means the display has gone, which is the machine closing.
                    let _ = failures.send(format!("could not open the packages folder: {error}"));
                }
            }
        });
    if let Err(error) = spawned {
        tracing::warn!(%error, "could not start the thread that opens the packages folder");
    }
}

/// The URL `Ctrl+I` should open, or the reason there is not one.
///
/// Split out from [`show_remote`] so it can be asserted without launching a browser, which is the
/// reason [`folder_to_show`] is split from its own caller and the reason `sm_osopen::command_for` is
/// split from its.
///
/// Two refusals, and they are different failures worth different sentences. **The remote turned
/// off** is a working machine doing what it was told: `api.serve_remote` is a settings key, and with
/// it false `/` serves the API's diagnostic landing page — so opening it would put an index of
/// endpoints in front of somebody expecting a list of songs, which is worse than saying no. **No
/// server at all** is the port conflict the connect panel already exists for, and it carries the
/// same words that panel does rather than inventing a second phrasing for one fault.
fn remote_url(api: &ApiState, remote_served: bool) -> Result<String, String> {
    if !remote_served {
        return Err(
            "the singer's remote is turned off in settings (api.serve_remote), so there is \
             nothing to open"
                .to_owned(),
        );
    }
    own_page(&api.connect_info(), "")
}

/// The URL the Menu's *Set up the machine* opens, or the reason there is not one.
///
/// It has no switch to refuse on. The setup page is served whether or not the remote is, so only a
/// server that never started stops it.
fn setup_url(api: &ApiState) -> Result<String, String> {
    own_page(&api.connect_info(), km_api::routes::ADMIN_PAGE_PATH)
}

/// A page of this machine's own server, by its path, or the reason there is no server to open.
fn own_page(info: &km_api::ConnectInfo, path: &str) -> Result<String, String> {
    match crate::connect::own_url(info) {
        Some(base) => Ok(format!("{base}{path}")),
        None => Err(match &info.problem {
            Some(km_api::ConnectProblem::ServerFailed { message }) => {
                format!("the web server did not start, so there is nothing to open: {message}")
            }
            _ => "the web server did not start, so there is nothing to open".to_owned(),
        }),
    }
}

/// Opens the owner's setup page in whatever this computer uses for web pages.
fn show_setup_page(api: &ApiState, failures: &std::sync::mpsc::Sender<String>) {
    open_in_browser(setup_url(api), "the setup page", failures);
}

/// Opens the singer's remote in whatever this computer uses for web pages. `Ctrl+I`.
///
/// The same shape as [`show_packages_folder`] in every respect that matters, and for the same
/// reasons: **off this thread**, because `sm_osopen::open_url` blocks until the child process exits
/// and a browser cold-starting is seconds of frozen picture; **failures down a channel**, because
/// the thread has no way to draw; and **silence on success**, because a browser window standing in
/// front of the machine says it better than a band over the lyrics could.
///
/// It shares [`show_packages_folder`]'s channel rather than taking one of its own. Both are keys
/// that reach outside the machine, both can only ever report a failure, and only one of them can be
/// mid-flight in any frame that matters — a second channel would be a second `try_recv` in the loop
/// for no property gained.
fn show_remote(api: &ApiState, remote_served: bool, failures: &std::sync::mpsc::Sender<String>) {
    open_in_browser(remote_url(api, remote_served), "the remote", failures);
}

/// Opens one of the machine's own pages in a browser, or reports why it cannot. `page` names it
/// in the log.
fn open_in_browser(
    url: Result<String, String>,
    page: &'static str,
    failures: &std::sync::mpsc::Sender<String>,
) {
    if !WEB_BROWSER {
        tracing::debug!("this build has nothing to open a web page in");
        return;
    }
    let url = match url {
        Ok(url) => url,
        Err(reason) => {
            tracing::warn!(%reason, page, "the page could not be opened");
            let _ = failures.send(reason);
            return;
        }
    };
    let failures = failures.clone();
    let spawned = std::thread::Builder::new()
        .name("km-open-page".into())
        .spawn(move || match sm_osopen::open_url(&url) {
            Ok(()) => tracing::debug!(%url, page, "opened the page"),
            Err(error) => {
                tracing::warn!(%url, %error, page, "could not open the page");
                // A send that fails means the display has gone, which is the machine closing.
                let _ = failures.send(format!("could not open a browser: {error}"));
            }
        });
    if let Err(error) = spawned {
        tracing::warn!(%error, page, "could not start the thread that opens the page");
    }
}

/// Flips demo mode, asks for a song when it went on, and says which happened.
///
/// **`persist: false`, always.** The machine keeps two switches — `demo_enabled` for this run and
/// `settings.demo.enabled` for what a restart finds — and this moves only the first. A key pressed
/// at the machine is the evening's switch; `settings.json`, the owner's `/admin/` page and
/// `PUT /api/v1/admin/demo` remain the ways to make it hold.
///
/// **Turning it on asks for a song rather than moving the deadline**, which is the whole reason the
/// key is worth having. `Controller::start_demo_song` sets the machine's `demo_once` one-shot and
/// the poll thread loads the song fifty milliseconds later — a press is a person saying *now*, not
/// a deadline arriving early. Left to the clock instead, a press in a room that has just been
/// singing would do nothing at all for the whole delay and read as a key that does not work.
///
/// **A refusal is reported as `Done`, not `Failed`, and that is deliberate.** The four refusals in
/// `why_no_demo` — a song loaded, a queue to play first, no sound, off the screen — all mean *not
/// yet*, and the mode is on regardless and will take the deck the moment it clears. Only
/// `set_demo` failing is a failure, and it is the one that gets the red band.
///
/// **Switching off leaves the song playing**, which is the same bargain the API route makes: this
/// is a mode, not a transport command, and `Ctrl+N` is one key away for somebody who meant stop.
///
/// Generic over the trait rather than taking `&Machine`, purely so the three outcomes can be tested
/// against `km_api::testing::TestMachine` — starting a real one needs an audio device, a catalog and
/// a window, none of which a unit test has.
fn toggle_demo<C: km_api::machine::Controller>(machine: &C) -> Flashed {
    let on = !machine.demo().enabled;
    if let Err(error) = machine.set_demo(on, false) {
        tracing::warn!(%error, "demo mode could not be changed");
        return Flashed {
            text: error.to_string(),
            kind: km_display::FlashKind::Failed,
            until: Some(Instant::now() + FLASH_FAILED),
        };
    }
    let text = if !on {
        "demo mode off".to_owned()
    } else {
        match machine.start_demo_song() {
            Ok(_) => "demo mode on".to_owned(),
            // The machine's own sentence, rather than a second wording for the same four facts.
            Err(reason) => format!("demo mode on · {reason}"),
        }
    };
    tracing::info!(on, %text, "demo mode was changed from the keyboard");
    Flashed {
        text,
        kind: km_display::FlashKind::Done,
        until: Some(Instant::now() + FLASH_DONE),
    }
}

/// Moves the music volume for a volume key, and says where it went on the flash band.
///
/// **`muted_from` is the volume mute took the music away from**, so a second press puts it back
/// where it was. The loop holds it, and nothing writes it down. A volume key while muted starts
/// from silence and forgets it: the music is already coming back, so a second mute press should
/// mute again rather than jump. If a phone moved the volume up since, mute mutes from there.
///
/// Whole percentages, as the phone's remote shows the same number, so the two cannot disagree
/// about a level by a rounding.
///
/// Generic over the trait for [`toggle_demo`]'s reason: the arithmetic can be tested against
/// `km_api::testing::TestMachine`.
fn change_volume<C: km_api::machine::Controller>(
    machine: &C,
    muted_from: &mut Option<u32>,
    action: DisplayAction,
) -> Flashed {
    let now = (machine.snapshot().settings.music_volume * 100.0).round() as u32;
    let step = u32::from(km_display::input::VOLUME_STEP_PERCENT);
    let percent = match action {
        DisplayAction::VolumeUp => {
            *muted_from = None;
            now.saturating_add(step).min(100)
        }
        DisplayAction::VolumeDown => {
            *muted_from = None;
            now.saturating_sub(step)
        }
        _ => match muted_from.take() {
            Some(was) if now == 0 => was,
            _ if now == 0 => 100,
            _ => {
                *muted_from = Some(now);
                0
            }
        },
    };
    let result = machine.update_settings(&SettingsPatch {
        music_volume_milli: Some(percent * 10),
        ..Default::default()
    });
    if let Err(error) = result {
        tracing::warn!(%error, "the volume could not be changed");
        return Flashed {
            text: error.to_string(),
            kind: km_display::FlashKind::Failed,
            until: Some(Instant::now() + FLASH_FAILED),
        };
    }
    let text = match (action, percent) {
        (DisplayAction::ToggleMute, 0) => "sound off".to_owned(),
        (DisplayAction::ToggleMute, _) => format!("sound on · volume {percent}%"),
        _ => format!("volume {percent}%"),
    };
    Flashed {
        text,
        kind: km_display::FlashKind::Done,
        until: Some(Instant::now() + FLASH_DONE),
    }
}

/// Acts on a key. Returns whether the machine should stop.
fn handle(
    machine: &Arc<Machine>,
    entry: &mut NumberEntry,
    walls: &mut Walls,
    show_connect: &mut bool,
    show_queue: &mut bool,
    action: DisplayAction,
) -> bool {
    match action {
        DisplayAction::Digit(digit) => {
            if let NumberAction::Submit(number) = entry.push_digit(digit) {
                queue_number(machine, entry, number);
            }
            look_up_preview(machine, entry);
        }
        DisplayAction::Submit => {
            if let NumberAction::Submit(number) = entry.submit(machine.locale()) {
                queue_number(machine, entry, number);
            }
        }
        DisplayAction::Backspace => {
            entry.backspace();
            look_up_preview(machine, entry);
        }
        DisplayAction::Clear => {
            entry.clear();
        }
        DisplayAction::TogglePause => {
            let playing = machine.snapshot().transport == Transport::Playing;
            let command = if playing {
                TransportCommand::Pause
            } else {
                TransportCommand::Play
            };
            report(entry, machine.transport(command));
        }
        DisplayAction::Play => report(entry, machine.transport(TransportCommand::Play)),
        DisplayAction::Pause => report(entry, machine.transport(TransportCommand::Pause)),
        DisplayAction::Stop => report(entry, machine.transport(TransportCommand::Stop)),
        DisplayAction::Skip => report(entry, machine.transport(TransportCommand::Skip)),
        DisplayAction::Restart => report(entry, machine.transport(TransportCommand::Restart)),
        DisplayAction::SeekBy(seconds) => seek_by(machine, entry, seconds),
        DisplayAction::TransposeUp => nudge_transpose(machine, entry, 1),
        DisplayAction::TransposeDown => nudge_transpose(machine, entry, -1),
        DisplayAction::TransposeReset => set_transpose(machine, entry, 0),
        DisplayAction::ToggleMelody => {
            let enabled = machine.snapshot().settings.melody_enabled;
            let result = machine.update_settings(&SettingsPatch {
                melody_enabled: Some(!enabled),
                ..Default::default()
            });
            report_settings(entry, result);
        }
        DisplayAction::NextWallpaper => {
            walls.playlist.advance();
            walls.pending = false;
        }
        DisplayAction::Focus(_) => {
            // Intercepted in the event loop, where the keypad lives. Unreachable here, and an arm
            // rather than a catch-all so adding an action stays a compile error.
        }
        DisplayAction::ToggleConnect => *show_connect = !*show_connect,
        DisplayAction::ToggleQueue => *show_queue = !*show_queue,
        DisplayAction::SelectSoundFont(slot) => {
            // Straight to the machine, like every other arm here: `handle` already holds one, and
            // the switch needs nothing the event loop has. A machine with an empty
            // `debug.soundfonts` returns `Ok` without doing anything, so an unconfigured build
            // shows no message for a key somebody pressed by accident.
            if let Err(error) = machine.switch_debug_soundfont(slot) {
                entry.show_message(error.to_string());
            }
        }
        DisplayAction::Back => {
            // The last of the levels the event loop starts, in this order:
            //
            //   1. the queue overlay     -> close it
            //   2. a number being typed  -> clear it
            //   3. a song loaded         -> nothing: back never ends a song
            //   4. nothing               -> leave, where the window is the whole screen
            //
            // The typed-number level matters more than it looks: without it, mistyping a number and
            // reaching for back would close the machine instead of correcting the digits.
            //
            // **Leaving is only for a platform with no other way out**, Android, iOS and the
            // televisions, which have no window chrome and no `Ctrl+Q`. On a desktop and the Linux
            // appliance, back from an empty screen does nothing, where it used to quit — and on the
            // appliance, quitting is the service restarting under a television.
            //
            // No confirmation at any level — Android's TV guidelines forbid gating back behind one.
            //
            // Logged because one press must produce exactly one of these. A remote that delivers a
            // button twice — which is how the touch keypad's doubled digits turned out — would show
            // up here as two lines and traverse two levels, which from a sofa looks indistinguishable
            // from "back just exits".
            if *show_queue {
                tracing::debug!("back: closing the queue");
                *show_queue = false;
            } else if entry.is_active() {
                tracing::debug!("back: clearing the number being typed");
                entry.clear();
            } else if machine.snapshot().transport != Transport::Idle {
                tracing::debug!("back: a song is loaded, and back never ends one");
            } else if FULLSCREEN_IS_FIXED {
                tracing::debug!("back: nothing left to close, leaving the machine");
                return true;
            } else {
                tracing::debug!("back: nothing left to close");
            }
        }
        DisplayAction::Escape
        | DisplayAction::ToggleFullscreen
        | DisplayAction::ToggleAlwaysOnTop
        | DisplayAction::ToggleCursor => {
            // Intercepted in the event loop, where the window is. Unreachable here, and arms
            // rather than a catch-all so adding an action stays a compile error.
        }
        DisplayAction::ToggleStripPin => {
            // Likewise: the pin is a local of the loop that draws the strip, and deliberately
            // reaches no further than that. See the arm in the event loop.
        }
        DisplayAction::OpenPackagesFolder
        | DisplayAction::OpenRemote
        | DisplayAction::OpenSongs
        | DisplayAction::TogglePerformance => {
            // Intercepted in the event loop too, where the paths, the flash and the meter are. Same
            // reasoning as the arm above, and the same reason they are written out.
        }
        DisplayAction::RescanPackages => {
            // Likewise: it needs the installer's worker and the loop's own `flash`, neither of
            // which reaches here.
        }
        DisplayAction::ToggleDemo => {
            // Likewise: it answers on the flash band, because a mode has nothing on screen of its
            // own to speak with. See the arm in the event loop.
        }
        DisplayAction::ShowBar => {
            // Likewise: the bar is the event loop's own.
        }
        DisplayAction::VolumeUp | DisplayAction::VolumeDown | DisplayAction::ToggleMute => {
            // Likewise: they answer on the flash band, and mute's memory is the loop's.
        }
        DisplayAction::Quit => return true,
    }
    false
}

/// What is wrong with this machine, counted by area.
///
/// The catalog on this machine is what somebody is looking at when an album is missing, and until a
/// line above the title existed the only account of why was a line in a log — which, on a box under
/// a television with no console and no browser, nobody reads.
///
/// **What it says is how many and where, and never why.** It quoted the first package's reason
/// until 2026-09-08, back when the screen was the only surface a refusal reached. It is not any
/// more: `/admin/`'s Problems tab lists every one of them and offers to delete the file behind each,
/// `GET /packages` carries the whole of it, and so does the online remote. What was left here was a
/// diagnostic reproduced in the one place with the least room for it — two lines above the title,
/// wrapping on whitespace — so the half that got cut was always the informative half. See
/// `A clash warns rather than only logging`.
///
/// The two areas, and both are faults nobody would otherwise see standing in front of the machine:
///
/// * **Packages.** A file that would not open, or a bank another package already holds. A missing
///   album with nothing on screen accounting for it.
/// * **Sound.** A stale `audio.soundfont` playing the bundled bank instead, a bank that resolved and
///   would not parse so the instruments are a test tone, or no audio device at all. A machine that
///   sounds wrong is not obviously the machine's fault, and the person who could act on it is the
///   one standing in front of it.
///
/// Cheap on a healthy machine, which is the ordinary case: one lock and a length for the packages,
/// one enum read for the sound.
pub(crate) fn faults(machine: &Machine) -> km_display::Faults {
    km_display::Faults {
        packages: machine.package_problems().len(),
        // `SoundFontStatus::complaint` rather than this module's own reading of `problem` and
        // `fallback`: the owner's Problems tab says the same thing through the same function, and
        // one machine must not word one fault two ways. It is asked whether it has something to say
        // rather than what — three states collapse to one count here, and the tab is where the three
        // are told apart.
        sound: usize::from(machine.soundfont().complaint().is_some()),
    }
}

/// What this machine has open that a machine in a living room should not.
///
/// **The screen's half of a rule the pages already state**, and what makes it owed is that both
/// switches are things somebody turns on to get something done and then has no reason to think about
/// again. Debugging mode lets anybody on the network play a file off this machine's disk; the
/// development console goes further, and serves the whole API a second time with no password on any
/// of it. Neither left a mark anywhere a person in the room could see.
///
/// **The state, not the words** — see `km_display::Frame::developer_mode`. Two fixed states need no
/// value from here, so `km-display` says them in the language it is already drawing the screen in.
///
/// **The running values and not the stored ones**, which is the whole of what this function decides.
/// The pages draw a switch, and a switch has to show what the next start will do; the screen has to
/// show what *this* machine is doing, or a marker would appear the moment somebody pressed a switch
/// and before the surface it warns about existed.
fn developer_mode(api: &km_api::ApiConfig) -> Option<km_display::DeveloperMode> {
    if km_api::routes::dev_console_served(api) {
        return Some(km_display::DeveloperMode::Console);
    }
    api.debug_enabled
        .then_some(km_display::DeveloperMode::Debugging)
}

/// Names the song being dialled, so it is on screen before anybody presses OK.
///
/// Called once per key press and never per frame: [`NumberEntry::pending_lookup`] answers `None`
/// once the current input has been asked about, so a held digit or a still screen costs nothing.
/// **No debounce** — a timer would delay exactly the feedback this exists to give, and the cost
/// being deferred is one indexed row read.
///
/// A number nobody has is recorded as an answer of `None` rather than as an error: see the module
/// documentation of `km_display::numbers` for why a miss draws nothing while typing.
fn look_up_preview(machine: &Machine, entry: &mut NumberEntry) {
    let Some(key) = entry.pending_lookup() else {
        return;
    };
    // Only a well-formed number is worth asking about. Anything else simply stays unanswered, and
    // the next key press asks again.
    let Ok(number) = key.parse::<SongCode>() else {
        return;
    };
    match machine.song_preview(number) {
        SongPreviewLookup::Found { title, artist } => {
            entry.set_lookup(&key, Some(km_display::SongPreview { title, artist }));
        }
        // Recording the miss is what stops the same number being asked about again.
        SongPreviewLookup::Missing => entry.set_lookup(&key, None),
        // Nothing was learned, so nothing is recorded and the next key press asks again.
        SongPreviewLookup::Busy => {}
    }
}

/// Looks a number up and queues it, reporting only a failure on the keypad.
///
/// **Success says nothing, which is the same judgment [`show_packages_folder`] makes**: a song that
/// was queued is on the screen already — it starts playing, or it appears as `next: …`, which is
/// permanent where a message lingers eight seconds. A failure is the case with nothing else to show
/// for it.
///
/// Showing the song's title on success is a real fault rather than clutter: every entry message is
/// drawn in `theme.alert`, so the confirmation that a song was queued arrives in the color reserved
/// for things going wrong — a red strip naming the song, as reported from a sofa. **Having no
/// success case is what makes that color correct** — every caller of `show_message` is a failure, so
/// the one channel carries one meaning.
fn queue_number(machine: &Arc<Machine>, entry: &mut NumberEntry, number: SongCode) {
    // On a song library the song is fetched first, on a thread of its own: the keypad clears, the
    // screen says the number is being fetched, and a refusal comes back to the keypad when the
    // library answers. See `Machine::queue_keyed`.
    match machine.queue_keyed(number) {
        Keyed::Queued | Keyed::Fetching => {
            entry.clear();
        }
        Keyed::Refused(message) => entry.show_message(message),
    }
}

/// Moves the position within the song that is playing.
///
/// Clamped here for the same reason a transpose is: the display knows the delta, the machine knows
/// the song, and holding the key down should stop at the end rather than flash a refusal at every
/// press. The last second is kept back deliberately — seeking exactly to the end would trip the
/// watchdog that advances the queue, so `+10s` near the end would look like NEXT.
fn seek_by(machine: &Machine, entry: &mut NumberEntry, seconds: i32) {
    let snapshot = machine.snapshot();
    let Some(now) = snapshot.now_playing.as_ref() else {
        entry.show_message("nothing is playing".to_owned());
        return;
    };
    let duration = now.duration_ms;
    let delta = seconds.saturating_mul(1_000);
    let target = (snapshot.position_ms as i64 + i64::from(delta)).max(0) as u64;
    let ceiling = u64::from(duration.saturating_sub(1_000));
    let ms = target.min(ceiling) as u32;
    report(entry, machine.transport(TransportCommand::Seek { ms }));
}

/// Converts a pointer `x` on the transport bar's seek slider into a song position in milliseconds,
/// holding back the final second so dragging all the way right does not trip end-of-song advance.
fn seek_ms_for(bar: &km_display::TransportBar, x: f32, duration_ms: u32) -> u32 {
    let frac = bar.seek_value_at(x);
    let target = (f64::from(frac) * f64::from(duration_ms)).round() as u32;
    target.min(duration_ms.saturating_sub(1_000))
}

/// Commits a seek from the transport bar through `km_api::ops::transport` so every open phone
/// stays in step.
fn commit_seek(api: &ApiState, entry: &mut NumberEntry, ms: u32) {
    if let Err(error) = km_api::ops::transport(api, TransportCommand::Seek { ms }) {
        entry.show_message(error.to_string());
    }
}

/// Steps a tempo ratio by `delta`, snapped to 5% increments and clamped to the allowed range.
fn nudge_tempo(current: f32, delta: f32) -> f32 {
    let stepped = ((current + delta) * 20.0).round() / 20.0;
    stepped.clamp(km_queue::MIN_TEMPO_RATIO, km_queue::MAX_TEMPO_RATIO)
}

/// Acts on a click or tap on one of the transport bar's controls, routing mutations through
/// `km_api::ops` so every connected phone remote sees the change.
fn handle_bar_hit(
    api: &ApiState,
    machine: &Machine,
    entry: &mut NumberEntry,
    show_queue: &mut bool,
    hit: km_display::BarHit,
) {
    match hit {
        km_display::BarHit::Command(DisplayAction::TogglePause) => {
            let cmd = if machine.snapshot().transport == Transport::Playing {
                TransportCommand::Pause
            } else {
                TransportCommand::Play
            };
            if let Err(error) = km_api::ops::transport(api, cmd) {
                entry.show_message(error.to_string());
            }
        }
        km_display::BarHit::Command(DisplayAction::Restart) => {
            if let Err(error) = km_api::ops::transport(api, TransportCommand::Restart) {
                entry.show_message(error.to_string());
            }
        }
        km_display::BarHit::Command(DisplayAction::Skip) => {
            if let Err(error) = km_api::ops::transport(api, TransportCommand::Skip) {
                entry.show_message(error.to_string());
            }
        }
        km_display::BarHit::Command(DisplayAction::ToggleQueue) => {
            *show_queue = !*show_queue;
        }
        km_display::BarHit::Command(DisplayAction::TransposeDown) => {
            let cur = machine.snapshot().settings.transpose;
            let next = cur
                .saturating_sub(1)
                .clamp(-km_queue::MAX_TRANSPOSE, km_queue::MAX_TRANSPOSE);
            let patch = SettingsPatch {
                transpose: Some(next),
                ..Default::default()
            };
            if let Err(error) = km_api::ops::apply_settings(api, patch) {
                entry.show_message(error.to_string());
            }
        }
        km_display::BarHit::Command(DisplayAction::TransposeUp) => {
            let cur = machine.snapshot().settings.transpose;
            let next = cur
                .saturating_add(1)
                .clamp(-km_queue::MAX_TRANSPOSE, km_queue::MAX_TRANSPOSE);
            let patch = SettingsPatch {
                transpose: Some(next),
                ..Default::default()
            };
            if let Err(error) = km_api::ops::apply_settings(api, patch) {
                entry.show_message(error.to_string());
            }
        }
        km_display::BarHit::Command(DisplayAction::ToggleMelody) => {
            let enabled = machine.snapshot().settings.melody_enabled;
            let patch = SettingsPatch {
                melody_enabled: Some(!enabled),
                ..Default::default()
            };
            if let Err(error) = km_api::ops::apply_settings(api, patch) {
                entry.show_message(error.to_string());
            }
        }
        km_display::BarHit::TempoDown => {
            let cur = machine.snapshot().settings.tempo_ratio;
            let tempo_milli = (nudge_tempo(cur, -TEMPO_STEP) * 1_000.0).round() as u32;
            let patch = SettingsPatch {
                tempo_milli: Some(tempo_milli),
                ..Default::default()
            };
            if let Err(error) = km_api::ops::apply_settings(api, patch) {
                entry.show_message(error.to_string());
            }
        }
        km_display::BarHit::TempoUp => {
            let cur = machine.snapshot().settings.tempo_ratio;
            let tempo_milli = (nudge_tempo(cur, TEMPO_STEP) * 1_000.0).round() as u32;
            let patch = SettingsPatch {
                tempo_milli: Some(tempo_milli),
                ..Default::default()
            };
            if let Err(error) = km_api::ops::apply_settings(api, patch) {
                entry.show_message(error.to_string());
            }
        }
        km_display::BarHit::Seek
        | km_display::BarHit::Songs
        | km_display::BarHit::Settings
        | km_display::BarHit::InstallPackage
        | km_display::BarHit::SetUp
        | km_display::BarHit::SettingsClose
        | km_display::BarHit::Command(_) => {}
    }
}

/// Triggers *Install packages* from the bottom toolbar Settings menu: delegates to the mobile
/// shell's native document picker on Android/iOS, or opens SDL's file dialog on desktop.
fn trigger_install_package(
    window: &Window,
    choosing: &Arc<AtomicBool>,
    failures: &std::sync::mpsc::Sender<String>,
) {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = (window, choosing, failures);
        crate::opened::request_install_package();
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        choose_package(window, choosing, failures);
    }
}

/// Triggers *Set up the machine* from the bottom toolbar Settings menu: delegates to the mobile
/// shell's embedded WebView on Android/iOS, or opens the system browser on desktop.
fn trigger_open_setup(api: &ApiState, failures: &std::sync::mpsc::Sender<String>) {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = (api, failures);
        crate::opened::request_open_setup();
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        show_setup_page(api, failures);
    }
}

fn nudge_transpose(machine: &Machine, entry: &mut NumberEntry, by: i8) {
    let current = machine.snapshot().settings.transpose;
    set_transpose(machine, entry, current.saturating_add(by));
}

fn set_transpose(machine: &Machine, entry: &mut NumberEntry, semitones: i8) {
    // Clamped here rather than letting the machine reject it, so holding the key down stops at the
    // limit instead of flashing an error at every press.
    let semitones = semitones.clamp(-km_queue::MAX_TRANSPOSE, km_queue::MAX_TRANSPOSE);
    let result = machine.update_settings(&SettingsPatch {
        transpose: Some(semitones),
        ..Default::default()
    });
    report_settings(entry, result);
}

fn report(entry: &mut NumberEntry, result: Result<(), km_api::machine::ControlError>) {
    if let Err(error) = result {
        entry.show_message(error.to_string());
    }
}

fn report_settings(
    entry: &mut NumberEntry,
    result: Result<km_api::machine::Settings, km_api::machine::ControlError>,
) {
    if let Err(error) = result {
        entry.show_message(error.to_string());
    }
}

/// How much of a wallpaper one band sends to the GPU.
///
/// About 60 rows of a 2048-pixel-wide picture. Small enough that a band is a fraction of a
/// millisecond at the launch rate measured on an A10 iPad (a 2048x1536 picture whole in 4.5 to
/// 5 ms), and large enough that the per-call cost of an update stays small beside the copy.
const UPLOAD_BAND_BYTES: usize = 512 * 1024;

/// How long one frame spends sending a wallpaper. At least one band goes whatever it costs.
const UPLOAD_SLICE: Duration = Duration::from_millis(2);

/// A wallpaper on its way to the GPU, a few bands of rows a frame.
///
/// **Whole, it cost a frame of 10 to 16 ms at a song change** on an A10 iPad, against 4.5 to 5 ms
/// for the same picture at launch, because the change a song asks for lands among the song's own
/// first frames. Spread out, it costs each frame at most [`UPLOAD_SLICE`] and a band, and the
/// picture comes a few frames later, which nobody watching a crossfade can tell.
///
/// Held apart from [`Walls::current`] until its last row is up, so a half-sent picture is never
/// drawn.
struct Upload {
    texture: Texture,
    image: km_display::wallpaper::LoadedImage,
    /// The first row not yet sent.
    row: u32,
    /// Time spent sending, across frames, for `--frame-stats`.
    spent: Duration,
    /// How many frames it has taken so far.
    frames: u32,
}

impl Upload {
    /// A texture the picture's size, with nothing in it yet.
    ///
    /// **The loader's bytes go to the GPU as they are.** It hands over tightly packed RGBA, and
    /// `SDL_PIXELFORMAT_RGBA32` names exactly that byte order on any endianness. This used to copy
    /// them into an `ARGB8888` surface, swapping red and blue pixel by pixel, on the render thread.
    /// Measured on a desktop at 1280x720 the surface and the swap were about 1 ms of the 2 the
    /// change cost, and both grow with the screen. A renderer without a native RGBA format
    /// converts inside SDL, which is no worse than converting here.
    fn begin<T>(
        creator: &TextureCreator<T>,
        image: km_display::wallpaper::LoadedImage,
    ) -> Result<Self, String> {
        let format = PixelFormat::try_from(sdl3::sys::pixels::SDL_PIXELFORMAT_RGBA32)
            .map_err(|error| error.to_string())?;
        let texture = creator
            .create_texture_static(format, image.width, image.height)
            .map_err(|error| error.to_string())?;
        Ok(Self {
            texture,
            image,
            row: 0,
            spent: Duration::ZERO,
            frames: 0,
        })
    }

    /// Sends bands until `budget` is spent, and at least one. `Ok(true)` once the last row is up.
    fn advance(&mut self, budget: Duration) -> Result<bool, String> {
        let started = Instant::now();
        let (width, height) = (self.image.width, self.image.height);
        let pitch = width as usize * 4;
        let band = upload_band_rows(pitch);
        while self.row < height {
            let rows = band.min(height - self.row);
            let start = self.row as usize * pitch;
            let end = start + rows as usize * pitch;
            self.texture
                .update(
                    Rect::new(0, self.row as i32, width, rows),
                    &self.image.rgba[start..end],
                    pitch,
                )
                .map_err(|error| error.to_string())?;
            self.row += rows;
            if started.elapsed() >= budget {
                break;
            }
        }
        self.spent += started.elapsed();
        self.frames += 1;
        Ok(self.row >= height)
    }

    /// The finished texture, and with `--frame-stats` a log line saying what sending it cost.
    ///
    /// **Sent before the frame's clock starts**, so `draw_worst_ms` never includes it: it lands in
    /// the frame's `interval_ms`. `upload_ms` is the whole picture across `frames`.
    fn finish(self, logging: bool) -> (Texture, km_display::wallpaper::LoadedImage) {
        if logging {
            tracing::info!(
                width = self.image.width,
                height = self.image.height,
                upload_ms = format_args!("{:.1}", self.spent.as_secs_f32() * 1000.0),
                frames = self.frames,
                "wallpaper uploaded"
            );
        }
        (self.texture, self.image)
    }

    /// Frees the texture of an upload that failed or was never finished.
    fn abandon(self) {
        retire(Some(Wall {
            texture: self.texture,
            name: String::new(),
        }));
    }
}

/// How many rows of a picture `pitch` bytes wide go in one band: at least one.
fn upload_band_rows(pitch: usize) -> u32 {
    u32::try_from((UPLOAD_BAND_BYTES / pitch.max(1)).max(1)).unwrap_or(u32::MAX)
}

/// The catalog lookup the keypad performs, exposed so `main` can report a cold catalog.
pub fn catalog_is_empty(machine: &Machine) -> bool {
    use km_install::CatalogHost as _;

    machine
        .installer()
        .lock_library()
        .search(&SearchQuery {
            limit: 1,
            ..Default::default()
        })
        .map(|songs| songs.is_empty())
        .unwrap_or(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pointer_follows_its_switch_and_comes_back_with_the_menu() {
        assert!(cursor_shown(true, false), "a switch that is on shows it");
        assert!(!cursor_shown(false, false), "a switch that is off hides it");
        assert!(cursor_shown(false, true), "the toolbar brings it back");
    }

    #[test]
    fn the_setup_page_is_the_admin_path_of_the_machine_itself() {
        let info = km_api::connect::resolve_from("0.0.0.0:8177".parse().unwrap(), &[], false);
        assert_eq!(
            own_page(&info, km_api::routes::ADMIN_PAGE_PATH).as_deref(),
            Ok("http://127.0.0.1:8177/admin")
        );
        assert_eq!(own_page(&info, "").as_deref(), Ok("http://127.0.0.1:8177"));
    }

    #[test]
    fn a_server_that_never_bound_has_no_setup_page_to_open() {
        let info = km_api::ConnectInfo::server_failed("Address already in use", 8177);
        let reason = own_page(&info, km_api::routes::ADMIN_PAGE_PATH).unwrap_err();
        assert!(reason.contains("Address already in use"), "{reason}");
    }

    /// One press asks and changes nothing. The same key again, in time, is the answer.
    #[test]
    fn a_new_evening_takes_two_presses_of_the_skip_key() {
        let now = Instant::now();
        let mut question = NewEveningQuestion::default();
        assert!(!question.asked(now));

        assert_eq!(
            question.press(&DisplayAction::Skip, false, now),
            NewEveningAnswer::Asked
        );
        assert!(question.asked(now));
        assert_eq!(
            question.press(&DisplayAction::Skip, false, now + Duration::from_secs(1)),
            NewEveningAnswer::Confirmed
        );
        assert!(!question.asked(now), "and the question is answered");
    }

    /// A held key repeats, and a repeat is no second press.
    #[test]
    fn a_held_skip_key_asks_and_never_answers() {
        let now = Instant::now();
        let mut question = NewEveningQuestion::default();
        question.press(&DisplayAction::Skip, false, now);
        for _ in 0..30 {
            assert_eq!(
                question.press(&DisplayAction::Skip, true, now),
                NewEveningAnswer::Asked
            );
        }
        assert!(question.asked(now), "the question is still open");
    }

    #[test]
    fn another_key_or_a_wait_withdraws_the_question() {
        let now = Instant::now();
        let mut question = NewEveningQuestion::default();

        question.press(&DisplayAction::Skip, false, now);
        assert_eq!(
            question.press(&DisplayAction::ToggleQueue, false, now),
            NewEveningAnswer::Other,
            "the other key does what it always does"
        );
        assert!(!question.asked(now));
        assert_eq!(
            question.press(&DisplayAction::Skip, false, now),
            NewEveningAnswer::Asked,
            "so the next press asks again"
        );

        let late = now + NEW_EVENING_CONFIRM;
        assert!(!question.asked(late));
        assert_eq!(
            question.press(&DisplayAction::Skip, false, late),
            NewEveningAnswer::Asked,
            "a press after the wait asks again"
        );
    }

    #[test]
    fn the_kept_evening_line_counts_and_names_both_keys() {
        let line = kept_evening_line(3, 1, false);
        assert!(line.contains("3 songs, 1 singer"), "{line}");
        assert!(line.contains("SPACE") && line.contains('N'), "{line}");
        assert!(kept_evening_line(1, 2, false).contains("1 song, 2 singers"));
        assert!(kept_evening_line(3, 1, true).contains("again"));
    }

    /// A key or tempo badge names what the song is playing at, and a song that cannot change plays
    /// at its own.
    #[test]
    fn only_a_song_that_changes_key_and_tempo_draws_them() {
        let settings = km_api::machine::Settings {
            transpose: 2,
            tempo_ratio: 1.1,
            ..km_api::machine::Settings::default()
        };
        assert_eq!(drawn_adjustments(true, &settings), (2, 1.1));
        assert_eq!(drawn_adjustments(false, &settings), (0, 1.0));
    }

    /// A desktop drop is a path and passes through untouched, and an iOS URL becomes the path it
    /// names.
    ///
    /// The percent-decoding is the half worth asserting. A package a person named is likely to hold
    /// a space, and `Catalog::install` refuses a `%20` as a file that is not there.
    #[test]
    fn dropped_path_turns_a_drop_into_the_file_it_names() {
        let cases = [
            (
                "a path",
                "/tunes/karaoke/party.kmpkg",
                "/tunes/karaoke/party.kmpkg",
            ),
            (
                "a Windows path",
                r"D:\tunes\karaoke\party.kmpkg",
                r"D:\tunes\karaoke\party.kmpkg",
            ),
            (
                "a URL",
                "file:///var/mobile/Documents/party.kmpkg",
                "/var/mobile/Documents/party.kmpkg",
            ),
            (
                "a URL with a space",
                "file:///var/mobile/Documents/party%20night.kmpkg",
                "/var/mobile/Documents/party night.kmpkg",
            ),
            (
                "a URL naming localhost",
                "file://localhost/var/mobile/party.kmpkg",
                "/var/mobile/party.kmpkg",
            ),
            // An escape is a byte of UTF-8, not a character. Two escapes that mean one letter
            // decode together, or they come out as two wrong letters.
            (
                "a name that is not ASCII",
                "file:///var/mobile/can%C3%A7%C3%B5es.kmpkg",
                "/var/mobile/canções.kmpkg",
            ),
            // A stray `%` is kept rather than swallowed.
            (
                "a trailing percent",
                "file:///var/mobile/100%.kmpkg",
                "/var/mobile/100%.kmpkg",
            ),
            (
                "a percent before non-hex",
                "file:///var/mobile/50%zz.kmpkg",
                "/var/mobile/50%zz.kmpkg",
            ),
        ];
        for (name, dropped, want) in cases {
            assert_eq!(dropped_path(dropped), PathBuf::from(want), "{name}");
        }
    }

    /// What `D` does, driven through the real [`km_api::machine::Controller`] trait.
    ///
    /// Against `TestMachine` rather than a `Machine`, which is the whole reason [`toggle_demo`] is
    /// generic: a real one needs an audio device, a catalog and a window. The double records what
    /// it was asked, so these assert the two calls actually made and not merely the sentence drawn.
    /// What the operating system is told the machine is doing.
    ///
    /// Composed by a function of its own so it can be asserted without a window: the loop that
    /// pushes it needs a display, and what goes wrong here is the shape of a string.
    mod window_title {
        use super::*;

        const BASE: &str = "KaraokeMachine 1.8.0";

        #[test]
        fn a_song_leads_and_the_version_trails() {
            assert_eq!(
                song_window_title("Exagerado", Some("Cazuza"), BASE),
                "Exagerado — Cazuza — KaraokeMachine 1.8.0"
            );
        }

        #[test]
        fn a_song_nobody_named_a_performer_for_draws_no_empty_separator() {
            assert_eq!(
                song_window_title("Exagerado", None, BASE),
                "Exagerado — KaraokeMachine 1.8.0"
            );
            // The package builder's *Title from file name* writes exactly this, so it is not a
            // shape that only a malformed file can produce.
            assert_eq!(
                song_window_title("Exagerado", Some(""), BASE),
                "Exagerado — KaraokeMachine 1.8.0"
            );
            assert_eq!(
                song_window_title("Exagerado", Some("   "), BASE),
                "Exagerado — KaraokeMachine 1.8.0"
            );
        }

        /// The guard that keeps `SDL_SetWindowTitle` off sixty frames a second.
        #[test]
        fn only_a_change_of_song_asks_for_a_new_title() {
            let playing = |title: &str, artist: Option<&str>| NowPlaying {
                origin: km_api::machine::Origin::File {
                    path: "/tunes/karaoke/a.kar".into(),
                },
                title: title.to_owned(),
                artist: artist.map(ToOwned::to_owned),
                language: None,
                singer: None,
                kind: km_catalog::SongKind::Midi,
                duration_ms: 1_000,
                melody_channel: None,
                has_lyrics: true,
                lyrics_hidden: false,
                adjustable: true,
            };

            let idle: Option<(String, Option<String>)> = None;
            assert!(!title_changed(&idle, None), "an idle machine stays idle");
            assert!(title_changed(&idle, Some(&playing("Exagerado", None))));

            let up = Some(("Exagerado".to_owned(), Some("Cazuza".to_owned())));
            assert!(
                !title_changed(&up, Some(&playing("Exagerado", Some("Cazuza")))),
                "the same song frame after frame asks for nothing"
            );
            assert!(title_changed(&up, Some(&playing("Wave", Some("Cazuza")))));
            // The artist alone moves while a machine plays two takes of one title, and a window
            // still owes the room the difference.
            assert!(title_changed(&up, Some(&playing("Exagerado", Some("Ney")))));
            assert!(title_changed(&up, None), "a song ending clears it");
        }
    }

    mod volume_keys {
        use km_api::testing::TestMachine;

        use super::*;

        fn percent(machine: &TestMachine) -> u32 {
            (machine.snapshot().settings.music_volume * 100.0).round() as u32
        }

        #[test]
        fn a_volume_key_steps_the_music_volume_and_stops_at_the_ends() {
            let machine = TestMachine::new();
            let mut muted = None;
            assert_eq!(percent(&machine), 100);

            let flash = change_volume(&machine, &mut muted, DisplayAction::VolumeUp);
            assert_eq!(percent(&machine), 100, "full stays full");
            assert_eq!(flash.text, "volume 100%");

            let flash = change_volume(&machine, &mut muted, DisplayAction::VolumeDown);
            assert_eq!(percent(&machine), 95);
            assert_eq!(flash.text, "volume 95%");
            assert_eq!(flash.kind, km_display::FlashKind::Done);

            for _ in 0..30 {
                change_volume(&machine, &mut muted, DisplayAction::VolumeDown);
            }
            assert_eq!(percent(&machine), 0, "silence stays silence");
        }

        #[test]
        fn mute_puts_the_music_back_where_it_was() {
            let machine = TestMachine::new();
            let mut muted = None;
            change_volume(&machine, &mut muted, DisplayAction::VolumeDown);
            change_volume(&machine, &mut muted, DisplayAction::VolumeDown);

            let flash = change_volume(&machine, &mut muted, DisplayAction::ToggleMute);
            assert_eq!(percent(&machine), 0);
            assert_eq!(flash.text, "sound off");

            let flash = change_volume(&machine, &mut muted, DisplayAction::ToggleMute);
            assert_eq!(percent(&machine), 90);
            assert_eq!(flash.text, "sound on · volume 90%");
        }

        /// A volume key while muted brings the music up from silence, and mute then mutes again
        /// rather than jumping back to the level it forgot.
        #[test]
        fn a_volume_key_while_muted_forgets_the_old_level() {
            let machine = TestMachine::new();
            let mut muted = None;
            change_volume(&machine, &mut muted, DisplayAction::ToggleMute);
            change_volume(&machine, &mut muted, DisplayAction::VolumeUp);
            assert_eq!(percent(&machine), 5);

            change_volume(&machine, &mut muted, DisplayAction::ToggleMute);
            assert_eq!(percent(&machine), 0);
            change_volume(&machine, &mut muted, DisplayAction::ToggleMute);
            assert_eq!(percent(&machine), 5);
        }
    }

    mod demo_key {
        use km_api::testing::{Recorded, TestMachine};

        use super::*;

        #[test]
        fn turning_it_on_asks_for_a_song_rather_than_waiting_out_the_clock() {
            let machine = TestMachine::new();

            let flash = toggle_demo(&machine);

            assert!(machine.demo().enabled, "the mode is on");
            assert_eq!(flash.text, "demo mode on");
            assert_eq!(flash.kind, km_display::FlashKind::Done);
            // The point of the key, and the half a plain `set_demo` would miss: the clock counts
            // idleness, so without this the room stays silent for another whole delay.
            assert!(
                machine.recorded().contains(&Recorded::DemoStarted),
                "turning the mode on must ask for a song, not just move the switch"
            );
            // And never written down: `settings.json` is the owner's switch, not this one.
            assert!(machine.recorded().contains(&Recorded::SetDemo {
                enabled: true,
                persist: false,
            }));
            assert!(!machine.demo().stored, "a key press must not persist");
        }

        #[test]
        fn turning_it_off_says_so_and_asks_for_nothing() {
            let machine = TestMachine::new();
            let _ = toggle_demo(&machine);
            machine.clear_recorded();

            let flash = toggle_demo(&machine);

            assert!(!machine.demo().enabled);
            assert_eq!(flash.text, "demo mode off");
            assert_eq!(flash.kind, km_display::FlashKind::Done);
            assert!(
                !machine.recorded().contains(&Recorded::DemoStarted),
                "switching the mode off must not start a song"
            );
        }

        /// A refusal means *not yet*, and the band has to say that rather than report a failure.
        #[test]
        fn a_refused_song_still_leaves_the_mode_on_and_is_not_a_failure() {
            let machine = TestMachine::new();
            machine
                .queue_add(km_queue::QueueRequest {
                    number: "1001".parse().expect("a song number"),
                    title: "Something".to_owned(),
                    artist: None,
                    singer: None,
                    duration_ms: 0,
                    seat: None,
                })
                .expect("the queue takes it");

            let flash = toggle_demo(&machine);

            assert!(
                machine.demo().enabled,
                "the mode goes on regardless -- it takes the deck once the queue clears"
            );
            assert_eq!(
                flash.kind,
                km_display::FlashKind::Done,
                "not yet is not a failure, and must not get the red band"
            );
            // The machine's own sentence, rather than a second wording for the same fact.
            assert_eq!(
                flash.text,
                "demo mode on · there are songs in the queue to play first"
            );
        }
    }

    /// A closing window writes back what it was left as — unless this run was told, or is Android.
    ///
    /// The window is asked only where the answer is kept, which is the other half of what this
    /// pins: a `Canvas` that has already been dropped, or a platform with nothing to ask, must not
    /// be reached for to produce a value that is then discarded.
    #[test]
    fn only_a_run_that_chose_nothing_remembers_how_it_was_left() {
        let mut asked = false;
        let live = |asked: &mut bool| {
            *asked = true;
            true
        };

        // A run given `--fullscreen` or `--windowed` writes nothing, and does not even look.
        assert_eq!(fullscreen_to_remember(false, || live(&mut asked)), None);
        assert!(!asked, "the window was asked for an answer nobody wanted");

        // A run given neither writes back whatever the window ended as — except on Android, where
        // fullscreen is the platform rather than a choice.
        let remembered = fullscreen_to_remember(true, || live(&mut asked));
        if FULLSCREEN_IS_FIXED {
            assert_eq!(
                remembered, None,
                "Android has no window state worth keeping"
            );
            assert!(!asked);
        } else {
            assert_eq!(remembered, Some(true));
            assert!(asked);
            assert_eq!(fullscreen_to_remember(true, || false), Some(false));
        }
    }

    /// A window closed in a window writes its rect; one closed fullscreen keeps the old one.
    #[test]
    fn only_a_window_closed_in_a_window_remembers_where_it_was() {
        let rect = WindowRect {
            position: Some((200, 150)),
            width: 1000,
            height: 600,
        };
        assert_eq!(window_rect_to_remember(true, rect), None);
        let windowed = window_rect_to_remember(false, rect);
        if FULLSCREEN_IS_FIXED {
            assert_eq!(windowed, None, "Android has no window to place");
        } else {
            assert_eq!(windowed, Some(rect));
        }
    }

    /// A saved position is used only while its title bar lands on a display that is still there.
    #[test]
    fn a_window_saved_on_a_missing_monitor_is_centered() {
        let rect = |x, y| WindowRect {
            position: Some((x, y)),
            width: 1000,
            height: 600,
        };
        // Two screens, the left one at a negative x, which is how a desk with the primary on the
        // right reports itself.
        let primary = Rect::new(0, 0, 1920, 1080);
        let left = Rect::new(-1920, 0, 1920, 1080);

        assert_eq!(
            reachable_position(rect(200, 100), &[primary]),
            Some((200, 100))
        );
        assert_eq!(
            reachable_position(rect(-1500, 100), &[primary, left]),
            Some((-1500, 100))
        );
        // The left monitor has gone.
        assert_eq!(reachable_position(rect(-1500, 100), &[primary]), None);
        // A title bar with only a sliver on screen cannot be grabbed.
        assert_eq!(reachable_position(rect(1900, 100), &[primary]), None);
        // Above the top edge, where the bar is off screen and the body is not.
        assert_eq!(reachable_position(rect(200, -200), &[primary]), None);
        // Nothing to test against, and nothing saved.
        assert_eq!(reachable_position(rect(200, 100), &[]), None);
        let centered = WindowRect {
            position: None,
            ..rect(0, 0)
        };
        assert_eq!(reachable_position(centered, &[primary]), None);
    }

    /// `F10` makes the folder it is about to show, if somebody deleted it since the machine started.
    ///
    /// The measured Windows behavior is what makes this worth a test rather than a line: `start` on
    /// a path that does not exist blocks on a modal dialog instead of failing, so the branch this
    /// removes is one that could not have reported itself. Asserted here rather than by pressing the
    /// key, because [`folder_to_show`] is exactly the part that launches nothing.
    #[test]
    fn f12_makes_the_packages_folder_if_it_is_missing() {
        let scratch = std::env::temp_dir().join(format!(
            "km-f12-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&scratch);
        let paths = crate::settings::Paths::data_rooted_at(scratch.clone());

        let folder = folder_to_show(&paths).expect("the folder is made");
        assert_eq!(folder, paths.packages_dir());
        assert!(
            folder.is_dir(),
            "F10 must not be pointed at a folder that is not there"
        );

        // Twice, because the ordinary case is a folder that already exists and `create_dir_all` has
        // to be quiet about that rather than an error somebody sees on every other press.
        assert_eq!(folder_to_show(&paths).expect("still fine"), folder);

        let _ = std::fs::remove_dir_all(&scratch);
    }

    /// A keyboard draws for the sofa everywhere but on a touch screen, because it may be a remote's.
    /// The desktop case is the one measured: a remote's D-pad at the mouse's scale moved a highlight
    /// nobody could see.
    #[test]
    fn a_keyboard_opens_songs_at_the_televisions_scale() {
        use km_display::UiMode;
        assert_eq!(keyboard_songs_mode(None), UiMode::Tv);
        assert_eq!(keyboard_songs_mode(Some(UiMode::Tv)), UiMode::Tv);
        assert_eq!(keyboard_songs_mode(Some(UiMode::Touch)), UiMode::Touch);
        assert_eq!(keyboard_songs_mode(Some(UiMode::Mouse)), UiMode::Tv);
    }

    /// An air mouse held still enough to press buttons still drifts, and each drift was a layout
    /// flip. Only an open panel at the television's scale is kept.
    #[test]
    fn a_pointer_leaves_an_open_panel_at_the_televisions_scale() {
        use km_display::UiMode;
        assert_eq!(pointer_mode(Some(UiMode::Tv), true), UiMode::Tv);
        assert_eq!(pointer_mode(Some(UiMode::Tv), false), UiMode::Mouse);
        assert_eq!(pointer_mode(Some(UiMode::Touch), true), UiMode::Mouse);
        assert_eq!(pointer_mode(None, true), UiMode::Mouse);
    }

    /// The idle pad is a platform decision and the transport strip is not.
    ///
    /// Driven through the real [`keypad_visible`] and into a real [`KeypadCache`], rather than
    /// re-spelling the condition here: a test carrying its own copy of the expression would keep
    /// passing after somebody simplified the loop back to `!playing || strip_visible`, which still
    /// reads sensibly and silently returns the number pad to every desktop.
    #[test]
    fn the_number_pad_is_conditional_and_the_transport_strip_is_not() {
        let mut cache = KeypadCache::new();
        // `true` here is `melody_available`, which only decides whether the strip has a MELODY key.
        let drawn = |cache: &mut KeypadCache, keypad, number_pad, playing, strip| {
            let visible = keypad_visible(keypad, number_pad, playing, strip);
            !cache
                .get(&Theme::default(), 1920, 1080, playing, true, visible)
                .is_empty()
        };

        // Idle. The desktop declines the pad; Android asks for it.
        assert!(!drawn(&mut cache, true, false, false, false));
        assert!(drawn(&mut cache, true, true, false, false));

        // Playing. The strip appears while its timer is alive whatever the platform decided about
        // the pad, and goes when the timer lapses. This pair is what pins "the strip is unchanged".
        assert!(drawn(&mut cache, true, false, true, true));
        assert!(!drawn(&mut cache, true, false, true, false));

        // And the master switch still overrides both.
        assert!(!drawn(&mut cache, false, true, false, false));
        assert!(!drawn(&mut cache, false, false, true, true));
    }

    /// The pin holds the strip up, and hands the timer back untouched.
    ///
    /// The second half is the one worth a test. Unpinning restores whatever the timer had left
    /// rather than dropping the strip on the spot, which is what makes `Ctrl+F12` usable twice in
    /// a row while somebody works on the layout.
    #[test]
    fn pinning_the_strip_beats_its_timer_without_consuming_it() {
        let now = Instant::now();
        let alive = Some(now + STRIP_LINGER);
        let lapsed = Some(now - Duration::from_secs(1));

        // The timer alone, which is the behavior that must not change.
        assert!(strip_visible(false, alive, now));
        assert!(!strip_visible(false, lapsed, now));
        assert!(!strip_visible(false, None, now));

        // The pin alone, with no press behind it: the strip comes up over a song nobody has
        // touched, which is the whole point of the key.
        assert!(strip_visible(true, None, now));
        assert!(strip_visible(true, lapsed, now));

        // And unpinning gives back the deadline rather than the strip.
        assert!(strip_visible(false, alive, now));
    }

    /// The card fades in, holds at full strength, and fades out to nothing at its end.
    #[test]
    fn an_announcement_fades_in_holds_and_fades_out() {
        let total = Duration::from_secs(5);
        let at = |ms: u64| announce_alpha(Duration::from_millis(ms), total);

        assert_eq!(at(0), 0.0);
        assert!((at(125) - 0.5).abs() < 0.01, "half way up the ramp");
        assert_eq!(at(250), 1.0);
        assert_eq!(at(2_500), 1.0);
        assert_eq!(at(4_750), 1.0);
        assert!((at(4_875) - 0.5).abs() < 0.01, "half way down it");
        assert_eq!(at(5_000), 0.0);
        assert_eq!(at(9_000), 0.0, "a card past its end draws nothing");
    }

    /// A card shorter than its two ramps still peaks at its middle, and one of no length is blank.
    #[test]
    fn a_very_short_announcement_still_reaches_its_peak() {
        let total = Duration::from_millis(200);
        assert_eq!(announce_alpha(Duration::from_millis(100), total), 1.0);
        assert!(announce_alpha(Duration::from_millis(50), total) < 1.0);
        assert_eq!(announce_alpha(Duration::ZERO, Duration::ZERO), 0.0);
    }

    /// The card `km-display` is handed carries the machine's names and the opacity for its moment.
    #[test]
    fn the_drawn_card_carries_the_songs_names_and_its_opacity() {
        let view = crate::machine::AnnouncementView {
            title: "Bola de Meia, Bola de Gude".to_owned(),
            artist: None,
            singer: Some("Ana".to_owned()),
            elapsed: Duration::from_secs(2),
            total: Duration::from_secs(5),
        };
        let card = announcement_for(&view);

        assert_eq!(card.title, "Bola de Meia, Bola de Gude");
        assert_eq!(card.artist, None);
        assert_eq!(card.singer, Some("Ana"));
        assert_eq!(card.alpha, 1.0);
    }

    /// A song three minutes long, for the tests that want a middle to be hidden in.
    const LONG_SONG_MS: u32 = 180_000;

    /// The bar visits both ends of a song and the words have the middle.
    ///
    /// Both screens, because the rule is now one rule and only the width of the window differs.
    #[test]
    fn the_position_bar_visits_both_ends_of_a_song() {
        for picture in [false, true] {
            let window = position_window_ms(picture);
            let unasked =
                |position| position_visible(false, false, picture, position, LONG_SONG_MS);

            assert!(unasked(0), "the bar is up as the song begins");
            assert!(unasked(window - 1), "and to the end of the first window");
            assert!(
                !unasked(window),
                "then the words have the screen for the middle of the song"
            );
            assert!(!unasked(LONG_SONG_MS / 2));
            assert!(
                !unasked(LONG_SONG_MS - window - 1),
                "up to the frame before the last window"
            );
            assert!(unasked(LONG_SONG_MS - window), "which it is drawn through");
            assert!(unasked(LONG_SONG_MS), "and at the end");
        }
    }

    /// The two windows differ by screen, and the machine's own is the wider.
    ///
    /// One assertion, and it is the one that would go quietly if somebody folded the two constants
    /// into one: the row a picture song's bar takes is a row of that song's words, and the row it
    /// takes on the machine's own screen holds nothing else.
    #[test]
    fn the_wider_window_belongs_to_the_machines_own_screen() {
        assert!(position_window_ms(false) > position_window_ms(true));
    }

    /// A song shorter than two windows keeps its bar the whole way through.
    ///
    /// The two ends overlap, and a song that is all beginning and all end is drawn as both rather
    /// than as neither.
    #[test]
    fn a_short_song_keeps_its_bar_throughout() {
        for picture in [false, true] {
            let window = position_window_ms(picture);
            let duration = window + window / 2;
            for position in [0, window / 2, window, duration - 1, duration] {
                assert!(
                    position_visible(false, false, picture, position, duration),
                    "a song of {duration}ms has no middle to hide in at {position}ms"
                );
            }
        }
    }

    /// A song with no length draws no bar unasked, and draws the empty track when asked.
    ///
    /// A bar with no length cannot move, so unasked it would take a row to say nothing. A key press
    /// is answered anyway: somebody who pressed something has to see the machine heard it.
    #[test]
    fn a_song_with_no_length_draws_no_bar_unasked() {
        for picture in [false, true] {
            assert!(
                !position_visible(false, false, picture, 0, 0),
                "a length of zero is the one thing the window cannot answer about"
            );
            assert!(position_visible(true, false, picture, 0, 0));
            assert!(position_visible(false, true, picture, 0, 0));
        }
    }

    /// A stopped song keeps its bar for as long as it is stopped.
    ///
    /// The position stops advancing with the song, so the window cannot answer for it, and this is
    /// the one state where how far through the song is is all there is left to say. It outlasts the
    /// key that stopped the song, which is the half worth a test: the deadline is lapsed here.
    #[test]
    fn a_stopped_song_keeps_its_bar_past_the_key_that_stopped_it() {
        let middle = LONG_SONG_MS / 2;
        for picture in [false, true] {
            assert!(
                !position_visible(false, false, picture, middle, LONG_SONG_MS),
                "the middle of a playing song has no bar"
            );
            assert!(
                position_visible(false, true, picture, middle, LONG_SONG_MS),
                "and the middle of a stopped one does"
            );
        }
    }

    /// A song change holds the queue's waits until the audio reports the new song.
    ///
    /// The frame a song loads carries the new length beside the old position. A wait read off that
    /// pair is wrong for every entry, so the position counts as stale until it moves.
    #[test]
    fn a_position_is_stale_until_the_audio_reports_the_new_song() {
        // The song before stopped at 3:19, and the new song has loaded.
        let stale = Some(199_000);
        assert!(
            !position_is_fresh(stale, 199_000),
            "the device has not reported"
        );
        assert!(
            position_is_fresh(stale, 20),
            "the first report of the new song"
        );
        // A first song on an idle deck: zero until the device reports.
        assert!(!position_is_fresh(Some(0), 0));
        assert!(position_is_fresh(Some(0), 250));
        // And a song already under way has nothing held against it.
        assert!(position_is_fresh(None, 199_000));
    }

    /// A song change shows the bar while the position still reports the song before it.
    ///
    /// **The regression test for the raise on a song change.** `now_playing` reaches the frame from
    /// the locked state as soon as a song is loaded, while `position_ms` waits on the audio
    /// callback — so a frame in between holds the new song's length beside the old song's position,
    /// which is past both windows and can land inside the *end* one when the song before was the
    /// longer. Nothing the window can compute from that pair is about either song, and the deadline
    /// is what carries the start of a song until the device reports.
    #[test]
    fn a_song_change_shows_the_bar_before_the_audio_reports() {
        let now = Instant::now();
        let wanted = position_wanted(false, Some(now + POSITION_LINGER), now);

        // The song before was the shorter, so its position lands in this song's middle.
        let hidden = 100_000;
        // The song before was the longer, so `duration - position` saturates to zero and the
        // window reports the *end* of a song that has not started.
        let ending = LONG_SONG_MS + 20_000;

        for picture in [false, true] {
            assert!(
                !within_position_window(picture, hidden, LONG_SONG_MS),
                "read alone this pair hides the bar as the song begins"
            );
            assert!(
                within_position_window(picture, ending, LONG_SONG_MS),
                "and this one calls the beginning of the song its end"
            );

            // Neither answer is about either song, and neither is reached: the deadline carries
            // both frames until the device reports a position belonging to this song.
            assert!(position_visible(
                wanted,
                false,
                picture,
                hidden,
                LONG_SONG_MS
            ));
            assert!(position_visible(
                wanted,
                false,
                picture,
                ending,
                LONG_SONG_MS
            ));
        }
    }

    /// The pin holds the bar, and a lapsed deadline does not.
    ///
    /// The bar's deadline is its own and not the strip's, so this drives the real predicate: only a
    /// D-pad move and a touch raise the strip, and a bar that followed it would be absent from the
    /// machine somebody is sitting at with a keyboard.
    #[test]
    fn the_position_bar_follows_its_own_deadline_and_the_pin() {
        let now = Instant::now();
        let alive = Some(now + POSITION_LINGER);
        let lapsed = Some(now - Duration::from_secs(1));

        assert!(position_wanted(false, alive, now));
        assert!(!position_wanted(false, lapsed, now));
        assert!(!position_wanted(false, None, now));

        // The pin with no press behind it, so somebody working on the layout sees the bar and the
        // strip together for as long as they need to.
        assert!(position_wanted(true, None, now));
        assert!(position_wanted(true, lapsed, now));
    }

    /// A machine with no transport strip keeps a picture song's bar.
    ///
    /// **This is the case the composition exists to protect.** `display.keypad` off means there are
    /// no touch targets and so no strip at all, and a bar that had waited for one would wait for
    /// ever. Driven through both real functions rather than re-spelling either: a test carrying its
    /// own copy would keep passing after somebody simplified the loop to read `keypad_visible`,
    /// which reads sensibly and takes the bar off every appliance with the pad switched off.
    #[test]
    fn a_machine_with_no_transport_strip_keeps_a_picture_songs_bar() {
        let now = Instant::now();
        let alive = Some(now + POSITION_LINGER);

        assert!(
            !keypad_visible(false, true, true, true),
            "with the master switch off there is no strip to wait for"
        );
        assert!(
            position_visible(
                position_wanted(false, alive, now),
                false,
                true,
                LONG_SONG_MS / 2,
                LONG_SONG_MS
            ),
            "and the bar comes up anyway, because it follows its own deadline"
        );
        assert!(
            position_visible(false, false, true, 0, LONG_SONG_MS),
            "and a song beginning needs no strip either"
        );
    }

    /// The appliance's measured period: 8192 frames at 48 kHz.
    const P: u32 = 170;
    /// A plausible per-callback step in whatever unit is being smoothed.
    const STEP: u32 = 170;

    /// Feeds `reported` at `t`, having already established a step of `STEP`.
    fn primed(now: Instant) -> (StepSmoother, Instant) {
        let mut c = StepSmoother::new();
        c.smooth(1_000, P, true, now);
        let next = now + Duration::from_millis(u64::from(P));
        c.smooth(1_000 + STEP, P, true, next);
        (c, next)
    }

    #[test]
    fn the_first_report_is_shown_unchanged_because_no_step_is_known_yet() {
        let mut c = StepSmoother::new();
        assert_eq!(c.smooth(1_000, P, true, Instant::now()), 1_000);
    }

    /// Once a step is known, one report after it is swept forward by elapsed time, and a seek or a
    /// pause shows the report exactly.
    ///
    /// Each row primes a smoother to a step of `STEP`, then feeds one report some time after the
    /// last.
    #[test]
    fn a_primed_smoother_sweeps_a_step_and_lands_a_seek_exactly() {
        // The report the priming ended on.
        let at = 1_000 + STEP;
        let half = Duration::from_millis(u64::from(P) / 2);
        let soon = Duration::from_millis(10);
        let quiet = Duration::from_secs(30);
        let jumped = at + STEP * StepSmoother::SEEK_FACTOR + 1;
        // Twice the usual step: a tempo change or a long block, not a seek.
        let varied = at + STEP * 2;
        // Each row is a label, the report, whether it plays, the time since the priming, and the
        // value shown.
        let cases: [(&str, u32, bool, Duration, u32); 7] = [
            // Re-reading the same report at the same instant: the sweep has not started.
            ("half a step early", at, true, Duration::ZERO, at - STEP / 2),
            ("sweeps between reports", at, true, half, at),
            // The sweep never passes one step when the engine goes quiet.
            ("a quiet engine", at, true, quiet, at + STEP / 2),
            ("a seek backwards lands", 500, true, soon, 500),
            ("a far jump forward is a seek", jumped, true, soon, jumped),
            ("a varied step is a step", varied, true, soon, varied - STEP),
            // A paused position is never invented.
            ("a pause", at, false, Duration::from_millis(200), at),
        ];
        for (name, reported, playing, after, want) in cases {
            let (mut c, t) = primed(Instant::now());
            assert_eq!(c.smooth(reported, P, playing, t + after), want, "{name}");
        }
    }

    /// The property the design rests on: no seam where the staircase used to step.
    #[test]
    fn the_sweep_joins_up_exactly_when_the_next_report_arrives() {
        let (mut c, t) = primed(Instant::now());
        let due = t + Duration::from_millis(u64::from(P));
        let last = c.smooth(1_000 + STEP, P, true, due);
        let first = c.smooth(1_000 + 2 * STEP, P, true, due);
        assert_eq!(
            last, first,
            "a seam here is the judder this exists to remove"
        );
    }

    #[test]
    fn the_average_matches_the_staircase_so_the_offset_judged_by_eye_still_holds() {
        let (mut c, t) = primed(Instant::now());
        let mut total: u64 = 0;
        for step in 0..P {
            total += u64::from(c.smooth(
                1_000 + STEP,
                P,
                true,
                t + Duration::from_millis(u64::from(step)),
            ));
        }
        let mean = total / u64::from(P);
        let staircase = u64::from(1_000 + STEP);
        assert!(
            (mean as i64 - staircase as i64).abs() <= 1,
            "mean drifted to {mean}, staircase was {staircase}"
        );
    }

    #[test]
    fn a_pause_is_not_counted_as_song_time_when_play_resumes() {
        let (mut c, t) = primed(Instant::now());
        c.smooth(1_000 + STEP, P, false, t + Duration::from_secs(10));
        // Ten seconds paused must not become ten seconds of song: the step is forgotten with the
        // anchor, so the first frame back shows exactly what the engine says.
        assert_eq!(
            c.smooth(1_000 + STEP, P, true, t + Duration::from_secs(10)),
            1_000 + STEP
        );
    }

    #[test]
    fn nothing_is_smoothed_before_a_stream_has_ever_run() {
        let mut c = StepSmoother::new();
        let t = Instant::now();
        assert_eq!(c.smooth(1_000, 0, true, t), 1_000);
        assert_eq!(
            c.smooth(1_000, 0, true, t + Duration::from_millis(500)),
            1_000
        );
    }

    // -- the heard lag ----------------------------------------------------------------------------

    #[test]
    fn no_lag_draws_the_position_and_the_offset_exactly_as_before() {
        // Every ALSA machine, Tizen, and any backend that reports nothing: bit for bit, at any
        // tempo, including the nonsense a hand-edited settings file can hold.
        for position in [0, 1, 999, 61_234, u32::MAX] {
            for ratio in [0.0, 0.75, 1.0, 1.25, f32::NAN, f32::MAX] {
                assert_eq!(heard_position_ms(position, 0, ratio), position);
            }
        }
        for offset in [
            -km_display::lyrics::MAX_LYRIC_OFFSET_MS,
            -40,
            0,
            60,
            km_display::lyrics::MAX_LYRIC_OFFSET_MS,
        ] {
            assert_eq!(lyric_shift_ms(offset, 0), i32::from(offset));
        }
    }

    #[test]
    fn the_position_drawn_is_behind_by_the_lag_in_song_time() {
        assert_eq!(heard_position_ms(10_000, 194, 1.0), 9_806);
        // Faster playback covers more song in the same wall-clock lag.
        assert_eq!(heard_position_ms(10_000, 200, 1.25), 9_750);
        assert_eq!(heard_position_ms(10_000, 200, 0.75), 9_850);
        // The start of a song is the start, not the end of a wrapped u32.
        assert_eq!(heard_position_ms(100, 194, 1.0), 0);
        // A tempo out of range is held to the engine's ceiling, and a lag to km-audio's.
        assert_eq!(
            heard_position_ms(10_000, 200, 99.0),
            heard_position_ms(10_000, 200, km_queue::MAX_TEMPO_RATIO)
        );
        assert_eq!(
            heard_position_ms(10_000, 9_000, 1.0),
            10_000 - km_audio::latency::MAX_OUTPUT_LATENCY_MS
        );
    }

    #[test]
    fn a_midi_songs_shift_folds_the_lag_into_the_rooms_offset() {
        assert_eq!(lyric_shift_ms(0, 194), -194);
        assert_eq!(lyric_shift_ms(60, 194), -134);
        // The widest the two can reach together is still inside what `shift_ticks` accepts, so the
        // lag is never clipped off a room that also set the most negative offset.
        let widest = lyric_shift_ms(-km_display::lyrics::MAX_LYRIC_OFFSET_MS, u32::MAX);
        assert_eq!(
            widest,
            -i32::from(km_display::lyrics::MAX_LYRIC_OFFSET_MS)
                - km_audio::latency::MAX_OUTPUT_LATENCY_MS as i32
        );
        assert!(widest.abs() <= km_display::lyrics::MAX_SHIFT_MS);
    }

    /// **A band is never empty**, so a picture wider than a band's bytes still finishes.
    #[test]
    fn a_wallpaper_band_is_at_least_one_row() {
        assert_eq!(upload_band_rows(UPLOAD_BAND_BYTES * 3), 1);
        assert_eq!(
            upload_band_rows(0),
            u32::try_from(UPLOAD_BAND_BYTES).unwrap()
        );
        assert_eq!(upload_band_rows(2048 * 4), 64);
    }

    /// A picture with each pixel different, so a band sent to the wrong rows shows.
    fn numbered_picture(width: u32, height: u32) -> km_display::wallpaper::LoadedImage {
        let rgba = (0..width * height)
            .flat_map(|index| {
                let [a, b, c, _] = index.wrapping_mul(2_654_435_761).to_le_bytes();
                [a, b, c, 255]
            })
            .collect();
        km_display::wallpaper::LoadedImage {
            source: km_display::wallpaper::ImageSource::File(PathBuf::from("numbered.png")),
            width,
            height,
            rgba,
        }
    }

    /// The pixels a texture draws over the whole of `canvas`, which made it.
    fn drawn(canvas: &mut Canvas<sdl3::surface::Surface<'static>>, texture: &Texture) -> Vec<u8> {
        canvas.copy(texture, None, None).unwrap();
        // A renderer queues what it is asked to draw, and the surface holds none of it until then.
        canvas.present();
        let mut pixels = Vec::new();
        canvas
            .surface_mut()
            .with_lock(|bytes| pixels.extend_from_slice(bytes));
        pixels
    }

    /// **Sent in bands, the picture is the one sent whole**: every row lands where it belongs,
    /// the last band included, which is shorter than the rest.
    #[test]
    fn a_wallpaper_sent_in_bands_is_the_picture_sent_whole() {
        // Three bands of a 512-pixel-wide picture: 256 rows, 256, and the 88 left over.
        let (width, height) = (512, 600);
        let format = PixelFormat::try_from(sdl3::sys::pixels::SDL_PIXELFORMAT_ARGB8888).unwrap();
        let surface = sdl3::surface::Surface::new(width, height, format).unwrap();
        let mut canvas = surface.into_canvas().unwrap();
        let creator = canvas.texture_creator();

        let mut upload = Upload::begin(&creator, numbered_picture(width, height)).unwrap();
        // A zero budget sends one band a call, which is the slowest a frame can go.
        let mut calls = 1;
        while !upload.advance(Duration::ZERO).unwrap() {
            calls += 1;
        }
        assert_eq!(calls, 3, "one band a call, the last one short");
        let (banded, image) = upload.finish(false);

        // The reference is one plain `update` of the whole picture, not this code with a large
        // budget, which would put a band in the wrong rows on both sides alike.
        let rgba = PixelFormat::try_from(sdl3::sys::pixels::SDL_PIXELFORMAT_RGBA32).unwrap();
        let mut whole = creator.create_texture_static(rgba, width, height).unwrap();
        whole.update(None, &image.rgba, width as usize * 4).unwrap();

        let expected = drawn(&mut canvas, &whole);
        assert!(
            expected.chunks(4).any(|pixel| pixel[..3] != [0, 0, 0]),
            "the reference has to be the picture, not an empty surface"
        );
        assert!(
            drawn(&mut canvas, &banded) == expected,
            "a band went astray"
        );
        retire(Some(Wall {
            texture: banded,
            name: String::new(),
        }));
        retire(Some(Wall {
            texture: whole,
            name: String::new(),
        }));
    }

    #[test]
    fn top_edge_swipe_triggers_on_vertical_pull_from_top_band() {
        let mut swipe = TopEdgeSwipe::default();
        let h = 1000.0;
        // Starts inside the top 15% band (y = 40 <= 150) and moves down 90 px (>= 80).
        swipe.begin(1, 500.0, 40.0, h);
        assert!(!swipe.motion(1, 505.0, 100.0, h), "below threshold");
        assert!(swipe.motion(1, 510.0, 130.0, h), "crossed threshold");
        assert!(!swipe.motion(1, 510.0, 300.0, h), "fires once per gesture");
    }

    #[test]
    fn top_edge_swipe_accepts_negative_y_in_notch_inset() {
        let mut swipe = TopEdgeSwipe::default();
        let h = 1000.0;
        swipe.begin(7, 300.0, -20.0, h);
        assert!(swipe.motion(7, 305.0, 70.0, h));
    }

    #[test]
    fn top_edge_swipe_ignores_mid_screen_horizontal_and_other_fingers() {
        let mut swipe = TopEdgeSwipe::default();
        let h = 1000.0;
        // Mid-screen start is ignored.
        swipe.begin(1, 500.0, 400.0, h);
        assert!(!swipe.motion(1, 500.0, 600.0, h));

        // Mostly horizontal swipe from top band is ignored.
        swipe.begin(2, 100.0, 20.0, h);
        assert!(!swipe.motion(2, 300.0, 120.0, h));

        // Other finger does not advance active swipe; ending the active finger cancels it.
        swipe.begin(3, 200.0, 20.0, h);
        assert!(!swipe.motion(4, 200.0, 200.0, h));
        swipe.end(3);
        assert!(!swipe.motion(3, 200.0, 200.0, h));
    }
}
