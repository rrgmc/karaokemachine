//! What the folders hold, and which of it to install this pass.
//!
//! The deciding half of a scan, kept apart from the installing so it can be tested against a real
//! directory or a path-to-id map with no catalog and no host.

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use km_kmpkg::Package;

/// A path canonicalised, without the Windows long-path prefix.
///
/// `canonicalize` on Windows returns the extended-length form, `\\?\C:\…`. It is a valid path and
/// every API accepts it, but `settings.json` is hand-edited, and a path nobody recognizes invites
/// somebody to "fix" it into something that no longer matches. Stripped back to the plain form.
pub fn tidy(path: &Path) -> PathBuf {
    let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let text = canonical.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(plain) => PathBuf::from(plain),
        None => canonical,
    }
}

/// The packages sitting in `dir`, in the order they should be installed.
///
/// Creates the folder when it is missing, and says so rather than failing when it cannot: a machine
/// with nowhere to drop packages is still a machine, and every other route to installing one still
/// works.
///
/// **Sorted by file name, and that sort carries the whole stability guarantee on its own.** Two
/// packages claiming one song number is not a collision (see `Number collisions are impossible, not
/// refused`), so install order does not decide what the catalog holds. What it does decide is which
/// of two packages wanting one bank keeps it and which takes the next, so an unsorted scan gives the
/// same folder different numbers on two starts — a printed book going stale for no reason anybody
/// could see. Nothing else holds this up. Paths go through [`tidy`], because the spelling the
/// catalog stored need not match the one a directory walk produces.
///
/// **This answers *what is in the folder*, and nothing else.** Deciding what to skip is
/// [`startup_plan`]'s job, because the only honest answer is by package **id** rather than by path —
/// the same file can be in two folders under two names — and that needs a manifest opened, which is
/// exactly the work this function exists to stay out of.
pub fn packages_to_install(dir: &Path) -> Vec<PathBuf> {
    if let Err(error) = std::fs::create_dir_all(dir) {
        tracing::warn!(
            dir = %dir.display(),
            %error,
            "could not make the packages folder; nothing will be picked up from it"
        );
        return Vec::new();
    }

    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => {
            tracing::warn!(dir = %dir.display(), %error, "could not read the packages folder");
            return Vec::new();
        }
    };

    let mut found: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && is_package(path))
        .map(|path| tidy(&path))
        .collect();

    // By file name rather than by full path: they all share a parent, so the parent contributes
    // nothing but would drag platform path separators into the ordering.
    found.sort_by(|left, right| left.file_name().cmp(&right.file_name()));
    found.dedup();
    found
}

/// Whether a path names a package, by extension and ignoring case.
///
/// Case-insensitive because the folder is somewhere a person copies files into, and Windows will
/// hand back whatever case the copy had.
fn is_package(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("kmpkg"))
}

/// A package's id, for the scan's deduplication. `None` if the file will not open.
///
/// Costs one zip central-directory seek and one manifest parse per candidate, which is nothing
/// beside indexing the songs — and a good deal less than indexing them twice.
pub(crate) fn package_id_of(path: &Path) -> Option<String> {
    Package::open(path)
        .ok()
        .map(|package| package.manifest().package.id.clone())
}

/// Which candidates to install this pass, in order, each package only once.
///
/// **Deduplicated by package id, not by path**, and that is the whole reason this exists. Nothing is
/// remembered between starts, so deduplicating by path would be cheaper and would miss the case that
/// actually happens: **one package present twice under two names**, in the packages folder and in a
/// `package_dirs` folder, or as one of the `-2` copies the machine's drop handling mints.
/// [`km_catalog::Library::install`] replaces by id, so installing it twice is *correct* and merely
/// re-indexes a four-thousand-song package for nothing, at every start, invisibly: the digest check
/// means it does not even register as a catalog version move.
///
/// Paths are deduplicated too, ahead of the ids, because it is free and it catches the same file
/// named twice — an entry the host names by hand that is also in a scanned folder, or two folders
/// that are the same folder. Both sides go through [`tidy`].
///
/// A candidate whose id cannot be read is **kept rather than dropped**, so it reaches the install
/// and fails there — one place records a fault, and it is the one that puts it in front of somebody.
///
/// **The order offered is the order of precedence.** Whatever is offered first wins a collision, so
/// the host's named files come before the scan and its own folder before anybody else's.
pub fn startup_plan(
    candidates: impl IntoIterator<Item = PathBuf>,
    id_of: impl Fn(&Path) -> Option<String>,
) -> Vec<PathBuf> {
    let mut seen_paths: HashSet<PathBuf> = HashSet::new();
    let mut seen_ids: BTreeSet<String> = BTreeSet::new();
    let mut plan: Vec<PathBuf> = Vec::new();

    for path in candidates {
        if !seen_paths.insert(tidy(&path)) {
            continue;
        }
        if let Some(id) = id_of(&path)
            && !seen_ids.insert(id.clone())
        {
            tracing::info!(
                package = %id,
                path = %path.display(),
                "skipping a second copy of a package already offered this pass"
            );
            continue;
        }
        plan.push(path);
    }

    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    use km_testkit::Scratch;

    /// Makes an empty file, which is all the scan looks at — it reads names, never contents.
    fn touch(path: &Path) {
        std::fs::write(path, b"").expect("write a file");
    }

    #[test]
    fn a_tidied_path_is_absolute_and_free_of_the_windows_long_path_prefix() {
        // `Cargo.toml` exists relative to the crate, so this exercises the canonicalising branch.
        let tidied = tidy(Path::new("Cargo.toml"));
        assert!(tidied.is_absolute());
        assert!(
            !tidied.to_string_lossy().starts_with(r"\\?\"),
            "settings.json is hand-edited; {} would invite somebody to 'fix' it",
            tidied.display()
        );
        assert!(tidied.ends_with("Cargo.toml"));
    }

    #[test]
    fn a_path_that_does_not_exist_is_left_as_it_was() {
        // Canonicalising fails, and inventing an absolute path would be worse than keeping what the
        // caller said.
        let given = Path::new("no/such/package.kmpkg");
        assert_eq!(tidy(given), given.to_path_buf());
    }

    #[test]
    fn a_folder_that_is_not_there_is_made_rather_than_being_an_error() {
        let scratch = Scratch::new("install-packages-missing");
        let dir = scratch.join("packages");
        assert_eq!(packages_to_install(&dir), Vec::<PathBuf>::new());
        assert!(dir.is_dir(), "the scan should have made it");
    }

    #[test]
    fn only_packages_are_picked_up_and_the_order_is_by_name() {
        let scratch = Scratch::new("install-packages-order");
        let dir = scratch.join("packages");
        std::fs::create_dir_all(&dir).expect("the folder");
        // Made out of order, so a scan that just returned what the filesystem said would be caught
        // on at least one platform.
        touch(&dir.join("vol2.kmpkg"));
        touch(&dir.join("vol1.kmpkg"));
        // Neither of these is a package: one is the wrong extension, and the other is what the
        // curation tool leaves beside a build.
        touch(&dir.join("notes.txt"));
        touch(&dir.join("vol1.kmpkg.bak"));
        // A directory is never a package, whatever it is called. Nothing puts one beside a package
        // any more — media lives inside the `.kmpkg` — but a folder somebody made by hand, or left
        // behind by an interrupted copy, must still be passed over rather than opened.
        std::fs::create_dir_all(dir.join("vol1.kmpkg.d")).expect("a stray directory");

        let found = packages_to_install(&dir);
        let names: Vec<_> = found
            .iter()
            .map(|path| {
                path.file_name()
                    .expect("a name")
                    .to_string_lossy()
                    .to_string()
            })
            .collect();
        assert_eq!(names, vec!["vol1.kmpkg", "vol2.kmpkg"]);
        assert!(
            found.iter().all(|path| path.is_absolute()),
            "install takes a path, not a name: {found:?}"
        );
    }

    #[test]
    fn the_extension_is_matched_whatever_case_it_was_copied_in() {
        // The folder is somewhere a person copies files into, and Windows hands back whatever case
        // the copy had.
        let scratch = Scratch::new("install-packages-case");
        let dir = scratch.join("packages");
        std::fs::create_dir_all(&dir).expect("the folder");
        touch(&dir.join("SHOUTED.KMPKG"));
        assert_eq!(packages_to_install(&dir).len(), 1);
    }

    #[test]
    fn what_the_folder_holds_is_what_is_offered() {
        // Deduplication is by package **id** in `startup_plan`, because the same file can be in two
        // folders under two names; and an uninstall deletes the file, so there is nothing left to
        // keep out. This answers only what is in the folder.
        let scratch = Scratch::new("install-packages-folder-is-truth");
        let dir = scratch.join("packages");
        std::fs::create_dir_all(&dir).expect("the folder");
        let package = dir.join("vol1.kmpkg");
        touch(&package);
        assert_eq!(packages_to_install(&dir), vec![tidy(&package)]);
    }

    /// The same package under two names goes in once, and the copy that is skipped is the later one.
    ///
    /// This is the case a path-keyed dedupe cannot see, and it is the one that happens: one volume
    /// in the packages folder and the same volume in a `package_dirs` folder, or one of the `-2`
    /// copies the machine's drop handling mints. Installing it twice is *correct* and merely
    /// re-indexes every song in it for nothing, at every start, without saying so.
    #[test]
    fn the_same_package_under_two_names_is_installed_once() {
        let first = PathBuf::from(r"D:\tunes\karaoke\vol1.kmpkg");
        let second = PathBuf::from(r"D:\tunes\elsewhere\vol1-2.kmpkg");
        let plan = startup_plan(vec![first.clone(), second], |_| Some("vol1".to_owned()));
        assert_eq!(
            plan,
            vec![first],
            "the first spelling wins and the second is skipped"
        );
    }

    /// A named entry that the scan also finds installs once, not twice.
    ///
    /// Naming a file that is already in the packages folder is the easy mistake with that list, so
    /// it is an ordinary shape rather than a corner case.
    #[test]
    fn a_debug_path_that_is_also_in_the_packages_folder_is_installed_once() {
        let named = PathBuf::from(r"D:\tunes\karaoke\vol1.kmpkg");
        let plan = startup_plan(vec![named.clone(), named.clone()], |_| {
            Some("vol1".to_owned())
        });
        assert_eq!(plan, vec![named], "one path named twice is one package");
    }

    /// The named list is offered before the scan, so an entry there decides which copy installs.
    #[test]
    fn the_debug_list_goes_first_and_the_scan_cannot_displace_it() {
        let debug = PathBuf::from(r"D:\builds\vol1.kmpkg");
        let scanned = PathBuf::from(r"D:\tunes\karaoke\vol1.kmpkg");
        let plan = startup_plan(vec![debug.clone(), scanned], |_| Some("vol1".to_owned()));
        assert_eq!(plan, vec![debug]);
    }

    /// A file that will not open is still offered, so that one place records the fault.
    ///
    /// Dropping it here would lose it silently: the install is what turns a refusal into a problem
    /// somebody can see, and it cannot do that for something it never saw.
    #[test]
    fn a_package_that_will_not_open_is_still_offered() {
        let broken = PathBuf::from(r"D:\tunes\karaoke\truncated.kmpkg");
        let plan = startup_plan(vec![broken.clone()], |_| None);
        assert_eq!(plan, vec![broken]);
    }

    /// Two packages with different ids both go in — so the tests above are not passing vacuously.
    #[test]
    fn two_different_packages_both_install() {
        let first = PathBuf::from(r"D:\tunes\karaoke\vol1.kmpkg");
        let second = PathBuf::from(r"D:\tunes\karaoke\vol2.kmpkg");
        let plan = startup_plan(vec![first.clone(), second.clone()], |path| {
            Some(path.file_stem()?.to_string_lossy().into_owned())
        });
        assert_eq!(plan, vec![first, second]);
    }
}
