//! What a call answers with when it cannot do what it was asked.

use km_remote_flows::machine::RemoteError;
use km_remote_flows::said::{message_for, say};
use km_remote_flows::words;
use sm_locale::Locale;

use crate::records::Said;

/// What kind of failure it is, for the few places where a screen does more than say the sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FaultKind {
    /// No machine is in hand, or the one in hand does not answer.
    Offline,
    /// The command was sent, and the machine never confirmed it. It may have happened.
    NotConfirmed,
    /// The song, the entry, the singer or the folder is gone.
    NotFound,
    /// The queue is full.
    QueueFull,
    /// The machine or this phone refused, and the sentence says why.
    Refused,
    /// This phone's access level does not reach it.
    NotAllowed,
    /// The session is closed.
    Closed,
    /// Something is wrong. The log has the details.
    Broken,
}

/// Why a call did not do what it was asked.
///
/// **One case, so that both languages catch it in one line** and always have a sentence to show:
/// `catch let SessionError.Failed(kind, said)` in Swift, and `catch (error: SessionException)` with
/// `error.said` in Kotlin.
///
/// A step that was refused is not an error where its answer has a `said` of its own. The answer then
/// also holds what the machine really has, which is what the screen draws.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, uniffi::Error)]
pub enum SessionError {
    /// It did not happen.
    #[error("{}", said.text)]
    Failed {
        /// What kind of failure it is.
        kind: FaultKind,
        /// The sentence for the person, in the session's language.
        said: Said,
    },
}

impl SessionError {
    /// The failure for a refusal of the steps.
    pub(crate) fn of(error: &RemoteError, locale: Locale) -> Self {
        let kind = match error {
            RemoteError::Offline(_) => FaultKind::Offline,
            RemoteError::NotAcknowledged => FaultKind::NotConfirmed,
            RemoteError::NotFound => FaultKind::NotFound,
            RemoteError::QueueFull => FaultKind::QueueFull,
            RemoteError::Unavailable { .. } | RemoteError::Refused(_) => FaultKind::Refused,
            RemoteError::Unauthorized => FaultKind::NotAllowed,
            RemoteError::Rejected(_) | RemoteError::Failed(_) => FaultKind::Broken,
        };
        if kind == FaultKind::Broken {
            tracing::warn!(%error, "a call failed");
        }
        Self::Failed {
            kind,
            said: message_for(error, locale).into(),
        }
    }

    /// A call to a session that is closed.
    pub(crate) fn closed(locale: Locale) -> Self {
        Self::general(FaultKind::Closed, locale)
    }

    /// A call that failed inside this library. The caller has logged why.
    pub(crate) fn broken(locale: Locale) -> Self {
        Self::general(FaultKind::Broken, locale)
    }

    fn general(kind: FaultKind, locale: Locale) -> Self {
        Self::Failed {
            kind,
            said: km_remote_flows::said::Said::bad(say(locale, words::ERROR_FAILED)).into(),
        }
    }
}
