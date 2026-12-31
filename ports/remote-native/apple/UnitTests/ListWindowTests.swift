#if os(iOS)
import KmRemoteNative
import SwiftUI
import XCTest

@testable import KaraokeRemoteNative

/// The song list in a window, where SwiftUI lays it out. What the list is told by hand is in `ListTests`.
@MainActor
final class ListWindowTests: XCTestCase {
    private var window: UIWindow?

    override func tearDown() async throws {
        window?.isHidden = true
        window?.rootViewController = nil
        window = nil
    }

    /// Opens the app at a kept row, and returns its song list once nothing moves any more.
    private func open(
        at row: Int32, size: CGSize = CGSize(width: 402, height: 874), text: DynamicTypeSize = .large,
        problems: [String] = [], folder: Int64? = nil, on tab: AppTab = .songs, fails: Bool = false
    ) async throws -> (RemoteStore, BrowseList) {
        let session = FakeSession()
        session.packageList = [
            PackageSetting(id: "a", name: "A", songs: "300", shown: true, uncurated: false, linked: false)
        ]
        session.startingPlace = ListPlace(
            request: BrowseRequest(mode: folder == nil ? .songs : .favorites, folder: folder, count: 100), row: row)
        let songs = (1...300).map { Samples.song(Int32($0), "Song \($0)") }
        session.reader = { asked in
            if fails { throw SessionError.Failed(kind: .broken, said: Said(tone: .bad, text: "Broken.")) }
            let from = Int(asked.offset), many = asked.count > 0 ? Int(asked.count) : 50
            return Samples.browse(
                songs: Array(songs.dropFirst(from).prefix(many)), more: from + many < 300, problems: problems)
        }
        let store = RemoteStore(languages: ["en"])
        store.tab = tab
        let screens = ScreenModels(store: store)
        await store.open { session }
        let scene = try XCTUnwrap(UIApplication.shared.connectedScenes.first as? UIWindowScene)
        let window = UIWindow(windowScene: scene)
        window.frame = CGRect(origin: .zero, size: size)
        window.rootViewController = UIHostingController(
            rootView: RootView(store: store, screens: screens).dynamicTypeSize(text))
        window.makeKeyAndVisible()
        self.window = window
        await screens.openSongs()
        try await Task.sleep(for: .seconds(2))
        return (store, try XCTUnwrap(screens.shownList))
    }

    func testTheListOpensAtItsRow() async throws {
        let (_, list) = try await open(at: 68)
        XCTAssertFalse(list.isOnItsWay)
        XCTAssertEqual(list.top, 68)
    }

    /// On an iPhone on its side, what stands above the rows can be higher than the screen.
    func testTheListIsSeenWhenItsHeaderFillsTheScreen() async throws {
        let (_, list) = try await open(
            at: 68, size: CGSize(width: 874, height: 402), text: .accessibility5,
            problems: (1...4).map { "Package \($0) could not be read, because its file is damaged." })
        XCTAssertFalse(list.isOnItsWay, "the list is not invisible")
        XCTAssertEqual(list.top, 68)
    }

    func testAListOfAnotherTabIsSeenLater() async throws {
        let (store, list) = try await open(at: 68, on: .setup)
        store.tab = .songs
        try await Task.sleep(for: .seconds(2))
        XCTAssertFalse(list.isOnItsWay)
        XCTAssertEqual(list.top, 68)
    }

    func testAListThatCannotBeReadIsSeen() async throws {
        let (_, list) = try await open(at: 68, fails: true)
        XCTAssertEqual(list.failure, "Broken.")
        XCTAssertFalse(list.isOnItsWay)
    }

    /// The core answers for a folder that is gone too, and its name is missing.
    func testAFolderThatIsGoneIsSeen() async throws {
        let (_, list) = try await open(at: 68, folder: 7)
        XCTAssertFalse(list.isOnItsWay)
    }
}
#endif
