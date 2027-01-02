//! An evening for the published pictures of the remote: invented songs, singers and a queue.
//!
//! **Every title, artist and name here is invented.** A picture in a store or in the manual shows no
//! real song, and a list of "Song 1001 / Even Artist" would show a test. The tests keep that plain
//! catalog, because they look for its titles.

use km_catalog::{CatalogSong, InstalledPackage, SongKind};
use km_queue::queue::QueueRequest;
use km_queue::seats::SeatName;
use km_songcode::SongCode;

use super::TestMachine;

/// The name that the machine of this evening goes by.
pub const NAME: &str = "Living Room";

/// The lowest song number.
const FIRST: u32 = 1001;

/// How far apart the numbers of two neighbors in [`TITLES`] are. It shares no factor with the number
/// of titles, so each song gets a number of its own.
const STRIDE: u32 = 37;

/// Who waits, and for which song. The first one sings already.
const QUEUE: [(&str, &str); 7] = [
    ("Marcus", "Porch Light Serenade"),
    ("June", "Borrowed Umbrella"),
    ("Priya", "Kite Season"),
    ("Owen", "Two Tickets to Halloway"),
    ("Sofia", "Cardboard Crown"),
    ("Dev", "Neon Orchard"),
    ("Hannah", "Last Ferry Out of Denby"),
];

/// How far into the first song the evening is.
const ELAPSED_PERCENT: u32 = 42;

/// In the order of the alphabet, as a list shows them.
const TITLES: [&str; 96] = [
    "A Lantern for Tuesday",
    "After the Carnival Left",
    "All My Maps Are Wrong",
    "Almost Like Marigolds",
    "Apple Crate Radio",
    "Attic Full of Summers",
    "Back Porch Astronomers",
    "Barefoot in Calloway",
    "Blue Enamel Coffee Pot",
    "Borrowed Umbrella",
    "Bread and Thunder",
    "Brighter by the Mile",
    "Cardboard Crown",
    "Cartwheels at Midnight",
    "Cinnamon Weather",
    "Clockmaker's Daughter's Song",
    "Copper Wire Heart",
    "Count the Porch Steps",
    "Dance Like the Rent Is Paid",
    "Dear Night Librarian",
    "Delmar Street Parade",
    "Don't Wake the Lighthouse",
    "Driftwood Telephone",
    "Dust on the Jukebox Glass",
    "Early Train to Ashby",
    "Eleven Paper Boats",
    "Every Window Facing East",
    "Feathers in the Glovebox",
    "Ferris Wheel Confession",
    "Firefly Arithmetic",
    "Found Your Scarf in October",
    "Garden Party for Ghosts",
    "Ginger Ale and Gasoline",
    "Glass Harmonica Sky",
    "Goodbye, Gravel Road",
    "Half a Mile of Moonlight",
    "Half Past Summer",
    "Hand-Me-Down Halo",
    "Harvest Moon Motel",
    "Honey, the Kettle's Singing",
    "House on Juniper Hill",
    "If the River Had a Phone",
    "Ink Stains and Tangerines",
    "January Swimmers",
    "Jigsaw Valentine",
    "Just South of Sunday",
    "Keys in the Flowerpot",
    "Kite Season",
    "Last Ferry Out of Denby",
    "Leave the Hallway Light On",
    "Lemonade Stand Blues",
    "Letters to a Satellite",
    "Little Tin Parade",
    "Long Way Round to Maybe",
    "Magnet on the Fridge Door",
    "Matchbox Constellations",
    "Mercy on a Monday",
    "Mockingbird Motorway",
    "My Brother's Blue Canoe",
    "Neon Orchard",
    "Never Trust a Weathervane",
    "Nickel for the Ferryman's Hat",
    "No Snow in Savoy",
    "Old Coat, New Pockets",
    "One Good Umbrella Storm",
    "Orchard Gate",
    "Overdue at the Library of You",
    "Paper Lantern Avenue",
    "Parking Lot Ballroom",
    "Penny Whistle Winter",
    "Porch Light Serenade",
    "Postcard from Marlowe",
    "Quarter to Forever",
    "Quiet Side of the Parade",
    "Raincoat Romance",
    "Record Shop on Fifth and Pine",
    "Rooftop Cartographers",
    "Saltwater Typewriter",
    "Saturday's Second Coat",
    "Seven Dollar Sunglasses",
    "Slow Elevator, Fast Goodbye",
    "Somebody Stole the Sunday",
    "Spare Key Lullaby",
    "Strawberry Static",
    "Sycamore and Third",
    "Tambourine Weather",
    "The Baker Sings at Dawn",
    "The Year We Painted Boats",
    "Thimble Full of Thunder",
    "Two Tickets to Halloway",
    "Umbrellas Over Union Pier",
    "Velvet Rope Runaway",
    "Waltz for a Broken Clock",
    "Weathervane Heart",
    "Yellow Bicycle Blues",
    "Zigzag Home",
];

/// Thirty-one, which the titles are dealt to in turn. So no artist is twice on one screen.
const ARTISTS: [&str; 31] = [
    "Copper Lake",
    "The Tin Sparrows",
    "Nell Harrow",
    "Paper Harbor",
    "Dale Hargrove",
    "The Midnight Couriers",
    "Ivy Castellane",
    "Static Orchard",
    "Marlon Pryce & the Lanterns",
    "Goldenrod Avenue",
    "June Ellery",
    "The Velvet Ferries",
    "Otis Fairbanks",
    "Kestrel Road",
    "Rosalind Quay",
    "West of Winter",
    "Zadie Holm",
    "The Eighth Street Choir",
    "Harlan Boone",
    "Little Cartography",
    "Vera Lindqvist",
    "The Quiet Riverboats",
    "Theo Marchetti",
    "Union Pier Social Club",
    "Lena Marsh",
    "The Borrowed Suits",
    "Cassidy Vale",
    "Ten Cent Telescope",
    "Amos Whitlock",
    "The Foxglove Sisters",
    "Ruby Tolliver",
];

impl TestMachine {
    /// A machine in the middle of an evening, for a picture of the remote.
    ///
    /// A song plays, and each of the others in the queue belongs to another singer.
    ///
    /// # Panics
    ///
    /// When the queue refuses a song, which a queue this short never does.
    #[must_use]
    pub fn with_evening() -> Self {
        let machine = Self::new();
        {
            let mut inner = machine.lock();
            inner.songs = songs();
            inner.packages.push(InstalledPackage {
                id: "evening".to_owned(),
                name: "Songs for a Long Evening".to_owned(),
                version: "1.0.0".to_owned(),
                path: "/packages/evening.kmpkg".to_owned(),
                song_count: TITLES.len(),
                installed_at: "2026-08-23T12:00:00Z".to_owned(),
                bank: 1,
                flags: km_kmpkg::PackageFlags::NONE,
                linked_root: None,
            });
            inner.settings.melody_enabled = true;
            inner.settings.music_volume = 0.8;
            for (singer, title) in QUEUE {
                let name = SeatName {
                    shown: singer.to_owned(),
                    key: singer.to_lowercase(),
                };
                let seat = inner
                    .evening
                    .create_singer(Some(name))
                    .expect("no two singers share a name");
                let song = inner
                    .songs
                    .iter()
                    .find(|song| song.title == title)
                    .expect("the queue names songs of this catalog");
                let request = QueueRequest {
                    number: song.number,
                    title: song.title.clone(),
                    artist: song.artist.clone(),
                    singer: Some(singer.to_owned()),
                    duration_ms: song.duration_ms,
                    seat: Some(seat.id),
                };
                inner.evening.add(request).expect("the queue has room");
            }
            inner.start_next();
            let duration = inner
                .now_playing
                .as_ref()
                .map_or(0, |song| song.duration_ms);
            inner.position_ms = duration / 100 * ELAPSED_PERCENT;
        }
        machine
    }
}

fn songs() -> Vec<CatalogSong> {
    let count = TITLES.len() as u32;
    (0..count)
        .zip(TITLES)
        .zip(ARTISTS.iter().cycle())
        .map(|((place, title), artist)| {
            let number = FIRST + place * STRIDE % count;
            CatalogSong {
                number: SongCode::new(number),
                package_id: "evening".to_owned(),
                kind: SongKind::Midi,
                title: title.to_owned(),
                artist: Some((*artist).to_owned()),
                language: Some("en".to_owned()),
                file: format!("songs/{number}.kar"),
                // From 2:34 to 4:46, with no two neighbors alike.
                duration_ms: 154_000 + place * 53 % 133 * 1_000,
                lyric_encoding: None,
                default_transpose: 0,
                lyrics_hidden: false,
                fixes: Vec::new(),
                melody_channel: Some(4),
                suitability: Some(9),
                content_hash: Some(format!("{number:032x}")),
                lyric_preview: Vec::new(),
                tags: Vec::new(),
                loudness_lufs: None,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::machine::Controller;

    #[test]
    fn each_song_has_a_title_and_a_number_of_its_own_in_the_order_of_a_list() {
        let songs = songs();
        let numbers: BTreeSet<SongCode> = songs.iter().map(|song| song.number).collect();
        assert_eq!(numbers.len(), TITLES.len());
        assert!(
            TITLES
                .windows(2)
                .all(|pair| pair[0].to_lowercase() < pair[1].to_lowercase())
        );
        assert_eq!(ARTISTS.iter().collect::<BTreeSet<_>>().len(), ARTISTS.len());
    }

    #[test]
    fn a_song_is_in_its_middle_and_six_singers_wait() {
        let machine = TestMachine::with_evening();
        let now = machine.snapshot();
        let playing = now.now_playing.expect("a song plays");
        assert_eq!(playing.singer.as_deref(), Some("Marcus"));
        assert!(now.position_ms > 60_000 && now.position_ms < playing.duration_ms);
        let singers: BTreeSet<_> = machine
            .queue()
            .into_iter()
            .filter_map(|entry| entry.singer)
            .collect();
        assert_eq!(singers.len(), QUEUE.len() - 1);
    }
}
