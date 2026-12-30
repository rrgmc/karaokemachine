//! What a step says to the person who pressed the button.
//!
//! **Every step answers with a finished sentence in the caller's language.** The web page and each
//! native app then say the same thing, and none of them composes a sentence of its own. A step that
//! reads a list answers with the list and says something only when it was refused.

use sm_locale::Locale;

use crate::machine::RemoteError;
use crate::words;

/// How a sentence is meant, which an interface shows as a color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// It happened.
    Good,
    /// It happened, or nothing had to, and there is something to know about it.
    Info,
    /// It did not happen, and that is ordinary.
    Warn,
    /// Something is wrong.
    Bad,
}

/// One sentence, and how it is meant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    /// How it is meant.
    pub tone: Tone,
    /// The sentence, in the caller's language.
    pub text: String,
}

impl Said {
    /// It happened.
    pub fn good(text: impl Into<String>) -> Self {
        Self::new(Tone::Good, text)
    }

    /// It happened, with something to know about it.
    pub fn info(text: impl Into<String>) -> Self {
        Self::new(Tone::Info, text)
    }

    /// It did not happen, and that is ordinary.
    pub fn warn(text: impl Into<String>) -> Self {
        Self::new(Tone::Warn, text)
    }

    /// Something is wrong.
    pub fn bad(text: impl Into<String>) -> Self {
        Self::new(Tone::Bad, text)
    }

    fn new(tone: Tone, text: impl Into<String>) -> Self {
        Self {
            tone,
            text: text.into(),
        }
    }
}

/// Turns a refusal or a fault into something to say.
///
/// **Nothing the machine wrote is said.** Every arm takes its sentence from this crate's own
/// catalog, in the language the person asked for. The machine's sentence goes to the log, which is
/// where whoever is diagnosing wants it and where its being English costs nobody anything.
///
/// **Nor is anything `km-remote-core` wrote.** That crate has no catalog and no reader to ask, so
/// [`RemoteError::Offline`] travels as one of [`crate::machine::codes`], and so do
/// [`RemoteError::Refused`] and `Connection::reason`.
///
/// [`RemoteError::Rejected`] is the one arm that still carries prose, and it is not said. A 400 is
/// aimed at whatever built the request rather than at the person holding the phone, so it goes to
/// the log and the person reads the general failure.
#[must_use]
pub fn message_for(error: &RemoteError, locale: Locale) -> Said {
    let words = words::messages(locale);
    match error {
        RemoteError::NotAcknowledged => Said::info(words.msg(words::ERROR_NOT_ACKNOWLEDGED)),
        RemoteError::Offline(code) => Said::bad(words.msg(coded(code))),
        RemoteError::Refused(code) => Said::warn(words.msg(coded(code))),
        RemoteError::QueueFull => Said::warn(words.msg(words::ERROR_QUEUE_FULL)),
        RemoteError::Unavailable { code, message } => {
            let key = words::refusal_key(code);
            if key == words::ERROR_UNAVAILABLE && code != words::ERROR_UNAVAILABLE {
                // Worth a line: it means this build met a refusal a newer machine has a name for,
                // and the singer got the generic sentence. The machine's own words are here and
                // nowhere else.
                tracing::debug!(code, message, "a refusal code this build does not know");
            }
            Said::warn(words.msg_with(key, &[("kind", words::refusal_kind(code).into())]))
        }
        RemoteError::Unauthorized => Said::bad(words.msg(words::ERROR_UNAUTHORIZED)),
        RemoteError::NotFound => Said::bad(words.msg(words::ERROR_NOT_FOUND)),
        RemoteError::Rejected(why) => {
            tracing::debug!(why, "the machine refused a request");
            Said::bad(words.msg(words::ERROR_FAILED))
        }
        RemoteError::Failed(_) => Said::bad(words.msg(words::ERROR_FAILED)),
    }
}

/// The message id for one of this device's own codes, or the general failure.
///
/// Something has to be *said*, so a code this build has no message for falls back to the general
/// sentence. See [`crate::words::code_key`], whose other caller draws nothing instead.
fn coded(code: &str) -> &'static str {
    words::code_key(code).unwrap_or(words::ERROR_FAILED)
}

/// One message with nothing to put into it, in the caller's language.
#[must_use]
pub fn say(locale: Locale, key: &str) -> String {
    words::messages(locale).msg(key).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A command with no answer has very likely been obeyed, so it must not read as a failure.
    #[test]
    fn an_unacknowledged_command_is_not_said_as_a_failure() {
        let said = message_for(&RemoteError::NotAcknowledged, Locale::English);
        assert_eq!(said.tone, Tone::Info);
        assert!(!RemoteError::NotAcknowledged.is_fault());
    }

    #[test]
    fn a_refusal_is_said_in_the_language_of_the_reader() {
        let refusal = RemoteError::Unavailable {
            code: "no_key_video".to_owned(),
            message: "this machine does not change the key of a video song".to_owned(),
        };
        assert_eq!(
            message_for(&refusal, Locale::English).text,
            "Key change is not available for video songs."
        );
        // The article agrees with the noun, which is why the kind is an argument and not part of a
        // sentence the machine composed.
        assert_eq!(
            message_for(&refusal, Locale::BrazilianPortuguese).text,
            "Não é possível mudar o tom de músicas em vídeo."
        );
    }

    #[test]
    fn the_machines_own_words_are_never_said() {
        // A machine composes in English because it has no idea who is reading. Repeating its
        // sentence is how English ends up inside a Portuguese page.
        for (code, message) in [
            ("no_key_video", "a video song has no key to change"),
            ("nothing_playing", "nothing is playing"),
            ("invented_by_a_later_version", "some new sentence"),
        ] {
            let said = message_for(
                &RemoteError::Unavailable {
                    code: code.to_owned(),
                    message: message.to_owned(),
                },
                Locale::BrazilianPortuguese,
            );
            assert!(
                !said.text.contains(message),
                "`{code}` repeats the machine's own words: {}",
                said.text
            );
            assert!(!said.text.is_empty(), "`{code}` said nothing at all");
        }
    }

    #[test]
    fn a_code_from_a_newer_machine_gets_the_general_sentence() {
        let said = message_for(
            &RemoteError::Unavailable {
                code: "invented_by_a_later_version".to_owned(),
                message: "whatever it said".to_owned(),
            },
            Locale::BrazilianPortuguese,
        );
        assert_eq!(said.text, "A máquina não pode fazer isso agora.");
        assert_eq!(said.tone, Tone::Warn, "a refusal is not a red failure");
    }
}
