//! The queue with its waits, moving an entry, and adding a song.

use km_api::Access;
use km_api::dto::{OriginDto, QueueEntryDto, RequestDto, RequestStateDto};
use km_queue::Wait;
use km_songcode::SongCode;
use sm_locale::Locale;

use crate::Flows;
use crate::machine::{RemoteError, Transport};
use crate::model::{PlayerView, QueueRow};
use crate::phone::{Kept, Phone, new_device_id};
use crate::said::{Said, message_for, say};
use crate::words;

/// The queue, worded for one reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueView {
    /// The songs that wait, first to last.
    pub rows: Vec<QueueRow>,
}

impl QueueView {
    /// The list for one queue.
    ///
    /// `remaining_ms` is the time left in the playing song, `None` when its length is not known.
    #[must_use]
    pub fn of(
        entries: &[QueueEntryDto],
        online: bool,
        remaining_ms: Option<u32>,
        locale: Locale,
    ) -> Self {
        let words = words::messages(locale);
        let last = entries.len().saturating_sub(1);
        let sentence = |wait: Wait| match wait {
            Wait::Soon => words.msg("queue-wait-soon").into_owned(),
            Wait::Minutes(minutes) => words
                .msg_with(
                    "queue-wait-minutes",
                    &[("minutes", i64::from(minutes).into())],
                )
                .into_owned(),
        };
        Self {
            rows: entries
                .iter()
                .zip(queue_waits(entries, remaining_ms))
                .enumerate()
                .map(|(index, (entry, wait))| QueueRow {
                    entry: entry.clone(),
                    can_move_up: online && index != 0,
                    can_move_down: online && index != last,
                    can_remove: online,
                    wait: wait.map(sentence),
                })
                .collect(),
        }
    }
}

/// The wait each entry shows, which also decides whether the list is worth drawing again.
///
/// `None` for an entry whose machine sent no figure to state one from, and for every entry while
/// the playing song's time left is not known.
#[must_use]
pub fn queue_waits(entries: &[QueueEntryDto], remaining_ms: Option<u32>) -> Vec<Option<Wait>> {
    entries
        .iter()
        .map(|entry| {
            let remaining_ms = remaining_ms?;
            entry
                .ahead_ms
                .map(|ahead_ms| Wait::of(remaining_ms, ahead_ms))
        })
        .collect()
}

/// The queue and the song that plays, read at one moment so that the waits agree with both.
#[derive(Debug, Clone, PartialEq)]
pub struct QueueScreen {
    /// What plays.
    pub playing: PlayerView,
    /// What waits.
    pub queue: QueueView,
}

/// A press on an entry of the queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueMove {
    /// One place earlier.
    Up,
    /// One place later.
    Down,
    /// Out of the queue.
    Remove,
}

impl QueueMove {
    /// The level each of these needs, because the entry may be somebody else's.
    pub const NEEDS: Access = Access::Control;
}

/// What a press on the queue answers with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueAnswer {
    /// The queue the machine really holds, read after the press.
    pub queue: QueueView,
    /// Why it did not happen.
    pub said: Option<Said>,
}

/// How a song is added from a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SongAction {
    /// Ask for it as this phone's singer. The machine queues it in that singer's turn.
    Ask,
    /// Add it at the end with no singer, which takes no turn.
    Plain,
    /// Add it with no singer and play it next.
    Next,
    /// Add it with no singer and play it now.
    Now,
}

impl SongAction {
    /// The level it needs.
    #[must_use]
    pub fn needs(self) -> Access {
        match self {
            SongAction::Ask => Access::Request,
            SongAction::Plain => Access::Queue,
            SongAction::Next | SongAction::Now => Access::Control,
        }
    }
}

/// Where a song that was just added stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SongMark {
    /// In the queue.
    Queued,
    /// Waiting for its singer's turn.
    Waiting,
    /// First in the queue.
    NextUp,
    /// Playing.
    Playing,
    /// Sent, and the machine never confirmed it.
    Sent,
}

impl SongMark {
    fn key(self) -> &'static str {
        match self {
            SongMark::Queued => "badge-queued",
            SongMark::Waiting => "badge-waiting",
            SongMark::NextUp => "badge-next-up",
            SongMark::Playing => "badge-playing",
            SongMark::Sent => "badge-sent",
        }
    }
}

/// What became of a song somebody pressed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SongOutcome {
    /// It is in the queue already. Nothing was added, and the person decides: pressing again with
    /// `sure` adds it.
    AskAgain {
        /// The question.
        question: String,
    },
    /// It was added.
    Added {
        /// Where it stands.
        mark: SongMark,
        /// One or two words for the row: `queued`, `next up`.
        label: String,
        /// The whole sentence.
        said: Said,
    },
    /// It was not added.
    Refused {
        /// Why.
        said: Said,
    },
}

/// What a press on a song answers with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SongAnswer {
    /// What became of it.
    pub outcome: SongOutcome,
    /// What the phone keeps, after it asked as a singer. **Kept whether or not the song was
    /// taken**: a singer registered on the way is still this phone's.
    pub kept: Option<Kept>,
}

impl Flows {
    /// The songs that wait, or none from a machine that has not answered.
    pub async fn queue_entries(&self) -> Vec<QueueEntryDto> {
        if !self.machine.answering().await {
            return Vec::new();
        }
        self.machine
            .queue()
            .await
            .map(|queue| queue.entries)
            .unwrap_or_default()
    }

    /// The queue and what plays.
    pub async fn queue_screen(&self, locale: Locale) -> QueueScreen {
        let playing = self.player().await;
        QueueScreen {
            queue: self.queue(playing.remaining_ms(), locale).await,
            playing,
        }
    }

    /// The queue, given the time left in the playing song.
    async fn queue(&self, remaining_ms: Option<u32>, locale: Locale) -> QueueView {
        let online = self.machine.connection().online;
        QueueView::of(&self.queue_entries().await, online, remaining_ms, locale)
    }

    /// Moves an entry one place, or takes it out.
    ///
    /// The list comes back either way, and it comes back **from the machine** rather than from what
    /// this believes it did. A move that was refused then shows the order that actually holds.
    pub async fn change_queue(&self, phone: &Phone, entry: u64, change: QueueMove) -> QueueAnswer {
        let result = match self.permit(phone, QueueMove::NEEDS).await {
            Ok(()) => self.move_or_remove(entry, change).await,
            refused => refused,
        };
        QueueAnswer {
            queue: self.queue_screen(phone.locale).await.queue,
            said: result.err().map(|error| message_for(&error, phone.locale)),
        }
    }

    async fn move_or_remove(&self, entry: u64, change: QueueMove) -> Result<(), RemoteError> {
        if change == QueueMove::Remove {
            return self.machine.dequeue(entry).await.map(|_| ());
        }
        // The index a move needs is the entry's own, plus or minus one, which means reading the
        // queue first. Doing it here keeps both machines free of a step the API does not have.
        let position = self
            .machine
            .queue()
            .await
            .ok()
            .and_then(|queue| {
                queue
                    .entries
                    .iter()
                    .find(|e| e.id == entry)
                    .map(|e| e.position)
            })
            .ok_or(RemoteError::NotFound)?;
        let to = match change {
            QueueMove::Up => position.saturating_sub(1),
            _ => position + 1,
        };
        self.machine.move_entry(entry, to).await.map(|_| ())
    }

    /// Adds a song, in one of the four ways.
    ///
    /// **A song that is in the queue already is asked about once**, and only for
    /// [`SongAction::Ask`]. `sure` says that the person has answered. It is a question and never a
    /// refusal: two people may want one song.
    pub async fn add_song(
        &self,
        phone: &Phone,
        number: SongCode,
        action: SongAction,
        sure: bool,
    ) -> SongAnswer {
        let locale = phone.locale;
        if let Err(refused) = self.permit(phone, action.needs()).await {
            return SongAnswer {
                outcome: SongOutcome::Refused {
                    said: message_for(&refused, locale),
                },
                kept: None,
            };
        }
        if action == SongAction::Ask && !sure && self.is_queued(number).await {
            return SongAnswer {
                outcome: SongOutcome::AskAgain {
                    question: say(locale, "ask-again-queued"),
                },
                kept: None,
            };
        }
        let mut kept = None;
        let added = match action {
            SongAction::Ask => {
                let device = phone.device.clone().unwrap_or_else(new_device_id);
                let mut seats = phone.seats.clone();
                let asked = self.ask_for(phone, &device, &mut seats, number).await;
                kept = Some(Kept { device, seats });
                asked.map(|request| asked_said(&request, locale))
            }
            SongAction::Plain => self.machine.enqueue(number).await.map(|added| {
                let said = Said::good(titled(locale, "queued-song", &added.title));
                (SongMark::Queued, said)
            }),
            SongAction::Next => self.add_next(number, locale).await,
            SongAction::Now => self.add_now(number, locale).await,
        };
        let added = match added {
            // A command the machine never acknowledged is not a failure. The song is almost
            // certainly queued, and what is missing is the confirmation, so "sent" is the honest
            // answer.
            Err(RemoteError::NotAcknowledged) => Ok((
                SongMark::Sent,
                message_for(&RemoteError::NotAcknowledged, locale),
            )),
            added => added,
        };
        SongAnswer {
            outcome: match added {
                Ok((mark, said)) => SongOutcome::Added {
                    mark,
                    label: say(locale, mark.key()),
                    said,
                },
                Err(error) => SongOutcome::Refused {
                    said: message_for(&error, locale),
                },
            },
            kept,
        }
    }

    /// Whether a song waits in the queue.
    ///
    /// A song sung earlier in the evening is not asked about: singing it again is ordinary. A
    /// machine that does not answer warns about nothing, and the request itself then says so.
    async fn is_queued(&self, number: SongCode) -> bool {
        self.machine
            .queue()
            .await
            .is_ok_and(|queue| queue.entries.iter().any(|entry| entry.number == number))
    }

    /// Adds a song and moves it to the front.
    ///
    /// Two calls, because the API has no "queue at the front". If neither lands the song at the
    /// front the answer says so, because the song is still queued either way.
    async fn add_next(
        &self,
        number: SongCode,
        locale: Locale,
    ) -> Result<(SongMark, Said), RemoteError> {
        let added = self.machine.enqueue(number).await?;
        let at_the_front = self.machine.move_entry(added.entry_id, 0).await.is_ok()
            || self.is_on_the_deck(number).await;
        Ok(if at_the_front {
            (
                SongMark::NextUp,
                Said::good(titled(locale, "playing-next-song", &added.title)),
            )
        } else {
            not_moved(locale, &added.title)
        })
    }

    /// Adds a song, moves it to the front, and ends whatever is playing.
    ///
    /// Three calls, because the API has no "play this one instead".
    ///
    /// **Skip first and fall back to play**, rather than reading the state to find out which is
    /// wanted. `Skip` answers `Unavailable` when nothing is loaded, and the front of the queue is
    /// then simply where to start. Asking first would be a fourth round trip, and would still be
    /// racing the song that ends between the question and the answer.
    async fn add_now(
        &self,
        number: SongCode,
        locale: Locale,
    ) -> Result<(SongMark, Said), RemoteError> {
        let added = self.machine.enqueue(number).await?;
        let moved = self.machine.move_entry(added.entry_id, 0).await.is_ok();
        let started = if moved {
            match self.machine.transport(Transport::Skip).await {
                Ok(_) => true,
                Err(RemoteError::Unavailable { .. }) => {
                    self.machine.transport(Transport::Play).await.is_ok()
                }
                Err(_) => false,
            }
        } else if self.is_on_the_deck(number).await {
            // It is already the loaded song, so **skipping here would skip the very song that was
            // asked for**. Play is insurance for a machine that loaded it without starting it, and
            // its answer is ignored: a machine that is already playing may refuse it.
            let _ = self.machine.transport(Transport::Play).await;
            true
        } else {
            return Ok(not_moved(locale, &added.title));
        };
        Ok(if started {
            (
                SongMark::Playing,
                Said::good(titled(locale, "playing-now-song", &added.title)),
            )
        } else {
            // The song is at the front and will play when this one ends. Saying `playing` would be
            // wrong about a television that nobody in this room can see from their phone.
            (
                SongMark::NextUp,
                Said::warn(titled(locale, "next-not-started", &added.title)),
            )
        })
    }

    /// Whether a song that was just added is the one the machine has loaded.
    ///
    /// **A refused move is not necessarily a failure**, and this is the ordinary case on a machine
    /// that is not already playing. Adding to an empty queue wakes the machine, which takes the
    /// song straight to the deck. The entry the API just named is then gone, and moving it answers
    /// "not found". The song is not stuck in the queue: it is playing.
    ///
    /// Asked *after* the move rather than before it, which would answer a question about the moment
    /// before the song was added.
    ///
    /// It matches on the song number, so a song queued a second time while an identical one is
    /// loaded reads as having reached the deck. That ambiguity resolves the kind way: what the
    /// singer asked to hear is what is playing.
    async fn is_on_the_deck(&self, number: SongCode) -> bool {
        let playing = self.machine.state().await.ok().and_then(|s| s.now_playing);
        // A demo song counts. It is on the deck, and somebody who just queued the song they can
        // already hear should be told so.
        match playing.map(|now| now.origin) {
            Some(
                OriginDto::Catalog { number: loaded, .. } | OriginDto::Demo { number: loaded },
            ) => loaded == number,
            Some(OriginDto::File { .. }) | None => false,
        }
    }
}

/// What to say after a song was asked for, by where the request stands.
fn asked_said(request: &RequestDto, locale: Locale) -> (SongMark, Said) {
    let title = &request.title;
    match request.state {
        RequestStateDto::Waiting => (
            SongMark::Waiting,
            Said::info(titled(locale, "asked-waiting", title)),
        ),
        // An idle machine took it straight to the deck.
        RequestStateDto::Played => (
            SongMark::Playing,
            Said::good(titled(locale, "playing-now-song", title)),
        ),
        _ => (
            SongMark::Queued,
            Said::good(titled(locale, "queued-song", title)),
        ),
    }
}

/// Added, and still where it was added.
fn not_moved(locale: Locale, title: &str) -> (SongMark, Said) {
    (
        SongMark::Queued,
        Said::warn(titled(locale, "queued-not-moved", title)),
    )
}

/// A sentence with a song's title in it.
fn titled(locale: Locale, key: &str, title: &str) -> String {
    words::messages(locale)
        .msg_with(key, &[("title", title.into())])
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::codes;
    use crate::said::Tone;
    use crate::testing::{FakeMachine, Stage, song};

    const SONG: SongCode = SongCode::new(1001);
    const OTHER: SongCode = SongCode::new(1002);

    fn playing() -> FakeMachine {
        FakeMachine::default().playing(&song(1009, "Corcovado", None))
    }

    async fn press(stage: &Stage, phone: &Phone, action: SongAction) -> SongAnswer {
        stage.flows.add_song(phone, SONG, action, false).await
    }

    fn mark(answer: &SongAnswer) -> (SongMark, Tone) {
        match &answer.outcome {
            SongOutcome::Added { mark, said, label } => {
                assert!(!label.contains('⟦'), "{label}");
                assert!(!said.text.contains('⟦'), "{}", said.text);
                (*mark, said.tone)
            }
            other => panic!("not added: {other:?}"),
        }
    }

    #[tokio::test]
    async fn the_first_song_a_phone_asks_for_registers_its_singer() {
        let stage = Stage::with(playing());
        let phone = Phone {
            singer: Some("Ana".to_owned()),
            ..Phone::default()
        };
        let answer = press(&stage, &phone, SongAction::Ask).await;
        assert_eq!(mark(&answer), (SongMark::Queued, Tone::Good));
        let kept = answer.kept.expect("the phone keeps its singer");
        assert_eq!(kept.device.len(), 32);
        assert_eq!(kept.seats.seats().len(), 1);
        assert_eq!(stage.machine.singer_names(), ["Ana"]);

        // The second song waits for the singer's turn, and nobody new is registered.
        let phone = Phone {
            device: Some(kept.device),
            seats: kept.seats,
            ..phone
        };
        let answer = stage
            .flows
            .add_song(&phone, OTHER, SongAction::Ask, false)
            .await;
        assert_eq!(mark(&answer), (SongMark::Waiting, Tone::Info));
        assert_eq!(stage.machine.singer_names(), ["Ana"]);
    }

    #[tokio::test]
    async fn a_song_in_the_queue_is_asked_about_once() {
        let stage = Stage::with(playing().queueing(&[SONG]));
        let phone = Phone::default();
        let answer = press(&stage, &phone, SongAction::Ask).await;
        assert!(matches!(answer.outcome, SongOutcome::AskAgain { .. }));
        assert_eq!(answer.kept, None);
        assert_eq!(stage.machine.queued(), [SONG], "nothing was added");

        let answer = stage
            .flows
            .add_song(&phone, SONG, SongAction::Ask, true)
            .await;
        assert_eq!(mark(&answer).0, SongMark::Queued);
        // Only a singer's request asks. Somebody who runs the night knows what is in the queue.
        let answer = press(&stage, &phone, SongAction::Plain).await;
        assert_eq!(mark(&answer).0, SongMark::Queued);
    }

    #[tokio::test]
    async fn a_seat_that_is_gone_is_replaced_and_a_missing_song_costs_no_seat() {
        let stage = Stage::with(playing());
        let mut seats = crate::phone::PhoneSeats::default();
        seats.hold("0ld", 41, "t0ken");
        let phone = Phone {
            seats,
            ..Phone::default()
        };
        let answer = press(&stage, &phone, SongAction::Ask).await;
        assert_eq!(mark(&answer).0, SongMark::Queued);
        let held = answer.kept.expect("kept").seats;
        assert_eq!(held.seats().len(), 1);
        assert_ne!(held.current().map(|seat| seat.id), Some(41));

        let phone = Phone {
            seats: held.clone(),
            ..phone
        };
        stage.machine.refuse("request", RemoteError::NotFound);
        let answer = stage
            .flows
            .add_song(&phone, OTHER, SongAction::Ask, false)
            .await;
        assert!(matches!(answer.outcome, SongOutcome::Refused { .. }));
        assert_eq!(answer.kept.expect("kept").seats, held);
    }

    #[tokio::test]
    async fn play_next_puts_the_song_first() {
        let stage = Stage::with(playing().queueing(&[OTHER]));
        let answer = press(&stage, &Phone::default(), SongAction::Next).await;
        assert_eq!(mark(&answer), (SongMark::NextUp, Tone::Good));
        assert_eq!(stage.machine.queued(), [SONG, OTHER]);

        let stage = Stage::with(playing().queueing(&[OTHER]));
        stage.machine.refuse("move_entry", RemoteError::NotFound);
        let answer = press(&stage, &Phone::default(), SongAction::Next).await;
        assert_eq!(mark(&answer), (SongMark::Queued, Tone::Warn));
    }

    #[tokio::test]
    async fn play_now_skips_the_song_that_plays() {
        let stage = Stage::with(playing());
        let answer = press(&stage, &Phone::default(), SongAction::Now).await;
        assert_eq!(mark(&answer), (SongMark::Playing, Tone::Good));
        assert_eq!(
            stage.machine.commands(),
            ["enqueue 1001", "move_entry 1 0", "transport Skip"]
        );

        // Nothing was loaded, so there is nothing to skip and the front of the queue starts.
        let stage = Stage::with(playing());
        stage.machine.refuse(
            "transport Skip",
            RemoteError::Unavailable {
                code: "nothing_playing".to_owned(),
                message: String::new(),
            },
        );
        let answer = press(&stage, &Phone::default(), SongAction::Now).await;
        assert_eq!(mark(&answer).0, SongMark::Playing);
        assert_eq!(
            stage.machine.commands().last().map(String::as_str),
            Some("transport Play")
        );
    }

    /// Adding to an idle machine takes the song straight to the deck, and skipping then would skip
    /// the song that was asked for.
    #[tokio::test]
    async fn play_now_on_an_idle_machine_never_skips_its_own_song() {
        let stage = Stage::with(FakeMachine::default().playing(&song(1001, "Garota", None)));
        stage.machine.refuse("move_entry", RemoteError::NotFound);
        let answer = press(&stage, &Phone::default(), SongAction::Now).await;
        assert_eq!(mark(&answer), (SongMark::Playing, Tone::Good));
        assert!(
            !stage
                .machine
                .commands()
                .contains(&"transport Skip".to_owned())
        );
    }

    #[tokio::test]
    async fn a_command_that_is_never_confirmed_is_sent_and_not_failed() {
        let stage = Stage::with(playing());
        stage
            .machine
            .refuse("enqueue", RemoteError::NotAcknowledged);
        let answer = press(&stage, &Phone::default(), SongAction::Plain).await;
        assert_eq!(mark(&answer), (SongMark::Sent, Tone::Info));
    }

    #[tokio::test]
    async fn each_action_needs_its_own_level() {
        let stage = Stage::with(playing().room(Access::Request));
        for action in [SongAction::Plain, SongAction::Next, SongAction::Now] {
            let answer = press(&stage, &Phone::default(), action).await;
            assert!(
                matches!(answer.outcome, SongOutcome::Refused { .. }),
                "{action:?}"
            );
        }
        assert!(stage.machine.commands().is_empty());
        let answer = press(&stage, &Phone::default(), SongAction::Ask).await;
        assert_eq!(mark(&answer).0, SongMark::Queued);
    }

    #[tokio::test]
    async fn an_entry_moves_one_place_and_the_queue_comes_back() {
        let stage = Stage::with(playing().queueing(&[SONG, OTHER]));
        let phone = Phone::default();
        let screen = stage.flows.queue_screen(Locale::English).await;
        let [first, second] = &screen.queue.rows[..] else {
            panic!("two rows: {:?}", screen.queue.rows);
        };
        assert!(!first.can_move_up && first.can_move_down && first.can_remove);
        assert!(second.can_move_up && !second.can_move_down);
        assert!(second.wait.is_some());

        let answer = stage
            .flows
            .change_queue(&phone, second.id(), QueueMove::Up)
            .await;
        assert_eq!(answer.said, None);
        assert_eq!(answer.queue.rows[0].entry.number, OTHER);

        let answer = stage
            .flows
            .change_queue(&phone, second.id(), QueueMove::Remove)
            .await;
        assert_eq!(answer.queue.rows.len(), 1);

        let gone = stage.flows.change_queue(&phone, 99, QueueMove::Down).await;
        assert_eq!(gone.said.map(|said| said.tone), Some(Tone::Bad));
        assert_eq!(gone.queue.rows.len(), 1);
    }

    #[tokio::test]
    async fn a_queue_from_a_machine_that_is_away_offers_no_buttons() {
        let entry = Stage::with(playing().queueing(&[SONG]))
            .flows
            .queue_entries()
            .await;
        let view = QueueView::of(&entry, false, Some(0), Locale::English);
        assert!(!view.rows[0].can_remove);

        let stage = Stage::with(FakeMachine::away());
        assert!(stage.flows.queue_entries().await.is_empty());
        let offline = RemoteError::Offline(codes::NOT_ANSWERING);
        assert_eq!(message_for(&offline, Locale::English).tone, Tone::Bad);
    }
}
