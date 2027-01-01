import AppKit
import KmRemoteNative
import SwiftUI
import XCTest

@testable import KaraokeRemoteNative

/// The menu bar: every command has a shortcut of its own, and does nothing where it cannot be used.
@MainActor
final class MenuBarTests: XCTestCase {
    private let session = FakeSession()
    private let home = Connection(
        online: true, address: "http://192.168.1.5:8177", name: "Living Room", reason: nil, hasDemo: true,
        hasSongBook: false)

    private func opened(_ level: AccessLevel? = nil, hasSongs: Bool = true) async -> MacModel {
        if hasSongs { session.isCopied = true }
        session.reader = { _ in Samples.browse(songs: [Samples.song(1, "One"), Samples.song(2, "Two")]) }
        let app = MacModel(store: RemoteStore(languages: ["en"]))
        await app.store.open { [session] in session }
        guard let level else { return app }
        await session.tell(.connection(connection: home))
        await session.tell(.access(access: Samples.access(level)))
        await session.tell(.now(now: Samples.now()))
        await session.tell(.queue(queue: Samples.queue("Kite Season", "Harbor")))
        await session.tell(.host(host: Samples.evening()))
        return app
    }

    private func commands(_ app: MacModel) -> [MenuCommand] { MenuBar(app: app).all.flatMap { $0 }.flatMap { $0 } }

    private func enabled(_ app: MacModel) -> Set<String> {
        Set(commands(app).filter(\.isEnabled).map(\.title))
    }

    private func press(_ title: String, _ app: MacModel) throws {
        let command = try XCTUnwrap(commands(app).first { $0.title == title }, title)
        XCTAssertTrue(command.isEnabled, title)
        command.perform()
    }

    private func eventually(_ what: String, _ held: () -> Bool) async {
        for _ in 0..<400 where !held() { try? await Task.sleep(for: .milliseconds(5)) }
        XCTAssertTrue(held(), what)
    }

    func testEveryShortcutIsForOneCommand() async {
        let commands = commands(await opened(.host))
        XCTAssertEqual(Set(commands.map(\.shortcut)).count, commands.count)
        XCTAssertEqual(Set(commands.map(\.title)).count, commands.count)
    }

    /// The menu bar answers before a text field, so its commands may not be the keys that edit a text, nor
    /// the ones that every Mac app has.
    func testNoShortcutIsTheSystems() async {
        let system: [KeyboardShortcut] =
            "acvxzqwhm,".map { KeyboardShortcut(KeyEquivalent($0)) }
            + [KeyboardShortcut("z", modifiers: [.command, .shift]), KeyboardShortcut("h", modifiers: [.command, .option])]
            + "sfqd".map { KeyboardShortcut(KeyEquivalent($0), modifiers: [.command, .control]) }
            + [KeyEquivalent.leftArrow, .rightArrow, .upArrow, .downArrow, .delete].flatMap {
                [KeyboardShortcut($0), KeyboardShortcut($0, modifiers: [.command, .shift])]
            }
        for command in commands(await opened(.host)) {
            XCTAssertFalse(system.contains(command.shortcut), command.title)
            XCTAssertTrue(command.shortcut.modifiers.contains(.command), command.title)
        }
    }

    func testAFirstStartHasOnlyTheSearchForAMachine() async {
        let app = await opened(hasSongs: false)
        await app.machine.read()
        XCTAssertEqual(enabled(app), ["Rescan"])
    }

    func testWithTheMachineAwayTheListsGoOn() async {
        let app = await opened()
        XCTAssertEqual(
            enabled(app),
            [
                "Save a backup…", "Restore from a file…", "Find a song…", "Songs", "Artists", "Favorites",
                "Now", "Queue", "Refresh song list",
            ])
    }

    /// Its level is remembered, and each step says no by itself.
    func testNoSongIsAskedOfAMachineThatIsAway() async throws {
        let app = await opened()
        await app.store.changed(update: .access(access: Samples.access(.control)))
        await app.screens.openSongs()
        await app.screens.songs?.list.settled()
        app.screens.songs?.list.selected = 0
        await app.store.changed(
            update: .connection(
                connection: Connection(
                    online: false, address: "http://192.168.1.5:8177", name: nil, reason: nil, hasDemo: false,
                    hasSongBook: false)))
        for _ in 0..<100 where app.store.awayReason == nil { try await Task.sleep(for: .milliseconds(100)) }
        let enabled = enabled(app)
        XCTAssertFalse(enabled.contains("Add to queue"))
        XCTAssertFalse(enabled.contains("Play now"))
        XCTAssertTrue(enabled.contains("Add to favorites…"))
    }

    func testAGuestMayAskForASongAndNoMore() async {
        let app = await opened(.request)
        await app.screens.openSongs()
        await app.screens.songs?.list.settled()
        XCTAssertFalse(enabled(app).contains("Add to queue"), "no row is selected")
        app.screens.songs?.list.selected = 0
        let enabled = enabled(app)
        XCTAssertTrue(enabled.contains("Add to queue"))
        XCTAssertTrue(enabled.contains("Add to favorites…"))
        for title in ["Play now", "Skip to the next song", "Raise key", "Host", "Start a new evening…"] {
            XCTAssertFalse(enabled.contains(title), title)
        }
    }

    func testTheSongMenuActsOnTheSelectedRow() async throws {
        let asked = Asked()
        session.added = { number, action, _ in
            await asked.add(number, action)
            return .added(mark: .queued, label: "queued", said: Said(tone: .good, text: "Queued."))
        }
        let app = await opened(.host)
        await app.screens.openSongs()
        await app.screens.songs?.list.settled()
        app.screens.songs?.list.selected = 1
        try press("Play next", app)
        await eventually("a song is added") { app.store.badges[2] != nil }
        let all = await asked.all
        XCTAssertEqual(all, ["2 next"])
        try press("Add to favorites…", app)
        XCTAssertEqual(app.screens.shownList?.filing?.number, 2)
        try press("Add for a singer on the Host tab", app)
        XCTAssertEqual(app.store.tab, .host)
        XCTAssertEqual(app.store.songForHost?.number, 2)
        XCTAssertFalse(enabled(app).contains("Add to queue"), "the list is not on the screen")
    }

    func testTheQueueMenuActsOnTheSelectedSong() async throws {
        let moves = Moves()
        session.moved = { entry, change in
            await moves.add(entry, change)
            return QueueAnswer(queue: Samples.queue("Harbor", "Kite Season"), said: nil)
        }
        let app = await opened(.control)
        app.store.tab = .queue
        XCTAssertFalse(enabled(app).contains("Move down"))
        app.screens.queueEntry = SelectedEntry(id: 10)
        XCTAssertFalse(enabled(app).contains("Move up"), "it is the first")
        try press("Move down", app)
        await eventually("moved") { app.store.queue.first?.title == "Harbor" }
        let all = await moves.all
        XCTAssertEqual(all, ["10 down"])
        app.store.tab = .songs
        XCTAssertFalse(enabled(app).contains("Move down"), "the queue is not on the screen")
    }

    func testThePlayerFollowsTheSong() async throws {
        let app = await opened(.control)
        XCTAssertTrue(enabled(app).isSuperset(of: ["Pause", "Stop", "Raise key", "Faster", "Guide melody"]))
        XCTAssertFalse(enabled(app).contains("Demo song"))
        await session.tell(.now(now: Samples.now("Film", hint: "The key cannot change in a video song.")))
        XCTAssertFalse(enabled(app).contains("Raise key"))
        XCTAssertTrue(enabled(app).contains("Raise music volume"))
        await session.tell(.now(now: Samples.now("", canStartDemo: true)))
        XCTAssertTrue(enabled(app).isSuperset(of: ["Play", "Demo song"]))
        XCTAssertFalse(enabled(app).contains("Stop"))
        try press("Show the player", app)
        XCTAssertTrue(app.screens.showsPlayer)
        try press("Now", app)
        XCTAssertEqual(app.store.tab, .now)
        XCTAssertFalse(enabled(app).contains("Show the player"), "the screen shows it")
    }

    func testANewEveningIsAskedAboutFirst() async throws {
        let app = await opened(.host)
        try press("Start a new evening…", app)
        XCTAssertTrue(app.screens.asksForNewEvening)
    }

    /// The commands as AppKit has them, with the key and the state of each.
    func testTheMenusHoldTheCommands() async throws {
        guard #available(macOS 14.4, *) else { throw XCTSkip("no menu outside the menu bar") }
        let app = await opened(.host)
        let menu = NSHostingMenu(rootView: MenuItems(app: app, menu: \.player))
        menu.update()
        let items = menu.items.filter { !$0.isSeparatorItem }
        XCTAssertEqual(items.map(\.title), MenuBar(app: app).player.flatMap { $0 }.map(\.title))
        let pause = try XCTUnwrap(items.first)
        XCTAssertEqual(pause.keyEquivalent, "p")
        XCTAssertEqual(pause.keyEquivalentModifierMask, .command)
        XCTAssertTrue(items.allSatisfy { !$0.keyEquivalent.isEmpty })
        XCTAssertEqual(items.first { $0.title == "Demo song" }?.isEnabled, false)
    }

    private actor Asked {
        private(set) var all: [String] = []
        func add(_ number: Int32, _ action: SongAction) { all.append("\(number) \(action)") }
    }

    private actor Moves {
        private(set) var all: [String] = []
        func add(_ entry: Int64, _ change: QueueMove) { all.append("\(entry) \(change)") }
    }
}
