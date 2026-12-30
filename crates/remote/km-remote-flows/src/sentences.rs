//! The sentences with a count, a name or a filter in them.
//!
//! **Composed here and never in an interface**, because each is a value inside a sentence. Markup
//! and a native view both carry a finished sentence, and a test can reach every one.

use sm_locale::Catalog;

use crate::machine::{Miss, SongRef};
use crate::model::Mode;

/// `12 songs`, under an artist or a folder.
///
/// The same message the list count uses, because it is the same sentence — a number of songs — and
/// two ids would be two chances to translate it differently.
#[must_use]
pub fn song_count(words: &Catalog, songs: usize) -> String {
    words
        .msg_with("count-songs", &[("count", (songs as i64).into())])
        .into_owned()
}

/// `112 shown`, or `50 of 112` where the total was cheap to know.
///
/// Beside [`empty_text`] because it is the same kind of thing: two numbers and a word, which is a
/// sentence and not markup. The `shown` arm is a plural in Portuguese and reads as one word there
/// rather than two, which is exactly what a catalog is for.
#[must_use]
pub fn list_summary(words: &Catalog, showing: usize, total: Option<usize>) -> String {
    match total {
        Some(total) if total != showing => words
            .msg_with(
                "list-count-of",
                &[
                    ("showing", (showing as i64).into()),
                    ("total", (total as i64).into()),
                ],
            )
            .into_owned(),
        _ => words
            .msg_with("list-count-shown", &[("count", (showing as i64).into())])
            .into_owned(),
    }
}

/// What to say when a list has nothing in it.
///
/// Three kinds of list times four reasons, which is a table. "Nothing matches" on its own is the
/// unhelpful version: what somebody needs to know is *which* of the things they have set is the one
/// hiding everything.
///
/// `list` is what the rows are, so a folder's own songs are [`Mode::Songs`] with `folder` set.
#[must_use]
pub fn empty_text(
    words: &Catalog,
    list: Mode,
    query: &str,
    initial: Option<char>,
    folder: Option<&str>,
) -> String {
    let query = query.trim();
    let initial = initial.map(|initial| initial.to_string());
    let sentence = match (list, query.is_empty(), initial.as_deref(), folder) {
        (Mode::Favorites, true, _, _) => words.msg("empty-folders"),
        (Mode::Favorites, false, _, _) => {
            words.msg_with("empty-folders-search", &[("query", query.into())])
        }
        // **The letter arms come first, because the wildcard ones below them would swallow these.**
        // `(Mode::Artists, true, _, _)` says that nobody has been tagged with an artist, which is
        // wrong for a list that a letter emptied.
        (Mode::Artists, true, Some(initial), _) => {
            words.msg_with("empty-artists-initial", &[("initial", initial.into())])
        }
        (Mode::Artists, false, Some(initial), _) => words.msg_with(
            "empty-artists-initial-search",
            &[("initial", initial.into()), ("query", query.into())],
        ),
        (Mode::Artists, true, None, _) => words.msg("empty-artists"),
        (Mode::Artists, false, None, _) => {
            words.msg_with("empty-artists-search", &[("query", query.into())])
        }
        (_, true, Some(initial), Some(folder)) => words.msg_with(
            "empty-folder-initial",
            &[("folder", folder.into()), ("initial", initial.into())],
        ),
        (_, true, Some(initial), None) => {
            words.msg_with("empty-initial", &[("initial", initial.into())])
        }
        (_, true, None, Some(folder)) => {
            words.msg_with("empty-folder", &[("folder", folder.into())])
        }
        (_, true, None, None) => words.msg("empty-songs"),
        (_, false, Some(initial), _) => words.msg_with(
            "empty-initial-search",
            &[("initial", initial.into()), ("query", query.into())],
        ),
        (_, false, None, Some(folder)) => words.msg_with(
            "empty-folder-search",
            &[("folder", folder.into()), ("query", query.into())],
        ),
        (_, false, None, None) => words.msg_with("empty-search", &[("query", query.into())]),
    };
    sentence.into_owned()
}

/// How many codes one of the sentences below names before it stops.
///
/// A restore onto a phone with no packages installed misses everything, and a sentence carrying
/// eleven hundred numbers is not a sentence. The count is always exact; the list is a sample, and
/// the log line beside it has the rest.
const NAMED_IN_A_LINE: usize = 12;

/// What a folder holds and cannot show, said where somebody is looking at the folder.
///
/// **A folder's count comes from the collection and its rows come from the catalog**, so a phone
/// pointed at a machine without those packages draws a folder that claims more songs than it lists.
/// The count is the honest one — a favorite outliving the package its song came from is a state
/// this app keeps on purpose — and what was missing is the sentence saying so.
///
/// **Its own count line rather than `favorites-left-out`.** That one ends *"so they were left out"*,
/// which is true of a restore deciding what to write and false of a folder being read: nothing was
/// left out of anything here, and the songs come back by pointing the remote at a machine that has
/// them. The two remedy lines underneath are the restore report's own, unchanged.
#[must_use]
pub fn not_here_lines(words: &Catalog, unplaced: &[(SongRef, Miss)]) -> Vec<String> {
    if unplaced.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![
        words
            .msg_with(
                "favorites-not-here",
                &[("count", (unplaced.len() as i64).into())],
            )
            .into_owned(),
    ];
    lines.extend(unplaced_lines(words, unplaced));
    lines
}

/// The unplaceable favorites, grouped by what would fix them.
///
/// **One line per remedy rather than one per song**, and the grouping *is* the information: a
/// package that is not installed is something the owner can go and install, and a recording that is
/// in none of the packages they do have is not. [`Miss::NumberAbsent`] gets no line here — it is a
/// favorite carrying nothing but a number, which is what `favorites-left-out` has always counted.
#[must_use]
pub fn unplaced_lines(words: &Catalog, unplaced: &[(SongRef, Miss)]) -> Vec<String> {
    let mut lines = Vec::new();
    for (reason, key) in [
        (Miss::PackageAbsent, "favorites-missing-package"),
        (Miss::RecordingAbsent, "favorites-missing-recording"),
    ] {
        let codes: Vec<String> = unplaced
            .iter()
            .filter(|(_, miss)| *miss == reason)
            .map(|(asked, _)| asked.code.to_string())
            .collect();
        if codes.is_empty() {
            continue;
        }
        // The count is over every one of them; the list is trimmed. A sentence that said "12 songs"
        // and then named twelve out of nine hundred would be the lie this split avoids.
        let named = codes
            .iter()
            .take(NAMED_IN_A_LINE)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        let named = if codes.len() > NAMED_IN_A_LINE {
            format!("{named}…")
        } else {
            named
        };
        lines.push(
            words
                .msg_with(
                    key,
                    &[
                        ("count", (codes.len() as i64).into()),
                        ("codes", named.as_str().into()),
                    ],
                )
                .into_owned(),
        );
    }
    lines
}

#[cfg(test)]
mod tests {
    use sm_locale::Locale;

    use super::*;

    /// "Nothing matches" is the unhelpful version. What somebody needs is which of the things they
    /// have set is hiding everything.
    #[test]
    fn an_empty_list_says_which_filter_emptied_it() {
        let english = crate::words::messages(Locale::English);
        assert!(
            empty_text(english, Mode::Songs, "tempo", Some('J'), None).contains("starting with J")
        );
        assert!(
            empty_text(english, Mode::Songs, "", None, Some("Party")).contains("Party is empty")
        );
        assert!(empty_text(english, Mode::Favorites, "", None, None).contains("No favorites yet"));
        assert!(empty_text(english, Mode::Artists, "jobim", None, None).contains("jobim"));
    }

    /// And it says it in the reader's language.
    ///
    /// Every arm is checked, because a table is exactly where one arm gets missed.
    #[test]
    fn an_empty_list_says_it_in_the_viewers_language() {
        let portuguese = crate::words::messages(Locale::BrazilianPortuguese);
        let cases = [
            (Mode::Songs, "", None, None),
            (Mode::Songs, "tempo", None, None),
            (Mode::Songs, "", Some('J'), None),
            (Mode::Songs, "tempo", Some('J'), None),
            (Mode::Songs, "", None, Some("Festa")),
            (Mode::Songs, "tempo", None, Some("Festa")),
            (Mode::Songs, "", Some('J'), Some("Festa")),
            (Mode::Artists, "", None, None),
            (Mode::Artists, "jobim", None, None),
            (Mode::Favorites, "", None, None),
            (Mode::Favorites, "festa", None, None),
        ];
        for (list, query, initial, folder) in cases {
            let sentence = empty_text(portuguese, list, query, initial, folder);
            assert!(
                !sentence.contains('⟦'),
                "`{list}`/`{query}` has no Portuguese: {sentence}"
            );
        }
    }
}
