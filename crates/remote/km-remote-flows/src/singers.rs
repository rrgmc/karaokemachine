//! The singers on this phone.

use km_api::dto::RequestDto;
use km_songcode::SongCode;

use crate::Flows;
use crate::machine::RemoteError;
use crate::phone::{Phone, PhoneSeat, PhoneSeats};

impl Flows {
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
