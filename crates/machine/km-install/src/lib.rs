//! Installing song packages into a catalog: the folder scan, the install, bank allocation and the
//! reconcile.
//!
//! **Two hosts, one implementation.** The machine installs from its own folders, and the library
//! server (`km-library`) will install from its folders for every machine in the house. Both need
//! the same scan, the same bank rule and the same reconcile, so that a package numbered by one is
//! numbered the same by the other. The library cannot depend on the machine's crate, which links
//! SDL and the audio engine, so this crate holds the part they share and takes nothing of either.
//! See `The library assigns the banks` in `docs/decisions/library.md`.
//!
//! **What the host keeps is behind [`Host`]**, and it is small: where a bank is written down, which
//! folders are scanned and which files are named by hand, whether a linked package is welcome,
//! whether something is playing, and which files are the host's to delete. The machine answers
//! from its `settings.json`, its `Paths` and its queue.
//!
//! **Locking.** Three mutexes — the catalog, the open archives and the refused files — and the rule
//! the machine already kept: never hold more than one at a time. **No [`Host`] method is called
//! while any of them is held**, so a host may take its own locks inside one, as the machine's do.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use km_api::machine::{CatalogError, PackageProblem, RescanReport};
use km_catalog::{CatalogSong, InstallReport, Library, LibraryError};
use km_kmpkg::Package;
use km_songcode::SongCode;

mod bank;
mod place;
mod scan;
mod served;
pub mod wallpapers;

pub use bank::choose_bank;
pub use place::{MAX_NAME_ATTEMPTS, adopt, adopt_with, is_package, place};
pub use scan::{packages_to_install, startup_plan, tidy};
pub use served::{CatalogHost, Change, HostCatalog, warn_if_damaged};

/// What an [`Installer`] asks of whoever runs it.
///
/// Every method is called with none of the installer's own locks held.
pub trait Host {
    /// Files to install ahead of every folder, in order — the machine's `debug.packages`.
    ///
    /// First, because the order decides which file wins when two claim one bank, and a file named
    /// by hand is the one somebody is working on.
    fn named_packages(&self) -> Vec<PathBuf>;

    /// Every folder packages are scanned from, in the order they are scanned.
    ///
    /// **The order is load-bearing**: [`startup_plan`] resolves a collision in favor of whatever was
    /// offered first.
    fn package_dirs(&self) -> Vec<PathBuf>;

    /// The bank recorded for a package, if one has been decided.
    fn recorded_bank(&self, package_id: &str) -> Option<u16>;

    /// Every bank recorded, for any package, installed or not.
    ///
    /// The recorded set holds banks for packages that failed to install, which is why
    /// [`Installer::ensure_bank`] takes the union of this and the catalog: handing one of those out
    /// would move a package the next time its file was fixed.
    fn recorded_banks(&self) -> Vec<u16>;

    /// Writes a package's bank down, **before** the install that depends on it.
    ///
    /// The answer has to survive an install that then fails, or the next attempt would allocate a
    /// different bank. The machine saves its settings file here.
    fn record_bank(&self, package_id: &str, bank: u16);

    /// Releases a package's bank, because its file is gone for good.
    fn forget_bank(&self, package_id: &str);

    /// Whether a package of this type is welcome here, or the sentence that says why not.
    ///
    /// The machine's answer is its linked-packages gate: one that bundles its files always is.
    ///
    /// # Errors
    ///
    /// The refusal, without the file's path: the installer puts that in front.
    fn admit(&self, package: &Package) -> Result<(), String>;

    /// The folder a linked package's song files are read from, or why there is none.
    ///
    /// # Errors
    ///
    /// The refusal, without the package's id: the installer puts that in front.
    fn linked_folder(&self) -> Result<PathBuf, String>;

    /// Whether removing rows now could take a number out from under something — on the machine,
    /// a song loaded or queued.
    fn busy(&self) -> bool;

    /// Why a package's file is not this host's to delete, in a sentence, or `None` if it is.
    fn why_not_removable(&self, path: &Path) -> Option<String>;
}

/// The installed packages: the catalog, the open archives and the files that were refused.
pub struct Installer {
    library: Mutex<Library>,
    /// Open archives, by package id. A package's manifest is parsed once rather than on every song.
    packages: Mutex<HashMap<String, Arc<Package>>>,
    /// Packages found and refused, so something other than the log can say so.
    ///
    /// In memory only, and deliberately: it describes what *this* start found, and a package fixed
    /// between two runs should leave no trace. There is no companion list of packages the owner
    /// chose to ignore, either: an uninstall deletes the file, so there is nothing left for a
    /// rescan to put back.
    problems: Mutex<Vec<PackageProblem>>,
}

impl std::fmt::Debug for Installer {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Installer").finish_non_exhaustive()
    }
}

impl Installer {
    /// An installer over an open catalog, with nothing cached and nothing refused yet.
    pub fn new(library: Library) -> Self {
        Self {
            library: Mutex::new(library),
            packages: Mutex::new(HashMap::new()),
            problems: Mutex::new(Vec::new()),
        }
    }

    /// The catalog, locked.
    pub fn lock_library(&self) -> MutexGuard<'_, Library> {
        self.library
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// The catalog if nobody holds it, for a reader that must not wait — the machine's display.
    ///
    /// `None` when it is busy, and when a thread panicked holding it: neither is worth waiting on
    /// from a thread that draws.
    pub fn try_lock_library(&self) -> Option<MutexGuard<'_, Library>> {
        self.library.try_lock().ok()
    }

    fn lock_packages(&self) -> MutexGuard<'_, HashMap<String, Arc<Package>>> {
        self.packages
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn lock_problems(&self) -> MutexGuard<'_, Vec<PackageProblem>> {
        self.problems
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Packages this start found and refused, newest last.
    pub fn problems(&self) -> Vec<PackageProblem> {
        self.lock_problems().clone()
    }

    /// Reads the folders and makes the catalog agree with them, wherever it safely can.
    ///
    /// **The folders are the truth.** Nothing is remembered between starts about which files were
    /// installed — a scan says what is there, and what is there is what is installed. Remembering
    /// individual paths cannot work: an entry goes stale the moment a file is renamed or tidied
    /// away, and nothing can safely prune one, because a file that is absent looks exactly like a
    /// drive that is unplugged. A folder needs no such judgement — there is no removable media to
    /// model, so a folder that is not there is simply not there.
    ///
    /// **One code path for a start and for a rescan asked for while the host runs**, so that "a
    /// rescan does what a restart does" is true rather than merely intended.
    ///
    /// The two halves are gated differently, because only one of them can take anything away:
    ///
    /// * **Installing always runs.** A package that is new takes a free bank and adds rows; it
    ///   disturbs nothing that is playing or queued, so there is nothing to wait for.
    /// * **Pruning waits for [`Host::busy`] to clear** — but only when there is something to prune,
    ///   which is the uncommon case. Somebody dropping a file in is never refused.
    ///
    /// A package that will not open, or whose bank is taken, is logged and remembered rather than
    /// fatal — the rest of the catalog is still worth having, and [`Installer::problems`] says so
    /// until somebody fixes it.
    pub fn rescan(&self, host: &dyn Host) -> RescanReport {
        let mut installed: BTreeSet<String> = BTreeSet::new();
        let mut count = 0usize;
        for path in Self::candidates(host) {
            if let Some(id) = self.install_and_report(host, &path) {
                installed.insert(id);
                count += 1;
            }
        }
        let (removed, deferred) = self.reconcile(host, &installed);
        RescanReport {
            installed: count,
            removed,
            deferred,
            problems: self.lock_problems().len(),
        }
    }

    /// The packages to install this pass, in order, each one only once.
    ///
    /// The host's named files first, then every scanned folder in its order. Gathers the candidates
    /// and hands them to [`startup_plan`], which is pure.
    pub fn candidates(host: &dyn Host) -> Vec<PathBuf> {
        let named = host.named_packages();
        let scanned = host
            .package_dirs()
            .into_iter()
            .flat_map(|dir| packages_to_install(&dir));
        startup_plan(named.into_iter().chain(scanned), scan::package_id_of)
    }

    /// Removes catalog rows for packages this pass did not install.
    ///
    /// **The other half of the folders being the truth**: before it, an uninstall was the only
    /// thing that removed a package, so a `.kmpkg` taken out of a folder left its songs in the
    /// catalog for ever — counted, dialable, and failing at the moment somebody picked one.
    ///
    /// **Reconciled against what actually installed**, which means a file that is present but will
    /// not open loses its rows too. That is deliberate: no song can be served out of an archive
    /// nobody can read, so rows that survived would be exactly the phantoms this exists to remove —
    /// and the fault is not silent, because `install_and_report` has already recorded the file's
    /// name and the reason.
    ///
    /// Safe to do at all only because a folder that is not there is not an unplugged drive; see
    /// `No removable media`.
    fn reconcile(
        &self,
        host: &dyn Host,
        installed: &BTreeSet<String>,
    ) -> (Vec<String>, Vec<String>) {
        // What is in the catalog and was not installed this pass. Asked before the gate, because
        // whether there is anything to prune is what decides whether the gate matters at all.
        let doomed: Vec<String> = match self.lock_library().packages() {
            Ok(packages) => packages
                .into_iter()
                .map(|package| package.id)
                .filter(|id| !installed.contains(id))
                .collect(),
            Err(error) => {
                tracing::error!(%error, "could not read the catalog to reconcile it");
                return (Vec::new(), Vec::new());
            }
        };
        let (prune, deferred) = prunable(doomed, host.busy());
        for id in &deferred {
            tracing::info!(
                package = %id,
                "leaving a package in the catalog for now: it is gone from the folders, but \
                 something is playing or queued and its numbers may be in the queue"
            );
        }
        if prune.is_empty() {
            return (Vec::new(), deferred);
        }

        let keep: Vec<&str> = installed
            .iter()
            .map(String::as_str)
            .chain(deferred.iter().map(String::as_str))
            .collect();
        let dropped = {
            let mut library = self.lock_library();
            match library.retain_packages(&keep) {
                Ok(dropped) => dropped,
                Err(error) => {
                    tracing::error!(%error, "could not reconcile the catalog against the folders");
                    return (Vec::new(), deferred);
                }
            }
        };
        for id in &dropped {
            // At `warn` and one line each: this is forgetting songs that were held yesterday, and
            // the log is the only account of it.
            tracing::warn!(
                package = %id,
                "dropping a package from the catalog: it is not in any folder that is scanned"
            );
            self.lock_packages().remove(id);
        }
        (dropped, deferred)
    }

    /// Installs one package, saying what happened either way.
    ///
    /// A failure is **remembered as well as logged**. The scan runs at every start, so a package
    /// that will not open or that collides is a standing fault, and a log line is the one place
    /// nobody standing in front of a television can read. Returns the package's id when it went
    /// in, so the caller can reconcile against it.
    fn install_and_report(&self, host: &dyn Host, path: &Path) -> Option<String> {
        match self.install(host, path) {
            Ok(report) => {
                tracing::info!(
                    package = %report.package_id,
                    songs = report.songs_added,
                    "installed"
                );
                Some(report.package_id)
            }
            Err(error) => {
                tracing::error!(path = %path.display(), %error, "could not install a package");
                self.record_problem(path, &error);
                None
            }
        }
    }

    /// Notes a package that could not be installed, replacing any earlier note for the same file.
    ///
    /// **One sentence per fault.** Two packages cannot claim one number, so the faults that reach
    /// here are a file that will not open and a bank already taken — each of which is a sentence
    /// with a remedy.
    fn record_problem(&self, path: &Path, error: &CatalogError) {
        let package_id = scan::package_id_of(path);
        let path = path.display().to_string();
        let problem = PackageProblem {
            reason: reason_without_path(&path, &error.to_string()),
            path,
            package_id,
        };
        let mut problems = self.lock_problems();
        problems.retain(|held| held.path != problem.path);
        problems.push(problem);
    }

    /// Drops any note about a package, because it has just installed or its file is gone.
    fn forget_problem(&self, path: &Path) {
        let path = path.display().to_string();
        self.lock_problems().retain(|held| held.path != path);
    }

    /// Installs a package file where it lies.
    ///
    /// # Errors
    ///
    /// [`CatalogError::Rejected`] for a file that will not open, a package the host will not take,
    /// and a bank another package holds; [`CatalogError::Failed`] for a catalog that could not be
    /// written.
    pub fn install(&self, host: &dyn Host, path: &Path) -> Result<InstallReport, CatalogError> {
        // No `could not open {path}:` in front of it: every `PackageError` variant already names the
        // file, so a prefix here printed the path twice. That was not merely untidy — the idle
        // screen gives a notice two lines, `wrap` cannot break a Windows path, and the second copy
        // pushed the actual reason off the end.
        let package =
            Package::open(path).map_err(|error| CatalogError::Rejected(error.to_string()))?;
        // Before the bank is reserved, so a package this host will not take leaves nothing behind.
        // The path leads the sentence, as it leads every `PackageError`, and the Problems tab takes
        // it off again.
        host.admit(&package)
            .map_err(|refusal| CatalogError::Rejected(format!("{}: {refusal}", path.display())))?;
        let now = timestamp();
        // Where it goes, decided before the install because the install writes the bank into every
        // song's number.
        //
        // `wanted_bank()` and not `meta.bank`: a package that names no bank asks for the one its id
        // implies, which is the same answer `km-pack book` prints for the same file.
        let meta = &package.manifest().package;
        let bank = self
            .ensure_bank(host, &meta.id, meta.wanted_bank())
            .map_err(CatalogError::Rejected)?;
        let report = {
            let mut library = self.lock_library();
            library
                .install(&package, bank, &now)
                .map_err(|error| match error {
                    // A bank another package holds is the caller's problem to resolve rather than a
                    // server fault — and it is the *only* clash an install can have, since two
                    // packages in different thousands cannot claim one number.
                    taken @ LibraryError::BankTaken { .. } => {
                        CatalogError::Rejected(taken.to_string())
                    }
                    other => CatalogError::Failed(other.to_string()),
                })?
        };

        // A reinstall replaces the archive under the same id, so the cached manifest is stale.
        self.lock_packages().remove(&report.package_id);

        // A package that had been refused and has now gone in must stop being complained about,
        // whichever route installed it.
        self.forget_problem(path);

        // **Nothing is written down but the bank.** The folders say what is installed, and a scan
        // at every pass is what brings a package back.
        Ok(report)
    }

    /// The bank to install a package into, allocating one if it has none.
    ///
    /// **The host assigns this, and a package only suggests.** A bank is a *slot* with no meaning,
    /// which must be filled either way, and honoring a suggestion that is free takes nothing from
    /// anybody and changes nothing already installed.
    ///
    /// The order is what makes it safe, and each step is load-bearing:
    ///
    /// 1. **What is recorded**, so a package keeps the bank it was given.
    /// 2. **The catalog**, written back into the record — because a record that was lost starts
    ///    empty, and without this step an already-installed package could be moved to a different
    ///    bank under a live queue. With it, *automatic banking never moves a package that already
    ///    has a bank, from either source*.
    /// 3. **The bank the package asks for**, and then the next free one after it — see
    ///    [`choose_bank`].
    ///
    /// The taken set is the **union** of what the catalog holds and what is recorded; see
    /// [`Host::recorded_banks`].
    ///
    /// **A recorded bank 0 is a stale value, not an assignment**, and is the one thing that reads
    /// past steps 1 and 2. Bank 0 is the machine's own and `Library::install` refuses it, so a
    /// package pinned there by a hand-edited record would be refused at every start, which is a
    /// machine that quietly lost songs. It is banked as though nothing had been recorded, and the
    /// move is logged.
    ///
    /// `wanted` comes from [`km_kmpkg::PackageMeta::wanted_bank`], so the answer is the same one
    /// `km-pack book` prints for the same file.
    ///
    /// # Errors
    ///
    /// A sentence, when every assignable bank is held.
    pub fn ensure_bank(
        &self,
        host: &dyn Host,
        package_id: &str,
        wanted: u16,
    ) -> Result<u16, String> {
        let recorded = host.recorded_bank(package_id);
        if let Some(bank) = recorded.filter(|bank| *bank != 0) {
            return Ok(bank);
        }

        let (catalogued, installed) = {
            let library = self.lock_library();
            let catalogued = library
                .bank_of(package_id)
                .ok()
                .flatten()
                .filter(|bank| *bank != 0);
            let installed = if catalogued.is_some() {
                Vec::new()
            } else {
                library.banks().unwrap_or_default()
            };
            (catalogued, installed)
        };
        // Recorded with the catalog released: the host takes its own locks to write it.
        if let Some(bank) = catalogued {
            host.record_bank(package_id, bank);
            return Ok(bank);
        }

        let mut taken: BTreeSet<u16> = installed.into_iter().collect();
        taken.extend(host.recorded_banks());

        let bank = choose_bank(wanted, &taken).ok_or_else(|| {
            format!(
                "this machine already holds {} packages, which is every bank it can assign",
                km_songcode::MAX_BANK
            )
        })?;
        if recorded == Some(0) {
            tracing::warn!(
                package = package_id,
                bank,
                "bank 0 is the machine's own; this package takes another bank"
            );
        }
        host.record_bank(package_id, bank);
        Ok(bank)
    }

    /// Moves a package to another block of a thousand.
    ///
    /// **Refused while [`Host::busy`].** Every song in the package changes its number, and a queue
    /// holds numbers — so a queue built before the change would name songs that no longer exist.
    ///
    /// **This is the only thing that ever moves an installed package**, which is what makes
    /// [`Installer::ensure_bank`] safe to run at every start.
    ///
    /// The assignment is recorded **first**, so that it survives a restart even if the catalog
    /// write fails, and so that a package which is not installed yet is banked where it was asked
    /// to be when it next goes in.
    ///
    /// # Errors
    ///
    /// [`CatalogError::Unavailable`] while busy, [`CatalogError::Rejected`] for a bank another
    /// package holds, and [`CatalogError::Failed`] for a catalog that could not be read or written.
    pub fn set_package_bank(
        &self,
        host: &dyn Host,
        package_id: &str,
        bank: u16,
    ) -> Result<usize, CatalogError> {
        if host.busy() {
            return Err(CatalogError::Unavailable(
                "a package's bank cannot change while a song is playing or queued: every song in \
                 it would be renumbered under the queue"
                    .into(),
            ));
        }
        let owner = self
            .lock_library()
            .package_holding(bank)
            .map_err(library_failed)?;
        if let Some(owner) = owner
            && owner != package_id
        {
            return Err(CatalogError::Rejected(format!(
                "bank {bank} already belongs to the package {owner}"
            )));
        }

        host.record_bank(package_id, bank);

        // A package that is not installed has nothing to re-key, and that is a success rather than a
        // 404: the assignment is recorded and takes effect when it next installs.
        let changed = self
            .lock_library()
            .set_package_bank(package_id, bank)
            .map_err(library_failed)?;

        // The archive's manifest is unchanged, but a cached one is keyed by package id and its songs
        // now answer to different numbers; drop it rather than reason about what is still valid.
        self.lock_packages().remove(package_id);
        Ok(changed)
    }

    /// Uninstalls a package: its file, then its rows, then its bank.
    ///
    /// **The file goes first, and a failure there fails the whole operation.** The catalog is
    /// reconciled against the folders at every pass, so dropping the rows while the file stayed
    /// would mean the next pass putting the package straight back — a loop whose cause the owner
    /// cannot see from the sofa. Refusing leaves everything exactly as it was and says what to do
    /// about it. Said at `warn`: it is the only account anywhere of a file that was destroyed.
    ///
    /// # Errors
    ///
    /// [`CatalogError::NotFound`] for a package that is not installed, [`CatalogError::Rejected`]
    /// for one whose file is not the host's to delete, and [`CatalogError::Failed`] for a file that
    /// would not go or a catalog that could not be written.
    pub fn uninstall(&self, host: &dyn Host, package_id: &str) -> Result<usize, CatalogError> {
        // The archive's path is read before the rows go, since that is where it is recorded.
        let path = self.lock_library().packages().ok().and_then(|packages| {
            packages
                .into_iter()
                .find(|package| package.id == package_id)
                .map(|package| PathBuf::from(package.path))
        });

        let Some(path) = path else {
            return Err(CatalogError::NotFound(format!("package '{package_id}'")));
        };

        // The same sentence a page is given in advance, so a page that omits its Remove button
        // omits it for the very reason this would have failed with.
        if let Some(reason) = host.why_not_removable(&path) {
            return Err(CatalogError::Rejected(reason));
        }

        match std::fs::remove_file(&path) {
            Ok(()) => tracing::warn!(
                package = package_id,
                path = %path.display(),
                "deleted a package's file: uninstalling is what does that now"
            ),
            // Somebody's file manager got there first. Nothing to undo, and the rows are all that
            // is left to remove.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => tracing::info!(
                path = %path.display(),
                "the package's file was already gone; removing its rows"
            ),
            Err(error) => {
                return Err(CatalogError::Failed(format!(
                    "\"{}\" could not be removed, so nothing was uninstalled: {error}",
                    path.display()
                )));
            }
        }

        let removed = {
            let mut library = self.lock_library();
            library.uninstall(package_id).map_err(library_failed)?
        };
        if removed == 0 {
            return Err(CatalogError::NotFound(format!("package '{package_id}'")));
        }
        self.lock_packages().remove(package_id);
        self.forget_problem(&path);

        // An explicit uninstall is the owner saying it is not coming back, so the bank goes with it.
        // A package that merely stopped being found keeps its reservation — see
        // [`Library::retain_packages`] — because that is what lets it come back with the same song
        // numbers rather than whatever is free next.
        host.forget_bank(package_id);
        Ok(removed)
    }

    /// Deletes a refused package's file, by the id [`PackageProblem::id`] gives it.
    ///
    /// # Errors
    ///
    /// As [`resolve_problem`], then [`CatalogError::Rejected`] for a file that is not the host's to
    /// delete and [`CatalogError::Failed`] for one that would not go.
    pub fn delete_problem_file(&self, host: &dyn Host, id: &str) -> Result<(), CatalogError> {
        // Resolved out of the list as it is now, never joined onto a folder — `PackageProblem::id`
        // says why. Cloned out so the lock is not held across the filesystem work below.
        let problem = resolve_problem(&self.lock_problems(), id)?;
        let path = PathBuf::from(&problem.path);

        // **The refusal, and not the resolution, is what keeps this safe.** Resolving against the
        // list already stops an invented id reaching the filesystem — but the list includes files
        // named by hand, which can be anywhere on the disk. So the order matters: found first, then
        // asked whether it is the host's at all.
        if let Some(reason) = host.why_not_removable(&path) {
            return Err(CatalogError::Rejected(reason));
        }

        // **Simpler than `uninstall` in exactly one way.** There are no rows here at all — the
        // package never opened far enough to have any — so this is a file and a note.
        match std::fs::remove_file(&path) {
            Ok(()) => tracing::warn!(
                path = %path.display(),
                "deleted a refused package's file at the owner's request"
            ),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => tracing::info!(
                path = %path.display(),
                "the refused package's file was already gone; forgetting it"
            ),
            Err(error) => {
                return Err(CatalogError::Failed(format!(
                    "\"{}\" could not be removed, so nothing was deleted: {error}",
                    path.display()
                )));
            }
        }

        self.forget_problem(&path);

        // **A refusal can have left a bank reserved, and nothing else would ever release it.**
        // `install` reserves the bank *before* the catalog write, deliberately, so a package that
        // opened and failed later holds a thousand numbers it has no rows in. `package_id` is `Some`
        // exactly when the package opened, so it is precisely the case that can have a reservation.
        // Deleting the file is the owner saying it is not coming back, as an uninstall is.
        if let Some(package_id) = &problem.package_id {
            host.forget_bank(package_id);
        }
        Ok(())
    }

    /// A catalog song's row and the package that holds it, opened.
    ///
    /// # Errors
    ///
    /// [`CatalogError::Failed`] for a row naming a package that is not installed, or one that will
    /// not open.
    pub fn package_for(
        &self,
        host: &dyn Host,
        number: SongCode,
    ) -> Result<Option<(CatalogSong, Arc<Package>)>, CatalogError> {
        // The library lock is taken and dropped before any file I/O, so a slow archive read never
        // blocks a search.
        let (row, package_path) = {
            let library = self.lock_library();
            let Some(row) = library.song(number).map_err(library_failed)? else {
                return Ok(None);
            };
            let path = library.package_path_for(number).map_err(library_failed)?;
            (row, path)
        };
        let Some(package_path) = package_path else {
            return Err(CatalogError::Failed(format!(
                "song {number} names package '{}', which is not installed",
                row.package_id
            )));
        };

        let package = self.open_package(host, &row.package_id, Path::new(&package_path))?;
        Ok(Some((row, package)))
    }

    /// An open package, from the cache or freshly opened.
    ///
    /// # Errors
    ///
    /// [`CatalogError::Failed`] for a file that will not open, and for a linked package the host
    /// has no folder for.
    pub fn open_package(
        &self,
        host: &dyn Host,
        id: &str,
        path: &Path,
    ) -> Result<Arc<Package>, CatalogError> {
        let cached = self.lock_packages().get(id).cloned();
        let package = match cached {
            // A package that bundles its files is the same whatever the host says.
            Some(package) if !package.is_linked() => return Ok(package),
            Some(package) => package,
            // The same doubled path `install` avoids: `PackageError` names the file itself.
            None => Arc::new(
                Package::open(path).map_err(|error| CatalogError::Failed(error.to_string()))?,
            ),
        };
        // **Asked at every load, cached or not.** A linked package installed while they were
        // allowed must stop playing when the owner turns them off, and must follow a folder the
        // owner changes. The cache therefore keeps a linked package only for the folder it was
        // given.
        let package = if package.is_linked() {
            let folder = host
                .linked_folder()
                .map_err(|refusal| CatalogError::Failed(format!("package '{id}': {refusal}")))?;
            if package.linked_dir() == Some(folder.as_path()) {
                package
            } else {
                Arc::new(Package::clone(&package).with_linked_dir(folder))
            }
        } else {
            package
        };
        self.lock_packages()
            .insert(id.to_owned(), Arc::clone(&package));
        Ok(package)
    }
}

/// A catalog failure, as the routes say it.
pub fn library_failed(error: LibraryError) -> CatalogError {
    CatalogError::Failed(error.to_string())
}

/// Which missing packages may be dropped now, and which wait.
///
/// **Split by whether there is anything to prune, not by whether the host is busy**, and that is
/// the whole of the rule. Refusing a rescan outright while something is playing would gut the
/// feature: the moment it is wanted is a party, when somebody has just handed over a stick and the
/// machine has been going all evening. But almost every rescan has nothing to remove — it is
/// somebody adding a package — so the gate is reached only in the uncommon case and never stands
/// between the owner and a file they just dropped in.
///
/// **What deferring costs**: a package whose file was taken away mid-party keeps its rows until the
/// host is idle, so its numbers stay dialable and fail at load. That is what a file deleted under a
/// running machine does anyway — this declines to fix it live rather than causing it. The
/// alternative removes rows a queue entry points at, and a singer losing their turn in silence is
/// worse than a number that says it cannot be opened.
fn prunable(doomed: Vec<String>, busy: bool) -> (Vec<String>, Vec<String>) {
    if doomed.is_empty() || !busy {
        return (doomed, Vec::new());
    }
    (Vec::new(), doomed)
}

/// The one refused package a delete names, or why it names none.
///
/// Two answers matter and only one of them is obvious:
///
/// * **Nothing matched** is [`CatalogError::NotFound`], and it usually means the good thing — a
///   rescan took the file in between a page being drawn and its link being pressed.
/// * **More than one matched** is a refusal rather than a coin toss. The id carries a 32-bit
///   fingerprint of the whole path, so this needs a genuine collision to fire at all and very
///   likely never will — which is precisely why it is written down: the one time it did fire, a
///   bare `find` would silently delete whichever file came first, and that is the worst outcome
///   this operation has available.
fn resolve_problem(problems: &[PackageProblem], id: &str) -> Result<PackageProblem, CatalogError> {
    let mut matched = problems.iter().filter(|problem| problem.id() == id);
    let Some(problem) = matched.next() else {
        return Err(CatalogError::NotFound(format!("package '{id}'")));
    };
    if matched.next().is_some() {
        return Err(CatalogError::Rejected(format!(
            "two of the refused files answer to \"{id}\", so neither was deleted: remove one of \
             them yourself and the next pass will sort the rest out"
        )));
    }
    Ok(problem.clone())
}

/// The reason a package was refused, with the file it happened to taken off the front.
///
/// [`PackageProblem`] carries the path in a field of its own, and **everything that shows a problem
/// to somebody deliberately shows the file's name instead of it** — the idle screen, the machine's
/// own remote and the owner's page. The reason then put the whole path back past all three. On a
/// television that is not merely redundant: the notice gets two lines above the title, its word
/// wrap can only break on whitespace, and one Windows path is one unbreakable word — so the path
/// took a whole line and the reason fell off the end, leaving a sentence ending in a bare colon.
///
/// Stripping rather than rendering the error a second way, because there is only one place the two
/// spellings can disagree: both strings come from `Path::display` on the same path. Rebuilding a
/// path-free message instead would mean a second copy of every `#[error]` string in
/// `PackageError` — and the CLI tools that print those *want* the file named.
///
/// Every variant begins with the path and then either `: ` (`Io`, `Manifest`) or a space and a verb
/// (`Archive`, `NoManifest`, `Invalid`), so both joins are taken off. A reason that does not begin
/// with the path is returned untouched.
pub fn reason_without_path(path: &str, reason: &str) -> String {
    let Some(rest) = reason.strip_prefix(path) else {
        return reason.to_owned();
    };
    let rest = rest.strip_prefix(": ").unwrap_or(rest).trim_start();
    // Never leave nothing at all: a reason that was only the path is worse than the path.
    if rest.is_empty() {
        return reason.to_owned();
    }
    rest.to_owned()
}

/// An ISO-8601 timestamp, to the second, in UTC.
///
/// The only wall-clock time an install needs: the stamp written beside a package's rows.
fn timestamp() -> String {
    let at = time::OffsetDateTime::now_utc();
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        at.year(),
        u8::from(at.month()),
        at.day(),
        at.hour(),
        at.minute(),
        at.second()
    )
}

#[cfg(test)]
mod tests;
