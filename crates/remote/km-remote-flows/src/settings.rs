//! What a phone's owner sets for that phone: which packages it searches, and an access code.
//!
//! The name in the "singing as" box is [`crate::singers`]'s.

use std::net::IpAddr;

use km_api::Access;
use sm_locale::Locale;

use crate::Flows;
use crate::machine::RemoteError;
use crate::phone::{Phone, hidden_packages};
use crate::said::{Said, message_for, say};
use crate::sentences::song_count;
use crate::words;

/// One package, and whether this phone shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageSetting {
    /// The package id.
    pub id: String,
    /// What its packager named it.
    pub name: String,
    /// `120 songs`.
    pub songs: String,
    /// Whether its songs are in this phone's song list.
    pub shown: bool,
    /// Whether it was built straight from a folder, which a row marks with a badge.
    pub uncurated: bool,
    /// Whether it keeps its song files outside itself, which a row marks with a badge.
    pub linked: bool,
}

/// What a choice of packages leaves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagesAnswer {
    /// Every package id the phone now leaves out, which it keeps.
    pub hidden: Vec<String>,
    /// The sentence.
    pub said: Said,
}

/// What an access code did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeAnswer {
    /// Nothing was typed, so the phone forgets the token it holds.
    Forget,
    /// The code is right, and the phone keeps this token.
    Granted {
        /// The token.
        token: String,
        /// How long it lasts.
        expires_in_secs: u64,
        /// The level it opens.
        access: Access,
    },
    /// The phone keeps what it had.
    Refused {
        /// Why.
        said: Said,
    },
}

/// Which packages a phone leaves out, once somebody has chosen among the ones they were shown.
///
/// A listed package that is not shown is hidden. **An id that was not listed keeps its place**, so a
/// package that is away from this catalog, or from this machine, stays hidden when it comes back.
#[must_use]
pub fn choose_packages(phone: &Phone, listed: &[String], shown: &[String]) -> PackagesAnswer {
    let kept = phone
        .hidden_packages
        .iter()
        .filter(|id| !listed.contains(id));
    let chosen = listed.iter().filter(|id| !shown.contains(id));
    let hidden = hidden_packages(kept.chain(chosen).map(String::as_str));
    let said = if hidden.is_empty() {
        Said::info(say(phone.locale, "packages-all-shown"))
    } else {
        Said::good(say(phone.locale, "packages-hidden-saved"))
    };
    PackagesAnswer { hidden, said }
}

impl Flows {
    /// Every package the catalog holds, and whether this phone shows it.
    ///
    /// A catalog that will not answer gives no packages rather than an error, because the screen
    /// around this holds the singer's name and the machine card as well.
    pub async fn packages(&self, phone: &Phone) -> Vec<PackageSetting> {
        let words = words::messages(phone.locale);
        let packages = self.songs.packages().await.unwrap_or_default();
        packages
            .into_iter()
            .map(|row| PackageSetting {
                shown: !phone.hidden_packages.contains(&row.id),
                uncurated: row.flags.is_uncurated(),
                linked: row.flags.is_linked(),
                songs: song_count(words, row.songs),
                id: row.id,
                name: row.name,
            })
            .collect()
    }

    /// Tries a code somebody typed, or forgets the one held where nothing was typed.
    ///
    /// `from` is the address the code came from, which a machine counts wrong codes by. A remote
    /// that is not the machine's own has none to give.
    pub async fn enter_code(
        &self,
        typed: &str,
        from: Option<IpAddr>,
        locale: Locale,
    ) -> CodeAnswer {
        let code = typed.trim();
        if code.is_empty() {
            self.machine.forget_access();
            return CodeAnswer::Forget;
        }
        match self.machine.log_in(code, from).await {
            Ok(grant) => CodeAnswer::Granted {
                token: grant.token,
                expires_in_secs: grant.expires_in_secs,
                access: grant.access,
            },
            Err(RemoteError::Unauthorized) => CodeAnswer::Refused {
                said: Said::bad(say(locale, "access-code-wrong")),
            },
            Err(error) => CodeAnswer::Refused {
                said: message_for(&error, locale),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::said::Tone;
    use crate::testing::{FakeMachine, FakeSongs, Stage, song};

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    #[test]
    fn a_package_that_was_not_listed_stays_hidden() {
        const AWAY: &str = "00000000000000aa";
        const ONE: &str = "00000000000000b1";
        const TWO: &str = "00000000000000b2";
        let phone = Phone {
            hidden_packages: ids(&[AWAY, ONE]),
            ..Phone::default()
        };
        let answer = choose_packages(&phone, &ids(&[ONE, TWO]), &ids(&[ONE]));
        assert_eq!(answer.hidden, [AWAY, TWO]);
        assert_eq!(answer.said.tone, Tone::Good);

        let answer = choose_packages(&Phone::default(), &ids(&[ONE]), &ids(&[ONE]));
        assert!(answer.hidden.is_empty());
        assert_eq!(answer.said.tone, Tone::Info);
    }

    #[tokio::test]
    async fn each_package_says_whether_this_phone_shows_it() {
        let songs = FakeSongs::holding(vec![song(1001, "Garota", None)]);
        let flows = Stage::new(FakeMachine::default(), songs).flows;
        let mut phone = Phone::default();
        let packages = flows.packages(&phone).await;
        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0].songs, "1 song");
        assert!(packages[0].shown);
        phone.hidden_packages = ids(&["vol1"]);
        assert!(!flows.packages(&phone).await[0].shown);
    }

    #[tokio::test]
    async fn a_code_is_granted_refused_or_forgotten() {
        let flows = Stage::with(FakeMachine::default()).flows;
        let english = Locale::English;
        let answer = flows.enter_code(" boss ", None, english).await;
        assert!(matches!(
            answer,
            CodeAnswer::Granted {
                access: Access::Host,
                ..
            }
        ));
        let CodeAnswer::Refused { said } = flows.enter_code("guess", None, english).await else {
            panic!("a wrong code opened something");
        };
        assert_eq!(said.text, "That code is incorrect.");
        assert_eq!(
            flows.enter_code("", None, english).await,
            CodeAnswer::Forget
        );
    }
}
