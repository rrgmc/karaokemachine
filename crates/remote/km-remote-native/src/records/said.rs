use km_remote_flows::said;

/// How a sentence is meant, which a banner shows as a color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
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

/// One sentence for the person, in the session's language.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Said {
    /// How it is meant.
    pub tone: Tone,
    /// The sentence.
    pub text: String,
}

impl From<said::Said> for Said {
    fn from(said: said::Said) -> Self {
        Self {
            tone: match said.tone {
                said::Tone::Good => Tone::Good,
                said::Tone::Info => Tone::Info,
                said::Tone::Warn => Tone::Warn,
                said::Tone::Bad => Tone::Bad,
            },
            text: said.text,
        }
    }
}
