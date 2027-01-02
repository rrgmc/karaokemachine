//! What a phone may do, and which steps a level reaches.

use km_api::Access;
use km_api::dto::AccessDto;

use crate::Flows;
use crate::machine::{Connection, RemoteError, codes};
use crate::phone::Phone;
use crate::player::Control;
use crate::queue::{QueueMove, SongAction};

/// The level a host's steps need: the singers, the requests and the new evening.
pub const HOST: Access = Access::Host;

/// Which parts of the remote a level reaches.
///
/// The web pages hide a control through a class on the page, `needs-control` and its siblings. An
/// interface without a stylesheet reads this instead. Hiding is only what the phone is *offered*:
/// each step checks the level again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offers {
    /// Ask for a song for this phone's singer, take one back, and name a singer.
    pub ask_for_songs: bool,
    /// Add a song with no singer.
    pub add_without_a_singer: bool,
    /// The key, the tempo, the volume and the guide melody.
    pub adjust_the_song: bool,
    /// Play a song next, or now.
    pub interrupt: bool,
    /// Move or remove an entry of the queue, which may be somebody else's.
    pub change_the_queue: bool,
    /// Play, pause, skip, restart, stop, and the demo song.
    pub transport: bool,
    /// The singers and the requests of the evening.
    pub run_the_night: bool,
}

impl Offers {
    /// What a phone at this level is offered.
    #[must_use]
    pub fn at(access: Access) -> Self {
        Self {
            ask_for_songs: access >= SongAction::Ask.needs(),
            add_without_a_singer: access >= SongAction::Plain.needs(),
            adjust_the_song: access >= Control::KeyUp.needs(),
            interrupt: access >= SongAction::Next.needs(),
            change_the_queue: access >= QueueMove::NEEDS,
            transport: access >= Control::Play.needs(),
            run_the_night: access >= HOST,
        }
    }
}

/// The message id that names a level, for the line beside the code box.
#[must_use]
pub fn access_key(access: Access) -> &'static str {
    match access {
        Access::View => "access-view",
        Access::Request => "access-request",
        Access::Queue => "access-queue",
        Access::Control => "access-control",
        Access::Host => "access-host",
        Access::Admin => "access-admin",
    }
}

/// The message key for a level that stands alone on the screen.
///
/// The sentences of [`access_key`] go up like a ladder, and the two above *change key and tempo* begin
/// with *all of the above*. These two name what they mean.
#[must_use]
pub fn sentence_key(access: Access) -> &'static str {
    match access {
        Access::Control => "access-control-alone",
        Access::Host => "access-host-alone",
        level => access_key(level),
    }
}

/// What stands around every screen: the queue's length, this phone's level and the connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    /// How many songs wait in the queue.
    pub queue_len: usize,
    /// What this phone may do, and what the room may do.
    pub access: AccessDto,
    /// The machine, as this device holds it.
    pub connection: Connection,
}

impl Flows {
    /// What this phone may do.
    ///
    /// A machine that cannot say is read as the lowest level. Every write would fail against it
    /// anyway, and hiding a button is better than offering it and then refusing.
    pub async fn access(&self, phone: &Phone) -> AccessDto {
        self.machine
            .access(phone.token.as_deref())
            .await
            .unwrap_or_else(|_| no_access())
    }

    /// Refuses unless this phone's level reaches `needed`.
    ///
    /// **The check that makes the level real.** The machine's own remote calls the machine
    /// in-process, so the API's check never runs for it. A machine that is away says so, because
    /// asking for a code would send the person to look for one.
    pub async fn permit(&self, phone: &Phone, needed: Access) -> Result<(), RemoteError> {
        match self.machine.access(phone.token.as_deref()).await {
            Ok(access) if access.access >= needed => Ok(()),
            Err(away @ RemoteError::Offline(_)) => Err(away),
            _ if needed == Access::View => Ok(()),
            _ => Err(RemoteError::Unauthorized),
        }
    }

    /// [`Self::permit`] for a screen rather than a command: a machine that is away is not asked.
    pub async fn permit_to_draw(&self, phone: &Phone, needed: Access) -> Result<(), RemoteError> {
        if self.machine.answering().await {
            self.permit(phone, needed).await
        } else {
            Err(RemoteError::Offline(codes::NOT_ANSWERING))
        }
    }

    /// What stands around every screen.
    pub async fn standing(&self, phone: &Phone) -> Standing {
        let (queue_len, access) = if self.machine.answering().await {
            let queue = self.machine.queue().await;
            (
                queue.map(|queue| queue.len).unwrap_or(0),
                self.access(phone).await,
            )
        } else {
            (0, no_access())
        };
        Standing {
            queue_len,
            access,
            // Read after the questions, which may have waited for the machine to connect.
            connection: self.machine.connection(),
        }
    }
}

/// The lowest level, for a machine that has not said.
fn no_access() -> AccessDto {
    AccessDto {
        access: Access::View,
        room: Access::View,
        queue_code: false,
        control_code: false,
        host_code: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeMachine, Stage};

    #[test]
    fn each_level_reaches_what_the_one_below_does_and_more() {
        let offered = |access| {
            let offers = Offers::at(access);
            [
                offers.ask_for_songs,
                offers.add_without_a_singer,
                offers.adjust_the_song,
                offers.interrupt,
                offers.change_the_queue,
                offers.transport,
                offers.run_the_night,
            ]
        };
        assert_eq!(offered(Access::View), [false; 7]);
        assert_eq!(
            offered(Access::Request),
            [true, false, false, false, false, false, false]
        );
        assert_eq!(
            offered(Access::Queue),
            [true, true, true, false, false, false, false]
        );
        assert_eq!(
            offered(Access::Control),
            [true, true, true, true, true, true, false]
        );
        assert_eq!(offered(Access::Host), [true; 7]);
        assert_eq!(offered(Access::Admin), [true; 7]);
    }

    #[tokio::test]
    async fn a_machine_that_is_away_is_the_lowest_level_and_is_asked_nothing() {
        let stage = Stage::with(FakeMachine::away());
        let standing = stage.flows.standing(&Phone::default()).await;
        assert_eq!(standing.access.access, Access::View);
        assert_eq!(standing.queue_len, 0);
        assert!(!standing.connection.online);
        assert_eq!(
            stage
                .flows
                .permit_to_draw(&Phone::default(), Access::View)
                .await,
            Err(RemoteError::Offline(codes::NOT_ANSWERING))
        );
        assert_eq!(stage.machine.asked(), 0, "nothing was asked of it");
    }

    #[tokio::test]
    async fn a_step_on_a_machine_that_is_away_is_not_asked_for_a_code() {
        let away = RemoteError::Offline(codes::NOT_ANSWERING);
        let stage = Stage::with(FakeMachine::default().refusing("access", away.clone()));
        assert_eq!(
            stage.flows.permit(&Phone::default(), Access::Request).await,
            Err(away)
        );
    }

    #[tokio::test]
    async fn a_phone_below_the_level_is_refused() {
        let stage = Stage::with(FakeMachine::default().room(Access::Request));
        let phone = Phone::default();
        assert_eq!(stage.flows.permit(&phone, Access::Request).await, Ok(()));
        assert_eq!(
            stage.flows.permit(&phone, Access::Queue).await,
            Err(RemoteError::Unauthorized)
        );
    }
}
