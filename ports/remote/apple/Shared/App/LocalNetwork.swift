import Foundation
import Network
import dnssd

/// Notices that the system refuses this app the local network.
///
/// The Rust core finds the machine and talks to it, and a refusal looks to it like a house with no
/// machine. No system call says what the person chose. A Bonjour browser does: it waits with a policy
/// error while the answer is no, and becomes ready when it is yes. **What it finds is not used.** The
/// type has to be under `NSBonjourServices` in `project.yml`, and this needs no entitlement.
@MainActor
class LocalNetwork {
    private var browser: NWBrowser?

    /// Starts to watch, and says whether the network is denied each time that is known. Watching twice
    /// is watching once.
    func watch(_ told: @escaping @MainActor (Bool) -> Void) {
        guard browser == nil else { return }
        let browser = NWBrowser(for: .bonjour(type: "_karaokemachine._tcp", domain: nil), using: .tcp)
        browser.stateUpdateHandler = { state in
            let isDenied: Bool? =
                switch state {
                case .waiting(.dns(let code)) where code == DNSServiceErrorType(kDNSServiceErr_PolicyDenied):
                    true
                case .ready: false
                default: nil
                }
            // The queue below is the main one.
            if let isDenied { MainActor.assumeIsolated { told(isDenied) } }
        }
        browser.start(queue: .main)
        self.browser = browser
    }

    func stop() {
        browser?.cancel()
        browser = nil
    }

    /// The page of the system's settings where the person turns it on.
    static var settings: URL {
        #if os(macOS)
        URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_LocalNetwork")!
        #else
        // The text of `UIApplication.openSettingsURLString`, because `Shared` has no UIKit.
        URL(string: "app-settings:")!
        #endif
    }
}
