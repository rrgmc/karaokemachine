//! A machine on a real library, served on loopback.
//!
//! **Nothing here binds anything but `127.0.0.1:0`, and nothing opens an mDNS daemon**: the library's
//! router is served by a bare `axum::serve` with no advertiser, and the follower's way of finding a
//! library on the network is a closure the test supplies.

use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;
use std::sync::Arc;

use km_api::Catalog as _;
use km_testkit::Scratch;

use super::*;
use crate::engine::Engine;
use crate::settings::{LibrarySource, Mode, Paths, Settings};
use km_api::events::Events;

/// Two package ids of the generated shape.
pub(crate) const VOL1: &str = "1f4a9c8e2b7d0356";
pub(crate) const VOL2: &str = "a1b2c3d4e5f60789";

/// A library served on loopback until dropped.
pub(crate) struct Served {
    pub(crate) library: km_library::Library,
    pub(crate) base: String,
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Served {
    pub(crate) fn open(dir: &Path) -> Self {
        let library = km_library::Library::open(
            km_library::Dirs::at(dir),
            SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
        )
        .expect("open a library");
        let router = library.router();
        let (bound_tx, bound_rx) = std::sync::mpsc::channel();
        let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
        let thread = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("a runtime");
            runtime.block_on(async move {
                let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
                    .await
                    .expect("bind loopback");
                bound_tx
                    .send(listener.local_addr().expect("an address"))
                    .expect("tell the test");
                tokio::spawn(async move {
                    let _ = axum::serve(
                        listener,
                        router.into_make_service_with_connect_info::<SocketAddr>(),
                    )
                    .await;
                });
                let _ = stopped.await;
            });
            // Dropping the runtime drops the server and every connection with it.
        });
        let bound = bound_rx.recv().expect("the address");
        assert!(bound.ip().is_loopback());
        Self {
            library,
            base: format!("http://{bound}"),
            stop: Some(stop),
            thread: Some(thread),
        }
    }

    pub(crate) fn id(&self) -> String {
        self.library.host().settings().id
    }

    /// The library is switched off.
    pub(crate) fn stop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(thread) = self.thread.take() {
            thread.join().expect("the server thread");
        }
    }

    pub(crate) fn install(&self, scratch: &Scratch, id: &str, titles: &[&str]) {
        let path = scratch.join(format!("{id}.kmpkg"));
        write_package(&path, id, titles);
        self.library
            .state()
            .catalog()
            .install_copied(&path)
            .expect("install on the library");
    }

    fn admin_token(&self) -> String {
        self.library
            .state()
            .auth()
            .issue()
            .expect("an admin token")
            .token
    }
}

impl Drop for Served {
    fn drop(&mut self) {
        self.stop();
    }
}

pub(crate) fn write_package(path: &Path, id: &str, titles: &[&str]) {
    let mut builder = km_kmpkg::PackageBuilder::new(km_kmpkg::PackageMeta {
        id: id.to_owned(),
        name: format!("Package {id}"),
        version: "1.0.0".to_owned(),
        publisher: None,
        created: None,
        volume: None,
    });
    for (index, title) in titles.iter().enumerate() {
        let number = u32::try_from(index).expect("a few songs") + 1;
        builder
            .add(
                km_kmpkg::SongEntry {
                    number,
                    kind: km_kmpkg::SongKind::Midi,
                    title: (*title).to_owned(),
                    artist: Some("A Singer".to_owned()),
                    language: Some("eng".to_owned()),
                    file: String::new(),
                    content_hash: None,
                    duration_ms: 200_000,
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
                // Distinct bytes for each song: a package may not hold one recording twice.
                [
                    km_song::testing::soft_karaoke,
                    km_song::testing::soft_karaoke_real_layout,
                    km_song::testing::lyric_events,
                ][index](),
            )
            .expect("add a song");
    }
    builder.write(path).expect("write the package");
}

/// A machine whose `library.source` is `id`, last found at `address`.
fn a_machine_on(root: &Path, id: &str, address: Option<&str>) -> Arc<Machine> {
    let mut settings = Settings::default();
    settings.announcement.enabled = false;
    settings.library.source = LibrarySource::Library(id.to_owned());
    settings.library.address = address.map(ToOwned::to_owned);
    started(root, settings)
}

fn started(root: &Path, settings: Settings) -> Arc<Machine> {
    let (engine, _log) = Engine::recording();
    let machine = Arc::new(
        Machine::new(Paths::rooted_at(root), settings, engine, Events::new())
            .expect("build a machine"),
    );
    machine.install_startup_packages();
    machine
}

pub(crate) fn files_of(machine: &Machine) -> LibraryFiles {
    match machine.mode() {
        Mode::Library { files, .. } => files.as_ref().clone(),
        Mode::Local => panic!("the machine follows a library"),
    }
}

/// A follower that finds nothing on the network.
pub(crate) fn follower(machine: &Machine, id: &str) -> Follower {
    follower_finding(machine, id, None)
}

fn follower_finding(machine: &Machine, id: &str, found: Option<String>) -> Follower {
    Follower::new(
        id.to_owned(),
        files_of(machine),
        Box::new(move |_| found.clone()),
    )
}

fn titles(machine: &Arc<Machine>) -> Vec<String> {
    let mut titles: Vec<String> = machine
        .catalog()
        .export(None, 1_000)
        .expect("export")
        .into_iter()
        .map(|song| song.title)
        .collect();
    titles.sort();
    titles
}

/// Nothing of local mode's was made or written.
fn assert_nothing_local(root: &Path) {
    let paths = Paths::rooted_at(root);
    assert!(!paths.library_file().exists(), "library.sqlite");
    assert!(!paths.packages_dir().exists(), "packages/");
    assert!(
        !root.join(crate::settings::WALLPAPER_SUBDIR).exists(),
        "wallpapers/"
    );
}

#[test]
fn the_first_round_copies_the_catalog_and_a_later_one_follows_an_install() {
    let scratch = Scratch::new("library-copy-follow");
    let served = Served::open(&scratch.join("library"));
    served.install(&scratch, VOL1, &["Alpha", "Bravo"]);
    let id = served.id();
    let root = scratch.join("machine");
    let machine = a_machine_on(&root, &id, Some(&address_of(&served.base)));
    let mut follower = follower(&machine, &id);
    assert_eq!(machine.catalog().song_count(), Ok(0), "empty until copied");

    let first = follower.round(&machine);
    assert!(first.reached);
    assert!(first.catalog.is_some(), "{first:?}");
    assert_eq!(titles(&machine), ["Alpha", "Bravo"]);
    // The library's numbers, bank and all.
    let banks = |packages: Vec<km_catalog::InstalledPackage>| {
        let mut banks: Vec<(String, u16)> = packages.into_iter().map(|p| (p.id, p.bank)).collect();
        banks.sort();
        banks
    };
    assert_eq!(
        banks(machine.catalog().packages().expect("packages")),
        banks(
            served
                .library
                .state()
                .catalog()
                .packages()
                .expect("packages")
        )
    );
    assert!(
        machine
            .catalog()
            .packages()
            .expect("packages")
            .iter()
            .all(|package| package.path.is_empty()),
        "the copy names no file of the library's"
    );

    // Nothing changed at the library: nothing is copied again.
    let quiet = follower.round(&machine);
    assert!(quiet.reached);
    assert_eq!(quiet.catalog, None);

    // A package installed at the library arrives at the next round.
    served.install(&scratch, VOL2, &["Charlie"]);
    let next = follower.round(&machine);
    assert!(next.catalog.is_some(), "{next:?}");
    assert_ne!(next.catalog, first.catalog);
    assert_eq!(titles(&machine), ["Alpha", "Bravo", "Charlie"]);
    assert_eq!(
        machine.catalog().catalog_version().ok(),
        next.catalog,
        "the copy carries the library's version"
    );

    // And one removed there goes from the copy too.
    served
        .library
        .state()
        .catalog()
        .uninstall(VOL1)
        .expect("uninstall on the library");
    follower.round(&machine);
    assert_eq!(titles(&machine), ["Charlie"]);

    assert!(
        !files_of(&machine).catalog_incoming.exists(),
        "the gathering file is gone"
    );
    assert_nothing_local(&root);
}

#[test]
fn a_library_that_goes_away_leaves_the_copy_as_it_was() {
    let scratch = Scratch::new("library-copy-away");
    let mut served = Served::open(&scratch.join("library"));
    served.install(&scratch, VOL1, &["Alpha", "Bravo"]);
    std::fs::write(
        served
            .library
            .host()
            .dirs()
            .wallpapers_dir()
            .join("beach.zip"),
        b"a wallpaper pack",
    )
    .expect("a pack at the library");
    let id = served.id();
    let root = scratch.join("machine");
    let machine = a_machine_on(&root, &id, Some(&address_of(&served.base)));
    let mut follower = follower(&machine, &id);
    assert!(follower.round(&machine).reached);
    let files = files_of(&machine);
    assert!(files.wallpapers.join("beach.zip").is_file());

    served.stop();
    let away = follower.round(&machine);
    assert_eq!(away, Round::default(), "nothing reached, nothing changed");
    assert_eq!(
        titles(&machine),
        ["Alpha", "Bravo"],
        "the copy stays browsable"
    );
    assert!(
        files.wallpapers.join("beach.zip").is_file(),
        "and the pictures stay"
    );
    assert_eq!(
        machine.library_address().as_deref(),
        Some(address_of(&served.base).as_str()),
        "the address is kept for when it comes back"
    );

    // A machine started while the library is off opens the copy it already had.
    drop(follower);
    drop(machine);
    let again = a_machine_on(&root, &id, Some(&address_of(&served.base)));
    assert_eq!(titles(&again), ["Alpha", "Bravo"]);
}

#[test]
fn a_library_that_moved_is_found_by_its_id_and_another_at_the_old_address_is_not_adopted() {
    let scratch = Scratch::new("library-copy-moved");
    let ours = Served::open(&scratch.join("ours"));
    ours.install(&scratch, VOL1, &["Ours"]);
    let theirs = Served::open(&scratch.join("theirs"));
    theirs.install(&scratch, VOL2, &["Theirs"]);
    assert_ne!(ours.id(), theirs.id());

    // The address the machine remembers now answers as another library.
    let root = scratch.join("machine");
    let machine = a_machine_on(&root, &ours.id(), Some(&address_of(&theirs.base)));

    let mut lost = follower(&machine, &ours.id());
    let round = lost.round(&machine);
    assert!(!round.reached, "a different library is not adopted");
    assert_eq!(machine.catalog().song_count(), Ok(0));

    let mut found = follower_finding(&machine, &ours.id(), Some(ours.base.clone()));
    let round = found.round(&machine);
    assert!(round.reached);
    assert_eq!(titles(&machine), ["Ours"]);
    assert_eq!(
        machine.library_address().as_deref(),
        Some(address_of(&ours.base).as_str()),
        "the new address is remembered"
    );
    let (on_disk, _) = Settings::load(&Paths::rooted_at(&root));
    assert_eq!(
        on_disk.library.address.as_deref(),
        Some(address_of(&ours.base).as_str())
    );
}

#[test]
fn a_read_password_is_exchanged_for_a_token_and_leaves_the_settings() {
    let scratch = Scratch::new("library-copy-password");
    let served = Served::open(&scratch.join("library"));
    served.install(&scratch, VOL1, &["Alpha"]);
    let set = ureq::put(format!("{}/library/v1/admin/read-password", served.base))
        .header("authorization", format!("Bearer {}", served.admin_token()))
        .header("content-type", "application/json")
        .send(r#"{ "password": "family-room" }"#)
        .expect("set the read password");
    assert_eq!(set.status(), 200);
    let id = served.id();
    let address = address_of(&served.base);

    // A machine with neither the password nor a token keeps an empty copy, and says why.
    let locked = a_machine_on(&scratch.join("locked"), &id, Some(&address));
    let round = follower(&locked, &id).round(&locked);
    assert!(round.reached);
    assert!(round.locked, "{round:?}");
    assert_eq!(locked.catalog().song_count(), Ok(0));

    // A wrong password is not tried twice, and stays where the owner put it.
    let mut settings = Settings::default();
    settings.library.source = LibrarySource::Library(id.clone());
    settings.library.address = Some(address.clone());
    settings.library.read_password = Some("a guess".to_owned());
    let wrong = started(&scratch.join("wrong"), settings.clone());
    let mut wrong_follower = follower(&wrong, &id);
    assert!(wrong_follower.round(&wrong).locked);
    assert_eq!(wrong.library_read_password().as_deref(), Some("a guess"));

    // The right one becomes a token, and the password leaves the file.
    settings.library.read_password = Some("family-room".to_owned());
    let root = scratch.join("signed-in");
    let machine = started(&root, settings);
    let round = follower(&machine, &id).round(&machine);
    assert!(round.reached && !round.locked, "{round:?}");
    assert_eq!(titles(&machine), ["Alpha"]);
    let files = files_of(&machine);
    assert!(
        files.token.is_file(),
        "the token is kept by the library's id"
    );
    assert_eq!(machine.library_read_password(), None);
    let (on_disk, _) = Settings::load(&Paths::rooted_at(&root));
    assert_eq!(
        on_disk.library.read_password, None,
        "not in the file either"
    );

    // A later run reads with the token alone.
    served.install(&scratch, VOL2, &["Bravo"]);
    drop(machine);
    let machine = a_machine_on(&root, &id, Some(&address));
    let round = follower(&machine, &id).round(&machine);
    assert!(round.catalog.is_some() && !round.locked, "{round:?}");
    assert_eq!(titles(&machine), ["Alpha", "Bravo"]);
}

#[test]
fn the_wallpaper_packs_are_copied_and_shown_in_the_owners_folders_place() {
    let scratch = Scratch::new("library-copy-wallpapers");
    let served = Served::open(&scratch.join("library"));
    let packs = served.library.host().dirs().wallpapers_dir();
    std::fs::write(packs.join("beach.zip"), b"a wallpaper pack").expect("a pack");
    let id = served.id();
    let root = scratch.join("machine");
    let machine = a_machine_on(&root, &id, Some(&address_of(&served.base)));
    let files = files_of(&machine);
    assert_eq!(
        machine.paths().wallpapers_dir(),
        files.wallpapers,
        "the display reads the copy"
    );

    let mut follower = follower(&machine, &id);
    let round = follower.round(&machine);
    assert!(round.wallpapers, "{round:?}");
    assert_eq!(
        std::fs::read(files.wallpapers.join("beach.zip")).expect("the copy"),
        b"a wallpaper pack"
    );
    assert!(
        machine.take_wallpaper_dir_stale(),
        "the display is told to look again"
    );
    assert!(!follower.round(&machine).wallpapers, "nothing new");

    // A pack sent again replaces the copy, and one removed there goes here too.
    std::fs::write(packs.join("beach.zip"), b"a better pack").expect("a pack");
    std::fs::write(packs.join("city.zip"), b"another pack").expect("a pack");
    assert!(follower.round(&machine).wallpapers);
    assert_eq!(
        std::fs::read(files.wallpapers.join("beach.zip")).expect("the copy"),
        b"a better pack"
    );
    std::fs::remove_file(packs.join("beach.zip")).expect("remove at the library");
    assert!(follower.round(&machine).wallpapers);
    assert!(!files.wallpapers.join("beach.zip").exists());
    assert!(files.wallpapers.join("city.zip").is_file());

    assert_nothing_local(&root);
}
