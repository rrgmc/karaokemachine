//! Running the evening: the singers, the requests that wait, and adding songs for people.
//!
//! Every step here needs [`HOST`]. One that is refused still answers with the lists, so the screen
//! shows how things stand beside the reason.

use km_api::dto::{RequestStateDto, SongDto};
use km_song::text::fold;
use km_songcode::SongCode;
use sm_locale::Locale;

use crate::Flows;
use crate::access::HOST;
use crate::machine::{BrowseQuery, RemoteError, Transport};
use crate::phone::{Phone, tidy_singer};
use crate::said::{Said, message_for, say};
use crate::singers::{WaitingSong, singer_label, waiting};
use crate::words;

/// How many songs a host's search shows. A host types more to narrow it.
const HOST_SONGS: usize = 8;

/// One singer of the evening, as a host sees them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostSinger {
    /// The seat's id.
    pub id: u64,
    /// The name, or `Guest 4`.
    pub label: String,
    /// Whether a phone holds the seat.
    pub phone: bool,
    /// Whether the singer has a name, which a seat needs before a phone can take it.
    pub named: bool,
    /// The singer's songs, as one sentence: sung, in the queue and waiting.
    pub counts: String,
}

/// The evening's singers, and the requests that wait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostLists {
    /// Whether the machine holds an evening it kept across a restart, and waits for a choice.
    pub kept: bool,
    /// Whether a phone may ask for a song.
    pub accepting: bool,
    /// The singers, in the order each registered.
    pub singers: Vec<HostSinger>,
    /// The requests that wait, oldest first.
    pub waiting: Vec<WaitingSong>,
}

/// What a host's press answers with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostAnswer {
    /// The lists as the machine now holds them.
    pub lists: HostLists,
    /// Why it did not happen.
    pub said: Option<Said>,
}

/// What a host does with a request that waits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestChange {
    /// Refuse it.
    Decline,
    /// Put it at the end of the queue, before its singer's turn.
    Accept,
    /// Play it next.
    AcceptNext,
}

/// What a host does with a singer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SingerChange {
    /// Take the seat from its phone, so that another phone can take it by the name.
    Reissue,
    /// Remove the singer and their songs.
    Remove,
    /// Give the singer's songs to another one, who stays.
    Merge {
        /// The singer who stays.
        into: u64,
    },
}

impl Flows {
    /// The two lists. A machine that is away is not asked for the level first: it is drawn as
    /// away, with nothing in it.
    pub async fn host_lists(&self, phone: &Phone) -> HostAnswer {
        let allowed = self.permit_to_draw(phone, HOST).await;
        self.host_answer(phone, allowed).await
    }

    /// The lists as they now stand, with a sentence where the machine refused.
    async fn host_answer(&self, phone: &Phone, result: Result<(), RemoteError>) -> HostAnswer {
        HostAnswer {
            lists: self.lists(phone.locale).await,
            said: result.err().map(|error| message_for(&error, phone.locale)),
        }
    }

    async fn lists(&self, locale: Locale) -> HostLists {
        let words = words::messages(locale);
        let (singers, list) = self.evening().await;
        let kept = list.as_ref().is_some_and(|list| list.waiting_for_host);
        let accepting = list.as_ref().is_none_or(|list| list.accepting);
        let (requests, sung) = list
            .map(|list| (list.requests, list.sung))
            .unwrap_or_default();
        let count = |id: u64, state: RequestStateDto| {
            requests
                .iter()
                .filter(|request| request.singer == id && request.state == state)
                .count() as i64
        };
        HostLists {
            kept,
            accepting,
            singers: singers
                .iter()
                .map(|singer| {
                    let sung = sung.iter().filter(|sung| sung.singer == Some(singer.id));
                    HostSinger {
                        id: singer.id,
                        label: singer_label(singer, locale),
                        phone: singer.phone,
                        named: singer.name.is_some(),
                        counts: words
                            .msg_with(
                                "host-singer-counts",
                                &[
                                    ("sung", (sung.count() as i64).into()),
                                    ("queued", count(singer.id, RequestStateDto::Queued).into()),
                                    ("waiting", count(singer.id, RequestStateDto::Waiting).into()),
                                ],
                            )
                            .into_owned(),
                    }
                })
                .collect(),
            waiting: waiting(&requests, &singers, locale),
        }
    }

    /// The songs a host's search finds, over title and artist. Nothing typed finds nothing, and
    /// neither does a phone below the level.
    pub async fn host_songs(&self, phone: &Phone, text: &str) -> Vec<SongDto> {
        let text = text.trim();
        if text.is_empty() || self.permit(phone, HOST).await.is_err() {
            return Vec::new();
        }
        let query = BrowseQuery {
            text: Some(text.to_owned()),
            limit: HOST_SONGS,
            ..BrowseQuery::default()
        };
        let found = self.songs.search(&query).await;
        found.map(|page| page.songs).unwrap_or_default()
    }

    /// Adds a song for the singer whose name is in the box.
    ///
    /// **Typing a name finds a singer first, and makes a new one when none matches.** The
    /// comparison is the machine's own: no case, no accents. A new one is a singer with no phone.
    /// The rule then gives the song that singer's turn, whatever order the host enters songs in.
    pub async fn host_add(&self, phone: &Phone, number: SongCode, typed: &str) -> Said {
        let locale = phone.locale;
        if let Err(refused) = self.permit(phone, HOST).await {
            return message_for(&refused, locale);
        }
        let Some(name) = tidy_singer(typed) else {
            return Said::warn(say(locale, "host-needs-singer"));
        };
        self.add_for(name, number, locale)
            .await
            .unwrap_or_else(|error| message_for(&error, locale))
    }

    async fn add_for(
        &self,
        name: String,
        number: SongCode,
        locale: Locale,
    ) -> Result<Said, RemoteError> {
        let key = fold(&name);
        let found = self.machine.singers().await.ok().and_then(|known| {
            known
                .singers
                .into_iter()
                .find(|singer| singer.name.as_deref().is_some_and(|held| fold(held) == key))
        });
        let singer = match found {
            Some(singer) => singer,
            None => self.machine.create_singer(Some(&name)).await?,
        };
        let request = self.machine.request_for(singer.id, number).await?;
        let key = match request.state {
            RequestStateDto::Waiting => "host-added-waiting",
            _ => "host-added-queued",
        };
        // The sentence holds the name the machine holds, which is how the screen will show it.
        let name = singer.name.unwrap_or(name);
        Ok(Said::good(words::messages(locale).msg_with(
            key,
            &[
                ("title", request.title.as_str().into()),
                ("name", name.as_str().into()),
            ],
        )))
    }

    /// Declines a request that waits, or takes it before its singer's turn.
    pub async fn change_request(
        &self,
        phone: &Phone,
        request: u64,
        change: RequestChange,
    ) -> HostAnswer {
        let result = match self.permit(phone, HOST).await {
            Err(refused) => Err(refused),
            Ok(()) => match change {
                RequestChange::Decline => self.machine.decline(request).await,
                RequestChange::Accept => self.machine.accept(request, false).await,
                RequestChange::AcceptNext => self.machine.accept(request, true).await,
            }
            .map(|_| ()),
        };
        self.host_answer(phone, result).await
    }

    /// Changes a singer's seat.
    pub async fn change_singer(
        &self,
        phone: &Phone,
        singer: u64,
        change: SingerChange,
    ) -> HostAnswer {
        let result = match self.permit(phone, HOST).await {
            Err(refused) => Err(refused),
            Ok(()) => match change {
                SingerChange::Reissue => self.machine.reissue_singer(singer).await,
                SingerChange::Remove => self.machine.remove_singer(singer).await,
                SingerChange::Merge { into } => self.machine.merge_singers(singer, into).await,
            }
            .map(|_| ()),
        };
        self.host_answer(phone, result).await
    }

    /// Lets phones ask for songs, or stops them.
    pub async fn accept_requests(&self, phone: &Phone, accepting: bool) -> HostAnswer {
        let result = match self.permit(phone, HOST).await {
            Ok(()) => self.machine.set_accepting(accepting).await.map(|_| ()),
            refused => refused,
        };
        self.host_answer(phone, result).await
    }

    /// Goes on with an evening the machine kept across a restart.
    ///
    /// The machine starts the first song of the kept queue, and its wait ends with that.
    pub async fn continue_evening(&self, phone: &Phone) -> HostAnswer {
        let result = match self.permit(phone, HOST).await {
            Ok(()) => self.machine.transport(Transport::Play).await.map(|_| ()),
            refused => refused,
        };
        self.host_answer(phone, result).await
    }

    /// Starts a new evening, which clears the queue, the requests and the singers.
    ///
    /// The phone's own singers go with the rest. The next [`Self::phone_singers`] says so.
    pub async fn new_evening(&self, phone: &Phone) -> HostAnswer {
        let result = match self.permit(phone, HOST).await {
            Ok(()) => self.machine.reset_evening().await.map(|_| ()),
            refused => refused,
        };
        self.host_answer(phone, result).await
    }
}

#[cfg(test)]
mod tests {
    use km_api::Access;

    use super::*;
    use crate::said::Tone;
    use crate::testing::{FakeMachine, FakeSongs, Stage, song};

    const ONE: SongCode = SongCode::new(1001);
    const TWO: SongCode = SongCode::new(1002);

    fn stage() -> Stage {
        Stage::with(FakeMachine::default().playing(&song(1009, "Corcovado", None)))
    }

    /// Ana with one song in the queue and one that waits.
    async fn ana(stage: &Stage) -> HostLists {
        let phone = Phone::default();
        for number in [ONE, TWO] {
            let said = stage.flows.host_add(&phone, number, "Ana").await;
            assert_eq!(said.tone, Tone::Good, "{said:?}");
        }
        stage.flows.host_lists(&phone).await.lists
    }

    #[tokio::test]
    async fn a_name_finds_its_singer_without_case_or_accents() {
        let stage = stage();
        let phone = Phone::default();
        let said = stage.flows.host_add(&phone, ONE, "João").await;
        assert_eq!(said.text, "Queued Song 1001 for João.");
        let said = stage.flows.host_add(&phone, TWO, " joao ").await;
        assert_eq!(said.text, "Song 1002 is waiting for João's turn.");
        assert_eq!(stage.machine.singer_names(), ["João"]);

        let said = stage.flows.host_add(&phone, TWO, "  ").await;
        assert_eq!(said.tone, Tone::Warn);
    }

    #[tokio::test]
    async fn the_lists_count_each_singers_songs() {
        let lists = ana(&stage()).await;
        assert!(lists.accepting && !lists.kept);
        assert_eq!(lists.singers.len(), 1);
        assert_eq!(lists.singers[0].counts, "0 sung, 1 in the queue, 1 waiting");
        assert!(lists.singers[0].named && !lists.singers[0].phone);
        assert_eq!(lists.waiting.len(), 1);
        assert_eq!(lists.waiting[0].singer, "Ana");
    }

    #[tokio::test]
    async fn a_request_is_declined_or_taken_early() {
        let stage = stage();
        let phone = Phone::default();
        let waits = ana(&stage).await.waiting[0].id;
        let answer = stage
            .flows
            .change_request(&phone, waits, RequestChange::AcceptNext)
            .await;
        assert_eq!(answer.said, None);
        assert!(answer.lists.waiting.is_empty());
        assert!(
            stage
                .machine
                .commands()
                .contains(&format!("accept {waits} true"))
        );

        let answer = stage
            .flows
            .change_request(&phone, 99, RequestChange::Decline)
            .await;
        assert_eq!(answer.said.map(|said| said.tone), Some(Tone::Bad));
    }

    #[tokio::test]
    async fn a_singer_is_merged_and_removed() {
        let stage = stage();
        let phone = Phone::default();
        ana(&stage).await;
        stage.flows.host_add(&phone, ONE, "Anna").await;
        let singers = stage.flows.host_lists(&phone).await.lists.singers;
        let into = singers[0].id;
        let answer = stage
            .flows
            .change_singer(&phone, singers[1].id, SingerChange::Merge { into })
            .await;
        assert_eq!(answer.lists.singers.len(), 1);
        let answer = stage
            .flows
            .change_singer(&phone, into, SingerChange::Remove)
            .await;
        assert!(answer.lists.singers.is_empty());
    }

    #[tokio::test]
    async fn the_evening_closes_its_requests_and_starts_again() {
        let stage = stage();
        let phone = Phone::default();
        ana(&stage).await;
        assert!(
            !stage
                .flows
                .accept_requests(&phone, false)
                .await
                .lists
                .accepting
        );
        assert!(
            stage
                .flows
                .accept_requests(&phone, true)
                .await
                .lists
                .accepting
        );
        let answer = stage.flows.new_evening(&phone).await;
        assert!(answer.lists.singers.is_empty() && answer.said.is_none());
        stage.flows.continue_evening(&phone).await;
        assert_eq!(
            stage.machine.commands().last().map(String::as_str),
            Some("transport Play")
        );
    }

    #[tokio::test]
    async fn nothing_here_is_for_a_phone_below_the_level() {
        let songs = FakeSongs::holding(vec![song(1001, "Garota de Ipanema", None)]);
        let stage = Stage::new(FakeMachine::default().room(Access::Control), songs);
        let phone = Phone::default();
        let refused = |answer: HostAnswer| {
            assert_eq!(answer.said.map(|said| said.tone), Some(Tone::Bad));
        };
        refused(stage.flows.host_lists(&phone).await);
        refused(stage.flows.new_evening(&phone).await);
        refused(stage.flows.accept_requests(&phone, false).await);
        refused(stage.flows.continue_evening(&phone).await);
        let remove = SingerChange::Remove;
        refused(stage.flows.change_singer(&phone, 1, remove).await);
        let decline = RequestChange::Decline;
        refused(stage.flows.change_request(&phone, 1, decline).await);
        let said = stage.flows.host_add(&phone, ONE, "Ana").await;
        assert_eq!(said.tone, Tone::Bad);
        assert!(stage.flows.host_songs(&phone, "garota").await.is_empty());
        assert!(stage.machine.commands().is_empty());
    }

    #[tokio::test]
    async fn a_search_shows_a_few_songs_and_nothing_for_nothing() {
        let songs = (1..20).map(|n| song(1000 + n, "Garota", None)).collect();
        let stage = Stage::new(FakeMachine::default(), FakeSongs::holding(songs));
        let phone = Phone::default();
        assert!(stage.flows.host_songs(&phone, " ").await.is_empty());
        let found = stage.flows.host_songs(&phone, "garota").await;
        assert_eq!(found.len(), HOST_SONGS);
    }
}
