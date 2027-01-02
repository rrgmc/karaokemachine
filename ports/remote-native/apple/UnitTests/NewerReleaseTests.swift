import KmRemoteNative
import XCTest

@testable import KaraokeRemoteNative

/// The notice about a newer release, with its switch and its check, and the licenses.
@MainActor
final class NewerReleaseTests: XCTestCase {
    private func opened(_ session: FakeSession) async -> UpdatesModel {
        let store = RemoteStore(languages: ["en"])
        await store.open { session }
        let model = UpdatesModel(store: store)
        model.read()
        return model
    }

    func testACheckFindsARelease() async {
        let session = FakeSession()
        session.updatesCard = Samples.updates(newer: false)
        let model = await opened(session)
        XCTAssertNil(model.card?.newer)
        await model.check()
        XCTAssertNotNil(model.card, "a check that fails keeps the card")
        XCTAssertFalse(model.isChecking)
        session.found = Samples.updates()
        await model.check()
        XCTAssertEqual(model.card?.newer?.version, "9.0.0")
    }

    func testTheSwitchStaysAndASkippedReleaseIsGone() async {
        let session = FakeSession()
        session.updatesCard = Samples.updates()
        let model = await opened(session)
        await model.checkDaily(false)
        XCTAssertEqual(session.updatesCard?.automatic, false)
        await model.skip("9.0.0")
        XCTAssertEqual(model.card?.automatic, false)
        XCTAssertNil(model.card?.newer)
    }

    func testAnAppFromAStoreHasNothingToSay() async {
        let model = await opened(FakeSession())
        XCTAssertNil(model.card)
    }

    /// The Rust core behind it, with a release in a file.
    func testTheAppLooksWhereItIsTold() async throws {
        let folder = URL.temporaryDirectory.appending(path: "release-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let release = folder.appending(path: "update.json")
        try Data(
            """
            {"schema": 1, "version": "99.0.0", "tag": "v99.0.0", "prerelease": false, "notes": "",
             "url": "https://example.invalid/tag/v99.0.0", "assets": {}}
            """.utf8
        ).write(to: release)
        setenv("KM_UPDATE_URL", "file://\(release.path(percentEncoded: false))", 1)
        defer { unsetenv("KM_UPDATE_URL") }
        let store = RemoteStore(languages: ["en"])
        await store.open(folder.appending(path: "data"), machine: "127.0.0.1:1")
        let model = UpdatesModel(store: store)
        model.read()
        XCTAssertEqual(model.card?.declined, true, "a debug build does not check on its own")
        await model.check()
        XCTAssertEqual(model.card?.newer?.version, "99.0.0")
        await store.session?.shutdown()
    }

    func testTheLicensesAreInTheApp() async {
        let licenses = await ListedLicense.all().map(\.license)
        XCTAssertEqual(licenses.first?.title, "KaraokeMachine (MIT)")
        let names = licenses.flatMap { ($0.names ?? $0.title).components(separatedBy: ", ") }
        XCTAssertTrue(names.contains("uniffi") && names.contains("rusqlite"))
        XCTAssertFalse(names.contains("Jetpack Compose"), "that is the other app's")
    }
}
