import KmRemoteNative
import XCTest

@testable import KaraokeRemoteNative

/// The store, told things by a session that the test writes.
@MainActor
final class StoreTests: XCTestCase {
    private let home = Connection(
        online: true, address: "http://192.168.1.5:8177", name: "Living Room", reason: nil, hasDemo: false,
        hasSongBook: false)
    private let gone = Connection(
        online: false, address: "http://192.168.1.5:8177", name: "Living Room",
        reason: "The karaoke machine is not answering.", hasDemo: false, hasSongBook: false)

    private func opened(
        _ session: FakeSession = FakeSession(), waits: RemoteStore.Waits = .init(),
        network: LocalNetwork? = nil
    ) async -> RemoteStore {
        let store = RemoteStore(languages: ["en"], waits: waits, network: network)
        await store.open { session }
        XCTAssertEqual(store.phase, .open)
        return store
    }

    private func eventually(_ what: String, _ held: () -> Bool) async {
        for _ in 0..<400 where !held() { try? await Task.sleep(for: .milliseconds(5)) }
        XCTAssertTrue(held(), what)
    }

    func testTheFirstStartEndsWhenTheSongsAreThere() async {
        let session = FakeSession()
        let store = await opened(session)
        XCTAssertFalse(store.hasSongs)
        await session.tell(.copying(progress: .songs(copied: 10, of: 20)))
        XCTAssertFalse(store.hasSongs)
        await session.tell(.copying(progress: .done(songs: 20, changed: true)))
        XCTAssertTrue(store.hasSongs)
        XCTAssertEqual(store.songsVersion, 1)
        await session.tell(.copying(progress: .done(songs: 20, changed: false)))
        XCTAssertEqual(store.songsVersion, 1, "the same songs are not read again")
    }

    func testAListOnTheDeviceNeedsNoMachine() async {
        let session = FakeSession()
        session.isCopied = true
        let store = await opened(session)
        XCTAssertTrue(store.hasSongs)
    }

    func testASessionThatDoesNotOpenSaysWhy() async {
        let store = RemoteStore(languages: ["en"])
        await store.open {
            throw SessionError.Failed(kind: .broken, said: Said(tone: .bad, text: "No room."))
        }
        XCTAssertEqual(store.phase, .failed("No room."))
        await store.open { FakeSession() }
        XCTAssertEqual(store.phase, .open)
    }

    func testAShortSilenceShowsNothing() async {
        let session = FakeSession()
        let store = await opened(session, waits: .init(trying: .milliseconds(80)))
        await session.tell(.connection(connection: gone))
        await session.tell(.connection(connection: home))
        try? await Task.sleep(for: .milliseconds(160))
        XCTAssertNil(store.gap)
    }

    func testAMachineThatIsGoneIsReportedUntilItAnswers() async {
        let session = FakeSession()
        let store = await opened(session, waits: .init(trying: .milliseconds(20)))
        await session.tell(.connection(connection: gone))
        await eventually("reported") {
            store.gap
                == .lost(reason: "The karaoke machine is not answering.", detail: "retrying Living Room")
        }
        try? await Task.sleep(for: .milliseconds(100))
        guard case .lost = store.gap else { return XCTFail("it is still gone") }
        await session.tell(.connection(connection: home))
        XCTAssertNil(store.gap)
    }

    func testComingBackHidesAnOldReportAndTriesAgain() async {
        let session = FakeSession()
        let store = await opened(session, waits: .init(trying: .milliseconds(20)))
        await session.tell(.connection(connection: gone))
        await eventually("a report") { store.gap != nil }
        store.resume()
        XCTAssertNil(store.gap)
        XCTAssertEqual(session.resumes, 1)
        await eventually("the report again, for the machine is still away") { store.gap != nil }
    }

    func testANewerSentenceTakesThePlaceOfTheOldOne() async {
        let store = await opened(waits: .init(notice: .milliseconds(120)))
        store.say(Said(tone: .good, text: "one"))
        try? await Task.sleep(for: .milliseconds(80))
        store.say(Said(tone: .bad, text: "two"))
        try? await Task.sleep(for: .milliseconds(80))
        XCTAssertEqual(store.notice, Notice(text: "two", level: .alert), "the first one's clock stopped")
        await eventually("gone") { store.notice == nil }
    }

    func testABadgeStaysOnItsRowAndGoes() async {
        let store = await opened(waits: .init(badge: .milliseconds(30)))
        store.mark(1001, .init(text: "queued"))
        XCTAssertNotNil(store.badges[1001])
        XCTAssertNil(store.badges[1002])
        await eventually("gone") { store.badges.isEmpty }
    }

    func testAFailedCallIsSaid() async {
        let store = await opened()
        let answer: Int? = await store.ask { _ in
            throw SessionError.Failed(kind: .queueFull, said: Said(tone: .bad, text: "The queue is full."))
        }
        XCTAssertNil(answer)
        XCTAssertEqual(store.notice?.text, "The queue is full.")
    }

    func testTheHostTabFollowsTheAccessLevel() async {
        let session = FakeSession()
        let store = await opened(session)
        XCTAssertEqual(store.tabs, [.songs, .now, .queue, .setup])
        XCTAssertEqual(store.offers, .none)
        await session.tell(.access(access: access(runsTheNight: true)))
        XCTAssertEqual(store.tabs, AppTab.allCases)
        store.tab = .host
        await session.tell(.access(access: access(runsTheNight: false)))
        XCTAssertEqual(store.tab, .songs, "a tab that is gone is left")
    }

    func testADeniedNetworkIsNoticed() async {
        let network = AskedNetwork()
        let session = FakeSession()
        let store = await opened(session, network: network)
        network.told?(true)
        XCTAssertTrue(store.isNetworkDenied)
        network.told?(false)
        XCTAssertFalse(store.isNetworkDenied)
        XCTAssertEqual(session.resumes, 1, "the machine is tried at once")
        await session.tell(.connection(connection: home))
        XCTAssertNil(network.told, "nothing is watched while the machine answers")
    }

    private func access(runsTheNight: Bool) -> AccessState {
        AccessState(
            level: runsTheNight ? .host : .request, label: "", room: .request,
            offers: Offers(
                askForSongs: true, addWithoutASinger: false, adjustTheSong: false, interrupt: false,
                changeTheQueue: false, transport: false, runTheNight: runsTheNight),
            takesACode: true)
    }
}

private final class AskedNetwork: LocalNetwork {
    private(set) var told: (@MainActor (Bool) -> Void)?
    override func watch(_ told: @escaping @MainActor (Bool) -> Void) { self.told = told }
    override func stop() { told = nil }
}
