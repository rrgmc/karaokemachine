//! A supervised Linux box: systemd turns it off and starts it again.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use km_api::power::{Power, PowerError};

/// The power controls this machine actually has, or `None`.
///
/// **The gate is "am I the appliance", not "would the operating system let me".** Those come apart
/// exactly where it matters: a developer running this from a terminal on a Linux desktop is inside
/// their own active logind session, so logind *would* power their desktop off — and offering that
/// on the owner's page of an application somebody installed on their laptop is the same category
/// error as `systemctl enable` in a `postinst`, which this project already refuses.
///
/// `INVOCATION_ID` is what tells them apart. systemd sets it in every unit's environment and a
/// `cargo run` never has one, so it answers *"I am supervised"* — which is simultaneously the
/// question `restart_application` needs answered, since ending the process only starts it again if
/// something is watching.
///
/// **One capability covering both actions rather than two flags.** A restart is meaningless without
/// a supervisor and a shutdown should be refused without one, so the two conditions coincide; two
/// flags would be structure for a variation with no instances, which is the trade `Controller`'s own
/// documentation argues against one file over.
///
/// **Deliberately not probed here**: whether the session is Active, and whether polkit will allow
/// it. Both are true at one moment and false at the next — somebody switches virtual terminal — and
/// both come back from `systemctl` as a readable sentence. Reporting them as *unavailability* would
/// hide a button because of a condition that no longer holds, where the page's own rule is that a
/// control which can only be refused is left out and one that merely *might* be refused is offered.
pub fn detect(shutdown: Arc<AtomicBool>) -> Option<Arc<dyn Power>> {
    if std::env::var_os("INVOCATION_ID").is_none() {
        tracing::debug!(
            "no INVOCATION_ID: this is not a supervised machine, so it offers no power controls"
        );
        return None;
    }
    let quit = Quit::from_env(std::env::var("KM_QUIT").ok().as_deref());
    match quit {
        Quit::PowerOff => tracing::info!(
            "supervised by systemd: the machine can be shut down and restarted remotely"
        ),
        Quit::None => tracing::info!(
            "supervised by systemd, KM_QUIT=none: the machine can be restarted and never powers \
             the box off"
        ),
    }
    Some(Arc::new(Systemd {
        shutdown,
        powers_off: quit == Quit::PowerOff,
    }))
}

/// What quitting means on this box, from `KM_QUIT`.
///
/// **A deploy decision, set in the unit's environment**, the same position `KM_NO_MDNS` and the
/// power-key drop-in take: whether the box may be switched off is a fact about what else it hosts,
/// which the person deploying it knows and nobody at the television does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Quit {
    /// Unset, or `poweroff`: the appliance. `Ctrl+Q`, the admin page and the API turn the box off.
    PowerOff,
    /// `none`: the box hosts other services. Restart stays; nothing here powers it off.
    None,
}

impl Quit {
    /// **Anything set and not understood is `None`**, with a warning, rather than the default. A
    /// box whose deployer wrote *something* asked not to be the plain appliance, and the failure
    /// worth avoiding is a typo that switches a home's other services off.
    ///
    /// `exit` is reserved: closing the machine back to a launcher, which is not built. Until it is,
    /// it gets `None`'s behavior and says so.
    fn from_env(value: Option<&str>) -> Self {
        match value.map(str::trim) {
            None | Some("") | Some("poweroff") => Self::PowerOff,
            Some("none") => Self::None,
            Some("exit") => {
                tracing::warn!(
                    "KM_QUIT=exit is reserved for a launcher and not built yet: behaving as none"
                );
                Self::None
            }
            Some(other) => {
                tracing::warn!(
                    value = other,
                    "KM_QUIT is not poweroff or none: behaving as none, so the box is never \
                     powered off"
                );
                Self::None
            }
        }
    }
}

/// A machine running as a systemd unit.
struct Systemd {
    /// Whether this box may be powered off, from [`Quit`].
    powers_off: bool,
    /// The one stop flag the display loop and the watchdog already watch.
    ///
    /// A restart sets *this* rather than inventing a second way out, which is what keeps the
    /// shutdown block at the end of [`crate::run`] the only exit there is.
    shutdown: Arc<AtomicBool>,
}

impl Power for Systemd {
    fn can_shut_down(&self) -> bool {
        self.powers_off
    }

    fn shut_down(&self) -> Result<(), PowerError> {
        // Nothing draws or mounts a power-off on such a box, so this is the belt to those braces.
        if !self.powers_off {
            return Err(PowerError::Refused(
                "This machine is set not to power the box off (KM_QUIT=none).".to_owned(),
            ));
        }
        // **`systemctl poweroff` rather than a D-Bus call, and it is not the lazier of the two.**
        // It calls `org.freedesktop.login1.Manager.PowerOff` on the system bus — the same method a
        // client would, checked against the same `org.freedesktop.login1.power-off` polkit action,
        // with our session resolved from the child's PID, which inherits our cgroup. So the only
        // thing a `zbus` dependency would buy is a typed error, at the price of some twenty crates
        // in a workspace that has no D-Bus stack at all, for one call made at most once per process
        // lifetime. `sm-osopen` reaches `xdg-open` the same way, for the same reason.
        //
        // **Nothing here stops the machine.** systemd notices the box going down and stops this
        // unit the way it stops it for any other reason, which runs the one shutdown path there is
        // — the same one the physical power button takes.
        run("poweroff")
    }

    fn restart_application(&self) -> Result<(), PowerError> {
        // **Not `systemctl restart karaokemachine`**, which would be denied: managing a unit is
        // `org.freedesktop.systemd1.manage-units`, which an unprivileged account does not get,
        // where exiting needs no privilege whatsoever.
        //
        // So this is an ordinary clean exit and `Restart=always` does the rest. `run()` returns
        // `Ok(())`, `main` turns that into exit 0, and systemd starts it again after `RestartSec`.
        // Nothing distinguishes exit reasons anywhere and nothing needs to — `Restart=always`
        // restarts after any exit and after none that `systemctl stop` caused.
        self.shutdown.store(true, Ordering::Release);
        Ok(())
    }
}

/// Runs one `systemctl` verb and turns how it went into a sentence.
///
/// **`output()` rather than `status()`, because the stderr *is* the diagnosis.** *"Interactive
/// authentication required."* is a line somebody can search for and act on; a bare exit code is
/// not, and on the appliance the journal is the only place anybody will look.
fn run(verb: &str) -> Result<(), PowerError> {
    let output = std::process::Command::new("systemctl")
        .arg(verb)
        .output()
        .map_err(|error| PowerError::Failed(format!("could not run systemctl {verb}: {error}")))?;
    if output.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    Err(PowerError::Refused(if said.is_empty() {
        // A non-zero exit with nothing on stderr is said plainly, because an empty refusal would
        // render as a blank message.
        format!("systemctl {verb} failed and said nothing")
    } else {
        said
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gate, from the side that matters: a developer's machine must not offer to switch itself
    /// off. Not the other direction — `INVOCATION_ID` cannot be set for a test without setting it
    /// for the whole process, and a test that leaked it would arm every later test in the binary.
    #[test]
    fn an_unsupervised_run_has_no_power_controls() {
        // `cargo test` is not a systemd unit, which is this test's premise rather than its subject.
        // Skipped rather than failed if it ever is one — a suite run from inside a unit would then
        // report a red test about its own launcher instead of about this code.
        if std::env::var_os("INVOCATION_ID").is_some() {
            return;
        }
        assert!(detect(Arc::new(AtomicBool::new(false))).is_none());
    }

    /// Unset and `poweroff` are today's appliance; everything else keeps the box on.
    #[test]
    fn km_quit_powers_off_only_when_unset_or_asked() {
        assert_eq!(Quit::from_env(None), Quit::PowerOff);
        assert_eq!(Quit::from_env(Some("")), Quit::PowerOff);
        assert_eq!(Quit::from_env(Some("poweroff")), Quit::PowerOff);
        assert_eq!(Quit::from_env(Some("none")), Quit::None);
        assert_eq!(Quit::from_env(Some(" none ")), Quit::None);
        // Reserved for the launcher, and not built: it must not power the box off meanwhile.
        assert_eq!(Quit::from_env(Some("exit")), Quit::None);
        // A typo is a deployer who asked for something other than the appliance.
        assert_eq!(Quit::from_env(Some("nonw")), Quit::None);
        assert_eq!(Quit::from_env(Some("PowerOff")), Quit::None);
    }

    #[test]
    fn a_box_that_may_not_power_off_refuses_and_still_restarts() {
        let shutdown = Arc::new(AtomicBool::new(false));
        let power = Systemd {
            shutdown: Arc::clone(&shutdown),
            powers_off: false,
        };
        assert!(!power.can_shut_down());
        // Refused before any `systemctl` runs, so this test cannot switch anything off.
        assert!(matches!(power.shut_down(), Err(PowerError::Refused(_))));
        assert!(power.restart_application().is_ok());
        assert!(shutdown.load(Ordering::Acquire));
    }
}
