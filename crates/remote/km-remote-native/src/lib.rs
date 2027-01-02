//! The offline remote for screens written in Swift and Kotlin.
//!
//! An app holds one [`Session`]. It is the whole remote: the copy of the song list, the favorites,
//! the machine on the network, and what this phone keeps. The app draws, and decides nothing that
//! the web pages also decide. Both ask `km-remote-flows`.
//!
//! # How an app uses it
//!
//! 1. **Open it once**, when the app starts, with a folder of the app's own and the device's
//!    languages. It answers at once from what is on the device, before any machine is found.
//! 2. **Follow it.** [`Session::follow`] looks for the machine and tells one [`SessionListener`]
//!    everything it knows, then each change. The app keeps the newest of each kind of [`Update`] in
//!    one store that every screen reads. A screen that appears needs no call for these.
//! 3. **Call [`Session::resume`] each time the app comes to the front.** Nothing is needed when it
//!    goes to the back: the system freezes the app, and the machine is tried again on return.
//! 4. **Never shut it down** in an app that ends with its process. [`Session::shutdown`] is for a
//!    test, and for an app that opens another folder.
//!
//! An app that replaces the web-based remote asks [`web_remote_waits`] before it opens the session. When
//! that says yes, it reads the web view's cookies and the typed address, and hands them over in
//! [`SessionConfig::web_remote`].
//!
//! In Swift the store is a class on the main actor, and in Kotlin it moves to the main thread:
//!
//! ```swift
//! @MainActor @Observable final class Store: SessionListener {
//!     private(set) var now: NowCard?
//!     private(set) var queue: [QueueRow] = []
//!
//!     func changed(update: Update) async {
//!         switch update {
//!         case .now(let now): self.now = now
//!         case .queue(let queue): self.queue = queue
//!         default: break
//!         }
//!     }
//! }
//! ```
//!
//! ```kotlin
//! class Store : SessionListener {
//!     val screen = MutableStateFlow(Screen())
//!
//!     override suspend fun changed(update: Update) = withContext(Dispatchers.Main) {
//!         screen.update { held ->
//!             when (update) {
//!                 is Update.Now -> held.copy(now = update.now)
//!                 is Update.Queue -> held.copy(queue = update.queue)
//!                 else -> held
//!             }
//!         }
//!     }
//! }
//! ```
//!
//! **The listener is called on a background thread, one update at a time.** The next one waits until
//! the call returns, and until then a newer update replaces an older one of its kind. A screen that
//! is slow, or an app that was frozen, gets the present and no backlog.
//!
//! # Reading and acting
//!
//! Every other call is `async` in Swift and `suspend` in Kotlin, and may be made from any thread.
//!
//! - **Lists are read by the screen that shows them**, with [`Session::browse`], a page at a time.
//!   They come from this device, so the machine may be off. A screen reads its list again when
//!   [`CopyProgress::Done`] says that the songs changed, and after a favorite changed.
//! - **An action answers with a sentence**, [`Said`], and mostly with what the screen then draws. The
//!   answer to a refused action holds what the machine really has. The app shows the sentence and
//!   never writes one of its own.
//! - **An error is always a [`SessionError::Failed`]** with a sentence in it. It means that there is
//!   no answer to draw.
//! - **What to show follows [`Offers`]**, from [`Update::Access`]. An app compares no level itself. While
//!   the machine is away they are the ones it told last, with [`AccessState::remembered`], so a control
//!   stays in its place and is disabled. It
//!   calls [`Session::screen_opened`] when somebody goes to another screen, because the machine does not
//!   announce another access level.
//! - **An action that began always finishes**, also when the screen that asked is gone and its Swift
//!   task or Kotlin scope was canceled.
//!
//! # A newer version
//!
//! The session checks once a day for a newer release, by the rules of the web-based remote, and
//! [`Session::updates`] is what Setup shows. **An app from a store that updates it has none of this**:
//! the app passes the name of its installer in [`SessionConfig::installer`], and the session then asks
//! nobody and answers with nothing to draw.
//!
//! [`licenses`] are the texts for the Licenses page. They need no session.
//!
//! # Words
//!
//! What a call returns is in the reader's language already. The labels of the app itself come from
//! [`Words`], which reads the same catalogs as the web pages: [`Words::text`] takes a key of
//! `km-remote-flows/i18n/en.ftl`, and [`Words::text_with`] fills in names and counts and picks the
//! plural. After [`Session::set_language`] the app asks for [`Session::words`] again, and the
//! listener is told everything again in the new language.
//!
//! # Building it
//!
//! `tools/port/remote-native/apple/core.sh` and `tools/port/remote-native/android/core.sh` build the
//! library with its bindings. `task test:remote-native:swift` and `task test:remote-native:kotlin`
//! call it from both languages on a computer. The bindings are generated and not committed. In Xcode they are a module of their own in the Swift 5 mode, because
//! UniFFI's code for `async` calls does not compile in the Swift 6 mode.
//!
//! | Feature | For |
//! |---|---|
//! | `sweep` | iOS, where an app may not multicast. It asks each address of the subnet. |
//! | `mdns` | Android and macOS, which hear the machine's announcement. |
//!
//! With neither, a machine is found by its address alone, which is what the tests do.

mod error;
mod licenses;
mod log;
mod preferences;
mod records;
mod session;
mod takeover;
mod updates;
mod words;

use std::sync::{Arc, OnceLock};

use km_remote_core::find::Locator;

pub use error::{FaultKind, SessionError};
pub use licenses::{License, licenses};
pub use records::*;
pub use session::{Session, SessionConfig};
pub use takeover::{WebCookie, WebRemote, web_remote_waits};
pub use updates::{SessionListener, Update};
pub use words::{Language, WordValue, Words, languages};

uniffi::setup_scaffolding!();

/// How this build looks for a machine.
///
/// **One for the process, and never one for each session.** The mDNS daemon lives until the process
/// ends, so an app that opens a second session would run a second daemon.
fn locator() -> Arc<dyn Locator> {
    static LOCATOR: OnceLock<Arc<dyn Locator>> = OnceLock::new();
    Arc::clone(LOCATOR.get_or_init(|| {
        #[cfg(feature = "sweep")]
        return Arc::new(km_remote_core::find::Sweep::new());
        #[cfg(all(feature = "mdns", not(feature = "sweep")))]
        return Arc::new(km_remote_core::find::Mdns::new());
        #[cfg(not(any(feature = "mdns", feature = "sweep")))]
        return Arc::new(km_remote_core::find::NoLocator);
    }))
}
