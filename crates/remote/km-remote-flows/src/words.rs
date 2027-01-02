//! What the remote says, and how a refusal becomes a sentence.
//!
//! **The catalog is this crate's**, and not the web pages', because every interface of the remote
//! says the same sentences. The keys that the web pages' markup asks for are checked in
//! `km-remote-pages`' `markup.rs`, because the templates are there.
//!
//! # Rendering a refusal
//!
//! [`refusal_key`] is the whole of the cross-process design. The machine sends a stable code; this
//! turns it into a message id; the page looks it up in the viewer's own language. **The machine's
//! sentence is never rendered** — it is English, written by a process that has no idea who is
//! reading, and putting it on the page is how an English sentence ends up inside a Portuguese one.
//! It stays in the log, where whoever is diagnosing wants it.
//!
//! A code this build does not know is not an error. It falls back to `error-unavailable`, the
//! sentence a refusal with no name of its own gets — so an offline remote talking to a newer
//! machine degrades to a true sentence rather than to a blank or a shrug.

use sm_locale::{Catalog, Catalogs, Locale};

/// The remote's own words, one catalog per locale.
///
/// `include_str!`, per `Bundling assets` — this crate ends up inside the machine, inside `km-remote-web`,
/// inside an APK and inside an iOS app, and a catalog that failed to travel would leave a page of
/// `⟦error-queue-full⟧`.
static CATALOGS: Catalogs = Catalogs::new(
    "remote",
    &[
        (Locale::English, include_str!("../i18n/en.ftl")),
        (
            Locale::BrazilianPortuguese,
            include_str!("../i18n/pt-BR.ftl"),
        ),
    ],
);

/// The remote's messages for one locale, parsed once.
///
/// `&'static` because that is what askama's values store needs to hold one — see
/// `sm_locale::filters`.
#[must_use]
pub fn messages(locale: Locale) -> &'static Catalog {
    CATALOGS.get(locale)
}

/// The generic refusal, and the fallback for a code this build does not know.
pub const ERROR_UNAVAILABLE: &str = "error-unavailable";
/// The queue is at its limit.
pub const ERROR_QUEUE_FULL: &str = "error-queue-full";
/// A password is needed.
pub const ERROR_UNAUTHORIZED: &str = "error-unauthorized";
/// The song, entry or folder is gone.
pub const ERROR_NOT_FOUND: &str = "error-not-found";
/// The command went out and was never confirmed. Not a fault; see `RemoteError::NotAcknowledged`.
pub const ERROR_NOT_ACKNOWLEDGED: &str = "error-not-acknowledged";
/// Anything else.
pub const ERROR_FAILED: &str = "error-failed";

/// The message id for one of the machine's stable refusal codes.
///
/// **The only place the two vocabularies meet.** Everything to the left of an arm is `km-api`'s or
/// `karaokemachine`'s; everything to the right is this crate's catalog. Keeping them apart is what
/// lets either be renamed without the other noticing — and what stops a page rendering a code it
/// half-recognizes.
#[must_use]
pub fn refusal_key(code: &str) -> &'static str {
    match family(code) {
        km_app_codes::NO_KEY => "error-no-key",
        km_app_codes::NO_TEMPO => "error-no-tempo",
        km_app_codes::NO_MELODY => "error-no-melody",
        km_app_codes::NO_MELODY_CHANNEL => "error-no-melody-channel",
        km_app_codes::NOTHING_PLAYING => "error-nothing-playing",
        km_app_codes::NOTHING_LOADED => "error-nothing-loaded",
        km_app_codes::NOTHING_QUEUED => "error-nothing-queued",
        km_app_codes::NO_SOUND => "error-no-sound",
        km_app_codes::LIBRARY_OFFLINE => "error-library-offline",
        // A singer's seat and requests. `km-queue` refuses, and `km-api` names each refusal.
        "name_taken" => "error-name-taken",
        "name_required" => "error-name-required",
        "unnamed_taken" => "error-unnamed-taken",
        "device_full" => "error-device-full",
        "singers_full" => "error-singers-full",
        "singer_requests_full" => "error-singer-requests-full",
        "requests_full" => "error-requests-full",
        "request_finished" => "error-request-finished",
        "requests_closed" => "error-requests-closed",
        "request_not_waiting" => "error-request-not-waiting",
        crate::machine::NO_FAVORITES => "error-no-favorites",
        crate::machine::NO_DEMO => "error-no-demo",
        crate::machine::PLAYER_OFFLINE => "error-player-offline",
        // Including `unavailable` itself, which is what a machine sends for a refusal that has no
        // finer name — and what an older or newer one sends for a name this build cannot place.
        _ => ERROR_UNAVAILABLE,
    }
}

/// The message id for one of this device's own stable codes.
///
/// **The third place two vocabularies meet, and the nearest one.** [`refusal_key`] maps what the
/// *machine* said and [`how_key`] maps what the *locator* decided; this maps what `km-remote-core`
/// decided — a machine that has stopped answering, a folder name already taken, an address box
/// submitted empty. That crate is in this process, which is what made sending finished sentences
/// look harmless, and it has no catalog and no viewer to ask, which is what made it wrong.
///
/// `None` for a code this build has no message for. Every caller has its own right answer to that:
/// a toast falls back to [`ERROR_FAILED`], and the banner draws nothing rather than a wrong reason.
#[must_use]
pub fn code_key(code: &str) -> Option<&'static str> {
    match code {
        crate::machine::codes::NOT_ANSWERING => Some("offline-not-answering"),
        crate::machine::codes::NONE_FOUND => Some("offline-none-found"),
        crate::machine::codes::STREAM_CLOSED => Some("offline-stream-closed"),
        crate::machine::codes::LOOKING => Some("connection-looking"),
        crate::machine::codes::CONNECTING => Some("connection-connecting"),
        crate::machine::codes::ADDRESS_NEEDED => Some("machine-type-address"),
        crate::machine::codes::FOLDER_NEEDS_NAME => Some("folder-needs-name"),
        crate::machine::codes::FOLDER_NAME_TAKEN => Some("folder-name-taken"),
        crate::machine::codes::ONLY_FOLDER => Some("folder-only-one"),
        _ => None,
    }
}

/// The message id for how a machine's address was arrived at.
///
/// **The second place the two vocabularies meet**, and it is the [`refusal_key`] bargain one screen
/// over: `km-remote-core` sends a stable code, this turns it into a message id, and the page looks
/// it up in the viewer's own language. It used to send the English words and the card printed them,
/// so a Portuguese reader was told their machine was `remembered`.
///
/// A code this build does not know renders nothing rather than a wrong sentence — unlike a refusal,
/// which has a true generic to fall back to. There is no true generic for *how* an address was
/// arrived at, and the line it sits on reads perfectly well without it.
#[must_use]
pub fn how_key(code: &str) -> Option<&'static str> {
    match code {
        "asked-for" => Some("machine-how-asked-for"),
        "remembered" => Some("machine-how-remembered"),
        "machine-moved" => Some("machine-how-moved"),
        "adopted" => Some("machine-how-adopted"),
        "chosen" => Some("machine-how-chosen"),
        _ => None,
    }
}

/// Which kind of song a refusal is about, for the three messages that select on it.
///
/// The kind rides in the code — `no_key_video` — because it has to reach the page and the code is
/// the only stable thing on this wire; see the machine's `no_key_code`. A code with no kind, and a
/// code from a build that spells its kinds differently, both come back `other`, whose arm is a true
/// sentence about any song.
#[must_use]
pub fn refusal_kind(code: &str) -> &'static str {
    match code.rsplit_once('_').map(|(_, kind)| kind) {
        Some("midi") => "midi",
        Some("video") => "video",
        Some("cdg") => "cdg",
        Some("ultrastar") => "ultrastar",
        Some("lrc") => "lrc",
        _ => "other",
    }
}

/// A code with its kind suffix removed, so one arm serves every kind of one refusal.
fn family(code: &str) -> &str {
    match code.rsplit_once('_') {
        Some((head, "midi" | "video" | "cdg" | "ultrastar" | "lrc")) => head,
        _ => code,
    }
}

/// The machine's refusal codes, spelled here rather than depended on.
///
/// **This crate must not take `karaokemachine`.** The dependency runs the other way — the machine
/// links this crate — so the codes are written out here, and the machine's
/// `every_refusal_this_machine_sends_is_a_sentence_the_remote_has` is what stops the two copies
/// drifting: it is the one place both spellings can be seen at once. Same bargain `LOG_TARGET`'s
/// four filter strings already make, with a test instead of a comment.
mod km_app_codes {
    /// A song kind with no key to change.
    pub const NO_KEY: &str = "no_key";
    /// A song kind with no tempo to change.
    pub const NO_TEMPO: &str = "no_tempo";
    /// A song kind with no guide melody at all.
    pub const NO_MELODY: &str = "no_melody";
    /// A MIDI song whose melody channel could not be identified.
    pub const NO_MELODY_CHANNEL: &str = "no_melody_channel";
    /// A transport command sent with nothing playing.
    pub const NOTHING_PLAYING: &str = "nothing_playing";
    /// A transport command sent with no song loaded.
    pub const NOTHING_LOADED: &str = "nothing_loaded";
    /// Play, with an empty machine and an empty queue.
    pub const NOTHING_QUEUED: &str = "nothing_queued";
    /// The machine cannot make sound at all.
    pub const NO_SOUND: &str = "no_sound";
    /// A machine on a song library that does not answer, asked for a song it has not cached.
    pub const LIBRARY_OFFLINE: &str = "library_offline";

    /// Every code above, for the test that compares them with the machine's own.
    ///
    /// Test-only: the machine's side of this pairing is asserted from `karaokemachine`, which is
    /// where both spellings can be seen at once.
    #[cfg(test)]
    pub const ALL: &[&str] = &[
        NO_KEY,
        NO_TEMPO,
        NO_MELODY,
        NO_MELODY_CHANNEL,
        NOTHING_PLAYING,
        NOTHING_LOADED,
        NOTHING_QUEUED,
        NO_SOUND,
        LIBRARY_OFFLINE,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every locale holds exactly the keys English holds, so nothing draws a bracketed key.
    #[test]
    fn every_catalog_holds_exactly_the_english_keys() {
        if let Err(fault) = sm_locale::check_catalogs(messages) {
            panic!("{fault}");
        }
    }

    #[test]
    fn every_refusal_code_reaches_a_message_that_exists() {
        // The gap a constant cannot close: the arm compiles and the catalog may still not have what
        // it names. Without this, pressing KEY+ on a video song shows `⟦error-no-key⟧`.
        let english = messages(Locale::English);
        for code in km_app_codes::ALL {
            let key = refusal_key(code);
            assert_ne!(
                key, ERROR_UNAVAILABLE,
                "`{code}` fell through to the generic"
            );
            assert!(english.keys().contains(key), "no message called `{key}`");
        }
        // And the same three with a kind on the end, which is the form the machine actually sends.
        for code in ["no_key_video", "no_tempo_cdg", "no_melody_midi"] {
            let key = refusal_key(code);
            assert_ne!(
                key, ERROR_UNAVAILABLE,
                "`{code}` fell through to the generic"
            );
            assert!(english.keys().contains(key), "no message called `{key}`");
        }
        for code in [
            crate::machine::NO_FAVORITES,
            crate::machine::NO_DEMO,
            crate::machine::PLAYER_OFFLINE,
        ] {
            let key = refusal_key(code);
            assert_ne!(
                key, ERROR_UNAVAILABLE,
                "`{code}` fell through to the generic"
            );
            assert!(english.keys().contains(key), "no message called `{key}`");
        }
    }

    /// Every code this device raises about itself reaches a message that exists.
    ///
    /// The third of these, and the one that closes the last hole: `km-remote-core` decides a
    /// machine has stopped answering or a folder name is taken, and for as long as it sent the
    /// sentence rather than the code its US English landed in translated pages. `codes::ALL` is
    /// what the compiler cannot check — a `const` added there and not here would draw the generic
    /// failure with nothing to say it had happened.
    #[test]
    fn every_code_this_device_raises_reaches_a_message_that_exists() {
        for code in crate::machine::codes::ALL {
            let key = code_key(code).unwrap_or_else(|| panic!("`{code}` reaches no message id"));
            for locale in Locale::ALL {
                assert!(
                    messages(*locale).keys().contains(key),
                    "no `{key}` in the {locale} catalog"
                );
            }
        }
        assert_eq!(code_key("invented-by-a-later-version"), None);
    }

    /// Every way a machine can have been arrived at reaches a message that exists.
    ///
    /// [`every_refusal_code_reaches_a_message_that_exists`] one wire over. `Why::code` is an
    /// exhaustive match, so the compiler covers the producing side; what it cannot see is whether
    /// this crate has a message for each — and the card used to print `km-remote-core`'s English
    /// straight onto a Portuguese page rather than fall through to anything.
    #[test]
    fn every_way_a_machine_is_arrived_at_reaches_a_message_that_exists() {
        use km_api::discover::known::Why;
        for why in [
            Why::AskedFor,
            Why::Remembered,
            Why::MachineMoved,
            Why::Adopted,
            Why::Chosen,
        ] {
            let code = why.code();
            let key = how_key(code).unwrap_or_else(|| panic!("`{code}` reaches no message id"));
            for locale in Locale::ALL {
                assert!(
                    messages(*locale).keys().contains(key),
                    "no `{key}` in the {locale} catalog"
                );
            }
        }
        assert_eq!(how_key("invented-by-a-later-version"), None);
    }

    #[test]
    fn a_code_this_build_does_not_know_falls_back_rather_than_failing() {
        // An offline remote may be talking to a machine of another version. What it must not do is
        // show the machine's English sentence inside a translated page.
        assert_eq!(refusal_key("something_invented_later"), ERROR_UNAVAILABLE);
        assert_eq!(refusal_key("unavailable"), ERROR_UNAVAILABLE);
        assert!(
            messages(Locale::BrazilianPortuguese)
                .keys()
                .contains(ERROR_UNAVAILABLE)
        );
    }
}
