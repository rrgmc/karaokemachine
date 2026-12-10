//! Which ALSA cards this box has, read from `/proc/asound/cards`. Linux alone has the file.

use std::collections::HashMap;

use super::{Cards, cards_from_proc};

/// Where the machine looks to find out which ALSA cards are USB.
const PROC_ASOUND_CARDS: &str = "/proc/asound/cards";

/// Read by [`crate::level`], which is the only caller that needs a card's number rather than its
/// name, and exists on Linux alone.
impl Cards {
    /// Card index to card id string, which is what [`device_of`](super::device_of) translates through.
    pub(crate) fn by_index(&self) -> &HashMap<String, String> {
        &self.by_index
    }

    /// The index ALSA currently gives this card, by its id string.
    ///
    /// The reverse of [`Cards::by_index`], and the direction `/proc/asound/card<n>/` needs: every
    /// path under there is numbered, while everything a setting holds is named. **The number is read
    /// each time rather than kept**, because it is the one that moves between boots.
    pub(crate) fn index_of(&self, card: &str) -> Option<&str> {
        self.by_index
            .iter()
            .find(|(_, id)| id.as_str() == card)
            .map(|(index, _)| index.as_str())
    }
}

/// What this box's sound cards are, as ALSA describes them.
pub(crate) fn cards() -> Cards {
    match std::fs::read_to_string(PROC_ASOUND_CARDS) {
        Ok(text) => cards_from_proc(&text),
        Err(error) => {
            tracing::debug!(%error, "could not read {PROC_ASOUND_CARDS}; guessing USB from names");
            Cards::default()
        }
    }
}
