//! The remote's sentences, by key.

use std::collections::HashMap;
use std::sync::Arc;

use km_remote_flows::words;
use sm_locale::Locale;

/// Something to put into a sentence.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum WordValue {
    /// Text, as it stands.
    Text {
        /// The text.
        text: String,
    },
    /// A number. The language picks the plural by it.
    Number {
        /// The number.
        number: i64,
    },
}

/// A language the remote speaks.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Language {
    /// Its tag, such as `pt-BR`. [`Session::set_language`](crate::Session::set_language) takes it.
    pub tag: String,
    /// Its name in itself, such as `Português (Brasil)`.
    pub name: String,
}

/// Every sentence of the remote, in one language.
///
/// Both apps draw the words that the web pages draw. The keys are the ones in
/// `crates/remote/km-remote-flows/i18n/en.ftl`, and only text that the system itself shows, such as
/// the reason for a permission, is in a platform file.
///
/// It is cheap to hold and safe on any thread. A screen that is drawn before the session is open
/// makes its own with [`Self::for_languages`].
#[derive(Debug, uniffi::Object)]
pub struct Words {
    locale: Locale,
}

impl Words {
    pub(crate) fn new(locale: Locale) -> Self {
        Self { locale }
    }
}

#[uniffi::export]
impl Words {
    /// The words for the first of these languages that the remote speaks, or English.
    #[uniffi::constructor]
    pub fn for_languages(languages: Vec<String>) -> Arc<Self> {
        Arc::new(Self::new(locale_for(None, &languages)))
    }

    /// The tag of the language, such as `pt-BR`.
    pub fn language(&self) -> String {
        self.locale.tag().to_owned()
    }

    /// One sentence. A key that does not exist comes back in `⟦brackets⟧`.
    pub fn text(&self, key: String) -> String {
        one_line(&words::messages(self.locale).msg(&key))
    }

    /// One sentence with something to put into it, by the names that its message uses.
    pub fn text_with(&self, key: String, values: HashMap<String, WordValue>) -> String {
        let values: Vec<_> = values
            .iter()
            .map(|(name, value)| {
                let value = match value {
                    WordValue::Text { text } => text.as_str().into(),
                    WordValue::Number { number } => (*number).into(),
                };
                (name.as_str(), value)
            })
            .collect();
        one_line(&words::messages(self.locale).msg_with(&key, &values))
    }

    /// Whether a key exists. An app's tests check every key that its screens name.
    pub fn has(&self, key: String) -> bool {
        words::messages(self.locale).keys().contains(&key)
    }
}

/// A sentence without the line breaks that only wrap it in the catalog. A web page draws each as a
/// space, and an app would draw it as a break. An empty line between two paragraphs stays.
fn one_line(text: &str) -> String {
    let paragraphs: Vec<_> = text
        .split("\n\n")
        .map(|part| {
            part.split('\n')
                .map(str::trim)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    paragraphs.join("\n\n")
}

/// Every language the remote speaks, for the choice on the Setup screen.
#[uniffi::export]
pub fn languages() -> Vec<Language> {
    Locale::ALL
        .iter()
        .map(|locale| Language {
            tag: locale.tag().to_owned(),
            name: locale.endonym().to_owned(),
        })
        .collect()
}

/// The language chosen in the app, or the first of the device's languages that the remote speaks.
pub(crate) fn locale_for(chosen: Option<&str>, device: &[String]) -> Locale {
    sm_locale::choose(chosen, Some(&device.join(",")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_spoken_language_of_the_device_is_used() {
        let of = |tags: &[&str]| {
            let tags: Vec<String> = tags.iter().map(|tag| (*tag).to_owned()).collect();
            Words::for_languages(tags).language()
        };
        assert_eq!(of(&["fr-FR", "pt-PT", "en-US"]), "pt-BR");
        assert_eq!(of(&["en-GB", "pt-BR"]), "en");
        assert_eq!(of(&["fr-FR"]), "en");
        assert_eq!(of(&[]), "en");
    }

    #[test]
    fn a_long_sentence_has_no_line_breaks_of_the_catalog() {
        for tag in ["en", "pt-BR"] {
            let text =
                Words::for_languages(vec![tag.to_owned()]).text("backup-add-only".to_owned());
            assert!(text.len() > 100 && !text.contains('\n'), "{text}");
        }
        assert_eq!(one_line("one\n  two\n\nthree"), "one two\n\nthree");
    }

    #[test]
    fn a_sentence_takes_values_and_picks_its_plural() {
        let words = Words::for_languages(vec!["pt-BR".to_owned()]);
        let songs = |count| {
            words.text_with(
                "count-songs".to_owned(),
                HashMap::from([("count".to_owned(), WordValue::Number { number: count })]),
            )
        };
        assert_ne!(songs(1).replace('1', "2"), songs(2), "a plural of its own");
        assert!(words.has("tab-songs".to_owned()));
        assert!(!words.has("no-such-key".to_owned()));
        assert!(words.text("no-such-key".to_owned()).contains("no-such-key"));
    }
}
