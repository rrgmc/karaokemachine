import AppKit
import KmRemoteNative
import SwiftUI
import Vision
import XCTest

@testable import KaraokeRemote

/// What the Mac app has and a phone has not: a folder among those of other programs, a file saved where
/// somebody chooses, codes read from a picture, a list for the keyboard, and one window.
@MainActor
final class MacAppTests: XCTestCase {
    private var scratch = URL.temporaryDirectory

    override func setUp() async throws {
        scratch = URL.temporaryDirectory.appending(path: "mac-tests-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
    }

    override func tearDown() async throws { try? FileManager.default.removeItem(at: scratch) }

    // MARK: Its own folder

    /// The released app's folder is beside this one's, with files of the same names.
    func testADevelopmentBuildNeverTouchesTheRealFavorites() async throws {
        XCTAssertEqual(RemoteFolder.standard.lastPathComponent, "km-remote-dev")
        XCTAssertEqual(RemoteFolder.name(forApp: "com.karaokemachine.remote"), "km-remote")
        XCTAssertEqual(RemoteFolder.name(forApp: nil), "km-remote-dev")
        let theirs = scratch.appending(path: "km-remote")
        let mine = scratch.appending(path: RemoteFolder.standard.lastPathComponent)
        let names = ["catalog.sqlite", "favorites.sqlite", "favourites.sqlite", "preferences.json"]
        try FileManager.default.createDirectory(at: theirs, withIntermediateDirectories: true)
        for name in names { try Data(name.utf8).write(to: theirs.appending(path: name)) }

        XCTAssertNotNil(getenv("KM_NO_MDNS"), "a test looks for nobody on the network")
        let session = try await Session.open(
            config: SessionConfig(
                dataFolder: mine.path(percentEncoded: false), languages: ["en"], machine: "127.0.0.1:9"))
        _ = try await session.fileInNewFolder(name: "Duets", number: 1)
        try await session.setLanguage(tag: "pt-BR")
        await session.shutdown()

        let made = try FileManager.default.contentsOfDirectory(atPath: mine.path(percentEncoded: false))
        XCTAssertTrue(made.contains("preferences.json"), "\(made)")
        XCTAssertEqual(
            try FileManager.default.contentsOfDirectory(atPath: theirs.path(percentEncoded: false)).sorted(),
            names.sorted())
        for name in names {
            XCTAssertEqual(try Data(contentsOf: theirs.appending(path: name)), Data(name.utf8), name)
        }
        XCTAssertEqual(
            try FileManager.default.contentsOfDirectory(atPath: scratch.path(percentEncoded: false)).sorted(),
            ["km-remote", mine.lastPathComponent].sorted())
    }

    // MARK: The backup

    func testABackupGoesWhereSomebodyChooses() async throws {
        let session = FakeSession()
        session.backup = BackupFile(name: "km-favorites.json", text: #"{"folders":[]}"#)
        let app = MacModel(store: RemoteStore(languages: ["en"]))
        await app.store.open { session }
        let place = scratch.appending(path: "mine.json")
        app.write(session.backup, to: place)
        XCTAssertEqual(try String(contentsOf: place, encoding: .utf8), session.backup.text)
        XCTAssertEqual(app.store.notice, Notice(text: "Saved mine.json.", level: .good))
        app.write(session.backup, to: scratch.appending(path: "nowhere/mine.json"))
        XCTAssertEqual(app.store.notice?.level, .alert)
    }

    func testWithNoFavoritesThereIsNoPanel() async {
        let app = MacModel(store: RemoteStore(languages: ["en"]))
        await app.store.open { FakeSession() }
        await app.saveBackup()
        XCTAssertEqual(
            app.store.notice?.text, "There are no favorites here yet, so there is nothing to save.")
    }

    // MARK: The camera

    /// The largest code that a folder makes has 177 squares on a side.
    func testACodeIsReadFromAPicture() throws {
        for digits in [40, 2900] {
            let text = String(String(repeating: "0123456789", count: 290).prefix(digits))
            let renderer = ImageRenderer(content: QRCard(code: .sample(text), label: "").frame(width: 352))
            renderer.scale = 3
            let image = try XCTUnwrap(renderer.cgImage)
            XCTAssertEqual(CodeReader.text(in: VNImageRequestHandler(cgImage: image)), text, "\(digits) digits")
        }
        let blank = ImageRenderer(content: Color.white.frame(width: 100, height: 100))
        XCTAssertNil(CodeReader.text(in: VNImageRequestHandler(cgImage: try XCTUnwrap(blank.cgImage))))
    }

    // MARK: The keyboard

    /// A window with 300 songs, and their table. The sidebar is a table too, with fewer rows.
    private func songs(at row: Int32 = 0) async throws -> (MacWindow, BrowseList, NSTableView) {
        let session = FakeSession()
        session.isCopied = true
        session.startingPlace = ListPlace(
            request: BrowseRequest(
                mode: .songs, text: "", language: "", tags: [], initial: "", artist: nil, folder: nil, offset: 0,
                count: 50), row: row)
        let songs = (1...300).map { Samples.song(Int32($0), "Song \($0)") }
        session.reader = { Samples.browse(songs: Array(songs.prefix(Int($0.offset + $0.count)).dropFirst(Int($0.offset)))) }
        let app = MacModel(store: RemoteStore(languages: ["en"]))
        await app.store.open { session }
        let window = MacWindow(MainView(app: app))
        // A slow computer can take longer than any fixed time. Before the songs are there, the longest table is
        // the sidebar's, and nothing can be selected.
        for _ in 0..<400 where !hasItsSongs(app, window) { await window.settle(.milliseconds(25)) }
        XCTAssertTrue(hasItsSongs(app, window), "the songs are in their table, which has the keyboard")
        await window.settle(.seconds(1))
        let list = try XCTUnwrap(app.screens.songs?.list)
        return (window, list, try XCTUnwrap(tables(window).last))
    }

    private func hasItsSongs(_ app: MacModel, _ window: MacWindow) -> Bool {
        guard let list = app.screens.songs?.list, list.count > 0, let table = tables(window).last else { return false }
        return table.numberOfRows > list.count && window.window.firstResponder === table
    }

    /// The tables of a window, the shortest first.
    private func tables(_ window: MacWindow) -> [NSTableView] {
        window.views(of: NSTableView.self).sorted { $0.numberOfRows < $1.numberOfRows }
    }

    private func press(_ key: Int, _ character: Int, in table: NSTableView) throws {
        let text = String(UnicodeScalar(character)!)
        table.window?.sendEvent(
            try XCTUnwrap(
                NSEvent.keyEvent(
                    with: .keyDown, location: .zero, modifierFlags: [.numericPad, .function], timestamp: 0,
                    windowNumber: table.window?.windowNumber ?? 0, context: nil, characters: text,
                    charactersIgnoringModifiers: text, isARepeat: false, keyCode: UInt16(key))))
    }

    func testTheArrowsGoThroughTheList() async throws {
        let (window, list, table) = try await songs()
        defer { window.close() }
        list.select(by: 1)
        await window.settle()
        for _ in 0..<30 {
            try press(125, NSDownArrowFunctionKey, in: table)
            await window.settle(.milliseconds(20))
        }
        await window.settle()
        XCTAssertEqual(list.selectedSong?.number, 31)
        XCTAssertTrue(table.visibleRect.contains(table.rect(ofRow: 31)), "the list follows the selection")
        try press(126, NSUpArrowFunctionKey, in: table)
        await window.settle()
        XCTAssertEqual(list.selectedSong?.number, 30)
        list.narrow { $0.text = "x" }
        XCTAssertNil(list.selected, "another list")
    }

    func testTheListOpensAtItsRow() async throws {
        let (window, list, table) = try await songs(at: 68)
        defer { window.close() }
        XCTAssertFalse(list.isOnItsWay)
        XCTAssertEqual(list.scroll.top, 68)
        // The first row is what stands above the songs.
        let line = table.visibleRect.minY + (table.enclosingScrollView?.contentInsets.top ?? 0)
        XCTAssertEqual(table.rect(ofRow: 69).minY, line, accuracy: 1)
    }

    func testTheKeyboardOpensAnArtist() async {
        let list = BrowseList(mode: .artists, sentence: { "\($0)" }) { _ in
            Browse(
                rows: .artists(artists: [ArtistRow(name: "Copper Lake", count: "12 songs")]), more: false,
                total: nil, summary: "", empty: "", folderName: nil, notHere: [], languages: [],
                tagChoices: [], offersInitials: true, packageProblems: [])
        }
        list.start()
        await list.settled()
        list.select(by: 1)
        XCTAssertEqual(list.selectedList, .artist("Copper Lake"))
        XCTAssertNil(list.selectedSong)
    }

    // MARK: The window

    func testTheSearchFieldTakesTheKeyboard() async throws {
        let session = FakeSession()
        session.isCopied = true
        let app = MacModel(store: RemoteStore(languages: ["en"]))
        await app.store.open { session }
        let window = MacWindow(MainView(app: app))
        defer { window.close() }
        await window.settle()
        XCTAssertTrue(SearchField.takeKeyboard(in: window.window))
        await window.settle()
        XCTAssertTrue(window.window.firstResponder is NSText, "\(String(describing: window.window.firstResponder))")
        app.store.tab = .queue
        await window.settle()
        XCTAssertFalse(SearchField.takeKeyboard(in: window.window), "the queue has no search")
    }

    func testTheWindowComesBackWhereItWas() async {
        let name = "mac-tests-\(UUID().uuidString)"
        defer { NSWindow.removeFrame(usingName: name) }
        let first = MacWindow(Color.clear.background(WindowPlace(name: name)), size: nil)
        await first.settle()
        let place = NSRect(x: 60, y: 80, width: 820, height: 610)
        first.window.setFrame(place, display: false)
        first.window.saveFrame(usingName: name)
        // Two windows cannot have one name.
        first.window.setFrameAutosaveName("")
        first.close()
        await first.settle()
        let second = MacWindow(Color.clear.background(WindowPlace(name: name)), size: nil)
        defer { second.close() }
        await second.settle()
        XCTAssertEqual(second.window.frame, place)
    }

    // MARK: What a window shows

    /// The rows of the sidebar, and the folder that a command opens over the list.
    func testTheWindowHasItsSidebarAndOpensAFolder() async throws {
        let evening = await Evening.open(language: "en")
        let window = MacWindow(MainView(app: evening.app))
        defer { window.close() }
        await window.settle()
        XCTAssertEqual(tables(window).first?.numberOfRows, 6, "songs, artists, favorites, now, queue and host")
        evening.app.store.show(.favorites)
        await window.settle()
        XCTAssertEqual(window.window.title, "Favorites")
        evening.app.screens.songs?.path = [.folder(1, name: "Duets")]
        for _ in 0..<30 where window.window.title != "Duets" { await window.settle(.milliseconds(100)) }
        XCTAssertEqual(window.window.title, "Duets")
        evening.app.screens.showsPlayer = true
        evening.app.store.tab = .now
        for _ in 0..<30 where window.window.title != "Now" { await window.settle(.milliseconds(100)) }
        XCTAssertEqual(window.window.title, "Now")
        XCTAssertFalse(evening.app.screens.showsPlayer, "the same card is on the screen")
    }
}
