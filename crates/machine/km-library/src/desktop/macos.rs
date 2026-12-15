//! macOS: telling a login item's launch apart, and the first start's one question.
//!
//! **A login item takes no arguments**, so `--background` cannot travel with it. What does travel is
//! the launch's own Apple Event: the system opens a login item with an `oapp` event whose
//! `keyAEPropData` parameter is `keyAELaunchedAsLogInItem`. It is current while the application
//! finishes launching, which is when `tao` delivers `StartCause::Init` and this is asked.
//!
//! **The question is an alert with the window's own checkbox in it**, ticked: the `.pkg` installs
//! as root and cannot register a login item for one user, so the first start asks once, as
//! `The library can start when its owner signs in` says.
//!
//! **`unsafe` because the bindings are**: these AppKit and Foundation calls are generated from
//! headers and marked so. Each is made on the main thread, which `MainThreadMarker` proves for the
//! ones that need it, with no pointer of ours crossing.
#![allow(unsafe_code)]

use objc2::MainThreadMarker;
use objc2_app_kit::{NSAlert, NSApplication, NSControlStateValueOn};
use objc2_foundation::{NSAppleEventManager, NSString};

/// `'oapp'`, the event that opens an application.
const OPEN_APPLICATION: u32 = u32::from_be_bytes(*b"oapp");
/// `'prdt'`, `keyAEPropData`.
const PROP_DATA: u32 = u32::from_be_bytes(*b"prdt");
/// `'lgit'`, `keyAELaunchedAsLogInItem`.
const LAUNCHED_AS_LOGIN_ITEM: u32 = u32::from_be_bytes(*b"lgit");

/// Whether this launch was the system starting a login item.
pub fn launched_at_sign_in() -> bool {
    // SAFETY: the shared manager, and getters on the event it is handling, if any.
    unsafe {
        let manager = NSAppleEventManager::sharedAppleEventManager();
        let Some(event) = manager.currentAppleEvent() else {
            return false;
        };
        if event.eventID() != OPEN_APPLICATION {
            return false;
        }
        event
            .paramDescriptorForKeyword(PROP_DATA)
            .is_some_and(|parameter| parameter.enumCodeValue() == LAUNCHED_AS_LOGIN_ITEM)
    }
}

/// Asks whether to start at sign-in. `Some(answer)`, or `None` off the main thread.
pub fn ask_about_sign_in() -> Option<bool> {
    let mtm = MainThreadMarker::new()?;
    // SAFETY: AppKit on the main thread, which `mtm` proves.
    unsafe {
        // A menu-bar program's alert would otherwise open behind whatever was in front.
        #[allow(deprecated)]
        NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
        let alert = NSAlert::new(mtm);
        alert.setMessageText(&NSString::from_str(
            "KaraokeMachine Library is in the menu bar",
        ));
        alert.setInformativeText(&NSString::from_str(
            "It goes on serving your machines when its window is closed. Choose Quit from its \
             menu-bar icon to stop it.",
        ));
        alert.setShowsSuppressionButton(true);
        let checkbox = alert.suppressionButton()?;
        checkbox.setTitle(&NSString::from_str("Start when I sign in"));
        checkbox.setState(NSControlStateValueOn);
        alert.addButtonWithTitle(&NSString::from_str("OK"));
        alert.runModal();
        Some(checkbox.state() == NSControlStateValueOn)
    }
}
