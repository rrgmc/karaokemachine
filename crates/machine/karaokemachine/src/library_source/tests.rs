//! Choosing a library from the owner's page, against a real library served on loopback.
//!
//! **Nothing here binds anything but `127.0.0.1:0`, and nothing opens an mDNS daemon**: the libraries
//! are `library_copy`'s loopback ones, and what the card finds on the network is a closure the test
//! hands in.

use std::collections::BTreeMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};

use km_admin_pages::machine::{ChoiceRefused, FoundLibrary, LibraryChoice, SongSource, Source};
use km_api::Catalog as _;
use km_testkit::Scratch;

use super::*;
use crate::library_copy::tests::{
    Served, VOL1, a_machine_on, set_read_password, started, write_package,
};
use crate::settings::{Paths, Settings};

/// What the owner typed or picked.
fn choice(address: &str, id: Option<&str>, password: Option<&str>) -> LibraryChoice {
    LibraryChoice {
        address: address.to_owned(),
        id: id.map(ToOwned::to_owned),
        password: password.map(ToOwned::to_owned),
    }
}

/// A machine on its own songs, one package installed, its settings written.
fn a_local_machine(root: &Path) -> Arc<Machine> {
    let paths = Paths::rooted_at(root);
    paths.create().expect("the folders");
    write_package(
        &paths.packages_dir().join("vol1.kmpkg"),
        VOL1,
        &["Alpha", "Bravo"],
    );
    let mut settings = Settings::default();
    settings.announcement.enabled = false;
    let machine = started(root, settings);
    machine.persist();
    machine
}

/// Every file under `root` but `settings.json` and the `library` folder, with its bytes.
///
/// The `#350` switching test's walk: choosing is a change to `settings.json`, and library mode's
/// files are below `library/`, so everything else has to be exactly as it was.
fn local_files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let relative = path
                .strip_prefix(root)
                .expect("below the root")
                .to_path_buf();
            if relative == Path::new(km_dirs::LIBRARY_FOLDER)
                || relative == Path::new("settings.json")
            {
                continue;
            }
            if path.is_dir() {
                files.insert(relative, Vec::new());
                walk(root, &path, files);
            } else {
                files.insert(relative, std::fs::read(&path).expect("read a file"));
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(root, root, &mut files);
    files
}

/// The settings file as it is on disk, parsed without `Settings::load`, which writes.
fn on_disk(root: &Path) -> (Settings, String) {
    let paths = Paths::rooted_at(root);
    let text = std::fs::read_to_string(paths.settings_file()).expect("a settings file");
    let settings = serde_json::from_str(&text).expect("settings that read");
    (settings, text)
}

/// Where the token for library `id` is kept under `root`.
fn token_file(root: &Path, id: &str) -> PathBuf {
    km_dirs::library_files(root, id)
        .expect("a library id")
        .token
}

/// An address nothing listens on: a loopback port bound and let go.
fn nobody_listening() -> String {
    let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind loopback");
    let address = listener.local_addr().expect("an address");
    drop(listener);
    address.to_string()
}

#[test]
fn the_right_password_keeps_only_the_token_and_the_choice_waits_for_the_next_start() {
    let scratch = Scratch::new("source-right-password");
    let served = Served::open(&scratch.join("library"));
    set_read_password(&served, "family-room");
    let id = served.id();
    let root = scratch.join("machine");
    let machine = a_local_machine(&root);
    let before = local_files(&root);

    let chosen = choose_now(
        &machine,
        &choice(&served.base, Some(&id), Some("family-room")),
    )
    .expect("the right password");
    assert_eq!(chosen.id, id);

    let token = token_file(&root, &id);
    assert!(token.is_file(), "the token is kept by the library's id");
    let (settings, text) = on_disk(&root);
    assert_eq!(settings.library.source, LibrarySource::Library(id.clone()));
    assert_eq!(
        settings.library.address.as_deref(),
        Some(address_of(&served.base).as_str())
    );
    assert!(
        !text.contains("family-room"),
        "the password is in no file: {text}"
    );
    assert!(
        !std::fs::read_to_string(&token)
            .expect("the token")
            .contains("family-room")
    );

    // The running machine is unchanged: same mode, same songs, and nothing local written.
    assert_eq!(machine.mode(), &Mode::Local);
    assert_eq!(machine.catalog().song_count(), Ok(2));
    let sources = sources_of(&machine);
    assert_eq!(sources.running, Source::Local);
    assert_eq!(sources.next.id(), Some(id.as_str()));
    assert!(sources.pending());
    assert_eq!(
        local_files(&root),
        before,
        "choosing wrote outside library/"
    );
}

#[test]
fn a_library_that_wants_its_password_and_was_given_none_or_a_wrong_one_is_not_chosen() {
    let scratch = Scratch::new("source-needs-password");
    let served = Served::open(&scratch.join("library"));
    set_read_password(&served, "family-room");
    let id = served.id();
    let root = scratch.join("machine");
    let machine = a_local_machine(&root);
    let (_, settings_before) = on_disk(&root);

    match choose_now(&machine, &choice(&served.base, Some(&id), None)) {
        Err(ChoiceRefused::NeedsPassword { id: asked, .. }) => assert_eq!(asked, id),
        other => panic!("no password answered {other:?}"),
    }
    match choose_now(&machine, &choice(&served.base, Some(&id), Some("a guess"))) {
        Err(ChoiceRefused::WrongPassword { id: asked, .. }) => assert_eq!(asked, id),
        other => panic!("a wrong password answered {other:?}"),
    }
    assert!(!token_file(&root, &id).exists(), "no token for a refusal");
    assert!(
        !root.join(km_dirs::LIBRARY_FOLDER).exists(),
        "nothing of library mode's is written for a refusal"
    );
    assert_eq!(
        on_disk(&root).1,
        settings_before,
        "the settings are untouched"
    );
    assert_eq!(sources_of(&machine).next, Source::Local);
}

#[test]
fn an_open_library_is_chosen_with_no_password_and_no_token() {
    let scratch = Scratch::new("source-open");
    let served = Served::open(&scratch.join("library"));
    let id = served.id();
    let root = scratch.join("machine");
    let machine = a_local_machine(&root);

    // Typed rather than found: no id to hold it to, and a bare host and port.
    let chosen = choose_now(&machine, &choice(&address_of(&served.base), None, None))
        .expect("an open library");
    assert_eq!(chosen.id, id);
    assert!(!token_file(&root, &id).exists(), "nothing to keep");
    assert_eq!(on_disk(&root).0.library.source, LibrarySource::Library(id));
}

#[test]
fn a_library_answering_under_another_id_than_it_was_offered_is_not_adopted() {
    let scratch = Scratch::new("source-wrong-id");
    let served = Served::open(&scratch.join("library"));
    let root = scratch.join("machine");
    let machine = a_local_machine(&root);
    let (_, settings_before) = on_disk(&root);

    assert_eq!(
        choose_now(
            &machine,
            &choice(&served.base, Some("0000000000000000"), None)
        ),
        Err(ChoiceRefused::NotTheOneOffered)
    );
    assert_eq!(on_disk(&root).1, settings_before);
}

#[test]
fn nothing_answering_and_a_machine_answering_are_said_and_not_chosen() {
    let scratch = Scratch::new("source-unreachable");
    let root = scratch.join("machine");
    let machine = a_local_machine(&root);
    let (_, settings_before) = on_disk(&root);

    assert_eq!(
        choose_now(&machine, &choice(&nobody_listening(), None, None)),
        Err(ChoiceRefused::Unreachable)
    );

    // A karaoke machine at the address: its `/discover` says so, and it is no library.
    let not_a_library = serve_a_machines_discover();
    assert_eq!(
        choose_now(&machine, &choice(&not_a_library, None, None)),
        Err(ChoiceRefused::NotALibrary)
    );
    assert_eq!(on_disk(&root).1, settings_before);
}

/// A loopback server answering `/api/v1/discover` as a machine does. Runs until the test ends.
fn serve_a_machines_discover() -> String {
    let (bound_tx, bound_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime");
        runtime.block_on(async move {
            let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
                .await
                .expect("bind loopback");
            let bound = listener.local_addr().expect("an address");
            let info = km_api::connect::resolve_from(bound, &[], false);
            let discovery = km_api::Discovery::new("a-machine", "Kitchen", &info, Some(1));
            let app = axum::Router::new().route(
                "/api/v1/discover",
                axum::routing::get(move || {
                    let discovery = discovery.clone();
                    async move { axum::Json(discovery) }
                }),
            );
            bound_tx.send(bound).expect("tell the test");
            let _ = axum::serve(listener, app).await;
        });
    });
    let bound: SocketAddr = bound_rx.recv().expect("the address");
    assert!(bound.ip().is_loopback());
    format!("http://{bound}")
}

/// Choosing a library and going back leaves the machine's own catalog, folders and banks exactly as
/// they were, and the next start on its own songs finds them. The `#350` switching test's pattern,
/// through the owner's page.
#[test]
fn choosing_a_library_and_back_from_the_page_leaves_the_local_files_untouched() {
    let scratch = Scratch::new("source-and-back");
    let served = Served::open(&scratch.join("library"));
    set_read_password(&served, "family-room");
    let id = served.id();
    let root = scratch.join("machine");
    let machine = a_local_machine(&root);
    let before = local_files(&root);
    let banks = on_disk(&root).0.package_banks;
    assert!(!banks.is_empty(), "the package's bank is recorded");

    choose_now(
        &machine,
        &choice(&served.base, Some(&id), Some("family-room")),
    )
    .expect("choose the library");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("a runtime");
    let card = SourceCard::looking_with(Arc::clone(&machine), Box::new(|| None));
    runtime
        .block_on(card.use_own_songs())
        .expect("back to the machine's own songs");
    let sources = sources_of(&machine);
    assert_eq!(sources.next, Source::Local);
    assert!(
        !sources.pending(),
        "nothing waits once the choice is undone"
    );
    // Compared while the machine still runs, as `before` was: closing the catalog checkpoints it,
    // which is the machine's doing and not the choice's.
    assert_eq!(
        local_files(&root),
        before,
        "a choice wrote outside library/"
    );
    drop(card);
    machine.persist();
    drop(machine);

    let (settings, _) = on_disk(&root);
    assert_eq!(settings.package_banks, banks);
    assert_eq!(settings.library.source, LibrarySource::Local);
    assert_eq!(settings.library.address, None);
    assert!(
        token_file(&root, &id).is_file(),
        "the library's token waits for the library"
    );

    let again = started(&root, settings);
    assert_eq!(again.mode(), &Mode::Local);
    assert_eq!(again.catalog().song_count(), Ok(2));
}

/// A machine running on one library whose owner chose another keeps following the one it started
/// with, at its own address, and its rounds do not move the address of the next choice.
#[test]
fn a_running_library_does_not_overwrite_the_next_choices_address() {
    let scratch = Scratch::new("source-running");
    let ours = Served::open(&scratch.join("ours"));
    let theirs = Served::open(&scratch.join("theirs"));
    let root = scratch.join("machine");
    let machine = a_machine_on(&root, &ours.id(), Some(&address_of(&ours.base)));
    assert_eq!(
        machine.library_address().as_deref(),
        Some(address_of(&ours.base).as_str())
    );

    choose_now(&machine, &choice(&theirs.base, Some(&theirs.id()), None)).expect("choose");
    let sources = sources_of(&machine);
    assert_eq!(sources.running.id(), Some(ours.id().as_str()));
    assert_eq!(sources.next.id(), Some(theirs.id().as_str()));
    assert!(sources.pending());
    assert_eq!(
        machine.library_address().as_deref(),
        Some(address_of(&ours.base).as_str()),
        "the running library is still reached where it answered"
    );
    machine.set_library_address("192.168.1.x:1");
    assert_eq!(machine.library_address().as_deref(), Some("192.168.1.x:1"));
    assert_eq!(
        on_disk(&root).0.library.address.as_deref(),
        Some(address_of(&theirs.base).as_str()),
        "a round of the running library left the next choice's address alone"
    );
}

/// What the card found is what it was handed, and a machine that does not look says so.
#[tokio::test]
async fn the_card_lists_what_was_found_without_opening_mdns() {
    let scratch = Scratch::new("source-look");
    let machine = a_local_machine(&scratch.join("machine"));
    let found = FoundLibrary {
        id: "3f9a0c21d4e5b6a7".to_owned(),
        name: "Upstairs".to_owned(),
        url: format!("http://192.168.1.20:{}", km_api::LIBRARY_DEFAULT_PORT),
    };
    let handed = found.clone();
    let card = SourceCard::looking_with(
        Arc::clone(&machine),
        Box::new(move || Some(vec![handed.clone()])),
    );
    assert_eq!(card.look().await, Some(vec![found]));
    let blind = SourceCard::looking_with(machine, Box::new(|| None));
    assert_eq!(blind.look().await, None);
}
