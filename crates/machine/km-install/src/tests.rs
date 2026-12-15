use super::*;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

use km_testkit::Scratch;

/// A refused package at a path, for the resolution tests.
fn refused(path: &str) -> PackageProblem {
    PackageProblem {
        path: path.to_owned(),
        package_id: None,
        reason: "could not read manifest.json".to_owned(),
    }
}

/// The two files sharing a name resolve to one row each, and neither shadows the other.
///
/// The observed case: the same package in two of the folders the machine scans.
#[test]
fn each_of_two_refused_files_with_one_name_resolves_to_itself() {
    let problems = vec![
        refused("/data/packages/carols.kmpkg"),
        refused("/tunes/karaoke/carols.kmpkg"),
    ];
    for problem in &problems {
        let found = resolve_problem(&problems, &problem.id()).expect("resolved");
        assert_eq!(found.path, problem.path);
    }
}

/// An id nothing answers to is a miss, and a crafted one is only ever a miss.
///
/// **This is what "never joined onto a folder" means in practice.** The id is compared against ids
/// computed from paths the installer itself recorded, so a browser cannot name a file that was never
/// found — there is no traversal to attempt, because there is no join.
#[test]
fn an_id_that_names_no_problem_is_not_found() {
    let problems = vec![refused("/data/packages/carols.kmpkg")];
    for id in [
        "nothing-00000000",
        "../../etc/passwd",
        "..%2f..%2fetc%2fpasswd",
        "/data/packages/carols.kmpkg",
    ] {
        assert!(
            matches!(
                resolve_problem(&problems, id),
                Err(CatalogError::NotFound(_))
            ),
            "{id} resolved to something"
        );
    }
}

/// Two files answering to one id delete neither, and say why.
///
/// Needs a fingerprint collision to happen for real, which is why it is arranged here by hand: the
/// branch has to be reachable to be worth having, and the alternative to having it is deleting an
/// arbitrary one of the two.
#[test]
fn two_files_answering_to_one_id_delete_neither() {
    let one = refused("/data/packages/carols.kmpkg");
    // The same path twice is the only way to force a collision without knowing one, and it
    // exercises the same branch: `record_problem` de-dupes by path, so a real list cannot hold
    // this — which is the point. The guard is against the case nobody arranged.
    let problems = vec![one.clone(), one.clone()];
    let why = match resolve_problem(&problems, &one.id()) {
        Err(CatalogError::Rejected(why)) => why,
        other => panic!("expected a refusal, got {other:?}"),
    };
    assert!(why.contains("two of the refused files"), "{why}");
}

/// The shape that put a bare colon on a television: the reason is stored beside the path, so it
/// must not repeat it. These are the real `PackageError` spellings, both joins.
#[test]
fn a_stored_reason_does_not_repeat_the_path_it_sits_beside() {
    // At the length one really is, because the length is the point: a path this long is a single
    // unbreakable word to the notice's wrap, so a second copy of it took the reason off screen.
    let path = r"D:\tunes\karaoke\build\scratch\fx.kmpkg";
    assert_eq!(
        reason_without_path(
            path,
            &format!("{path}: The system cannot find the file specified. (os error 2)")
        ),
        "The system cannot find the file specified. (os error 2)"
    );
    assert_eq!(
        reason_without_path(
            path,
            &format!("{path} is not a readable package: bad signature")
        ),
        "is not a readable package: bad signature"
    );
}

/// A reason that is about something other than this file is left exactly as it is — a bank
/// collision names two packages and neither join is at the front.
#[test]
fn a_reason_that_does_not_name_the_path_is_untouched() {
    let reason = "every bank from 1 to 999 is taken";
    assert_eq!(reason_without_path("/songs/vol2.kmpkg", reason), reason);
    // And the degenerate case: stripping must never leave an empty sentence behind.
    assert_eq!(
        reason_without_path("/songs/vol2.kmpkg", "/songs/vol2.kmpkg"),
        "/songs/vol2.kmpkg"
    );
}

/// The common rescan — somebody added a package — is never gated on anything.
///
/// This is the case the whole split exists for. A rescan that removes nothing cannot disturb a
/// queue, so making it wait for an idle machine would refuse the feature at exactly the moment it
/// is wanted: a party, with a stick just handed over.
#[test]
fn an_empty_prune_set_needs_no_gate_even_while_playing() {
    let (prune, deferred) = prunable(Vec::new(), true);
    assert!(prune.is_empty());
    assert!(
        deferred.is_empty(),
        "nothing to defer and nothing to refuse"
    );
}

/// A busy host defers removals rather than refusing the rescan.
///
/// Not a 409: the additive half succeeded, and telling the caller nothing happened when something
/// did is worse than telling it what is still outstanding.
#[test]
fn a_busy_machine_defers_removals_rather_than_refusing() {
    let (prune, deferred) = prunable(vec!["vol1".to_owned()], true);
    assert!(prune.is_empty(), "nothing is taken away under a live queue");
    assert_eq!(
        deferred,
        vec!["vol1".to_owned()],
        "and the caller is told so"
    );
}

/// An idle host prunes there and then, exactly as a restart would.
#[test]
fn an_idle_machine_prunes_live() {
    let (prune, deferred) = prunable(vec!["vol1".to_owned(), "vol2".to_owned()], false);
    assert_eq!(prune, vec!["vol1".to_owned(), "vol2".to_owned()]);
    assert!(deferred.is_empty());
}

#[test]
fn a_timestamp_looks_like_an_iso_8601_instant() {
    let stamp = timestamp();
    assert_eq!(stamp.len(), 20, "{stamp}");
    assert!(stamp.ends_with('Z'));
    assert_eq!(stamp.as_bytes()[4], b'-');
    assert_eq!(stamp.as_bytes()[10], b'T');
    // Somewhere this side of 2020 and the other side of 2100, which is all this needs to be.
    let year: i32 = stamp[..4].parse().expect("a year");
    assert!((2020..2100).contains(&year), "{stamp}");
}

// -- the installer under a host that is not a machine -------------------------------------------

/// A host with one folder, a bank book in memory, and a switch for being busy.
///
/// **No machine in it**, which is the point of the crate: everything below is what the library
/// server will run, with nothing of SDL, audio or a settings file.
struct TestHost {
    dir: PathBuf,
    banks: Mutex<BTreeMap<String, u16>>,
    busy: AtomicBool,
}

impl TestHost {
    fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            banks: Mutex::new(BTreeMap::new()),
            busy: AtomicBool::new(false),
        }
    }

    fn banks(&self) -> MutexGuard<'_, BTreeMap<String, u16>> {
        self.banks.lock().expect("the bank book")
    }
}

impl Host for TestHost {
    fn named_packages(&self) -> Vec<PathBuf> {
        Vec::new()
    }

    fn package_dirs(&self) -> Vec<PathBuf> {
        vec![self.dir.clone()]
    }

    fn recorded_bank(&self, package_id: &str) -> Option<u16> {
        self.banks().get(package_id).copied()
    }

    fn recorded_banks(&self) -> Vec<u16> {
        self.banks().values().copied().collect()
    }

    fn record_bank(&self, package_id: &str, bank: u16) {
        self.banks().insert(package_id.to_owned(), bank);
    }

    fn forget_bank(&self, package_id: &str) {
        self.banks().remove(package_id);
    }

    fn admit(&self, _package: &Package) -> Result<(), String> {
        Ok(())
    }

    fn linked_folder(&self) -> Result<PathBuf, String> {
        Err("no linked packages here".to_owned())
    }

    fn busy(&self) -> bool {
        self.busy.load(Ordering::Relaxed)
    }

    fn why_not_removable(&self, path: &Path) -> Option<String> {
        (!tidy(path).starts_with(tidy(&self.dir))).then(|| "not in the folder".to_owned())
    }
}

/// Two package ids, in the form a build generates: a typed one is refused.
const VOL1: &str = km_kmpkg::EXAMPLE_ID;
const VOL2: &str = "2a5b8c1d4e7f0369";

/// Writes a two-song package with this id into `dir`, as `<file>`.
fn a_package(dir: &Path, file: &str, id: &str) -> PathBuf {
    let path = dir.join(file);
    let mut builder = km_kmpkg::PackageBuilder::new(km_kmpkg::PackageMeta {
        id: id.to_owned(),
        name: id.to_owned(),
        version: "1.0.0".to_owned(),
        publisher: None,
        created: None,
        volume: None,
    });
    for (number, midi) in [
        (1, km_song::testing::soft_karaoke()),
        (2, km_song::testing::lyric_events()),
    ] {
        builder
            .add(
                km_kmpkg::SongEntry {
                    number,
                    kind: km_kmpkg::SongKind::Midi,
                    title: format!("Song {number}"),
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
                midi,
            )
            .expect("add a song");
    }
    builder.write(&path).expect("write the package");
    path
}

fn an_installer() -> Installer {
    Installer::new(Library::open_in_memory().expect("a catalog"))
}

fn installed_ids(installer: &Installer) -> Vec<String> {
    installer
        .lock_library()
        .packages()
        .expect("list")
        .into_iter()
        .map(|package| package.id)
        .collect()
}

/// A scan installs what the folder holds, in the bank each package asks for, and writes it down.
#[test]
fn a_scan_installs_the_folder_and_records_each_bank() {
    let scratch = Scratch::new("install-scan");
    let host = TestHost::new(scratch.join("packages"));
    std::fs::create_dir_all(&host.dir).expect("the folder");
    a_package(&host.dir, "vol1.kmpkg", VOL1);
    a_package(&host.dir, "vol2.kmpkg", VOL2);

    let installer = an_installer();
    let report = installer.rescan(&host);
    assert_eq!(report.installed, 2);
    assert_eq!(report.problems, 0);
    assert_eq!(installed_ids(&installer).len(), 2);

    let wanted = km_kmpkg::PackageMeta::suggested_bank(VOL1);
    assert_eq!(host.recorded_bank(VOL1), Some(wanted));
    let bank = installer
        .lock_library()
        .bank_of(VOL1)
        .expect("read");
    assert_eq!(bank, Some(wanted), "the catalog and the record agree");
}

/// A file taken out of the folder loses its rows at the next scan, and keeps its bank.
#[test]
fn a_file_taken_away_is_dropped_and_keeps_its_reservation() {
    let scratch = Scratch::new("install-reconcile");
    let host = TestHost::new(scratch.join("packages"));
    std::fs::create_dir_all(&host.dir).expect("the folder");
    let gone = a_package(&host.dir, "vol1.kmpkg", VOL1);
    a_package(&host.dir, "vol2.kmpkg", VOL2);

    let installer = an_installer();
    installer.rescan(&host);
    std::fs::remove_file(&gone).expect("take one away");

    let report = installer.rescan(&host);
    assert_eq!(report.removed, vec![VOL1.to_owned()]);
    assert_eq!(installed_ids(&installer), vec![VOL2.to_owned()]);
    assert!(
        host.recorded_bank(VOL1).is_some(),
        "a package that merely stopped being found comes back with the same numbers"
    );
}

/// While the host is busy, a missing package is deferred rather than dropped.
#[test]
fn a_busy_host_keeps_a_missing_package_until_it_is_idle() {
    let scratch = Scratch::new("install-busy");
    let host = TestHost::new(scratch.join("packages"));
    std::fs::create_dir_all(&host.dir).expect("the folder");
    let gone = a_package(&host.dir, "vol1.kmpkg", VOL1);

    let installer = an_installer();
    installer.rescan(&host);
    std::fs::remove_file(&gone).expect("take it away");

    host.busy.store(true, Ordering::Relaxed);
    let report = installer.rescan(&host);
    assert!(report.removed.is_empty());
    assert_eq!(report.deferred, vec![VOL1.to_owned()]);
    assert_eq!(installed_ids(&installer).len(), 1);

    host.busy.store(false, Ordering::Relaxed);
    let report = installer.rescan(&host);
    assert_eq!(report.removed, vec![VOL1.to_owned()]);
}

/// A recorded bank wins over the one the package asks for, and a recorded 0 does not.
#[test]
fn a_recorded_bank_is_kept_and_a_recorded_zero_is_not() {
    let scratch = Scratch::new("install-recorded");
    let host = TestHost::new(scratch.join("packages"));
    let installer = an_installer();

    host.record_bank(VOL1, 42);
    assert_eq!(installer.ensure_bank(&host, VOL1, 500), Ok(42));

    host.record_bank(VOL2, 0);
    assert_eq!(installer.ensure_bank(&host, VOL2, 500), Ok(500));
    assert_eq!(host.recorded_bank(VOL2), Some(500));
}

/// A file that will not open is a problem with its reason, and deleting it clears the problem.
#[test]
fn a_refused_file_is_a_problem_until_it_is_deleted() {
    let scratch = Scratch::new("install-problem");
    let host = TestHost::new(scratch.join("packages"));
    std::fs::create_dir_all(&host.dir).expect("the folder");
    let broken = host.dir.join("broken.kmpkg");
    std::fs::write(&broken, b"not a zip").expect("a broken file");

    let installer = an_installer();
    let report = installer.rescan(&host);
    assert_eq!(report.problems, 1);
    let problem = installer.problems().pop().expect("one problem");
    assert!(
        !problem.reason.starts_with(&problem.path),
        "the reason does not repeat the path: {}",
        problem.reason
    );

    installer
        .delete_problem_file(&host, &problem.id())
        .expect("deleted");
    assert!(!broken.exists());
    assert!(installer.problems().is_empty());
}

/// Uninstalling deletes the file, the rows and the bank, and refuses a file the host does not own.
#[test]
fn an_uninstall_takes_the_file_the_rows_and_the_bank() {
    let scratch = Scratch::new("install-uninstall");
    let host = TestHost::new(scratch.join("packages"));
    std::fs::create_dir_all(&host.dir).expect("the folder");
    let file = a_package(&host.dir, "vol1.kmpkg", VOL1);
    let elsewhere = a_package(scratch.path(), "vol2.kmpkg", VOL2);

    let installer = an_installer();
    installer.rescan(&host);
    installer.install(&host, &elsewhere).expect("install by path");

    assert!(matches!(
        installer.uninstall(&host, VOL2),
        Err(CatalogError::Rejected(_))
    ));
    assert!(elsewhere.exists(), "a refusal deletes nothing");

    assert_eq!(installer.uninstall(&host, VOL1), Ok(2));
    assert!(!file.exists());
    assert_eq!(host.recorded_bank(VOL1), None);
    assert!(matches!(
        installer.uninstall(&host, VOL1),
        Err(CatalogError::NotFound(_))
    ));
}

/// Moving a bank is refused while busy, and moves the songs when idle.
#[test]
fn a_bank_moves_only_while_the_host_is_idle() {
    let scratch = Scratch::new("install-move");
    let host = TestHost::new(scratch.join("packages"));
    std::fs::create_dir_all(&host.dir).expect("the folder");
    a_package(&host.dir, "vol1.kmpkg", VOL1);

    let installer = an_installer();
    installer.rescan(&host);

    host.busy.store(true, Ordering::Relaxed);
    assert!(matches!(
        installer.set_package_bank(&host, VOL1, 7),
        Err(CatalogError::Unavailable(_))
    ));

    host.busy.store(false, Ordering::Relaxed);
    assert_eq!(installer.set_package_bank(&host, VOL1, 7), Ok(2));
    assert_eq!(host.recorded_bank(VOL1), Some(7));
    let code = SongCode::in_bank(7, 1).expect("a code");
    let (row, _) = installer
        .package_for(&host, code)
        .expect("read")
        .expect("found in its new bank");
    assert_eq!(row.package_id, VOL1);
}
