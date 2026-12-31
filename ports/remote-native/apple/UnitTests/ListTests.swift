import KmRemoteNative
import XCTest

@testable import KaraokeRemoteNative

/// A list of songs, and the place in it that the Songs tab returns to.
@MainActor
final class ListTests: XCTestCase {
    /// Holds each question until the test answers it.
    @MainActor private final class Desk {
        private(set) var asked: [BrowseRequest] = []
        private var waiting: [CheckedContinuation<Browse, any Error>] = []

        func read(_ request: BrowseRequest) async throws -> Browse {
            asked.append(request)
            return try await withCheckedThrowingContinuation { waiting.append($0) }
        }

        func answer(_ page: Browse) { waiting.removeFirst().resume(returning: page) }

        func fail() {
            waiting.removeFirst().resume(
                throwing: SessionError.Failed(kind: .broken, said: Said(tone: .bad, text: "Broken.")))
        }

        func questions(_ count: Int) async {
            for _ in 0..<1000 where asked.count < count { try? await Task.sleep(for: .milliseconds(1)) }
            XCTAssertEqual(asked.count, count)
        }
    }

    private let desk = Desk()

    private func list(_ mode: BrowseMode = .songs) -> BrowseList {
        BrowseList(
            mode: mode, sentence: { RemoteStore(languages: ["en"]).sentence(of: $0).text }, read: desk.read)
    }

    private func page(_ titles: String..., more: Bool = false) -> Browse {
        Samples.browse(
            songs: titles.enumerated().map { Samples.song(Int32($0.offset + 1), $0.element) }, more: more)
    }

    func testAnOlderAnswerNeverReplacesANewerOne() async {
        let list = list()
        list.narrow { $0.text = "l" }
        await desk.questions(1)
        list.narrow { $0.text = "la" }
        list.narrow { $0.text = "lan" }
        XCTAssertEqual(desk.asked.count, 1, "one question at a time")
        desk.answer(page("Lighthouse"))
        await desk.questions(2)
        XCTAssertTrue(list.songs.isEmpty, "the answer to an old question is dropped")
        XCTAssertEqual(desk.asked[1].text, "lan", "and what was typed in between is never asked")
        desk.answer(page("Paper Lanterns"))
        await list.settled()
        XCTAssertEqual(list.songs.map(\.title), ["Paper Lanterns"])
    }

    func testTheRowsStayUntilTheAnswerComes() async {
        let list = list()
        list.start()
        await desk.questions(1)
        desk.answer(page("One", "Two"))
        await list.settled()
        list.narrow { $0.language = "pt" }
        await desk.questions(2)
        XCTAssertEqual(list.count, 2)
        desk.answer(page())
        await list.settled()
        XCTAssertEqual(list.count, 0)
    }

    func testTheNextPageIsAddedOnce() async {
        let list = list()
        list.start()
        await desk.questions(1)
        desk.answer(page("One", "Two", more: true))
        await list.settled()
        let first = Task { await list.more() }
        await desk.questions(2)
        await list.more()
        XCTAssertEqual(desk.asked.count, 2, "a second row that appears asks for nothing")
        XCTAssertEqual(desk.asked[1].offset, 2)
        desk.answer(page("Three"))
        await first.value
        XCTAssertEqual(list.songs.map(\.title), ["One", "Two", "Three"])
        await list.more()
        XCTAssertEqual(desk.asked.count, 2, "there is no fourth")
    }

    func testAPageOfAnOldListIsDropped() async {
        let list = list()
        list.start()
        await desk.questions(1)
        desk.answer(page("One", more: true))
        await list.settled()
        let reading = Task { await list.more() }
        await desk.questions(2)
        list.narrow { $0.tags = ["samba"] }
        await desk.questions(3)
        desk.answer(page("Two"))
        desk.answer(page("Rua Sem Fim"))
        await reading.value
        await list.settled()
        XCTAssertEqual(list.songs.map(\.title), ["Rua Sem Fim"])
    }

    func testAFailureKeepsTheRowsAndSaysWhy() async {
        let list = list()
        list.start()
        await desk.questions(1)
        desk.answer(page("One", more: true))
        await list.settled()
        let reading = Task { await list.more() }
        await desk.questions(2)
        desk.fail()
        await reading.value
        XCTAssertEqual(list.failure, "Broken.")
        XCTAssertEqual(list.count, 1)
    }

    func testSongsReadAgainReachAsFarAsBefore() async {
        let list = list()
        list.start()
        await desk.questions(1)
        desk.answer(page("One", "Two", "Three"))
        await list.settled()
        list.top = 2
        list.again()
        await desk.questions(2)
        XCTAssertEqual(desk.asked[1].count, 3)
        desk.answer(page("One", "Two"))
        await list.settled()
        XCTAssertEqual(list.top, BrowseList.header, "the row is gone, so the list is at its top")
    }

    func testAnotherModeKeepsTheSearchAndDropsTheLetter() {
        let list = list()
        list.narrow {
            $0.text = "sol"
            $0.initial = "S"
        }
        list.show(.artists)
        XCTAssertEqual(list.request, BrowseRequest(mode: .artists, text: "sol"))
    }

    // MARK: The place

    private func store(_ session: FakeSession) async -> RemoteStore {
        let store = RemoteStore(languages: ["en"])
        await store.open { session }
        return store
    }

    func testTheTabOpensWhereItWasLeft() async {
        let session = FakeSession()
        let request = BrowseRequest(mode: .songs, text: "lan", language: "en", count: 100)
        session.startingPlace = ListPlace(request: request, row: 98)
        let rows = (1...200).map { Samples.song(Int32($0), "Song \($0)") }
        session.reader = { asked in Samples.browse(songs: Array(rows.prefix(Int(asked.count)))) }
        let model = SongsModel(store: await store(session))
        await model.start()
        await model.list.settled()
        XCTAssertEqual(model.list.filters.text, "lan")
        XCTAssertEqual(model.list.count, 150, "a page after the row, too")
        XCTAssertEqual(model.list.top, 0, "the first row comes first, and the place when rows are drawn")
        XCTAssertTrue(model.list.isOnItsWay)
        await model.keepPlace()
        XCTAssertEqual(session.places.last?.row, 98, "a place that is kept now is the same one")
        model.list.drawn()
        XCTAssertEqual(model.list.top, 98)
        XCTAssertFalse(model.list.isOnItsWay)
        model.list.top = 40
        model.list.drawn()
        XCTAssertEqual(model.list.top, 40, "a row that is drawn later moves nothing")
    }

    func testASearchIsNewerThanThePlace() async {
        let list = list()
        list.restore(ListPlace(request: BrowseRequest(mode: .songs, count: 50), row: 30))
        await desk.questions(1)
        list.narrow { $0.text = "sol" }
        desk.answer(page())
        await desk.questions(2)
        desk.answer(page("One", "Two"))
        await list.settled()
        list.drawn()
        XCTAssertEqual(list.top, BrowseList.header)
    }

    func testAPlaceThatIsGoneIsTheTopOfTheList() async {
        let list = list()
        list.restore(ListPlace(request: BrowseRequest(mode: .songs, count: 50), row: 30))
        await desk.questions(1)
        desk.answer(page("One", "Two"))
        await list.settled()
        XCTAssertFalse(list.isOnItsWay)
        list.drawn()
        XCTAssertEqual(list.top, BrowseList.header)
    }

    func testAnOpenArtistIsAPlaceToo() async {
        let session = FakeSession()
        session.startingPlace = ListPlace(
            request: BrowseRequest(mode: .artists, artist: "Copper Lake", count: 50), row: 0)
        let model = SongsModel(store: await store(session))
        await model.start()
        XCTAssertEqual(model.path, [.artist("Copper Lake")])
        XCTAssertEqual(model.opened?.request.artist, "Copper Lake")
        XCTAssertEqual(model.list.mode, .artists, "the way back leads to the artists")
        await model.keepPlace()
        XCTAssertEqual(session.places.last?.request.artist, "Copper Lake")
        model.path = []
        model.list.top = 3
        await model.keepPlace()
        XCTAssertEqual(session.places.last?.request.artist, nil)
        XCTAssertEqual(session.places.last?.row, 3)
    }
}
