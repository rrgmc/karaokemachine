//! A catalog copied from another: what a machine on a library searches.
//!
//! Two properties matter. **The copy holds exactly what the original exports**, bank, tags and
//! words included, so a song dialled on any machine is the library's song. And **a new copy replaces
//! the old one whole**, so a package removed at the library is gone from the copy too.

mod common;

use common::build_package;
use km_catalog::{CopyOf, Library, SearchQuery};
use km_kmpkg::SongEntry;
use km_testkit::Scratch;

const NOW: &str = "2026-12-15T12:00:00Z";
const VOL1: &str = "1f4a9c8e2b7d0356";
const VOL2: &str = "a1b2c3d4e5f60789";
const A_LIBRARY: &str = "3f9a0c21d4e5b6a7";

fn song(number: u32, title: &str, tags: &[&str]) -> SongEntry {
    SongEntry {
        number,
        kind: km_kmpkg::SongKind::Midi,
        title: title.to_owned(),
        artist: Some("Legião Urbana".to_owned()),
        language: Some("por".to_owned()),
        file: String::new(),
        duration_ms: 200_000,
        lyric_encoding: Some("utf-8".to_owned()),
        default_transpose: -2,
        lyrics_hidden: false,
        fixes: Vec::new(),
        melody: None,
        melody_abstained: None,
        suitability: None,
        lyric_preview: vec!["first line".to_owned(), "second line".to_owned()],
        tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
        loudness: None,
        content_hash: None,
        edited: Vec::new(),
    }
}

/// Gathers `original` into a file beside `dir` the way a machine does, then swaps it into `copy`.
fn copy_into(dir: &Scratch, original: &Library, copy: &mut Library, version: u64) {
    let incoming = dir.join("incoming.sqlite");
    let _ = std::fs::remove_file(&incoming);
    {
        let mut gathering = Library::open(&incoming).expect("open the incoming file");
        let mut packages = original.packages().expect("packages");
        for package in &mut packages {
            // The library's path means nothing on a machine.
            package.path = String::new();
        }
        gathering
            .add_copied_packages(&packages)
            .expect("the packages");
        let mut after = None;
        loop {
            let page = original.export_after(after, 2).expect("a page");
            let Some(last) = page.last() else { break };
            after = Some(last.number);
            gathering.add_copied_songs(&page).expect("a page of songs");
        }
    }
    copy.replace_with_copy(
        &incoming,
        &CopyOf {
            source: A_LIBRARY.to_owned(),
            version,
        },
    )
    .expect("replace");
}

fn everything(library: &Library) -> Vec<km_catalog::CatalogSong> {
    library.export_after(None, 10_000).expect("export")
}

#[test]
fn a_copy_holds_exactly_what_the_original_exports() {
    let dir = Scratch::new("catalog-copy-exact");
    let mut original = Library::open_in_memory().expect("open");
    original
        .install(
            &build_package(
                &dir,
                VOL1,
                vec![
                    song(1, "Tempo Perdido", &["rock"]),
                    song(2, "Índios", &["rock", "anos-80"]),
                    song(3, "Será", &[]),
                ],
            ),
            17,
            NOW,
        )
        .expect("install");
    original
        .install(
            &build_package(&dir, VOL2, vec![song(1, "Eduardo e Mônica", &[])]),
            42,
            NOW,
        )
        .expect("install");

    let mut copy = Library::open(dir.join("copy.sqlite")).expect("open the copy");
    assert_eq!(
        copy.copy_of().expect("read"),
        None,
        "an empty file is no copy"
    );
    let version = original.catalog_version().expect("version");
    copy_into(&dir, &original, &mut copy, version);

    assert_eq!(everything(&copy), everything(&original));
    assert_eq!(
        copy.copy_of().expect("read"),
        Some(CopyOf {
            source: A_LIBRARY.to_owned(),
            version
        })
    );
    assert_eq!(copy.catalog_version().expect("version"), version);
    let banks: Vec<u16> = copy
        .packages()
        .expect("packages")
        .iter()
        .map(|p| p.bank)
        .collect();
    assert!(banks.contains(&17) && banks.contains(&42), "{banks:?}");

    // Searched as the original is: folded, by tag, by letter.
    let found = copy
        .search(&SearchQuery {
            text: Some("indios".to_owned()),
            ..SearchQuery::default()
        })
        .expect("search");
    assert_eq!(found.len(), 1);
    assert_eq!(
        copy.tags(&[]).expect("tags"),
        original.tags(&[]).expect("tags")
    );
    assert_eq!(
        copy.letters(&[]).expect("letters"),
        original.letters(&[]).expect("letters")
    );
}

#[test]
fn a_new_copy_replaces_the_old_one_whole() {
    let dir = Scratch::new("catalog-copy-replace");
    let mut original = Library::open_in_memory().expect("open");
    original
        .install(
            &build_package(&dir, VOL1, vec![song(1, "One", &[])]),
            17,
            NOW,
        )
        .expect("install");
    original
        .install(
            &build_package(&dir, VOL2, vec![song(1, "Two", &["x"])]),
            42,
            NOW,
        )
        .expect("install");
    let mut copy = Library::open(dir.join("copy.sqlite")).expect("open the copy");
    copy_into(&dir, &original, &mut copy, 5);
    assert_eq!(copy.song_count().expect("count"), 2);

    original.uninstall(VOL2).expect("uninstall");
    copy_into(&dir, &original, &mut copy, 6);

    assert_eq!(everything(&copy), everything(&original));
    assert_eq!(copy.package_count().expect("count"), 1);
    assert!(
        copy.tags(&[]).expect("tags").is_empty(),
        "the tag went with its song"
    );
    let gone = copy
        .search(&SearchQuery {
            text: Some("two".to_owned()),
            ..SearchQuery::default()
        })
        .expect("search");
    assert!(gone.is_empty(), "the index forgot the song too");
    assert_eq!(copy.catalog_version().expect("version"), 6);
}
