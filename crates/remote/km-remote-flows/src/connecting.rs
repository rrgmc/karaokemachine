//! Which machine this device talks to, and the four ways of changing that.
//!
//! The machine's own remote has no machine to choose, and every step then answers with a sentence
//! that says so.

use sm_locale::Locale;

use crate::Flows;
use crate::machine::{Connect, Copied, CopyOutcome, MachineStatus, Offer, RemoteError, Scanned};
use crate::said::{Said, message_for, say};
use crate::words;

/// Which machine, how it was found, and how much of it is held here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineCard {
    /// The facts.
    pub status: MachineStatus,
    /// How this device arrived at the address: `remembered`, `found on the network`.
    ///
    /// `None` before anything has been found, and for a way this build does not know.
    pub how: Option<String>,
    /// `394 songs in this copy`.
    pub songs: String,
}

impl MachineCard {
    /// The card for one machine, worded for one reader.
    #[must_use]
    pub fn of(status: MachineStatus, locale: Locale) -> Self {
        Self {
            how: status
                .how
                .as_deref()
                .and_then(words::how_key)
                .map(|key| say(locale, key)),
            songs: counted(locale, "machine-songs-copied", status.songs),
            status,
        }
    }
}

/// What a press on the machine card answers with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectAnswer {
    /// The card as it now stands, or `None` for a remote with no machine to choose.
    pub card: Option<MachineCard>,
    /// The machines a look at the network turned up and left alone.
    ///
    /// **Empty after every other press**, which takes an earlier offer away. An offer that outlived
    /// the press that acted on it would recommend a machine this device has since moved to.
    pub offers: Vec<Offer>,
    /// What came of it.
    pub said: Said,
}

/// What a move or a refresh did, as a sentence.
///
/// **The words are here and the facts came from `km-remote-core`**, which has no catalog and no
/// reader to ask. See [`Copied`].
fn copied_sentence(copied: &Copied, locale: Locale) -> String {
    let outcome = match copied.outcome {
        CopyOutcome::AlreadyCurrent(songs) => counted(locale, "machine-copy-current", songs),
        CopyOutcome::Imported(songs) => counted(locale, "machine-copy-imported", songs),
        CopyOutcome::NotAnswering => say(locale, "machine-copy-not-answering"),
    };
    match &copied.moved_to {
        Some(url) => format!(
            "{} {outcome}",
            words::messages(locale).msg_with("machine-now-using", &[("url", url.as_str().into())])
        ),
        None => outcome,
    }
}

/// A sentence that counts songs or machines.
fn counted(locale: Locale, key: &str, count: usize) -> String {
    words::messages(locale)
        .msg_with(key, &[("count", (count as i64).into())])
        .into_owned()
}

/// What came of a move or a refresh.
fn copied_said(result: Result<Copied, RemoteError>, locale: Locale) -> Said {
    match result {
        Ok(copied) => Said::good(copied_sentence(&copied, locale)),
        Err(error) => message_for(&error, locale),
    }
}

impl Flows {
    /// Which machine this device talks to, or `None` where there is no choice of one.
    pub async fn machine_status(&self) -> Option<MachineStatus> {
        Some(self.connect.as_ref()?.status().await)
    }

    /// The machine card.
    pub async fn machine_card(&self, locale: Locale) -> Option<MachineCard> {
        Some(MachineCard::of(self.machine_status().await?, locale))
    }

    async fn connect_answer(
        &self,
        said: Said,
        offers: Vec<Offer>,
        locale: Locale,
    ) -> ConnectAnswer {
        ConnectAnswer {
            card: self.machine_card(locale).await,
            offers,
            said,
        }
    }

    /// The answer of a remote with no machine to choose.
    fn no_choice(locale: Locale) -> ConnectAnswer {
        ConnectAnswer {
            card: None,
            offers: Vec::new(),
            said: Said::warn(say(locale, "machine-not-chooseable")),
        }
    }

    /// Uses the address somebody typed, and keeps it.
    pub async fn connect_to(&self, typed: &str, locale: Locale) -> ConnectAnswer {
        let Some(connect) = &self.connect else {
            return Self::no_choice(locale);
        };
        let said = match typed.trim() {
            "" => Said::warn(say(locale, "machine-type-address")),
            address => copied_said(connect.connect_to(address).await, locale),
        };
        self.connect_answer(said, Vec::new(), locale).await
    }

    /// Moves to an address that [`Self::rescan`] offered, without keeping it.
    ///
    /// An empty address is an offer pressed after the page had moved on. The offers go away and the
    /// card says where this device is.
    pub async fn use_offer(&self, address: &str, locale: Locale) -> ConnectAnswer {
        let Some(connect) = &self.connect else {
            return Self::no_choice(locale);
        };
        let said = match address.trim() {
            "" => Said::info(say(locale, "machine-offer-gone")),
            address => copied_said(connect.use_found(address).await, locale),
        };
        self.connect_answer(said, Vec::new(), locale).await
    }

    /// Reads the song list again from the machine in hand.
    pub async fn refresh_catalog(&self, locale: Locale) -> ConnectAnswer {
        let Some(connect) = &self.connect else {
            return Self::no_choice(locale);
        };
        let said = copied_said(connect.refresh().await, locale);
        self.connect_answer(said, Vec::new(), locale).await
    }

    /// Looks on the network now, and stops keeping an address somebody typed.
    ///
    /// **Four outcomes, and only one of them moves anything.** A remote with a machine answering
    /// keeps it and is shown what else is out there. See [`Scanned`] for why looking and switching
    /// are two acts.
    pub async fn rescan(&self, locale: Locale) -> ConnectAnswer {
        let Some(connect) = &self.connect else {
            return Self::no_choice(locale);
        };
        let (said, offers) = match connect.rescan().await {
            Ok(scan) => {
                let said = scanned_said(connect.as_ref(), &scan.outcome, scan.others.len(), locale);
                (said.await, scan.others)
            }
            Err(error) => (message_for(&error, locale), Vec::new()),
        };
        self.connect_answer(said, offers, locale).await
    }
}

/// What a look at the network came to.
async fn scanned_said(
    connect: &dyn Connect,
    outcome: &Scanned,
    others: usize,
    locale: Locale,
) -> Said {
    // What else answered, said once and appended to whichever sentence the outcome produced. The
    // offers themselves are drawn below the card; this only says how many there are to look at.
    let and_more = match others {
        0 => String::new(),
        others => format!(" {}", counted(locale, "machine-more-answered", others)),
    };
    match outcome {
        // Named where the machine said so, because "Found Living Room." is the sentence somebody
        // pressing this wants and an address is the one they can already see on the card. The
        // rescan refreshes before it returns, so the name is in hand by the time this reads it.
        Scanned::Using(url) => {
            let words = words::messages(locale);
            let found = match connect.status().await.connection.name {
                Some(name) => words.msg_with(
                    "machine-found-named",
                    &[("name", name.as_str().into()), ("url", url.as_str().into())],
                ),
                None => words.msg_with("machine-found", &[("url", url.as_str().into())]),
            };
            Said::good(format!("{found}{and_more}"))
        }
        // Not a failure, and worded so it does not read as one: the address is no longer kept,
        // which is half of what somebody pressing this asked for. The same is true of the two
        // below.
        Scanned::Nothing => Said::info(say(locale, "machine-scan-nothing")),
        Scanned::Already(_) => {
            Said::info(format!("{}{and_more}", say(locale, "machine-scan-already")))
        }
        // **The answer for a remote whose own machine is not on the network.** Every stranger that
        // is arrives in `and_more` and in the offers.
        Scanned::Kept => Said::info(format!("{}{and_more}", say(locale, "machine-scan-kept"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::said::Tone;
    use crate::testing::{FakeConnect, FakeMachine, Stage};

    const EN: Locale = Locale::English;
    const HERE: &str = "http://192.168.1.5:8177";
    const THERE: &str = "http://192.168.1.6:8177";

    fn stage(connect: FakeConnect) -> Stage {
        Stage::with(FakeMachine::default()).connect(connect)
    }

    #[tokio::test]
    async fn an_address_is_used_and_kept() {
        let stage = stage(FakeConnect::default());
        let answer = stage.flows.connect_to(&format!(" {HERE} "), EN).await;
        assert_eq!(
            answer.said.text,
            format!("Now using {HERE}. Copied 12 songs from the machine.")
        );
        let card = answer.card.expect("a card");
        assert_eq!(card.status.connection.address.as_deref(), Some(HERE));
        assert!(card.status.pinned);
        assert_eq!(card.how.as_deref(), Some("remembered"));

        let answer = stage.flows.connect_to("  ", EN).await;
        assert_eq!(answer.said.tone, Tone::Warn);
        assert!(answer.card.is_some(), "the card still stands");
    }

    #[tokio::test]
    async fn a_look_that_moves_nothing_offers_what_it_found() {
        let connect = FakeConnect::finding(Scanned::Already(HERE.to_owned()), &[THERE]);
        let stage = stage(connect);
        let answer = stage.flows.rescan(EN).await;
        assert_eq!(answer.said.tone, Tone::Info);
        let already = say(EN, "machine-scan-already");
        assert!(answer.said.text.starts_with(&already));
        assert!(
            answer.said.text.len() > already.len(),
            "and says how many more"
        );
        assert_eq!(answer.offers.len(), 1);

        let answer = stage.flows.use_offer(&answer.offers[0].url, EN).await;
        assert_eq!(answer.said.tone, Tone::Good);
        assert!(answer.offers.is_empty(), "the offer is taken away");
        let status = answer.card.expect("a card").status;
        assert_eq!(status.connection.address.as_deref(), Some(THERE));
        assert!(!status.pinned);

        let answer = stage.flows.use_offer("", EN).await;
        assert_eq!(answer.said.tone, Tone::Info);
    }

    #[tokio::test]
    async fn a_look_says_which_machine_it_took() {
        let found = FakeConnect::finding(Scanned::Using(HERE.to_owned()), &[]);
        let answer = stage(found).flows.rescan(EN).await;
        assert_eq!(answer.said, Said::good(format!("Found {HERE}.")));

        let nothing = FakeConnect::finding(Scanned::Nothing, &[]);
        let answer = stage(nothing).flows.rescan(EN).await;
        assert_eq!(answer.said.tone, Tone::Info);
    }

    #[tokio::test]
    async fn a_refresh_says_what_it_copied() {
        let answer = stage(FakeConnect::default())
            .flows
            .refresh_catalog(EN)
            .await;
        assert_eq!(answer.said.text, "Copied 12 songs from the machine.");
    }

    #[tokio::test]
    async fn the_machines_own_remote_has_no_machine_to_choose() {
        let flows = Stage::with(FakeMachine::default()).flows;
        for answer in [
            flows.connect_to(HERE, EN).await,
            flows.use_offer(HERE, EN).await,
            flows.refresh_catalog(EN).await,
            flows.rescan(EN).await,
        ] {
            assert_eq!(answer.card, None);
            assert_eq!(answer.said.tone, Tone::Warn);
        }
    }

    #[test]
    fn a_way_this_build_does_not_know_is_not_said() {
        let status = MachineStatus {
            how: Some("invented-by-a-later-version".to_owned()),
            ..FakeConnect::default().held()
        };
        assert_eq!(MachineCard::of(status, EN).how, None);
    }
}
