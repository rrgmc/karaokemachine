//! No card list outside Linux.

use super::Cards;

/// Nothing to read anywhere else; cpal's own classification carries these platforms, and no
/// identifier on them names a card for [`device_of`](super::device_of) to translate.
pub(crate) fn cards() -> Cards {
    Cards::default()
}
