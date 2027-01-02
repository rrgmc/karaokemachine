import KmRemoteNative
import SwiftUI
import XCTest

@testable import KaraokeRemote

/// Saves the picture of the Mac app that the manual and the site show. `mac-test.sh --published <folder>` runs
/// it, with the evening of `dev_server --evening` in the machine: a song plays, six singers wait, and every title
/// is invented. The window is drawn in memory, as in `MacPictures`.
@MainActor
final class PublishedPictures: XCTestCase {
    // Of the catalog in `crates/machine/km-api/src/testing/evening.rs`. The first two are on the first page.
    private let favorites = [
        "All My Maps Are Wrong", "Back Porch Astronomers", "Garden Party for Ghosts", "Kite Season",
    ]

    func testTheEvening() async throws {
        let environment = ProcessInfo.processInfo.environment
        guard let path = environment["PUBLISHED"], !path.isEmpty else {
            throw XCTSkip("no folder for the published picture")
        }
        let machine = try XCTUnwrap(environment["MACHINE"])
        let data = URL.temporaryDirectory.appending(path: "mac-published-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: data) }
        let app = MacModel(store: RemoteStore(languages: ["en"]))
        await app.store.open {
            try await Session.open(
                config: SessionConfig(
                    dataFolder: data.path(percentEncoded: false), languages: ["en"], machine: machine))
        }
        let window = MacWindow(MainView(app: app))
        defer { window.close() }
        try await until("the songs are here") { app.store.hasSongs && app.store.reach == .here }
        try await until("the list is shown") { app.screens.shownList?.songs.isEmpty == false }

        let session = try XCTUnwrap(app.store.session)
        for title in favorites {
            guard case .songs(let found) = try await session.browse(request: .init(mode: .songs, text: title)).rows
            else { return XCTFail("\(title) is not found") }
            _ = try await session.fileInNewFolder(name: "Friday night", number: XCTUnwrap(found.first).number)
        }
        app.screens.songs?.songsChanged()
        app.screens.shownList?.selected = 3
        await window.settle(.seconds(2))
        let picture = try XCTUnwrap(window.picture()?.representation(using: .png, properties: [:]))
        try picture.write(to: URL(filePath: path, directoryHint: .isDirectory).appending(path: "songs.png"))
        await session.shutdown()
    }

    private func until(_ what: String, _ held: () -> Bool) async throws {
        for _ in 0..<300 where !held() { try await Task.sleep(for: .milliseconds(100)) }
        guard held() else { return XCTFail("never: \(what)") }
    }
}
