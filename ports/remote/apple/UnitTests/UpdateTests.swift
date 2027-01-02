import KmRemoteNative
import WebKit
import XCTest

@testable import KaraokeRemoteNative

/// The first start of an app that was the web-based remote until its update. The machine is the one that
/// `app-test.sh` and `mac-test.sh` start, and the web view's cookies are in a store of the test's own.
@MainActor
final class UpdateTests: XCTestCase {
    private let page = URL(string: "http://127.0.0.1:8179/")!
    /// Held for the whole test, because WebKit drops the cookies with the last reference to their store.
    private let webData = WKWebsiteDataStore.nonPersistent()
    private var folder = URL.temporaryDirectory
    private var settings = UserDefaults.standard

    override func setUp() async throws {
        let name = "update-\(UUID().uuidString)"
        folder = URL.temporaryDirectory.appending(path: name, directoryHint: .isDirectory)
        settings = try XCTUnwrap(UserDefaults(suiteName: name))
        // The second app is given no machine, and looks for none on the network.
        setenv("KM_NO_MDNS", "1", 1)
    }

    override func tearDown() async throws {
        try? FileManager.default.removeItem(at: folder)
        settings.removePersistentDomain(forName: folder.lastPathComponent)
    }

    func testTheFirstStartAfterAnUpdateGoesToTheSongs() async throws {
        guard let machine = ProcessInfo.processInfo.environment["MACHINE"], !machine.isEmpty else {
            throw XCTSkip("no machine")
        }
        // The two remotes have the same files, except the preferences.
        let before = RemoteStore(languages: ["en"])
        await before.open(folder, machine: machine)
        for _ in 0..<300 where !(before.hasSongs && before.reach == .here) {
            try await Task.sleep(for: .milliseconds(100))
        }
        XCTAssertTrue(before.hasSongs, "the songs were copied")
        _ = try await before.session?.fileInNewFolder(name: "Duets", number: 1001)
        await before.session?.shutdown()
        let preferences = folder.appending(path: "preferences.json")
        try FileManager.default.removeItem(at: preferences)

        let web = webData.httpCookieStore
        let pairs = [
            "km_singer=Z%C3%A9%20%26%20Lu%C3%ADsa", "km_locale=pt-BR", "km_extra=1", "km_access=v2.queue.1.a.b",
            "km_device=0123456789abcdef", "km_hidden=0123456789abcdef",
        ]
        for pair in pairs {
            let header = ["Set-Cookie": "\(pair); Path=/; Max-Age=3600; HttpOnly; SameSite=Lax"]
            let cookie = try XCTUnwrap(HTTPCookie.cookies(withResponseHeaderFields: header, for: page).first)
            XCTAssertTrue(cookie.isHTTPOnly)
            await web.setCookie(cookie)
        }
        settings.set("127.0.0.1:9", forKey: WebRemoteData.machineKey)

        let store = RemoteStore(languages: ["en"])
        await store.open(folder, webRemote: WebRemoteData(cookies: { web }, settings: settings))
        XCTAssertEqual(store.phase, .open)
        XCTAssertTrue(store.hasSongs, "no first start")
        XCTAssertTrue(store.showsExtras)
        let session = try XCTUnwrap(store.session)
        XCTAssertEqual(session.words().language(), "pt-BR")
        let singers = try await session.singers()
        XCTAssertEqual(singers.singingAs, "Zé & Luísa")
        XCTAssertEqual(store.connection.place, machine, "the machine that answered, and not the typed one")
        let folders = try await session.browse(request: BrowseRequest(mode: .favorites, text: ""))
        guard case .folders(let folders) = folders.rows else { return XCTFail("\(folders.rows)") }
        XCTAssertTrue(folders.contains { $0.name == "Duets" }, "\(folders)")

        let kept = try JSONSerialization.jsonObject(with: Data(contentsOf: preferences)) as? [String: Any]
        let access = try XCTUnwrap(kept?["access"] as? [String: Any])
        let ends = try XCTUnwrap(access["until"] as? Double)
        XCTAssertEqual(ends, Date.now.timeIntervalSince1970 + 3600, accuracy: 120, "as the cookie says")
        await session.shutdown()

        let left = await web.allCookies()
        XCTAssertEqual(left.count, pairs.count, "nothing of the web-based remote is deleted")
        XCTAssertNotNil(settings.string(forKey: WebRemoteData.machineKey))
        let again = await WebRemoteData(cookies: unasked, settings: settings).waiting(in: folder)
        XCTAssertNil(again, "once")
    }

    func testANewAppDoesNotStartTheWebView() async {
        let found = await WebRemoteData(cookies: unasked, settings: settings).waiting(in: folder)
        XCTAssertNil(found)
    }

    private func unasked() -> WKHTTPCookieStore {
        XCTFail("the web view is asked for nothing")
        return webData.httpCookieStore
    }
}
