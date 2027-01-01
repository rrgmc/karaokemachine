#if os(iOS)
import KmRemoteNative
import SwiftUI
import XCTest

@testable import KaraokeRemoteNative

/// The song list in a window, where SwiftUI lays it out. What the list is told by hand is in `ListTests`.
@MainActor
final class ListWindowTests: XCTestCase {
    private var window: UIWindow?
    private var session = FakeSession()
    private var titled: @Sendable (Int) -> String = { "Song \($0)" }
    /// How long the next page takes.
    private var pageDelay = Duration.zero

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
        window?.isHidden = true
        session = FakeSession()
        session.isCopied = true
        session.startingPlace = ListPlace(
            request: BrowseRequest(mode: folder == nil ? .songs : .favorites, folder: folder, count: 100), row: row)
        let songs = (1...300).map { Samples.song(Int32($0), titled($0)) }
        let pageDelay = pageDelay
        session.reader = { asked in
            if asked.offset > 0 { try await Task.sleep(for: pageDelay) }
            if fails { throw SessionError.Failed(kind: .broken, said: Said(tone: .bad, text: "Broken.")) }
            let from = Int(asked.offset), many = asked.count > 0 ? Int(asked.count) : 50
            return Samples.browse(
                songs: Array(songs.dropFirst(from).prefix(many)), more: from + many < 300, problems: problems)
        }
        let store = RemoteStore(languages: ["en"])
        store.tab = tab
        let screens = ScreenModels(store: store)
        await store.open { [session] in session }
        // A simulator that was just started runs the first test before the app has its scene.
        for _ in 0..<100 where UIApplication.shared.connectedScenes.isEmpty {
            try await Task.sleep(for: .milliseconds(100))
        }
        let scene = try XCTUnwrap(UIApplication.shared.connectedScenes.first as? UIWindowScene)
        let window = UIWindow(windowScene: scene)
        window.frame = CGRect(origin: .zero, size: size)
        window.rootViewController = UIHostingController(
            rootView: RootView(store: store, screens: screens).dynamicTypeSize(text))
        window.makeKeyAndVisible()
        self.window = window
        await screens.openSongs()
        // A busy computer needs longer to draw the first list than to settle it.
        if tab == .songs, !fails {
            let end = ContinuousClock.now + .seconds(20)
            while foundList == nil, .now < end { try await Task.sleep(for: .milliseconds(100)) }
        }
        try await Task.sleep(for: .seconds(2))
        return (store, try XCTUnwrap(screens.shownList))
    }

    func testTheListOpensAtItsRow() async throws {
        let (_, list) = try await open(at: 68)
        XCTAssertFalse(list.isOnItsWay)
        try assertAtTheTop(68, list)
    }

    /// Titles of one, two and three lines, so that a height that is guessed is wrong.
    func testTheListOpensAtItsRowAmongRowsOfEveryHeight() async throws {
        titled = { number in "Song \(number) " + String(repeating: "of a very long evening ", count: number * 7 % 5) }
        for text in [DynamicTypeSize.large, .xxxLarge, .accessibility5] {
            for row in [Int32(3), 71, 139] {
                let (_, list) = try await open(at: row, text: text)
                try assertAtTheTop(Int(row), list)
            }
        }
    }

    /// A row near the end of what is read asks for the next page, which comes while the list goes there or just
    /// after. The heights above the row are still guesses then.
    func testTheListStaysAtItsRowWhenTheNextPageComes() async throws {
        titled = { number in "Song \(number) " + String(repeating: "of a very long evening ", count: number * 7 % 5) }
        for text in [DynamicTypeSize.large, .xxxLarge, .accessibility5] {
            for delay in [0, 30, 100] {
                pageDelay = .milliseconds(delay)
                let (_, list) = try await open(at: 139, text: text)
                // Two can come, when the jump goes too far before the heights are known.
                XCTAssertGreaterThanOrEqual(list.count, 200, "the next page came")
                try assertAtTheTop(139, list)
            }
        }
    }

    /// What the system does now and then, when it corrects the heights above the row that the list just reached.
    func testARowThatLeavesTheTopAtOnceComesBack() async throws {
        let (_, list) = try await open(at: 68)
        let there = await list.scroll.go(to: 90)
        XCTAssertTrue(there)
        let view = try systemList()
        view.contentOffset.y += 210
        XCTAssertNotEqual(list.scroll.top, 90)
        try await Task.sleep(for: .milliseconds(200))
        try assertAtTheTop(90, list)
        view.contentOffset.y += 210
        try await Task.sleep(for: .milliseconds(200))
        try assertAtTheTop(90, list)
        // Only in the first moments. Then the list is the person's.
        try await Task.sleep(for: .milliseconds(600))
        view.contentOffset.y += 210
        try await Task.sleep(for: .milliseconds(300))
        XCTAssertNotEqual(list.scroll.top, 90)
    }

    /// On an iPhone on its side, what stands above the rows can be higher than the screen.
    func testTheListIsSeenWhenItsHeaderFillsTheScreen() async throws {
        let (_, list) = try await open(
            at: 68, size: CGSize(width: 874, height: 402), text: .accessibility5,
            problems: (1...4).map { "Package \($0) could not be read, because its file is damaged." })
        XCTAssertFalse(list.isOnItsWay, "the list is not invisible")
        try assertAtTheTop(68, list)
    }

    func testAListOfAnotherTabIsSeenLater() async throws {
        let (store, list) = try await open(at: 68, on: .setup)
        store.tab = .songs
        try await Task.sleep(for: .seconds(2))
        XCTAssertFalse(list.isOnItsWay)
        try assertAtTheTop(68, list)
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

    /// Scrolls as a finger does, further than the first pages, and opens the app again.
    func testThePlaceIsKeptAfterARestart() async throws {
        let (_, list) = try await open(at: 0)
        var row = 0
        for _ in 0..<6 {
            let view = try systemList()
            view.setContentOffset(CGPoint(x: 0, y: view.contentOffset.y + 700), animated: true)
            try await Task.sleep(for: .milliseconds(900))
            row = list.scroll.top
        }
        XCTAssertGreaterThan(list.count, 50, "the next page came by itself")
        XCTAssertGreaterThan(row, 40)
        let kept = try XCTUnwrap(session.places.last)
        XCTAssertEqual(Int(kept.row), row, "the place is kept once the list stands still")
        let (_, again) = try await open(at: kept.row)
        try assertAtTheTop(row, again)
    }

    func testTheNextPageMovesNothing() async throws {
        let (_, list) = try await open(at: 120)
        XCTAssertEqual(list.count, 150)
        await list.more()
        try await Task.sleep(for: .milliseconds(300))
        XCTAssertEqual(list.count, 200)
        try assertAtTheTop(120, list)
    }

    /// The top joins the list on a phone that is turned, and leaves it again.
    func testAPhoneThatIsTurnedKeepsItsRow() async throws {
        let (_, list) = try await open(at: 68)
        for size in [CGSize(width: 874, height: 402), CGSize(width: 402, height: 874)] {
            window?.frame = CGRect(origin: .zero, size: size)
            try await Task.sleep(for: .seconds(1))
            try assertAtTheTop(68, list)
        }
    }

    func testASearchStartsAtTheTop() async throws {
        let (_, list) = try await open(at: 68)
        list.narrow { $0.text = "song" }
        await list.settled()
        try await Task.sleep(for: .milliseconds(300))
        XCTAssertEqual(list.scroll.top, ListScroll.header)
    }

    /// The strip above the list takes its room. No row becomes higher or lower.
    func testNoRowChangesWhenTheMachineGoesAndComesBack() async throws {
        let (store, list) = try await open(at: 68)
        store.showExtras(true)
        func heights(online: Bool) async throws -> [CGFloat] {
            await store.changed(update: .access(access: Samples.access(.control)))
            await store.changed(
                update: .connection(
                    connection: Connection(
                        online: online, address: "http://192.168.1.5:8177", name: nil, reason: nil, hasDemo: false,
                        hasSongBook: false)))
            await store.changed(update: .now(now: Samples.now(online: online)))
            for _ in 0..<100 where (store.awayReason == nil) != online {
                try await Task.sleep(for: .milliseconds(100))
            }
            XCTAssertEqual(store.awayReason == nil, online)
            try await Task.sleep(for: .milliseconds(400))
            let view = try systemList()
            return (69...72).compactMap { view.cellForItem(at: IndexPath(item: $0, section: 0))?.frame.height }
        }
        let here = try await heights(online: true)
        XCTAssertEqual(here.count, 4)
        let away = try await heights(online: false)
        XCTAssertEqual(away, here)
        XCTAssertEqual(list.scroll.top, 68)
        let back = try await heights(online: true)
        XCTAssertEqual(back, here)
    }

    /// What the system does now and then on an iPad, when it measures the rows above. Only half a row, so that
    /// no other row is the one at the top.
    func testAListThatTheStripMovedGoesBack() async throws {
        let (store, list) = try await open(at: 68)
        await store.changed(update: .now(now: Samples.now(online: false)))
        let view = try systemList()
        // Not the offset: it changes with the heights that are measured above.
        func place() -> CGFloat? {
            view.layoutAttributesForItem(at: IndexPath(item: 69, section: 0)).map { $0.frame.minY - view.contentOffset.y }
        }
        let before = try XCTUnwrap(place())
        list.scroll.stay()
        view.contentOffset.y -= 40
        try await Task.sleep(for: .milliseconds(700))
        XCTAssertEqual(try XCTUnwrap(place()), before, accuracy: 1)
        XCTAssertEqual(list.scroll.top, 68)
    }

    // MARK: The system's list

    private var foundList: UICollectionView? {
        func find(_ view: UIView) -> UICollectionView? {
            if let list = view as? UICollectionView { return list }
            // Not `lazy.compactMap(find).first`: it asks each view twice, so each level of views doubles the time.
            for child in view.subviews {
                if let list = find(child) { return list }
            }
            return nil
        }
        return window.flatMap(find)
    }

    private func systemList() throws -> UICollectionView { try XCTUnwrap(foundList) }

    /// The row stands right under the bars, to the point.
    private func assertAtTheTop(_ row: Int, _ list: BrowseList, line: UInt = #line) throws {
        XCTAssertEqual(list.scroll.top, row, line: line)
        let view = try systemList()
        let place = try XCTUnwrap(view.layoutAttributesForItem(at: IndexPath(item: row + 1, section: 0)))
        XCTAssertEqual(
            place.frame.minY, view.contentOffset.y + view.adjustedContentInset.top, accuracy: 1, line: line)
        XCTAssertNotNil(view.cellForItem(at: IndexPath(item: row + 1, section: 0)), "it is drawn", line: line)
    }
}
#endif
