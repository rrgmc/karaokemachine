import AppKit
import SwiftUI

/// The Mac app. **A unit test starts it with no window and no menu bar**: it would come to the front of
/// whatever somebody is doing on this Mac.
@main
enum Main {
    @MainActor static func main() {
        #if DEBUG
        // **A test, and an app that was given its machine, open no mDNS socket.** The core opens one also when
        // it was given an address, and macOS then asks whether the app may use the local network. The core
        // reads this once, so it is set before anything else.
        if Launch.isUnitTest || !Launch.looksAtNetwork { setenv("KM_NO_MDNS", "1", 1) }
        if Launch.isUnitTest {
            NSApplication.shared.setActivationPolicy(.prohibited)
            NSApplication.shared.run()
            return
        }
        #endif
        KaraokeRemoteNativeApp.main()
    }
}

struct KaraokeRemoteNativeApp: App {
    @NSApplicationDelegateAdaptor private var delegate: AppDelegate
    @State private var app = MacModel(store: .launched())

    var body: some Scene {
        Window(Text(verbatim: "KM Native"), id: "main") {
            #if DEBUG
            Group {
                if let stage = Launch.stage { StageView(stage: stage) } else { window }
            }
            .preferredColorScheme(Launch.isDark ? .dark : nil)
            #else
            window
            #endif
        }
        .defaultSize(width: 1040, height: 720)
        .commands { RemoteCommands(app: app) }

        Settings { MacSettings(app: app) }
    }

    private var window: some View {
        MainView(app: app)
            .background(WindowPlace(name: "main"))
            .task { await app.store.launch() }
    }
}

final class AppDelegate: NSObject, NSApplicationDelegate {
    /// There is one window, and nothing goes on without it.
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
}

/// The window: the whole app, and what only a Mac has around it.
struct MainView: View {
    let app: MacModel

    @Environment(\.openSettings) private var openSettings

    /// The least that holds the sidebar, a row with its buttons, and the player bar in one line of buttons.
    static let least = CGSize(width: 720, height: 440)

    var body: some View {
        @Bindable var screens = app.screens
        let store = app.store
        RootView(store: store, screens: app.screens) { Task { await store.launch() } }
            .modifier(NewEveningQuestion(isAsking: $screens.asksForNewEvening))
            .environment(store)
            .frame(minWidth: Self.least.width, minHeight: Self.least.height)
            // The menu bar offers the machine's own pages, and a search where there is one.
            .task(id: store.connection) { if store.phase == .open { await app.machine.read() } }
            .task(id: store.phase) { if store.phase == .open { await app.machine.read() } }
            .onChange(of: app.asksForSettings) {
                guard app.asksForSettings else { return }
                app.asksForSettings = false
                openSettings()
            }
            .modifier(TryingAgain(store: store))
    }
}

/// Tries a machine that is away at once, when the Mac wakes up and when somebody comes back to the app. A
/// Mac's app is never put away as a phone's is, so SwiftUI tells of neither.
private struct TryingAgain: ViewModifier {
    let store: RemoteStore

    func body(content: Content) -> some View {
        content
            .onReceive(NSWorkspace.shared.notificationCenter.publisher(for: NSWorkspace.didWakeNotification)) { _ in
                store.resume()
            }
            .onReceive(NotificationCenter.default.publisher(for: NSApplication.didBecomeActiveNotification)) { _ in
                if !store.connection.online { store.resume() }
            }
    }
}

/// Keeps the window's size and place between two starts, also where the system is set to close the windows
/// of an app that ends.
struct WindowPlace: NSViewRepresentable {
    let name: String

    func makeNSView(context: Context) -> NSView { Finder(name: name) }
    func updateNSView(_ view: NSView, context: Context) {}

    private final class Finder: NSView {
        private let name: String

        init(name: String) {
            self.name = name
            super.init(frame: .zero)
        }

        required init?(coder: NSCoder) { nil }

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            window?.setFrameUsingName(name)
            // SwiftUI puts a new window in the middle of the screen after this. With the name set already,
            // the middle would be kept in place of what was there.
            Task { [weak self] in
                guard let self, let window else { return }
                window.setFrameUsingName(name)
                window.setFrameAutosaveName(name)
            }
        }
    }
}
