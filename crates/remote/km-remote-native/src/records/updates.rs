use km_remote_flows::updates;

/// What Setup says about newer releases of this app, each sentence in the session's language.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct UpdatesCard {
    /// Whether the app checks once a day.
    pub automatic: bool,
    /// Whether this run does not check on its own, whatever the switch says. A development build does
    /// not.
    pub declined: bool,
    /// What the last check of this run came to: it failed, or this is the newest version. Nothing
    /// before the first one, and nothing beside a newer version.
    pub outcome: Option<String>,
    /// The day of the last check, as a sentence.
    pub checked_on: Option<String>,
    /// A newer version that nobody skipped.
    pub newer: Option<NewerVersion>,
}

/// A newer version of this app.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct NewerVersion {
    /// Its number, which [`Session::skip_version`](crate::Session::skip_version) takes.
    pub version: String,
    /// The sentence that says so.
    pub said: String,
    /// The address of its page, with the notes and the downloads. The browser opens it.
    pub page: String,
}

impl From<updates::UpdatesCard> for UpdatesCard {
    fn from(card: updates::UpdatesCard) -> Self {
        let found = card.found;
        Self {
            automatic: card.automatic,
            declined: card.declined,
            outcome: card.outcome,
            checked_on: card.checked_on,
            newer: card.release.map(|release| NewerVersion {
                version: release.version,
                said: found,
                page: release.page,
            }),
        }
    }
}
