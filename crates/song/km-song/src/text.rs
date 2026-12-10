//! Folding titles and artist names into comparable keys, delegated to `sm-lyrics`.

pub use sm_lyrics::fold::{FOLD_REVISION, fold};

/// The bucket a title belongs in for an A–Z browse strip.
///
/// `'#'` for anything that starts with a digit, and `None` for text with no letter or digit at all.
pub fn initial(value: &str) -> Option<char> {
    let folded = fold(value);
    let first = folded.chars().next()?;
    if first.is_ascii_digit() {
        Some('#')
    } else {
        first.to_uppercase().next()
    }
}
