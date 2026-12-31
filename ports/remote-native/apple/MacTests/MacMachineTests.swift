import KmRemoteNative
import SwiftUI
import XCTest

@testable import KaraokeRemoteNative

/// The Mac app with the whole Rust core, and a machine on this computer. `mac-test.sh` starts the machine.
@MainActor
final class MacMachineTests: XCTestCase {
    func testASongIsFoundAndQueuedByTheMenus() async throws {
        guard let address = ProcessInfo.processInfo.environment["MACHINE"], !address.isEmpty else {
            throw XCTSkip("no machine")
        }
        // Without it, macOS would ask whether the app may use the local network.
        XCTAssertNotNil(getenv("KM_NO_MDNS"))
        let folder = URL.temporaryDirectory.appending(path: "mac-tests-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: folder) }
        let app = MacModel(store: RemoteStore(languages: ["en"]))
        await app.store.open {
            try await Session.open(
                config: SessionConfig(
                    dataFolder: folder.path(percentEncoded: false), languages: ["en"], machine: address))
        }
        let window = MacWindow(MainView(app: app))
        defer { window.close() }
        try await until("the songs are here") { app.store.hasSongs && app.store.reach == .here }
        try await until("the list is shown") { app.screens.shownList?.songs.isEmpty == false }

        let list = try XCTUnwrap(app.screens.shownList)
        list.select(by: 1)
        list.select(by: 1)
        let song = try XCTUnwrap(list.selectedSong)
        try await until("this Mac may ask for a song") { self.command("Add to queue", app)?.isEnabled == true }
        command("Add to queue", app)?.perform()
        try await until("the row says what became of it") { app.store.badges[song.number] != nil }
        await app.store.session?.shutdown()
    }

    private func command(_ title: String, _ app: MacModel) -> MenuCommand? {
        MenuBar(app: app).all.flatMap { $0 }.flatMap { $0 }.first { $0.title == title }
    }

    private func until(_ what: String, _ held: () -> Bool) async throws {
        for _ in 0..<300 where !held() { try await Task.sleep(for: .milliseconds(100)) }
        guard held() else { return XCTFail("never: \(what)") }
    }
}
