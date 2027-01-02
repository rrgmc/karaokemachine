//! What an installed remote says about a newer release.

use km_updates::{Available, Last, Status};
use sm_locale::Locale;

use crate::words;

/// The card on the Setup screen, with its sentences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdatesCard {
    /// The switch.
    pub automatic: bool,
    /// Whether this run declines the automatic check whatever the switch says.
    pub declined: bool,
    /// A check is running.
    pub checking: bool,
    /// What the last check of this run came to, when that is worth a word: it failed, or nothing newer
    /// is out.
    pub outcome: Option<String>,
    /// "Last checked on 2026-12-10."
    pub checked_on: Option<String>,
    /// A newer release not skipped.
    pub release: Option<Available>,
    /// "Version 1.3.0 is out.", or nothing without a release.
    pub found: String,
    /// "Download <file>", or nothing without a file.
    pub download_label: String,
}

impl UpdatesCard {
    /// The card, from what the checker knows.
    #[must_use]
    pub fn of(status: Status, locale: Locale) -> Self {
        let words = words::messages(locale);
        let say = |key: &str, name: &str, value: String| {
            words.msg_with(key, &[(name, value.into())]).into_owned()
        };
        let found = status
            .available
            .as_ref()
            .map(|release| say("updates-found", "version", release.version.clone()));
        let download_label = status
            .available
            .as_ref()
            .and_then(|release| release.download.as_ref())
            .map(|file| say("updates-download", "name", file.name.clone()));
        let checked_on = status.last_check.map(|at| {
            let date = time::OffsetDateTime::from(at).date();
            let date = format!(
                "{:04}-{:02}-{:02}",
                date.year(),
                u8::from(date.month()),
                date.day()
            );
            say("updates-checked-on", "date", date)
        });
        let outcome = match status.last {
            // The checker's own sentence is English; the card says it in the reader's language.
            Last::Failed(_) => Some(words.msg("updates-failed").into_owned()),
            Last::UpToDate => Some(say("updates-current", "version", status.current)),
            Last::Never | Last::Found => None,
        };
        Self {
            automatic: status.automatic,
            declined: status.declined,
            checking: status.checking,
            outcome,
            checked_on,
            release: status.available,
            found: found.unwrap_or_default(),
            download_label: download_label.unwrap_or_default(),
        }
    }
}
