//! A machine's songs on a real library, served on loopback.
//!
//! **Nothing here binds anything but `127.0.0.1:0`, and nothing opens an mDNS daemon**: the library
//! is `library_copy`'s test server, and the machine's follower is never started; a test copies the
//! catalog with one round of its own.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use km_api::Catalog as _;
use km_api::machine::{ControlError, Controller as _};
use km_catalog::CatalogSong;
use km_testkit::Scratch;

use super::*;
use crate::engine::Engine;
use crate::library_copy::tests::{Served, VOL1, VOL2, follower};
use crate::machine::{Asked, Machine, SongSource};
use crate::settings::{LibrarySource, Paths, Settings};
use km_api::events::Events;

/// A package of one video song.
const VIDEOS: &str = "b2c3d4e5f6a70819";

/// Amounts small enough for the synthetic songs to cross a block, an opening and a lead.
fn small(block: u64) -> Budget {
    Budget {
        opening: 8 * 1024,
        lead: 4 * 1024,
        cache: 64 * 1024 * 1024,
        block,
        read_ahead: 1,
    }
}

/// A machine following `served`, its catalog copied, reading songs with `budget`.
fn a_machine_on(root: &Path, served: &Served, budget: Budget) -> Arc<Machine> {
    let mut settings = Settings::default();
    settings.announcement.enabled = false;
    settings.library.source = LibrarySource::Library(served.id());
    settings.library.address = Some(served.base.trim_start_matches("http://").to_owned());
    let (engine, _log) = Engine::recording();
    let machine = Arc::new(
        Machine::new(Paths::rooted_at(root), settings, engine, Events::new())
            .expect("build a machine")
            .with_library_budget(budget),
    );
    assert!(
        follower(&machine, &served.id())
            .round(&machine)
            .catalog
            .is_some(),
        "the catalog is copied"
    );
    machine
}

/// The copy's row for a title.
fn row(machine: &Arc<Machine>, title: &str) -> CatalogSong {
    machine
        .catalog()
        .export(None, 1_000)
        .expect("export")
        .into_iter()
        .find(|song| song.title == title)
        .unwrap_or_else(|| panic!("no song called {title}"))
}

fn songs(machine: &Machine) -> &LibrarySongs {
    machine.library_songs().expect("a machine on a library")
}

fn cached(machine: &Arc<Machine>, served_base: &str, title: &str) -> bool {
    songs(machine).is_wholly_cached(served_base, &row(machine, title))
}

/// Whether a refusal is the library's being away.
fn offline(result: Result<(), ControlError>) -> bool {
    matches!(
        result,
        Err(ControlError::Unavailable(Refusal { code: Some(code), .. })) if code == LIBRARY_OFFLINE
    )
}

/// The synthetic two-second test pattern `km-video` decodes in its own tests.
fn tone() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../playback/km-video/fixtures/tone.mp4")
}

/// Installs a package holding `tone.mp4` as one video song, "Tone".
fn install_video(served: &Served, scratch: &Scratch) {
    let path = scratch.join(format!("{VIDEOS}.kmpkg"));
    let mut builder = km_kmpkg::PackageBuilder::new(km_kmpkg::PackageMeta {
        id: VIDEOS.to_owned(),
        name: "Videos".to_owned(),
        version: "1.0.0".to_owned(),
        publisher: None,
        created: None,
        volume: None,
    });
    builder
        .add_video_source(
            km_kmpkg::SongEntry {
                number: 1,
                kind: km_kmpkg::SongKind::Video,
                title: "Tone".to_owned(),
                artist: Some("A Singer".to_owned()),
                language: Some("eng".to_owned()),
                file: String::new(),
                content_hash: None,
                duration_ms: 2_000,
                lyric_encoding: None,
                default_transpose: 0,
                lyrics_hidden: false,
                fixes: Vec::new(),
                melody: None,
                melody_abstained: None,
                suitability: None,
                lyric_preview: Vec::new(),
                tags: Vec::new(),
                loudness: None,
                edited: Vec::new(),
            },
            "media/0001.mp4",
            &tone(),
            None,
        )
        .expect("add the video");
    builder.write(&path).expect("write the package");
    served
        .library
        .state()
        .catalog()
        .install_copied(&path)
        .expect("install on the library");
}

#[test]
fn queueing_fetches_a_song_and_a_wholly_cached_one_queues_without_the_library() {
    let scratch = Scratch::new("library-songs-queue");
    let mut served = Served::open(&scratch.join("library"));
    served.install(&scratch, VOL1, &["Alpha", "Bravo"]);
    served.install(&scratch, VOL2, &["Charlie", "Delta"]);
    let base = served.base.clone();
    let machine = a_machine_on(&scratch.join("machine"), &served, small(256));
    assert_eq!(
        songs(&machine).cached_bytes(),
        0,
        "nothing is fetched before a queue"
    );

    let alpha = row(&machine, "Alpha").number;
    machine.prepare_song(alpha).expect("queue Alpha");
    assert!(
        cached(&machine, &base, "Alpha"),
        "queueing fetched all of it"
    );
    let vol1 = std::fs::metadata(scratch.join(format!("{VOL1}.kmpkg")))
        .expect("the package")
        .len();
    assert!(
        songs(&machine).cached_bytes() <= vol1.div_ceil(256) * 256,
        "nothing of a package nobody queued from is fetched"
    );
    let files = crate::library_copy::tests::files_of(&machine);
    assert!(
        std::fs::read_dir(&files.cache)
            .expect("the cache folder")
            .next()
            .is_some(),
        "the bytes are in library/<id>/cache/"
    );

    served.stop();

    // Wholly cached: queued and played without the library.
    machine.prepare_song(alpha).expect("a cached song queues");
    let Ok(Some((_, SongSource::Library(song)))) = machine.song_source(alpha, Asked::ByTheQueue)
    else {
        panic!("a cached song is ready for its turn");
    };
    assert_eq!(
        song.package()
            .read_song(u32::from(alpha.slot()))
            .expect("read from the cache"),
        km_song::testing::soft_karaoke(),
        "the cache gives back the library's bytes"
    );
    assert!(!machine.take_library_notice());

    // Not cached: refused at the queue, with the code the remote words.
    let delta = row(&machine, "Delta").number;
    assert!(offline(machine.prepare_song(delta)));

    // And as its turn comes, skipped with the notice -- unless the demo asked.
    assert!(machine.song_source(delta, Asked::ByTheDemo).is_err());
    assert!(!machine.take_library_notice(), "the demo owes no notice");
    assert!(machine.song_source(delta, Asked::ByTheQueue).is_err());
    assert!(
        machine.take_library_notice(),
        "a queued song skipped says why"
    );
}

#[test]
fn the_cache_keeps_to_its_bound_and_evicts_the_oldest() {
    const VOL3: &str = "c3d4e5f6a7b80912";
    let scratch = Scratch::new("library-songs-bound");
    let mut served = Served::open(&scratch.join("library"));
    let block = 256;
    let mut largest = 0;
    for (id, title) in [(VOL1, "Alpha"), (VOL2, "Bravo"), (VOL3, "Charlie")] {
        served.install(&scratch, id, &[title]);
        let len = std::fs::metadata(scratch.join(format!("{id}.kmpkg")))
            .expect("the package")
            .len();
        largest = largest.max(len.div_ceil(block) * block);
    }
    // Room for one package and a half: the songs are small enough that reading a package's
    // directory reads all of it, so each song queued costs its whole package.
    let bound = largest + largest / 2;
    let machine = a_machine_on(
        &scratch.join("machine"),
        &served,
        Budget {
            cache: bound,
            ..small(block)
        },
    );

    for title in ["Alpha", "Bravo", "Charlie"] {
        machine
            .prepare_song(row(&machine, title).number)
            .expect("queue");
        assert!(
            songs(&machine).cached_bytes() <= bound,
            "{} bytes held against a bound of {bound}",
            songs(&machine).cached_bytes()
        );
    }

    // What is still cached is what queues without the library.
    served.stop();
    machine
        .prepare_song(row(&machine, "Charlie").number)
        .expect("the newest is still there");
    assert!(
        offline(machine.prepare_song(row(&machine, "Alpha").number)),
        "the oldest made room for it"
    );
}

#[test]
fn a_video_is_fetched_by_its_opening_and_needs_the_library_for_the_rest() {
    let scratch = Scratch::new("library-songs-video-opening");
    let mut served = Served::open(&scratch.join("library"));
    install_video(&served, &scratch);
    let base = served.base.clone();
    let machine = a_machine_on(&scratch.join("machine"), &served, small(1024));
    let tone = row(&machine, "Tone").number;

    machine.prepare_song(tone).expect("queue the video");
    let video = std::fs::metadata(self::tone()).expect("the fixture").len();
    let held = songs(&machine).cached_bytes();
    assert!(
        held >= 8 * 1024 && held < video,
        "the opening, not the whole: {held} of {video}"
    );
    assert!(!cached(&machine, &base, "Tone"));

    served.stop();

    // Only its opening is cached, so it is not cached.
    assert!(offline(machine.prepare_song(tone)));
    // A video further down the queue the library cannot serve when its turn comes is skipped, with
    // the notice, rather than playing its opening.
    assert!(matches!(
        machine.song_source(tone, Asked::ByTheQueue),
        Err(km_api::machine::CatalogError::Unavailable(Refusal {
            code: Some(LIBRARY_OFFLINE),
            ..
        }))
    ));
    assert!(machine.take_library_notice());
}

/// The test the plan names: a video played from a library that goes away mid-song ends there, as
/// at its last frame, with the notice.
#[cfg(feature = "video")]
#[test]
fn a_video_from_a_library_that_goes_away_mid_song_ends_with_the_notice() {
    let scratch = Scratch::new("library-songs-video-away");
    let mut served = Served::open(&scratch.join("library"));
    install_video(&served, &scratch);
    let machine = a_machine_on(&scratch.join("machine"), &served, small(1024));
    let tone = row(&machine, "Tone").number;
    machine.prepare_song(tone).expect("queue the video");

    // Its turn: the library answers, and the decoder opens through the background reader.
    let Ok(Some((_, SongSource::Library(song)))) = machine.song_source(tone, Asked::ByTheQueue)
    else {
        panic!("the video is ready while the library answers");
    };
    let (reader, streaming) = song.video_reader(1).expect("the video's reader");
    let name = reader.name().to_owned();
    let (info, decoder, feed, _frames) = km_video::open_from(reader, &name).expect("it decodes");
    let mut track = km_audio::TrackPlayer::new(feed, 48_000);

    // Mid-song, the library is switched off.
    served.stop();

    let mut left = vec![0.0_f32; 1_024];
    let mut right = vec![0.0_f32; 1_024];
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while !track.is_finished() && std::time::Instant::now() < until {
        track.render(&mut left, &mut right, true);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(track.is_finished(), "the song ended rather than hanging");
    assert!(
        track.position_ms() + 300 < info.duration_ms,
        "it ended where the cache did, at {} of {} ms",
        track.position_ms(),
        info.duration_ms
    );
    assert!(
        machine.take_library_notice(),
        "the screen is owed \"The song library stopped answering\""
    );
    drop(streaming);
    drop(decoder);
}

/// A video played to its end through the reader is wholly in the cache afterwards, and plays
/// again with the library gone.
#[cfg(feature = "video")]
#[test]
fn a_video_played_to_its_end_is_wholly_cached() {
    let scratch = Scratch::new("library-songs-video-whole");
    let mut served = Served::open(&scratch.join("library"));
    install_video(&served, &scratch);
    let base = served.base.clone();
    let machine = a_machine_on(&scratch.join("machine"), &served, small(1024));
    let tone = row(&machine, "Tone").number;
    machine.prepare_song(tone).expect("queue the video");

    let Ok(Some((_, SongSource::Library(song)))) = machine.song_source(tone, Asked::ByTheQueue)
    else {
        panic!("ready");
    };
    let (reader, streaming) = song.video_reader(1).expect("the video's reader");
    let name = reader.name().to_owned();
    let (_, decoder, feed, _frames) = km_video::open_from(reader, &name).expect("it decodes");
    let mut track = km_audio::TrackPlayer::new(feed, 48_000);
    let mut left = vec![0.0_f32; 1_024];
    let mut right = vec![0.0_f32; 1_024];
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while !track.is_finished() && std::time::Instant::now() < until {
        track.render(&mut left, &mut right, true);
    }
    assert!(track.is_finished());
    drop(streaming);
    drop(decoder);
    assert!(!machine.take_library_notice(), "it played to its end");
    assert!(cached(&machine, &base, "Tone"), "all of it is in the cache");

    served.stop();
    machine
        .prepare_song(tone)
        .expect("a wholly cached video queues without the library");
}

/// A server that takes connections and never answers until it is let go.
struct Stalled {
    address: String,
    release: std::sync::mpsc::Sender<()>,
}

impl Stalled {
    fn open() -> Self {
        let listener =
            std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).expect("bind loopback");
        let address = listener.local_addr().expect("its address").to_string();
        let (release, released) = std::sync::mpsc::channel::<()>();
        listener.set_nonblocking(true).expect("non-blocking");
        std::thread::spawn(move || {
            let mut held = Vec::new();
            loop {
                if let Ok((stream, _)) = listener.accept() {
                    held.push(stream);
                }
                match released.recv_timeout(std::time::Duration::from_millis(10)) {
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                    // Dropping the connections answers every request still waiting with nothing.
                    _ => return,
                }
            }
        });
        Self { address, release }
    }
}

/// Waits for the keypad's fetch to end.
fn fetch_ends(machine: &Machine) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while machine.keypad_fetching().is_some() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(machine.keypad_fetching(), None, "the fetch ended");
}

/// The keypad is the display thread's, and a fetch from the library must never hold it.
#[test]
fn the_keypad_queues_a_library_song_without_waiting_on_the_fetch() {
    let scratch = Scratch::new("library-songs-keypad");
    let served = Served::open(&scratch.join("library"));
    served.install(&scratch, VOL1, &["Alpha", "Bravo"]);
    let base = served.base.clone();
    let machine = a_machine_on(&scratch.join("machine"), &served, small(256));
    let alpha = row(&machine, "Alpha").number;

    // A library that has taken the connection and not answered: a fetch waits on it.
    let stalled = Stalled::open();
    machine.set_library_address(&stalled.address);
    let started = std::time::Instant::now();
    assert_eq!(machine.queue_keyed(alpha), crate::machine::Keyed::Fetching);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(1),
        "the keypad came back at once, not after the fetch: {:?}",
        started.elapsed()
    );
    assert_eq!(
        machine.keypad_fetching(),
        Some(alpha),
        "the screen can say so"
    );
    assert_eq!(
        machine.take_keypad_refusal(),
        None,
        "nothing has answered yet"
    );

    // The library answers with nothing: the refusal arrives for the keypad to show.
    drop(stalled.release);
    fetch_ends(&machine);
    assert!(
        machine.take_keypad_refusal().is_some(),
        "a refusal is waiting for the keypad"
    );

    // And from a library that answers, the song is fetched and queued.
    machine.set_library_address(base.trim_start_matches("http://"));
    assert_eq!(machine.queue_keyed(alpha), crate::machine::Keyed::Fetching);
    fetch_ends(&machine);
    assert_eq!(machine.take_keypad_refusal(), None, "it was queued");
    assert!(cached(&machine, &base, "Alpha"));
}

/// A library with a read password serves a song's bytes to the token the owner's page kept, and
/// refuses them, saying why, without it. A token that comes back while the machine runs counts
/// from the next song, and the cache survives the change.
#[test]
fn a_library_with_a_read_password_serves_songs_to_the_token_and_refuses_them_without_it() {
    let scratch = Scratch::new("library-songs-password");
    let served = Served::open(&scratch.join("library"));
    served.install(&scratch, VOL1, &["Alpha", "Bravo"]);
    crate::library_copy::tests::set_read_password(&served, "family-room");
    let base = served.base.clone();
    let root = scratch.join("machine");

    // The owner gives the password on the owner's page, which keeps the token.
    let chooser = crate::library_copy::tests::started(&root, Settings::default());
    crate::library_source::choose_now(
        &chooser,
        &km_admin_pages::machine::LibraryChoice {
            address: crate::library_copy::address_of(&base),
            id: Some(served.id()),
            password: Some("family-room".to_owned()),
        },
    )
    .expect("the right password");
    drop(chooser);

    let machine = a_machine_on(&root, &served, small(256));
    let alpha = row(&machine, "Alpha").number;
    machine
        .prepare_song(alpha)
        .expect("the token reads the song");
    assert!(cached(&machine, &base, "Alpha"), "queueing fetched it");

    // The token gone, the library refuses the next song, and the refusal names the password.
    let token = crate::library_copy::tests::files_of(&machine).token;
    let kept = std::fs::read_to_string(&token).expect("the kept token");
    std::fs::remove_file(&token).expect("take the token away");
    let bravo = row(&machine, "Bravo").number;
    match machine.prepare_song(bravo) {
        Err(ControlError::Unavailable(Refusal {
            code: None,
            message,
        })) => assert!(
            message.contains("read password") && message.contains("missing or no longer accepted"),
            "{message}"
        ),
        other => panic!("refused for its read password, not {other:?}"),
    }
    assert!(!cached(&machine, &base, "Bravo"));

    // Given again while the machine runs: what was cached is still cached, and the song queues.
    std::fs::write(&token, kept).expect("keep the token again");
    assert!(
        cached(&machine, &base, "Alpha"),
        "a new token keeps the cache"
    );
    machine
        .prepare_song(bravo)
        .expect("the token reads the song again");
    assert!(cached(&machine, &base, "Bravo"));
}

/// The lyrics route reads a song's words out of its package, and on a library that is the
/// library's package through the cache: the copy of the catalog names no file.
#[test]
fn a_library_songs_words_are_read_through_the_cache() {
    let scratch = Scratch::new("library-songs-lyrics");
    let mut served = Served::open(&scratch.join("library"));
    served.install(&scratch, VOL1, &["Alpha", "Bravo"]);
    served.install(&scratch, VOL2, &["Charlie"]);
    let machine = a_machine_on(&scratch.join("machine"), &served, small(256));
    let alpha = row(&machine, "Alpha").number;

    let words = machine
        .catalog()
        .load(alpha)
        .expect("the lyrics route answers")
        .expect("Alpha has words");
    let expected = km_song::Song::parse(
        &km_song::testing::soft_karaoke(),
        &km_song::ParseOptions::default(),
    )
    .expect("the fixture parses");
    assert_eq!(words.lyrics, expected.lyrics, "the package's own words");

    // Read once, cached, and read again with the library gone.
    served.stop();
    assert!(
        machine
            .catalog()
            .load(alpha)
            .expect("a cached song's words")
            .is_some()
    );
    // A song never read needs the library, and says so.
    assert!(matches!(
        machine.catalog().load(row(&machine, "Charlie").number),
        Err(km_api::machine::CatalogError::Unavailable(Refusal {
            code: Some(LIBRARY_OFFLINE),
            ..
        }))
    ));
}
