//! Taking a package file into a host's own packages folder.
//!
//! **One copy policy for every host.** The machine takes a package in from a drop, a double-click
//! and the upload route; the library takes one in from the same upload route. Both put it in the
//! folder they write to under the name its manifest decides, through a `.part` and a rename, and
//! sweep an older file of the same package away. A second copy of these rules is how two files of
//! one package come to sit in one folder.

use std::fs;
use std::path::{Path, PathBuf};

use km_kmpkg::Package;

use crate::scan::tidy;
use crate::{Host, reason_without_path};

/// How far the `-2`, `-3` suffixes go before a drop is refused for want of a name.
///
/// **Nearly unreachable, and kept for the case that is left.** A derived name carries the package's
/// id, so two *different* packages cannot ask for one file name any more. What can still sit at the
/// name is a file that will not open — which the startup scan already complains about, and which
/// taking the name of would both hide the complaint and destroy the file. Reaching thirty-two of
/// those is a folder somebody should look at rather than a case to handle silently.
pub const MAX_NAME_ATTEMPTS: u32 = 32;

/// Opens a package, asks whether it is welcome, and puts it in the host's write folder.
///
/// Returns where it landed **and what it calls itself**, because every caller needs the id and
/// opening the package a second time to get it would be reading a manifest twice for a string
/// already in hand. Nothing is installed here.
///
/// # Errors
///
/// A sentence, already stripped of the path: a file that will not open, a package the host will
/// not take, or a copy that failed.
pub fn adopt(host: &dyn Host, write_dir: &Path, path: &Path) -> Result<(PathBuf, String), String> {
    adopt_with(
        write_dir,
        &host.package_dirs(),
        &host.named_packages(),
        |package| host.admit(package),
        path,
    )
}

/// [`adopt`], for a caller that has the folder lists but no [`Host`] — the machine, when a
/// double-clicked `.kmpkg` reaches it before there is a machine at all.
///
/// # Errors
///
/// As [`adopt`].
pub fn adopt_with(
    write_dir: &Path,
    scanned: &[PathBuf],
    named: &[PathBuf],
    admit: impl FnOnce(&Package) -> Result<(), String>,
    path: &Path,
) -> Result<(PathBuf, String), String> {
    // Opened before anything is copied. A file that will not open is refused here for the price of
    // reading its manifest, rather than after a gigabyte has been copied into the packages folder
    // and left there for the next start to trip over.
    //
    // The same stripping the startup scan applies: `km_kmpkg::PackageError` names the file in every
    // variant it has, and one line cannot hold a Windows path twice.
    let (stem, id) = {
        let package = Package::open(path).map_err(|error| {
            reason_without_path(&path.display().to_string(), &error.to_string())
        })?;
        // Refused before the copy, as a file that will not open is. A linked package this host
        // will not take would otherwise sit in the packages folder and be reported at every start.
        admit(&package)?;
        let meta = &package.manifest().package;
        (meta.file_stem(), meta.id.clone())
    };
    let destination = place(write_dir, scanned, named, path, &stem, &id)?;
    Ok((destination, id))
}

/// Where a dropped package should live, copying it there if it is not already somewhere scanned.
///
/// Takes the folder lists rather than the host they come from — `dir` is the one folder a
/// copy goes into, `scanned` is every folder a restart would find it in, and `debug_packages` is
/// what the owner named by hand — so the naming, copying and sweeping rules can be tested against a
/// scratch directory instead of a whole machine.
///
/// `stem` is the package's own, from [`km_kmpkg::PackageMeta::file_stem`], and not the source
/// file's: what a file is called on the way in says nothing about which package is inside it.
pub fn place(
    dir: &Path,
    scanned: &[PathBuf],
    debug_packages: &[PathBuf],
    path: &Path,
    stem: &str,
    id: &str,
) -> Result<PathBuf, String> {
    // Already in a folder the machine scans — the owner's own packages folder, Android's shared one,
    // or a folder they named in `settings.package_dirs`. Copying it would produce a second file of
    // the same package for no reason, and a rescan would then find both. Left under whatever name it
    // has, too: the owner put it there, and renaming somebody's file where it lies is not what
    // taking a package in means.
    if scanned.iter().any(|dir| is_directly_inside(path, dir)) {
        return Ok(path.to_owned());
    }

    // The name is settled before the folder is made, so a placement that is going to be refused
    // leaves nothing behind — not even an empty folder somebody would later wonder about.
    let destination = free_name(dir, stem, id)?;
    fs::create_dir_all(dir)
        .map_err(|error| format!("the packages folder could not be created: {error}"))?;

    // Copied under a name the scanner ignores and then renamed, so that a copy interrupted halfway
    // — a full disk, an unplugged drive, the machine being closed — cannot leave something that
    // looks like a package in the folder the machine reads at every start.
    let partial = destination.with_extension("part");
    fs::copy(path, &partial).map_err(|error| {
        let _ = fs::remove_file(&partial);
        format!("it could not be copied into the packages folder: {error}")
    })?;
    fs::rename(&partial, &destination).map_err(|error| {
        let _ = fs::remove_file(&partial);
        format!("it could not be copied into the packages folder: {error}")
    })?;

    // After the new file is safely in place, never before: a sweep that ran first would take the
    // only copy away and then have the copy fail.
    sweep_superseded(dir, debug_packages, &destination, id);
    Ok(destination)
}

/// Removes any other file in the write folder holding the package that has just landed.
///
/// **The other half of a name the manifest decides.** A derived name means the ordinary case never
/// reaches here — a rebuild lands on its predecessor and there is nothing left over. What is left
/// over is a file from before this rule existed, or one delivered under a name of somebody else's
/// choosing, and leaving it would put two files of one package in the folder. That is not merely
/// untidy: the scan sorts by file name and keeps the first id it meets, so the *older* file would go
/// on being the installed one, silently and for ever.
///
/// **What it may take is narrow, and each bound answers a rule already in force.** Only `dir`, which
/// is the folder the machine writes to and therefore one it owns — never another entry in
/// `packages_dirs`, because a `package_dirs` folder is somewhere the owner keeps their own files.
/// Never the file just written. Never a file named in `debug.packages`, which is the one place an
/// owner names a single file and is not the machine's to remove. And never a file that will not
/// open, which is a standing fault the Problems tab reports and which taking away would hide.
///
/// At `warn` and one line each, matching the account the uninstall route keeps: this is the machine
/// destroying a file, and the log is the only record of it.
fn sweep_superseded(dir: &Path, debug_packages: &[PathBuf], keep: &Path, id: &str) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for path in entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && is_package(path))
    {
        if tidy(&path) == tidy(keep) {
            continue;
        }
        if debug_packages
            .iter()
            .any(|named| tidy(named) == tidy(&path))
        {
            continue;
        }
        if !km_kmpkg::Package::open(&path).is_ok_and(|held| held.manifest().package.id == id) {
            continue;
        }
        match fs::remove_file(&path) {
            Ok(()) => tracing::warn!(
                package = %id,
                superseded = %file_name(&path),
                kept = %file_name(keep),
                "deleting an older file of a package that has just been installed again"
            ),
            // Not an error the install fails on: the package went in, and what is left is a second
            // file of it that the next start will skip. Saying so is the whole of what can be done.
            Err(error) => tracing::warn!(
                package = %id,
                superseded = %file_name(&path),
                %error,
                "could not delete an older file of a package that has just been installed again"
            ),
        }
    }
}

/// A name in the packages folder that does not take somebody else's file.
///
/// The package's derived name first. If something is already there under it, that file is opened:
/// the same id is the same package and this is an upgrade, so its file is replaced — which is what
/// makes rebuilding a volume and installing it again do the obvious thing, whatever the rebuilt file
/// was called.
///
/// Anything else at that name gets stepped over to `-2`, `-3` and so on. Two *different* packages
/// can no longer arrive here, the id being part of the name, so what this is left guarding is a file
/// that will not open — see [`MAX_NAME_ATTEMPTS`].
fn free_name(dir: &Path, stem: &str, id: &str) -> Result<PathBuf, String> {
    // The stem is built from the manifest, so it is the package's word for where its own file
    // should go. `Manifest::problems` refuses an id that is not a name and `file_stem` folds one
    // anyway, which makes this unreachable through either route in — and it is here because this
    // is the line that joins, and a guard at the join survives a caller that stops doing both.
    if !km_kmpkg::is_safe_name(stem) {
        return Err(format!(
            "{stem:?} is not a name a package's file can be called, so it will not be written"
        ));
    }
    for attempt in 1..=MAX_NAME_ATTEMPTS {
        let candidate = if attempt == 1 {
            dir.join(format!("{stem}.kmpkg"))
        } else {
            dir.join(format!("{stem}-{attempt}.kmpkg"))
        };
        if !candidate.exists() {
            return Ok(candidate);
        }
        // An unreadable file already sitting there is not something to overwrite either: it is a
        // fault the startup scan already complains about, and taking its name would hide it.
        if km_kmpkg::Package::open(&candidate).is_ok_and(|held| held.manifest().package.id == id) {
            return Ok(candidate);
        }
    }
    Err(format!(
        "the packages folder already has {MAX_NAME_ATTEMPTS} files named \"{stem}\" that are not \
         this package"
    ))
}

/// Whether a file sits directly in this folder, rather than merely below it.
///
/// Directly, because that is all [`crate::packages_to_install`] scans: a package two
/// folders down inside the packages folder is not installed by a restart, so leaving it where it is
/// would make a drop work once and never again.
///
/// **Both sides go through [`tidy`]**, as every other comparison of these paths
/// does, and it stopped being cosmetic when [`place`] gained a second caller in the API route. A
/// raw comparison is wrong wherever the two spellings differ but name one directory — a symlinked
/// home on the appliance, macOS resolving `/var` to `/private/var`, a Windows 8.3 short name — and
/// the failure it produces is expensive rather than obvious: `place` decides the file is *not* in
/// the folder, `free_name` hands back the same-id file already sitting there, and the copy then
/// writes the archive **onto itself** through a `.part`. That "works" while moving twenty gigabytes
/// for nothing, and on a nearly full disk it fails instead.
fn is_directly_inside(path: &Path, dir: &Path) -> bool {
    tidy(path)
        .parent()
        .is_some_and(|parent| parent == tidy(dir))
}

/// Whether a path names a package, by extension and ignoring case.
///
/// The same test [`crate::packages_to_install`] applies to the packages folder, and case-insensitive for the
/// same reason: this is a file somebody dragged out of a file manager, and Windows hands back
/// whatever case the copy happened to have.
pub fn is_package(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("kmpkg"))
}

/// The file's name, for a message that has no room for its path.
fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("that file")
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    use km_testkit::Scratch;

    #[test]
    fn only_a_kmpkg_is_a_package() {
        assert!(is_package(Path::new("vol1.kmpkg")));
        // Windows hands back whatever case the copy had.
        assert!(is_package(Path::new("VOL1.KMPKG")));
        assert!(!is_package(Path::new("song.mid")));
        // The name a half-finished copy carries. It must not read as a package, or the very
        // precaution that keeps a broken copy out of the folder would put one in.
        assert!(!is_package(Path::new("vol1.part")));
        assert!(!is_package(Path::new("kmpkg")));
    }

    #[test]
    fn a_file_below_the_folder_is_not_in_it() {
        let dir = Path::new("/data/packages");
        assert!(is_directly_inside(Path::new("/data/packages/a.kmpkg"), dir));
        // The startup scan does not recurse, so neither may this: leaving a package one folder down
        // where it lies would install it once and never again.
        assert!(!is_directly_inside(
            Path::new("/data/packages/old/a.kmpkg"),
            dir
        ));
        assert!(!is_directly_inside(Path::new("/elsewhere/a.kmpkg"), dir));
    }

    /// One folder spelled two ways is one folder.
    ///
    /// Cheap to get wrong and expensive when it is: a raw comparison would decide the file is not in
    /// the folder, `free_name` would hand back the same-id file already there, and the copy would
    /// write the archive **onto itself** through a `.part` — moving twenty gigabytes for nothing, or
    /// failing outright on a nearly full disk. Real paths rather than invented ones, because `tidy`
    /// canonicalises and canonicalising only resolves something that exists.
    #[test]
    fn one_folder_spelled_two_ways_is_still_one_folder() {
        let scratch = Scratch::new("spellings");
        let dir = scratch.path().join("packages");
        std::fs::create_dir_all(&dir).expect("the folder");
        let package = dir.join("vol1.kmpkg");
        std::fs::write(&package, b"not really a package").expect("the file");

        // The same folder reached through a `.` component — the shape a caller assembling a path
        // from parts produces, and the cheapest stand-in for the platform spellings that cannot be
        // manufactured in a test: a symlinked home, macOS resolving `/var`, a Windows short name.
        let roundabout = dir.join(".");
        assert!(
            is_directly_inside(&package, &roundabout),
            "a second spelling of the folder must not read as a different folder"
        );
    }

    #[test]
    fn a_free_name_is_the_packages_own_when_nothing_is_there() {
        let scratch = Scratch::new("free");
        let chosen =
            free_name(scratch.path(), "brasil1-vol1", km_kmpkg::EXAMPLE_ID).expect("a name");
        assert_eq!(chosen, scratch.path().join("brasil1-vol1.kmpkg"));
    }

    #[test]
    fn a_file_at_that_name_that_is_not_the_same_package_is_stepped_over() {
        // The file here is not a package at all, so its id can never match the incoming one's —
        // which is the only case left now that the name carries the id, and it is somebody's file
        // that this must not take the name of. The startup scan already complains about an
        // unreadable package; overwriting it would silence the complaint and destroy the file in one
        // go.
        let scratch = Scratch::new("collide");
        fs::write(scratch.path().join("brasil1-vol1.kmpkg"), b"not a package").expect("write");
        let chosen =
            free_name(scratch.path(), "brasil1-vol1", km_kmpkg::EXAMPLE_ID).expect("a name");
        assert_eq!(chosen, scratch.path().join("brasil1-vol1-2.kmpkg"));
    }

    #[test]
    fn names_run_out_rather_than_looping_for_ever() {
        let scratch = Scratch::new("full");
        fs::write(scratch.path().join("brasil1-vol1.kmpkg"), b"x").expect("write");
        for attempt in 2..=MAX_NAME_ATTEMPTS {
            fs::write(
                scratch.path().join(format!("brasil1-vol1-{attempt}.kmpkg")),
                b"x",
            )
            .expect("write");
        }
        assert!(
            free_name(scratch.path(), "brasil1-vol1", km_kmpkg::EXAMPLE_ID).is_err(),
            "a folder holding every name should be reported rather than searched for ever"
        );
    }

    /// Writes a real one-song package, so the id comparison is made against a manifest rather than
    /// against a stub that could agree with the code while the code was wrong.
    fn write_package(path: &Path, id: &str) {
        write_named_package(path, id, "Vol 1", "1.0.0");
    }

    /// The file name the machine gives a package of this name and id.
    ///
    /// Asked of `km_kmpkg` rather than spelled out, so a test cannot go on passing against a rule
    /// the placement code no longer follows.
    fn stem_of(id: &str, name: &str) -> String {
        km_kmpkg::PackageMeta {
            id: id.to_owned(),
            name: name.to_owned(),
            version: "1.0.0".to_owned(),
            publisher: None,
            created: None,
            volume: None,
        }
        .file_stem()
    }

    fn write_named_package(path: &Path, id: &str, name: &str, version: &str) {
        let mut builder = km_kmpkg::PackageBuilder::new(km_kmpkg::PackageMeta {
            id: id.to_owned(),
            name: name.to_owned(),
            version: version.to_owned(),
            publisher: None,
            created: None,
            volume: None,
        });
        builder
            .add(
                km_kmpkg::SongEntry {
                    number: 1,
                    kind: km_kmpkg::SongKind::Midi,
                    title: "A Song".to_owned(),
                    artist: None,
                    language: Some("und".to_owned()),
                    file: String::new(),
                    duration_ms: 1_000,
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
                    content_hash: None,
                    edited: Vec::new(),
                },
                km_song::testing::soft_karaoke(),
            )
            .expect("add the song");
        builder.write(path).expect("write the package");
    }

    /// What is in a folder, by file name, sorted so an assertion reads the same on every platform.
    fn listing(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .expect("read")
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_package_already_in_a_scanned_folder_is_installed_where_it_lies() {
        // Copying it would leave two files of one package in the folder, and the next start would
        // find both. It keeps the name it has, too: the owner put it there.
        let scratch = Scratch::new("in-place");
        let dir = scratch.path().join("packages");
        fs::create_dir_all(&dir).expect("the packages folder");
        let source = dir.join("whatever-they-called-it.kmpkg");
        write_package(&source, km_kmpkg::EXAMPLE_ID);

        let chosen = place(
            &dir,
            std::slice::from_ref(&dir),
            &[],
            &source,
            &stem_of(km_kmpkg::EXAMPLE_ID, "Vol 1"),
            km_kmpkg::EXAMPLE_ID,
        )
        .expect("a destination");
        assert_eq!(chosen, source);
        assert_eq!(listing(&dir).len(), 1, "nothing was copied");
    }

    /// A package names the file it is installed as, so the name is somebody else's to choose.
    ///
    /// **Asserted by where the file went, not by whether an error came back.** A refusal that still
    /// wrote the file would pass a test that only read the `Result`, and writing the file is the
    /// whole of the harm — the machine takes a package from the operating system before anybody has
    /// typed a password.
    #[test]
    fn a_stem_that_would_leave_the_packages_folder_writes_nothing() {
        let scratch = Scratch::new("escaping-stem");
        let dir = scratch.path().join("data").join("packages");
        let elsewhere = scratch.path().join("downloads");
        fs::create_dir_all(&elsewhere).expect("the downloads folder");
        let source = elsewhere.join("innocent.kmpkg");
        write_package(&source, km_kmpkg::EXAMPLE_ID);

        // What the manifest would have to say for the file to land outside. Passed to `place`
        // directly, because the two gates before it — `problems` and `file_stem` — each already
        // stop this, and what is under test is the line that joins.
        for stem in [
            "../../../../evil",
            "..\\..\\evil",
            "/etc/cron.d/evil",
            "D:\\tunes\\evil",
            "vol1/../../evil",
            "..",
            "",
        ] {
            let outcome = place(
                &dir,
                std::slice::from_ref(&dir),
                &[],
                &source,
                stem,
                km_kmpkg::EXAMPLE_ID,
            );
            assert!(
                outcome.is_err(),
                "{stem:?} must not be joined onto the packages folder"
            );
        }

        // The scratch folder holds the download and nothing else: no `evil.kmpkg` beside it, no
        // `.part` left behind, and no packages folder brought into being by a refused write.
        let mut left: Vec<String> = fs::read_dir(scratch.path())
            .expect("the scratch folder")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into()
            })
            .collect();
        left.sort();
        assert_eq!(
            left,
            vec!["downloads".to_owned()],
            "a refused placement wrote something"
        );
        assert_eq!(
            listing(&elsewhere).len(),
            1,
            "the file that was handed in is all that is there"
        );
    }

    /// The name on the way in decides nothing; the manifest does.
    #[test]
    fn a_package_is_stored_under_the_name_its_manifest_implies() {
        let scratch = Scratch::new("copy-in");
        let dir = scratch.path().join("packages");
        let elsewhere = scratch.path().join("downloads");
        fs::create_dir_all(&elsewhere).expect("the downloads folder");
        let source = elsewhere.join("brasil1-1.0.0.kmpkg");
        write_named_package(&source, "1f4a9c8e2b7d0356", "Brasil Volume 1", "1.0.0");

        let chosen = place(
            &dir,
            std::slice::from_ref(&dir),
            &[],
            &source,
            &stem_of("1f4a9c8e2b7d0356", "Brasil Volume 1"),
            "1f4a9c8e2b7d0356",
        )
        .expect("a destination");
        assert_eq!(
            chosen,
            dir.join("brasil-volume-1-1f4a9c8e2b7d0356.kmpkg"),
            "the built file's name must not reach the packages folder"
        );
        assert!(source.exists(), "the owner's own copy is left alone");
        // The `.part` name exists so an interrupted copy is never mistaken for a package. A
        // completed one must not leave it behind.
        assert_eq!(
            listing(&dir),
            vec!["brasil-volume-1-1f4a9c8e2b7d0356.kmpkg".to_owned()]
        );
    }

    /// **The case this naming rule exists for.**
    ///
    /// A rebuild carries a new version and therefore a new file name, and it still has to land on
    /// the file it replaces. Under the old rule — the source file's own stem — the two names
    /// differed, so the folder kept both and the scan went on serving whichever sorted first, which
    /// is the older one.
    #[test]
    fn a_rebuild_under_a_new_file_name_still_replaces_its_predecessor() {
        let scratch = Scratch::new("upgrade");
        let dir = scratch.path().join("packages");
        fs::create_dir_all(&dir).expect("the packages folder");
        let stem = stem_of("1f4a9c8e2b7d0356", "Brasil Volume 1");
        write_named_package(
            &dir.join(format!("{stem}.kmpkg")),
            "1f4a9c8e2b7d0356",
            "Brasil Volume 1",
            "1.0.0",
        );

        let elsewhere = scratch.path().join("downloads");
        fs::create_dir_all(&elsewhere).expect("the downloads folder");
        let source = elsewhere.join("brasil1-1.0.1.kmpkg");
        write_named_package(&source, "1f4a9c8e2b7d0356", "Brasil Volume 1", "1.0.1");

        let chosen = place(
            &dir,
            std::slice::from_ref(&dir),
            &[],
            &source,
            &stem,
            "1f4a9c8e2b7d0356",
        )
        .expect("a destination");
        assert_eq!(chosen, dir.join(format!("{stem}.kmpkg")));
        assert_eq!(listing(&dir), vec![format!("{stem}.kmpkg")]);
        assert_eq!(
            km_kmpkg::Package::open(&chosen)
                .expect("a package")
                .manifest()
                .package
                .version,
            "1.0.1",
            "the file in the folder must be the build that just arrived"
        );
    }

    #[test]
    fn two_different_packages_of_one_name_get_two_files_and_no_ladder() {
        // Two volumes both called `Vol 1` — different packages that happen to share a name. The id
        // in the file name is what keeps them apart, so neither has to step over the other.
        let scratch = Scratch::new("collide-real");
        let dir = scratch.path().join("packages");
        fs::create_dir_all(&dir).expect("the packages folder");
        let held = stem_of("a1b2c3d4e5f60789", "Vol 1");
        write_named_package(
            &dir.join(format!("{held}.kmpkg")),
            "a1b2c3d4e5f60789",
            "Vol 1",
            "1.0.0",
        );

        let elsewhere = scratch.path().join("downloads");
        fs::create_dir_all(&elsewhere).expect("the downloads folder");
        let source = elsewhere.join("vol1.kmpkg");
        write_named_package(&source, "0987f6e5d4c3b2a1", "Vol 1", "1.0.0");

        let incoming = stem_of("0987f6e5d4c3b2a1", "Vol 1");
        let chosen = place(
            &dir,
            std::slice::from_ref(&dir),
            &[],
            &source,
            &incoming,
            "0987f6e5d4c3b2a1",
        )
        .expect("a destination");
        assert_eq!(chosen, dir.join(format!("{incoming}.kmpkg")));
        assert!(
            !incoming.contains("-2"),
            "the ladder has nothing to do here: {incoming}"
        );
        assert_eq!(
            km_kmpkg::Package::open(dir.join(format!("{held}.kmpkg")))
                .expect("still a package")
                .manifest()
                .package
                .id,
            "a1b2c3d4e5f60789",
            "the package that was there is untouched"
        );
    }

    /// The sweep is what keeps a folder honest across the change of rule.
    ///
    /// A folder holding a package under a name from before this rule existed would otherwise keep
    /// both files, and the scan takes the first by name — which is as likely as not the older one.
    #[test]
    fn an_older_file_of_the_same_package_is_swept_out_of_the_write_folder() {
        let scratch = Scratch::new("sweep");
        let dir = scratch.path().join("packages");
        fs::create_dir_all(&dir).expect("the packages folder");
        // The name the builder used to write, which sorts before any slugged name beginning with a
        // letter — so leaving it is not a tidiness problem but a wrong-version-served one.
        write_named_package(
            &dir.join("1f4a9c8e2b7d0356.kmpkg"),
            "1f4a9c8e2b7d0356",
            "Brasil Volume 1",
            "1.0.0",
        );

        let elsewhere = scratch.path().join("downloads");
        fs::create_dir_all(&elsewhere).expect("the downloads folder");
        let source = elsewhere.join("brasil1-1.0.1.kmpkg");
        write_named_package(&source, "1f4a9c8e2b7d0356", "Brasil Volume 1", "1.0.1");

        let stem = stem_of("1f4a9c8e2b7d0356", "Brasil Volume 1");
        let chosen = place(
            &dir,
            std::slice::from_ref(&dir),
            &[],
            &source,
            &stem,
            "1f4a9c8e2b7d0356",
        )
        .expect("a destination");
        assert_eq!(chosen, dir.join(format!("{stem}.kmpkg")));
        assert_eq!(
            listing(&dir),
            vec![format!("{stem}.kmpkg")],
            "the file from before the rule must not be left behind"
        );
    }

    /// What the sweep may not take: another package, another folder, and a file the owner named.
    #[test]
    fn the_sweep_leaves_alone_what_is_not_the_machines_to_remove() {
        let scratch = Scratch::new("sweep-guards");
        let dir = scratch.path().join("packages");
        let theirs = scratch.path().join("their-packages");
        fs::create_dir_all(&dir).expect("the packages folder");
        fs::create_dir_all(&theirs).expect("their folder");

        // Same package, in a folder the machine only scans. Somewhere the owner keeps their own
        // files is not somewhere the machine deletes from.
        write_named_package(
            &theirs.join("old-copy.kmpkg"),
            "1f4a9c8e2b7d0356",
            "Brasil Volume 1",
            "1.0.0",
        );
        // Same package, in the write folder, but named in `debug.packages`. The one place an owner
        // names a single file, and not the machine's to remove.
        let named = dir.join("named-by-hand.kmpkg");
        write_named_package(&named, "1f4a9c8e2b7d0356", "Brasil Volume 1", "1.0.0");
        // A different package, which the sweep has no business touching at all.
        write_named_package(
            &dir.join("someone-else.kmpkg"),
            "0987f6e5d4c3b2a1",
            "Italia",
            "1.0.0",
        );

        let elsewhere = scratch.path().join("downloads");
        fs::create_dir_all(&elsewhere).expect("the downloads folder");
        let source = elsewhere.join("brasil1-1.0.1.kmpkg");
        write_named_package(&source, "1f4a9c8e2b7d0356", "Brasil Volume 1", "1.0.1");

        let stem = stem_of("1f4a9c8e2b7d0356", "Brasil Volume 1");
        place(
            &dir,
            &[dir.clone(), theirs.clone()],
            std::slice::from_ref(&named),
            &source,
            &stem,
            "1f4a9c8e2b7d0356",
        )
        .expect("a destination");

        assert_eq!(
            listing(&dir),
            vec![
                format!("{stem}.kmpkg"),
                "named-by-hand.kmpkg".to_owned(),
                "someone-else.kmpkg".to_owned(),
            ]
        );
        assert_eq!(listing(&theirs), vec!["old-copy.kmpkg".to_owned()]);
    }

    /// A file that will not open is a standing fault, and taking it away would hide it.
    #[test]
    fn the_sweep_leaves_a_file_it_cannot_read() {
        let scratch = Scratch::new("sweep-unreadable");
        let dir = scratch.path().join("packages");
        fs::create_dir_all(&dir).expect("the packages folder");
        fs::write(dir.join("broken.kmpkg"), b"not a package").expect("write");

        let elsewhere = scratch.path().join("downloads");
        fs::create_dir_all(&elsewhere).expect("the downloads folder");
        let source = elsewhere.join("vol1.kmpkg");
        write_package(&source, km_kmpkg::EXAMPLE_ID);

        let stem = stem_of(km_kmpkg::EXAMPLE_ID, "Vol 1");
        place(
            &dir,
            std::slice::from_ref(&dir),
            &[],
            &source,
            &stem,
            km_kmpkg::EXAMPLE_ID,
        )
        .expect("a destination");
        assert_eq!(
            listing(&dir),
            vec!["broken.kmpkg".to_owned(), format!("{stem}.kmpkg")]
        );
    }
}
