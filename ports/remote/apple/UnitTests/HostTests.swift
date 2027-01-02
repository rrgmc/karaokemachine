import KmRemoteNative
import XCTest

@testable import KaraokeRemoteNative

/// The host's presses, the host's form, and the entries of the sidebar.
@MainActor
final class HostTests: XCTestCase {
    private let session = FakeSession()
    private let store = RemoteStore(
        languages: ["en"], waits: .init(trying: .milliseconds(20), settling: .milliseconds(30)))
    private let home = Connection(
        online: true, address: "http://192.168.1.5:8177", name: "Living Room", reason: nil, hasDemo: true,
        hasSongBook: false)

    override func setUp() async throws {
        await store.open { [session] in session }
        await session.tell(.connection(connection: home))
        await session.tell(.access(access: Samples.access(.host)))
        await session.tell(.now(now: Samples.now()))
        await session.tell(.host(host: Samples.evening()))
    }

    private func eventually(_ what: String, _ held: () -> Bool) async {
        for _ in 0..<400 where !held() { try? await Task.sleep(for: .milliseconds(5)) }
        XCTAssertTrue(held(), what)
    }

    private var waiting: [Int64] { store.host?.waiting.map(\.id) ?? [] }

    func testTheHostTabIsThereForAHostAlone() async {
        XCTAssertTrue(store.tabs.contains(.host))
        store.tab = .host
        await session.tell(.access(access: Samples.access(.control)))
        XCTAssertFalse(store.tabs.contains(.host))
        XCTAssertEqual(store.tab, .songs, "the tab that is gone is left")
    }

    func testADeclinedRequestLeavesAtOnceAndDoesNotComeBack() async {
        let after = Samples.evening(waiting: [2])
        session.hosted = { press in
            XCTAssertEqual(press, .request(1, .decline))
            try await Task.sleep(for: .milliseconds(50))
            return HostAnswer(lists: after, said: nil)
        }
        let press = Task { await store.decide(1, .decline) }
        await eventually("it is gone before the machine answers") { waiting == [2] }
        // This left the machine before the press.
        await session.tell(.host(host: Samples.evening()))
        XCTAssertEqual(waiting, [2])
        await press.value
        XCTAssertEqual(waiting, [2])
        await session.tell(.host(host: after))
        await eventually("the newest told is right in the end") { waiting == [2] }
    }

    func testARefusedPressPutsTheRequestBackAndSaysWhy() async {
        let before = Samples.evening()
        session.hosted = { _ in
            HostAnswer(lists: before, said: Said(tone: .bad, text: "The queue is full."))
        }
        await store.decide(1, .accept)
        XCTAssertEqual(waiting, [1, 2])
        XCTAssertEqual(store.notice?.text, "The queue is full.")
    }

    func testAMoveToAnotherPhoneSaysWhatTheGuestDoes() async throws {
        let lists = Samples.evening()
        session.hosted = { _ in HostAnswer(lists: lists, said: nil) }
        await store.moveToAnotherPhone(try XCTUnwrap(store.host?.singers.first))
        XCTAssertTrue(store.notice?.text.contains("“Ana”") == true, store.notice?.text ?? "nothing")
    }

    func testTheFormKeepsTheNameAndEmptiesTheSong() async {
        session.hostFound = { text in [Samples.song(7, "Found for \(text)")] }
        session.hostAdded = { number, singer in Said(tone: .good, text: "Queued \(number) for \(singer).") }
        let form = HostModel(store: store, wait: .milliseconds(5))
        form.name = "Otto"
        form.text = "lan"
        form.text = "lantern"
        await eventually("one search, for the whole of the text") {
            form.found?.first?.title == "Found for lantern"
        }
        let isDone = await form.add(7)
        XCTAssertTrue(isDone)
        XCTAssertEqual(store.notice?.text, "Queued 7 for Otto.")
        XCTAssertEqual(form.name, "Otto")
        XCTAssertEqual(form.text, "")
        XCTAssertNil(form.found)
    }

    func testARefusedAddKeepsTheSong() async {
        session.hostFound = { _ in [Samples.song(7, "Lantern")] }
        session.hostAdded = { _, _ in Said(tone: .warn, text: "Type the singer's name first.") }
        let form = HostModel(store: store, wait: .milliseconds(5))
        form.text = "lantern"
        await eventually("found") { form.found != nil }
        let isDone = await form.add(7)
        XCTAssertFalse(isDone)
        XCTAssertEqual(form.text, "lantern")
        XCTAssertEqual(form.found?.count, 1)
    }

    func testASongFromTheSongsTabIsNotSearchedForAgain() async throws {
        session.hostFound = { _ in [] }
        let form = HostModel(store: store, wait: .milliseconds(5))
        store.addForSinger(Samples.song(9, "Lantern"))
        XCTAssertEqual(store.tab, .host)
        form.take(try XCTUnwrap(store.songForHost))
        XCTAssertEqual(form.part, .singers)
        try await Task.sleep(for: .milliseconds(60))
        XCTAssertEqual(form.found?.map(\.number), [9])
        form.text = "Lanter"
        await eventually("another text is searched for") { form.found?.isEmpty == true }
    }

    // MARK: The sidebar

    func testTheSidebarHasTheListsAndTheScreens() {
        var entries: [SidebarEntry] = [
            .list(.songs), .list(.artists), .list(.favorites), .screen(.now), .screen(.queue), .screen(.host),
        ]
        #if os(iOS)
        // On a Mac it is the Settings window.
        entries.append(.screen(.setup))
        #endif
        XCTAssertEqual(SidebarEntry.entries(store.tabs), entries)
        XCTAssertEqual(SidebarEntry.shown(.songs, .artists), .list(.artists))
        XCTAssertEqual(SidebarEntry.shown(.now, .songs), .screen(.now))
    }

    func testTheQueueIsNotCountedWhileTheMachineIsAway() async {
        await session.tell(.queue(queue: Samples.queue("One", "Two")))
        XCTAssertEqual(store.queueCount, 2)
        await session.tell(
            .connection(
                connection: Connection(
                    online: false, address: home.address, name: nil, reason: "Away.", hasDemo: true,
                    hasSongBook: false)))
        await eventually("the count goes with the queue") { store.queueCount == 0 }
    }

    // MARK: Setup

    func testAnotherLanguageChangesTheWordsAndTheLists() async {
        let lists = store.songsVersion
        await store.setLanguage("pt-BR")
        XCTAssertEqual(store.words("tab-queue"), "Fila")
        XCTAssertGreaterThan(store.songsVersion, lists)
    }
}
