//! macOS: the app's own login item, through `SMAppService.mainAppService`.
//!
//! **Registered by the app itself, for the user running it.** The `.pkg` installs as root and a
//! login item belongs to one user, which is why the setup cannot do this and the first start asks
//! instead. It wants the app running from its bundle; a bare executable from a build folder has no
//! bundle to register, and the system's refusal says so.
//!
//! **A login item takes no arguments**, so `--background` cannot travel with it. The desktop shell
//! tells a start at sign-in apart by the launch's own Apple Event instead; see
//! `desktop/macos.rs`.
//!
//! **`unsafe` because the bindings are**: `objc2-service-management` marks every `SMAppService`
//! method so, being generated from headers no human has audited for it. Each call here is a class
//! method or a getter on the singleton it returns, with no pointer of ours crossing.
#![allow(unsafe_code)]

use anyhow::anyhow;
use objc2_service_management::{SMAppService, SMAppServiceStatus};

use super::{Launch, Registration};

pub fn registration() -> Registration {
    // SAFETY: a class method returning the process's own singleton, and a getter on it.
    let status = unsafe { SMAppService::mainAppService().status() };
    match status {
        SMAppServiceStatus::Enabled => Registration::On,
        SMAppServiceStatus::RequiresApproval => Registration::NeedsApproval,
        _ => Registration::Off,
    }
}

pub fn set(on: bool, _launch: &Launch) -> anyhow::Result<()> {
    // SAFETY: as above.
    let service = unsafe { SMAppService::mainAppService() };
    // SAFETY: a getter.
    let status = unsafe { service.status() };
    match (on, status) {
        // Unregistering what is not registered is an error to the system and a no-op to the owner.
        (true, SMAppServiceStatus::Enabled)
        | (false, SMAppServiceStatus::NotRegistered | SMAppServiceStatus::NotFound) => {
            return Ok(());
        }
        // Registered already, and waiting on the owner: registering again changes nothing, and
        // the place that does is System Settings, so that is what opens.
        (true, SMAppServiceStatus::RequiresApproval) => {
            // SAFETY: a class method that opens a settings pane.
            unsafe { SMAppService::openSystemSettingsLoginItems() };
            return Ok(());
        }
        _ => {}
    }
    // SAFETY: both take no argument and report through the `NSError` they return.
    let result = unsafe {
        if on {
            service.registerAndReturnError()
        } else {
            service.unregisterAndReturnError()
        }
    };
    result.map_err(|error| {
        anyhow!(
            "macOS refused the login item: {}",
            error.localizedDescription()
        )
    })
}
