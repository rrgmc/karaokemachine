//! The singers on this phone, and the songs each one asked for.

use km_api::Access;
use km_api::dto::{OriginDto, RequestDto, RequestStateDto, RequestsDto, SingerDto};
use km_songcode::SongCode;
use sm_locale::Locale;

use crate::Flows;
use crate::machine::RemoteError;
use crate::phone::{Kept, Phone, PhoneSeat, PhoneSeats, new_device_id, tidy_singer};
use crate::said::{Said, message_for, say};
use crate::words;

/// How many colors a singer's name is drawn in.
pub const SINGER_COLORS: u64 = 8;

/// Which of the [`SINGER_COLORS`] draws this singer's name, counted from zero.
///
/// The color comes from the singer's id, so one singer keeps one color on every list and every
/// phone. Two singers whose ids differ by a multiple of eight share a color, and the name still
/// tells them apart.
#[must_use]
pub fn color_of(singer: u64) -> u8 {
    (singer % SINGER_COLORS) as u8
}

/// One singer this phone holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoneSinger {
    /// The seat's id, which is what choosing one takes.
    pub id: u64,
    /// The name, or `Guest 4` for a singer who gave none.
    pub label: String,
    /// Whether this is the one singing now.
    pub current: bool,
}

/// The singers this phone holds that the machine still knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoneSingers {
    /// The singers, in the order this phone registered them.
    pub singers: Vec<PhoneSinger>,
    /// The name in the "singing as" box: the singer who is singing, by the name the machine holds.
    /// A phone with no singer shows the name it typed, which its first request registers.
    pub singing_as: String,
    /// The phone's list, where the machine dropped a singer from it. The phone keeps this one.
    pub changed: Option<PhoneSeats>,
}

/// One song a singer of this phone asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MySong {
    /// The request's id, which is what taking it back takes.
    pub id: u64,
    /// The song's title.
    pub title: String,
    /// The singer who asked, as a label.
    pub singer: String,
    /// Where it stands, as a sentence.
    pub state: String,
    /// Whether its singer can still take it back: waiting, or in the queue.
    pub open: bool,
}

/// The songs this phone's singers asked for, from the asking to the singing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MySongs {
    /// The songs, oldest first.
    pub songs: Vec<MySong>,
    /// Whether this phone holds several singers, which is when a row says whose song it is.
    pub several: bool,
    /// The singers this phone holds, which mark its own rows in the queue.
    pub singers: Vec<u64>,
    /// See [`PhoneSingers::changed`].
    pub changed: Option<PhoneSeats>,
}

/// What taking a song back answers with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WithdrawAnswer {
    /// The songs as they now stand.
    pub mine: MySongs,
    /// Why it did not happen.
    pub said: Option<Said>,
}

/// A song that waits for its singer's turn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingSong {
    /// The request's id.
    pub id: u64,
    /// The song's title.
    pub title: String,
    /// The singer who asked, as a label.
    pub singer: String,
    /// The singer's id, which picks the singer's color. See [`color_of`].
    pub singer_id: u64,
}

/// What a phone does after somebody typed a singer's name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Naming {
    /// Nothing changed.
    Unchanged,
    /// The phone forgets the name it typed.
    Forget,
    /// The phone keeps the name for its first request, and holds no singer under it yet.
    Remember {
        /// The name, tidied.
        name: String,
    },
    /// The machine holds a singer under the name, and the phone holds that singer.
    Named {
        /// The name, tidied.
        name: String,
        /// The phone's id and its singers.
        kept: Kept,
    },
}

/// What naming a singer answers with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamingAnswer {
    /// What the phone does.
    pub naming: Naming,
    /// What to say about it.
    pub said: Said,
}

impl NamingAnswer {
    fn unchanged(said: Said) -> Self {
        Self {
            naming: Naming::Unchanged,
            said,
        }
    }
}

/// The label for a singer: the name, or `Guest 4`.
#[must_use]
pub fn singer_label(singer: &SingerDto, locale: Locale) -> String {
    match (&singer.name, singer.guest) {
        (Some(name), _) => name.clone(),
        (None, Some(number)) => words::messages(locale)
            .msg_with("singer-guest", &[("number", i64::from(number).into())])
            .into_owned(),
        (None, None) => say(locale, "singer-unnamed"),
    }
}

/// Where a request stands, as a sentence.
#[must_use]
pub fn request_state(request: &RequestDto, locale: Locale) -> String {
    let key = match (request.state, request.position) {
        (RequestStateDto::Queued, Some(position)) => {
            return words::messages(locale)
                .msg_with("request-queued", &[("place", (position as i64 + 1).into())])
                .into_owned();
        }
        // Accepted, and its entry is not in the queue this answer was read beside.
        (RequestStateDto::Queued, None) => "request-accepted",
        (RequestStateDto::Waiting, _) => "request-waiting",
        (RequestStateDto::Played, _) => "request-played",
        (RequestStateDto::Declined, _) => "request-declined",
        (RequestStateDto::Withdrawn, _) => "request-withdrawn",
    };
    say(locale, key)
}

/// The requests that wait, each with its singer's label, oldest first.
pub(crate) fn waiting(
    requests: &[RequestDto],
    singers: &[SingerDto],
    locale: Locale,
) -> Vec<WaitingSong> {
    requests
        .iter()
        .filter(|request| request.state == RequestStateDto::Waiting)
        .map(|request| WaitingSong {
            id: request.id,
            title: request.title.clone(),
            singer: label_of(singers, request.singer, locale),
            singer_id: request.singer,
        })
        .collect()
}

/// The label for one of these singers, or nothing for one who is not there.
fn label_of(singers: &[SingerDto], id: u64, locale: Locale) -> String {
    singers
        .iter()
        .find(|singer| singer.id == id)
        .map(|singer| singer_label(singer, locale))
        .unwrap_or_default()
}

/// The phone's singers checked against the machine's.
struct Known {
    /// The phone's list, without the singers the machine dropped.
    seats: PhoneSeats,
    /// Every singer of the evening, or none where the machine was not asked or did not answer.
    singers: Vec<SingerDto>,
    /// Whether the phone's list changed.
    changed: bool,
}

impl Known {
    fn changed(&self) -> Option<PhoneSeats> {
        self.changed.then(|| self.seats.clone())
    }
}

impl Flows {
    /// The singers this phone holds.
    pub async fn phone_singers(&self, phone: &Phone) -> PhoneSingers {
        let known = self.known_seats(phone).await;
        let current = known.seats.current().map(|seat| seat.id);
        let held = |id: u64| known.singers.iter().find(|singer| singer.id == id);
        PhoneSingers {
            singers: known
                .seats
                .seats()
                .iter()
                .filter_map(|seat| held(seat.id))
                .map(|singer| PhoneSinger {
                    id: singer.id,
                    label: singer_label(singer, phone.locale),
                    current: Some(singer.id) == current,
                })
                .collect(),
            singing_as: current
                .and_then(held)
                .map(|singer| singer.name.clone().unwrap_or_default())
                .or_else(|| phone.singer.clone())
                .unwrap_or_default(),
            changed: known.changed(),
        }
    }

    /// The phone's singers that the machine still holds, with the machine's list of singers.
    ///
    /// A phone with no singer asks the machine nothing.
    async fn known_seats(&self, phone: &Phone) -> Known {
        let mut known = Known {
            seats: phone.seats.clone(),
            singers: Vec::new(),
            changed: false,
        };
        if known.seats.is_empty() || !self.machine.answering().await {
            return known;
        }
        // Not answering is not the same as gone. The phone keeps what it has and draws nothing.
        if let Ok(evening) = self.machine.singers().await {
            known.changed = known.seats.keep_known(&evening.evening, |id| {
                evening.singers.iter().any(|singer| singer.id == id)
            });
            known.singers = evening.singers;
        }
        known
    }

    /// The songs this phone's singers asked for.
    pub async fn my_songs(&self, phone: &Phone) -> MySongs {
        let known = self.known_seats(phone).await;
        let changed = known.changed();
        if known.seats.is_empty() || !self.machine.answering().await {
            return MySongs {
                changed,
                ..MySongs::default()
            };
        }
        let requests = self
            .machine
            .requests()
            .await
            .map(|list| list.requests)
            .unwrap_or_default();
        // A song that started stays in the list while it plays and leaves it when it ends, so a
        // long night does not fill the list with songs already sung.
        let playing = match self.player().await.state.now_playing.map(|now| now.origin) {
            Some(OriginDto::Catalog { entry_id, .. }) => Some(entry_id),
            _ => None,
        };
        let seats = known.seats.seats();
        MySongs {
            songs: requests
                .iter()
                .filter(|request| known.seats.get(request.singer).is_some())
                .filter(|request| {
                    request.state != RequestStateDto::Played
                        || (playing.is_some() && request.entry_id == playing)
                })
                .map(|request| MySong {
                    id: request.id,
                    title: request.title.clone(),
                    singer: label_of(&known.singers, request.singer, phone.locale),
                    state: match request.state {
                        RequestStateDto::Played => say(phone.locale, "request-playing"),
                        _ => request_state(request, phone.locale),
                    },
                    open: matches!(
                        request.state,
                        RequestStateDto::Waiting | RequestStateDto::Queued
                    ),
                })
                .collect(),
            several: seats.len() > 1,
            singers: seats.iter().map(|seat| seat.id).collect(),
            changed,
        }
    }

    /// A singer takes a song back, waiting or queued.
    ///
    /// The singer's own token is the permission. The list comes back either way, from the machine,
    /// for [`Self::change_queue`]'s reason.
    pub async fn withdraw(&self, phone: &Phone, request: u64) -> WithdrawAnswer {
        let result = match self.permit(phone, Access::Request).await {
            Ok(()) => self.withdraw_own(phone, request).await,
            refused => refused,
        };
        WithdrawAnswer {
            mine: self.my_songs(phone).await,
            said: result.err().map(|error| message_for(&error, phone.locale)),
        }
    }

    async fn withdraw_own(&self, phone: &Phone, request: u64) -> Result<(), RemoteError> {
        // The request says whose it is, and the phone holds that singer's token or it does not.
        let list = self.machine.requests().await.ok();
        let token = list
            .iter()
            .flat_map(|list| &list.requests)
            .find(|held| held.id == request)
            .and_then(|held| phone.seats.get(held.singer))
            .map(|seat| seat.token.as_str())
            .ok_or(RemoteError::NotFound)?;
        self.machine.withdraw(request, token).await.map(|_| ())
    }

    /// The songs that wait for their singer's turn. Every phone reads these, as every phone reads
    /// the queue.
    pub async fn waiting_songs(&self, locale: Locale) -> Vec<WaitingSong> {
        let (singers, list) = self.evening().await;
        let requests = list.map(|list| list.requests).unwrap_or_default();
        waiting(&requests, &singers, locale)
    }

    /// The singers and the requests of the evening, or neither from a machine that is away.
    pub(crate) async fn evening(&self) -> (Vec<SingerDto>, Option<RequestsDto>) {
        if !self.machine.answering().await {
            return (Vec::new(), None);
        }
        let singers = self.machine.singers().await;
        (
            singers.map(|known| known.singers).unwrap_or_default(),
            self.machine.requests().await.ok(),
        )
    }

    /// The name in the "singing as" box.
    ///
    /// **A phone that holds a singer names that singer.** The seat keeps its place, its waiting
    /// songs and its token, and the name must be free. A phone that holds none registers one under
    /// the name, so a name somebody else holds is refused here and not at the first song.
    ///
    /// An empty box clears the name this phone typed. A singer who has a name keeps it, because a
    /// seat cannot give its name back.
    pub async fn name_singer(&self, phone: &Phone, typed: &str) -> NamingAnswer {
        let locale = phone.locale;
        let Some(name) = tidy_singer(typed) else {
            if !phone.seats.is_empty() {
                return NamingAnswer::unchanged(Said::info(say(locale, "singer-keeps-name")));
            }
            return NamingAnswer {
                naming: Naming::Forget,
                said: Said::info(say(locale, "singer-cleared")),
            };
        };
        if let Err(refused) = self.permit(phone, Access::Request).await {
            // A phone that may ask for nothing still keeps the name it typed, for the day it may.
            return NamingAnswer {
                naming: Naming::Remember { name },
                said: message_for(&refused, locale),
            };
        }
        let device = phone.device.clone().unwrap_or_else(new_device_id);
        let mut seats = phone.seats.clone();
        let named = match seats.current().cloned() {
            Some(seat) => {
                let renamed = self
                    .machine
                    .rename_singer(seat.id, &seat.token, &name)
                    .await
                    .map(|_| ());
                match renamed {
                    Err(RemoteError::NotFound | RemoteError::Unauthorized)
                        if !self.seat_is_held(&seats, seat.id).await =>
                    {
                        seats.drop_seat(seat.id);
                        self.register(&device, Some(&name), &mut seats)
                            .await
                            .map(|_| ())
                    }
                    answer => answer,
                }
            }
            None => self
                .register(&device, Some(&name), &mut seats)
                .await
                .map(|_| ()),
        };
        named_or_not(named, name, Kept { device, seats }, locale)
    }

    /// Another singer on this phone, who gives a name.
    pub async fn add_singer(&self, phone: &Phone, typed: &str) -> NamingAnswer {
        let locale = phone.locale;
        let Some(name) = tidy_singer(typed) else {
            return NamingAnswer::unchanged(Said::warn(say(locale, "singer-add-needs-name")));
        };
        if let Err(refused) = self.permit(phone, Access::Request).await {
            return NamingAnswer::unchanged(message_for(&refused, locale));
        }
        let device = phone.device.clone().unwrap_or_else(new_device_id);
        let mut seats = self.known_seats(phone).await.seats;
        let added = self
            .register(&device, Some(&name), &mut seats)
            .await
            .map(|_| ());
        named_or_not(added, name, Kept { device, seats }, locale)
    }

    /// Registers a singer for this phone, and holds the seat the machine issued.
    pub(crate) async fn register(
        &self,
        device: &str,
        name: Option<&str>,
        seats: &mut PhoneSeats,
    ) -> Result<PhoneSeat, RemoteError> {
        let issued = self.machine.register_singer(device, name).await?;
        seats.hold(&issued.evening, issued.singer.id, &issued.token);
        Ok(PhoneSeat {
            id: issued.singer.id,
            token: issued.token,
        })
    }

    /// Whether the machine still holds a seat this phone kept.
    ///
    /// Asked only after the machine refused the seat, so an ordinary request costs one call. A seat
    /// of an earlier evening and a seat somebody removed both read as gone. A machine that will not
    /// answer reads as *still held*, so a phone never throws a seat away over a dropped connection.
    pub(crate) async fn seat_is_held(&self, seats: &PhoneSeats, id: u64) -> bool {
        match self.machine.singers().await {
            Ok(known) => {
                known.evening == seats.evening && known.singers.iter().any(|singer| singer.id == id)
            }
            Err(_) => true,
        }
    }

    /// Asks for a song for the singer this phone has singing, and registers one first where it has
    /// none.
    ///
    /// **A phone registers a singer on its first request**, with the name in the "singing as" box
    /// or with none. No join step comes before the catalog.
    ///
    /// **A seat the machine refuses is checked before it is dropped.** A 404 is also what a missing
    /// song answers, and dropping a good seat for one would hand its name to the next registration.
    pub(crate) async fn ask_for(
        &self,
        phone: &Phone,
        device: &str,
        seats: &mut PhoneSeats,
        number: SongCode,
    ) -> Result<RequestDto, RemoteError> {
        if let Some(seat) = seats.current().cloned() {
            match self.machine.request(seat.id, &seat.token, number).await {
                Err(RemoteError::NotFound) if self.seat_is_held(seats, seat.id).await => {
                    return Err(RemoteError::NotFound);
                }
                // The seat is gone, or its token ended when the name went to another phone.
                Err(RemoteError::NotFound | RemoteError::Unauthorized) => seats.drop_seat(seat.id),
                answer => return answer,
            }
        }
        let seat = self
            .register(device, phone.singer.as_deref(), seats)
            .await?;
        self.machine.request(seat.id, &seat.token, number).await
    }
}

/// The answer once the machine has taken a name or refused it.
fn named_or_not(
    result: Result<(), RemoteError>,
    name: String,
    kept: Kept,
    locale: Locale,
) -> NamingAnswer {
    match result {
        Ok(()) => NamingAnswer {
            said: Said::good(
                words::messages(locale).msg_with("singer-set", &[("name", name.as_str().into())]),
            ),
            naming: Naming::Named { name, kept },
        },
        Err(error) => NamingAnswer::unchanged(message_for(&error, locale)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::queue::SongAction;
    use crate::said::Tone;
    use crate::testing::{EVENING, FakeMachine, Stage, song};

    fn stage() -> Stage {
        Stage::with(FakeMachine::default().playing(&song(1009, "Corcovado", None)))
    }

    /// Names a singer and gives the phone what it keeps.
    async fn sit(stage: &Stage, phone: Phone, name: &str) -> Phone {
        let answer = match phone.seats.is_empty() {
            true => stage.flows.name_singer(&phone, name).await,
            false => stage.flows.add_singer(&phone, name).await,
        };
        match answer.naming {
            Naming::Named { name, kept } => Phone {
                singer: Some(name),
                device: Some(kept.device),
                seats: kept.seats,
                ..phone
            },
            other => panic!("{other:?}: {:?}", answer.said),
        }
    }

    async fn ask(stage: &Stage, phone: &Phone, number: u32) {
        let number = SongCode::new(number);
        stage
            .flows
            .add_song(phone, number, SongAction::Ask, false)
            .await;
    }

    #[tokio::test]
    async fn a_name_registers_the_first_singer_and_renames_after_that() {
        let stage = stage();
        let phone = sit(&stage, Phone::default(), "  Ana  ").await;
        assert_eq!(stage.machine.singer_names(), ["Ana"]);

        let answer = stage.flows.name_singer(&phone, "Beatriz").await;
        assert_eq!(answer.said.tone, Tone::Good);
        assert_eq!(stage.machine.singer_names(), ["Beatriz"]);
        assert_eq!(
            stage.flows.phone_singers(&phone).await.singing_as,
            "Beatriz"
        );
    }

    #[tokio::test]
    async fn an_empty_name_is_forgotten_and_a_singer_keeps_theirs() {
        let stage = stage();
        let answer = stage.flows.name_singer(&Phone::default(), " ").await;
        assert_eq!(answer.naming, Naming::Forget);

        let phone = sit(&stage, Phone::default(), "Ana").await;
        let answer = stage.flows.name_singer(&phone, "").await;
        assert_eq!(answer.naming, Naming::Unchanged);
        let answer = stage.flows.add_singer(&phone, "").await;
        assert_eq!(answer.said.tone, Tone::Warn);
        assert_eq!(stage.machine.singer_names(), ["Ana"]);
    }

    #[tokio::test]
    async fn a_name_somebody_holds_is_refused_and_changes_nothing() {
        let stage = stage();
        sit(&stage, Phone::default(), "Ana").await;
        let answer = stage.flows.name_singer(&Phone::default(), "Ana").await;
        assert_eq!(answer.naming, Naming::Unchanged);
        assert_eq!(answer.said.tone, Tone::Warn);
    }

    #[tokio::test]
    async fn a_phone_that_may_only_look_keeps_the_name_it_typed() {
        let stage = Stage::with(FakeMachine::default().room(Access::View));
        let answer = stage.flows.name_singer(&Phone::default(), "Ana").await;
        let name = "Ana".to_owned();
        assert_eq!(answer.naming, Naming::Remember { name });
        let answer = stage.flows.add_singer(&Phone::default(), "Ana").await;
        assert_eq!(answer.naming, Naming::Unchanged);
        assert!(stage.machine.commands().is_empty());
    }

    #[tokio::test]
    async fn a_seat_of_an_earlier_evening_is_replaced_by_a_rename() {
        let stage = stage();
        let mut seats = PhoneSeats::default();
        seats.hold("0ld", 41, "t0ken");
        let phone = Phone {
            seats,
            ..Phone::default()
        };
        let singers = stage.flows.phone_singers(&phone).await;
        assert!(singers.singers.is_empty());
        assert!(singers.changed.is_some_and(|seats| seats.is_empty()));

        let Naming::Named { kept, .. } = stage.flows.name_singer(&phone, "Ana").await.naming else {
            panic!("not named");
        };
        assert_eq!(kept.seats.evening, EVENING);
        assert_eq!(kept.seats.seats().len(), 1);
    }

    #[tokio::test]
    async fn two_singers_on_one_phone_each_ask_and_the_list_says_who() {
        let stage = stage();
        let mut phone = sit(&stage, Phone::default(), "Ana").await;
        ask(&stage, &phone, 1001).await;
        phone = sit(&stage, phone, "Bruno").await;
        ask(&stage, &phone, 1002).await;
        ask(&stage, &phone, 1003).await;

        let singers = stage.flows.phone_singers(&phone).await;
        let current: Vec<_> = singers.singers.iter().filter(|s| s.current).collect();
        assert_eq!(singers.singers.len(), 2);
        assert_eq!(current[0].label, "Bruno", "the newest one is singing");

        let mine = stage.flows.my_songs(&phone).await;
        assert!(mine.several);
        let who: Vec<_> = mine.songs.iter().map(|song| song.singer.as_str()).collect();
        assert_eq!(who, ["Ana", "Bruno", "Bruno"]);
        assert_eq!(mine.songs[0].state, "In the queue, place 1");
        assert_eq!(mine.songs[2].state, "Waiting for your turn");
        assert!(mine.songs.iter().all(|song| song.open));

        let waiting = stage.flows.waiting_songs(Locale::English).await;
        assert_eq!(waiting.len(), 1);
        assert_eq!(waiting[0].singer, "Bruno");
    }

    #[tokio::test]
    async fn a_song_is_taken_back_by_the_phone_that_asked_and_by_no_other() {
        let stage = stage();
        let phone = sit(&stage, Phone::default(), "Ana").await;
        ask(&stage, &phone, 1001).await;
        let request = stage.flows.my_songs(&phone).await.songs[0].id;

        let other = sit(&stage, Phone::default(), "Bruno").await;
        let answer = stage.flows.withdraw(&other, request).await;
        assert!(answer.said.is_some());
        assert_eq!(stage.machine.queued().len(), 1);

        let answer = stage.flows.withdraw(&phone, request).await;
        assert_eq!(answer.said, None);
        assert!(stage.machine.queued().is_empty());
        assert_eq!(answer.mine.songs[0].state, "Canceled");
        assert!(!answer.mine.songs[0].open);
    }

    #[tokio::test]
    async fn a_phone_with_no_singer_asks_the_machine_nothing() {
        let stage = stage();
        let singers = stage.flows.phone_singers(&Phone::default()).await;
        assert!(singers.singers.is_empty());
        assert_eq!(
            stage.flows.my_songs(&Phone::default()).await,
            MySongs::default()
        );
        assert_eq!(stage.machine.asked(), 0);
    }

    #[tokio::test]
    async fn a_machine_that_is_away_costs_a_phone_no_singer() {
        let mut seats = PhoneSeats::default();
        seats.hold(EVENING, 1, "t0ken");
        let phone = Phone {
            singer: Some("Ana".to_owned()),
            seats,
            ..Phone::default()
        };
        let singers = Stage::with(FakeMachine::away())
            .flows
            .phone_singers(&phone)
            .await;
        assert_eq!(singers.changed, None);
        assert_eq!(singers.singing_as, "Ana");
    }

    #[test]
    fn a_singer_keeps_one_color() {
        assert_eq!(color_of(3), color_of(11));
        assert!(u64::from(color_of(u64::MAX)) < SINGER_COLORS);
    }
}
