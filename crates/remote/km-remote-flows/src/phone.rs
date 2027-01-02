//! What one phone holds: the singers on it, its token, and what its owner chose.
//!
//! Each interface keeps these in its own way. The web pages keep a cookie each, and a native app
//! keeps them in its own storage. A step takes a [`Phone`] and hands back what changed.

use sm_locale::Locale;

/// The most singers one phone holds. A tablet passed round a room has a handful, and the cookie
/// that carries them has four kilobytes.
pub const MAX_PHONE_SEATS: usize = 16;
/// The most package ids one phone leaves out of its song list. 128 ids of seventeen characters is
/// about 2.2 KB, well inside the 4 KB a browser keeps for one cookie.
pub const MAX_HIDDEN: usize = 128;

/// The longest name that will be stored, in characters.
///
/// Not a validation rule so much as a refusal to put an essay in a header. It is truncated rather
/// than rejected: somebody who pasted something silly gets a short name, not an error page.
const MAX_SINGER: usize = 40;

/// What a step needs to know about the phone that asks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Phone {
    /// The language its owner reads.
    pub locale: Locale,
    /// The access token it holds, once somebody has typed a code.
    pub token: Option<String>,
    /// The package ids it leaves out of its song list. See [`hidden_packages`].
    pub hidden_packages: Vec<String>,
    /// The name typed in the "singing as" box, which its first request registers a singer under.
    pub singer: Option<String>,
    /// The id it made for itself, once it has registered a singer. See [`new_device_id`].
    pub device: Option<String>,
    /// The singers it holds.
    pub seats: PhoneSeats,
}

/// What a step leaves for the phone to keep: its id, and the singers it now holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    /// The phone's id.
    pub device: String,
    /// The singers.
    pub seats: PhoneSeats,
}

/// One singer this phone holds: the seat the machine issued, and the token that proves it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoneSeat {
    /// The seat's id on the machine.
    pub id: u64,
    /// The token the machine issued for it.
    pub token: String,
}

/// The singers this phone holds.
///
/// **The evening rides with the seats.** A seat ends when the machine stops, and ids start again
/// from zero. An id kept from an earlier evening would name somebody else's seat, so a phone keeps
/// the machine's word for the evening and drops its seats when that word differs.
///
/// As text it is `<evening>.<current>.<id>-<token>.<id>-<token>`. Every part is a number or a run
/// of hexadecimal, so none of it needs escaping.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PhoneSeats {
    /// The machine's word for the evening these seats belong to.
    pub evening: String,
    /// Which of the seats is singing now, as a seat id.
    current: Option<u64>,
    /// Every seat, in the order this phone registered them.
    seats: Vec<PhoneSeat>,
}

impl PhoneSeats {
    /// Reads what [`Self::to_text`] wrote. **Anything malformed is dropped rather than refused**,
    /// because the web remote keeps this in a cookie and anybody can edit one. A phone with no seats
    /// registers one when it next asks for a song.
    pub fn parse(value: &str) -> Self {
        let mut parts = value.split('.');
        let evening = parts.next().unwrap_or("").to_owned();
        if !is_word(&evening) {
            return Self::default();
        }
        let current = parts.next().and_then(|id| id.parse::<u64>().ok());
        let mut seats: Vec<PhoneSeat> = Vec::new();
        for part in parts {
            let Some((id, token)) = part.split_once('-') else {
                continue;
            };
            let Ok(id) = id.parse::<u64>() else {
                continue;
            };
            if is_word(token)
                && seats.len() < MAX_PHONE_SEATS
                && seats.iter().all(|seat| seat.id != id)
            {
                seats.push(PhoneSeat {
                    id,
                    token: token.to_owned(),
                });
            }
        }
        Self {
            evening,
            current: current.filter(|id| seats.iter().any(|seat| seat.id == *id)),
            seats,
        }
    }

    /// These seats as one line of text, which [`Self::parse`] reads back, or `None` when there are
    /// none to keep.
    pub fn to_text(&self) -> Option<String> {
        if self.seats.is_empty() || !is_word(&self.evening) {
            return None;
        }
        let mut value = format!(
            "{}.{}",
            self.evening,
            self.current
                .map_or_else(|| "-".to_owned(), |id| id.to_string())
        );
        for seat in &self.seats {
            value.push_str(&format!(".{}-{}", seat.id, seat.token));
        }
        Some(value)
    }

    /// Every seat, in the order this phone registered them.
    pub fn seats(&self) -> &[PhoneSeat] {
        &self.seats
    }

    /// Whether this phone holds no singer.
    pub fn is_empty(&self) -> bool {
        self.seats.is_empty()
    }

    /// The singer who is singing now: the chosen one, or the first where none is chosen.
    pub fn current(&self) -> Option<&PhoneSeat> {
        self.current
            .and_then(|id| self.get(id))
            .or_else(|| self.seats.first())
    }

    /// One seat by id, when this phone holds it.
    pub fn get(&self, id: u64) -> Option<&PhoneSeat> {
        self.seats.iter().find(|seat| seat.id == id)
    }

    /// Makes one of this phone's seats the singer. Answers whether the phone holds it.
    pub fn choose(&mut self, id: u64) -> bool {
        let held = self.get(id).is_some();
        if held {
            self.current = Some(id);
        }
        held
    }

    /// Takes a seat the machine just issued, and makes it the singer.
    ///
    /// A seat of another evening empties the list first. A seat this phone already holds takes the
    /// new token, which is what a name that came back brings.
    pub fn hold(&mut self, evening: &str, id: u64, token: &str) {
        if self.evening != evening {
            self.seats.clear();
            evening.clone_into(&mut self.evening);
        }
        if let Some(seat) = self.seats.iter_mut().find(|seat| seat.id == id) {
            token.clone_into(&mut seat.token);
        } else if self.seats.len() < MAX_PHONE_SEATS {
            self.seats.push(PhoneSeat {
                id,
                token: token.to_owned(),
            });
        } else {
            return;
        }
        self.current = Some(id);
    }

    /// Drops one seat, which the machine no longer holds.
    pub fn drop_seat(&mut self, id: u64) {
        self.seats.retain(|seat| seat.id != id);
        if self.current == Some(id) {
            self.current = None;
        }
    }

    /// Keeps the seats the machine still holds, given its word for the evening and its singers.
    ///
    /// A different evening drops every seat. Within one evening, a seat whose id the machine does
    /// not list is dropped. Answers whether anything changed, so a caller knows to store the seats.
    pub fn keep_known(&mut self, evening: &str, known: impl Fn(u64) -> bool) -> bool {
        let before = self.seats.len();
        if self.evening == evening {
            self.seats.retain(|seat| known(seat.id));
        } else {
            self.seats.clear();
        }
        if self.current.is_some_and(|id| self.get(id).is_none()) {
            self.current = None;
        }
        self.seats.len() != before
    }
}

/// Whether a value is a short run of letters and digits, which is every id and token kept here.
pub fn is_word(value: &str) -> bool {
    !value.is_empty() && value.len() <= 64 && value.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// A new id for this phone: sixteen random bytes, in hexadecimal.
///
/// # Panics
///
/// If the operating system will not produce entropy, which is no state a remote can serve from.
pub fn new_device_id() -> String {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).expect("the OS must be able to produce entropy for a device id");
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The package ids worth keeping from a list somebody sent: generated ids only, each once, and no
/// more than [`MAX_HIDDEN`].
///
/// **Anything else is dropped rather than refused**, because the web remote keeps this list in a
/// cookie and anybody can edit one. A machine refuses a package
/// whose id is not of the generated shape, so no other value can name a package.
pub fn hidden_packages<'a>(ids: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for id in ids.into_iter().map(str::trim) {
        if kept.len() == MAX_HIDDEN {
            break;
        }
        if km_kmpkg::PackageMeta::is_generated_id(id) && !kept.iter().any(|known| known == id) {
            kept.push(id.to_owned());
        }
    }
    kept
}

/// Trims a typed name to something worth storing.
pub fn tidy_singer(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(trimmed.chars().take(MAX_SINGER).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hidden_list_drops_what_cannot_name_a_package() {
        let messy = hidden_packages([
            "1f4a9c8e2b7d0356",
            "vol1",
            "1F4A9C8E2B7D0356",
            "1f4a9c8e2b7d0356",
            "",
        ]);
        assert_eq!(messy, ["1f4a9c8e2b7d0356"]);

        let many: Vec<String> = (0..MAX_HIDDEN + 10).map(|n| format!("{n:016x}")).collect();
        assert_eq!(
            hidden_packages(many.iter().map(String::as_str)).len(),
            MAX_HIDDEN
        );
    }

    #[test]
    fn a_phones_seats_round_trip_through_their_text() {
        let mut seats = PhoneSeats::default();
        seats.hold("ab12", 7, "t0ken7");
        seats.hold("ab12", 9, "t0ken9");
        assert_eq!(
            seats.current().map(|seat| seat.id),
            Some(9),
            "the newest sings"
        );
        assert!(seats.choose(7));
        assert!(!seats.choose(8), "a seat this phone does not hold");

        let text = seats.to_text().expect("two seats to keep");
        assert_eq!(text, "ab12.7.7-t0ken7.9-t0ken9");
        assert_eq!(PhoneSeats::parse(&text), seats);
    }

    #[test]
    fn a_seat_of_another_evening_empties_the_list() {
        let mut seats = PhoneSeats::default();
        seats.hold("ab12", 7, "old");
        seats.hold("cd34", 0, "new");
        assert_eq!(seats.seats().len(), 1);
        assert_eq!(seats.current().map(|seat| seat.token.as_str()), Some("new"));

        // And a list read against a machine that has restarted keeps nothing.
        let mut kept = PhoneSeats::parse("ab12.7.7-old");
        assert!(kept.keep_known("cd34", |_| true));
        assert!(kept.is_empty());
        assert_eq!(kept.to_text(), None, "an empty list is nothing to keep");
    }

    #[test]
    fn a_seat_the_machine_no_longer_lists_is_dropped() {
        let mut seats = PhoneSeats::parse("ab12.7.7-a.9-b");
        assert!(seats.keep_known("ab12", |id| id == 9));
        assert_eq!(seats.current().map(|seat| seat.id), Some(9));
        assert!(
            !seats.keep_known("ab12", |id| id == 9),
            "nothing left to drop"
        );
    }

    #[test]
    fn a_text_somebody_edited_is_read_as_far_as_it_makes_sense() {
        assert!(PhoneSeats::parse("").is_empty());
        assert!(PhoneSeats::parse("not seats").is_empty());
        let seats = PhoneSeats::parse("ab12.99.7-a.x-b.7-c.8.9-");
        assert_eq!(seats.seats().len(), 1, "one well-formed seat, once");
        assert_eq!(seats.current().map(|seat| seat.id), Some(7));
        assert_eq!(new_device_id().len(), 32);
    }

    #[test]
    fn a_long_name_is_shortened_rather_than_refused() {
        let long = "a".repeat(200);
        assert_eq!(tidy_singer(&long).expect("a name").chars().count(), 40);
        assert_eq!(tidy_singer("   "), None);
        assert_eq!(tidy_singer("  Ana  ").as_deref(), Some("Ana"));
    }
}
