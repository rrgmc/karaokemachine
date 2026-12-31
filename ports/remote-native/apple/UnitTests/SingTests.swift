import KmRemoteNative
import XCTest

@testable import KaraokeRemoteNative

/// Singing: what the store does with a press, and what the player card draws.
@MainActor
final class SingTests: XCTestCase {
    private let session = FakeSession()
    private let store = RemoteStore(
        languages: ["en"],
        waits: .init(trying: .milliseconds(20), badge: .milliseconds(40), settling: .milliseconds(30)))
    private let home = Connection(
        online: true, address: "http://192.168.1.5:8177", name: "Living Room", reason: nil, hasDemo: true,
        hasSongBook: false)

    override func setUp() async throws {
        await store.open { [session] in session }
        await session.tell(.connection(connection: home))
        await session.tell(.access(access: Samples.access(.control)))
        await session.tell(.now(now: Samples.now()))
        await session.tell(.queue(queue: Samples.queue("One", "Two", "Three")))
    }

    private func eventually(_ what: String, _ held: () -> Bool) async {
        for _ in 0..<400 where !held() { try? await Task.sleep(for: .milliseconds(5)) }
        XCTAssertTrue(held(), what)
    }

    private var titles: [String] { store.queue.map(\.title) }

    // MARK: Holding still

    func testNothingToldDuringAPressIsShownUntilItIsOver() {
        var held = Held(1)
        held.hear(2)
        XCTAssertEqual(held.shown, 2)
        held.press()
        held.hear(3)
        XCTAssertEqual(held.shown, 2)
        held.answer(5)
        held.hear(4)
        XCTAssertEqual(held.shown, 5, "an old value does not come back over the answer")
        held.release()
        XCTAssertEqual(held.shown, 4, "and the newest told is right in the end")
    }

    func testTwoPressesHoldUntilTheSecondIsOver() {
        var held = Held(0)
        held.press(expecting: 1)
        XCTAssertEqual(held.shown, 1)
        held.press(expecting: 2)
        held.hear(0)
        held.release()
        XCTAssertEqual(held.shown, 2)
        held.release()
        XCTAssertEqual(held.shown, 0)
    }

    func testAnOldUpdateDoesNotTakeAKeyBack() async {
        session.pressed = { [session] control in
            XCTAssertEqual(control, .keyUp)
            // This one left the machine before the press.
            await session.tell(.now(now: Samples.now(key: "0")))
            return ControlAnswer(now: Samples.now(key: "+1"), said: nil)
        }
        await store.press(.keyUp)
        XCTAssertEqual(store.now?.key, "+1")
        await session.tell(.now(now: Samples.now(key: "+1", tempo: 105)))
        XCTAssertEqual(store.now?.tempoPercent, 100, "still held")
        await eventually("the newest, after the press") { store.now?.tempoPercent == 105 }
    }

    func testAPressWithNoAnswerKeepsTheCardAndSaysSo() async {
        session.pressed = { _ in
            throw SessionError.Failed(kind: .offline, said: Said(tone: .bad, text: "Not reachable."))
        }
        await store.press(.keyUp)
        XCTAssertEqual(store.now?.key, "0")
        XCTAssertEqual(store.notice?.text, "Not reachable.")
    }

    func testTheMelodyIsSwitchedOnlyWhenItIsNotSoYet() async {
        let presses = Count()
        session.pressed = { _ in
            presses.add()
            return ControlAnswer(now: Samples.now(melody: false), said: nil)
        }
        await store.press(.melody(true))
        XCTAssertEqual(presses.value, 0)
        await store.press(.melody(false))
        XCTAssertEqual(presses.value, 1)
        XCTAssertEqual(store.now?.melodyOn, false)
    }

    // MARK: Adding a song

    func testASongThatIsAddedSaysSoOnItsRow() async {
        session.added = { number, action, sure in
            XCTAssertEqual(number, 7)
            XCTAssertEqual(action, .next)
            XCTAssertFalse(sure)
            return .added(mark: .queued, label: "queued", said: Said(tone: .good, text: "Added."))
        }
        await store.add(7, .next)
        XCTAssertEqual(store.badges[7], .init(text: "queued", level: .good))
        XCTAssertEqual(store.notice?.text, "Added.")
        await eventually("the badge goes") { store.badges.isEmpty }
    }

    func testASongThatIsOnlySentIsNotCalledQueued() async {
        session.added = { _, _, _ in
            .added(mark: .sent, label: "sent", said: Said(tone: .info, text: "Sent."))
        }
        await store.add(7)
        XCTAssertEqual(store.badges[7]?.level, .plain)
    }

    func testTheQuestionStaysOnItsRowUntilItIsAnswered() async {
        let sures = Count()
        session.added = { _, action, sure in
            XCTAssertEqual(action, .ask)
            guard sure else { return .askAgain(question: "Already in the queue.") }
            sures.add()
            return .added(mark: .queued, label: "queued", said: Said(tone: .good, text: "Added."))
        }
        await store.add(7)
        XCTAssertEqual(store.questions, [7: "Already in the queue."])
        XCTAssertTrue(store.badges.isEmpty)
        store.answerQuestion(7, false)
        XCTAssertTrue(store.questions.isEmpty)
        await store.add(7)
        store.answerQuestion(7, true)
        await eventually("asked again, for sure") { sures.value == 1 && store.badges[7] != nil }
        XCTAssertTrue(store.questions.isEmpty)
    }

    func testASecondTapOnARowAddsNothingTwice() async {
        let calls = Count()
        session.added = { _, _, _ in
            calls.add()
            try await Task.sleep(for: .milliseconds(20))
            return .refused(said: Said(tone: .bad, text: "The queue is full."))
        }
        let first = Task { await store.add(7) }
        let second = Task { await store.add(7) }
        await first.value
        await second.value
        XCTAssertEqual(calls.value, 1)
        XCTAssertEqual(store.notice?.text, "The queue is full.")
        XCTAssertTrue(store.adding.isEmpty)
    }

    // MARK: The queue

    func testADraggedSongIsInItsNewPlaceAtOnce() async {
        session.moved = { entry, change in
            XCTAssertEqual(entry, 10)
            XCTAssertEqual(change, .to(place: 3))
            try await Task.sleep(for: .milliseconds(20))
            return QueueAnswer(queue: Samples.queue("Two", "Three", "One"), said: nil)
        }
        // SwiftUI counts the rows as they were, so the end of three is 3.
        store.dragQueue(from: [0], to: 3)
        await eventually("moved before the machine answers") { titles == ["Two", "Three", "One"] }
        XCTAssertEqual(store.queue.map(\.place), [1, 2, 3])
        await session.tell(.queue(queue: Samples.queue("One", "Two", "Three")))
        XCTAssertEqual(titles, ["Two", "Three", "One"], "an old queue does not take it back")
    }

    func testARowThatIsPutBackMovesNothing() async {
        session.moved = { _, _ in
            XCTFail("nothing moved")
            return QueueAnswer(queue: [], said: nil)
        }
        store.dragQueue(from: [1], to: 1)
        store.dragQueue(from: [1], to: 2)
        try? await Task.sleep(for: .milliseconds(20))
        XCTAssertEqual(titles, ["One", "Two", "Three"])
    }

    func testADragThatFailsGoesBack() async {
        session.moved = { _, _ in
            throw SessionError.Failed(kind: .offline, said: Said(tone: .bad, text: "Not reachable."))
        }
        store.dragQueue(from: [2], to: 0)
        await eventually("said") { store.notice != nil }
        XCTAssertEqual(titles, ["One", "Two", "Three"])
    }

    // MARK: Who sings, and what the phone may do

    func testANameThatIsTakenClosesTheBox() async {
        session.named = { name in
            name == "Ana"
                ? NamingAnswer(singers: Samples.singers("Ana"), said: Said(tone: .good, text: "Hello."))
                : NamingAnswer(singers: Samples.singers("Ana"), said: Said(tone: .bad, text: "Too long."))
        }
        let isTaken = await store.nameSinger("Ana")
        XCTAssertTrue(isTaken)
        XCTAssertEqual(store.singers?.singingAs, "Ana")
        let isRefused = await store.addSinger("A name with no end")
        XCTAssertFalse(isRefused, "the box stays open, with what was typed")
    }

    func testAnotherSingerIsChosen() async {
        session.chosen = { Samples.singers("Ana", "Beto", current: $0) }
        await store.chooseSinger(2)
        XCTAssertEqual(store.singers?.singers.first(where: \.current)?.label, "Beto")
    }

    func testACodeThatIsRefusedSaysSoAndChangesNothing() async {
        session.coded = { code in
            code == "right"
                ? CodeAnswer(access: Samples.access(.host), refused: nil)
                : CodeAnswer(
                    access: Samples.access(.control), refused: Said(tone: .bad, text: "Not that code."))
        }
        let isRefused = await store.enterCode("wrong")
        XCTAssertFalse(isRefused)
        XCTAssertEqual(store.notice?.text, "Not that code.")
        XCTAssertFalse(store.offers.runTheNight)
        let isTaken = await store.enterCode("right")
        XCTAssertTrue(isTaken)
        XCTAssertTrue(store.offers.runTheNight)
    }

    func testAnotherTabAsksWhatThisPhoneMayDo() {
        store.tab = .queue
        store.tab = .queue
        XCTAssertEqual(session.opens, 1)
    }

    // MARK: The machine is gone

    func testNowAndQueueSayWhenThereIsNothingTrueToShow() async {
        XCTAssertEqual(store.reach, .here)
        let gone = Connection(
            online: false, address: home.address, name: home.name, reason: "Not answering.", hasDemo: true,
            hasSongBook: false)
        await session.tell(.connection(connection: gone))
        XCTAssertEqual(store.reach, .here, "a short silence changes nothing")
        await eventually("lost with the strip") { store.reach == .lost && store.strip != nil }
        store.resume()
        XCTAssertEqual(store.reach, .trying, "an old song is not shown while it is tried again")
        await session.tell(.connection(connection: home))
        XCTAssertEqual(store.reach, .here)
    }

    func testAPhoneThatNeverHeardFromAMachineIsStillTrying() async {
        let store = RemoteStore(languages: ["en"])
        await store.open { FakeSession() }
        XCTAssertEqual(store.reach, .trying)
    }

    // MARK: The player card, by access level

    private func model(_ now: NowCard, _ level: AccessLevel) -> PlayerCard.Model {
        .init(now, position: now.position, offers: Samples.offers(level), words: store.words)
    }

    func testWithNoSongTheCardNamesTheNextOne() {
        let next = Samples.queue("One", "Two").first
        let playing = NowPlaying(Samples.now(), next: next, words: store.words)
        XCTAssertEqual(playing.artist, Samples.now().playing?.artist)
        let quiet = NowPlaying(Samples.now(""), next: next, words: store.words)
        XCTAssertEqual(quiet.artist, "One")
    }

    func testAPhoneThatMayNotAdjustSeesTheSongAlone() {
        for level in [AccessLevel.view, .request] {
            let model = model(Samples.now(), level)
            XCTAssertEqual(model.now.title, "Paper Lanterns")
            XCTAssertEqual(model.now.singer, "for Ana")
            XCTAssertNil(model.key)
            XCTAssertNil(model.tempo)
            XCTAssertNil(model.volume)
            XCTAssertNil(model.melody)
            XCTAssertNil(model.demo)
        }
        XCTAssertNil(Transport(Samples.now(), offers: Samples.offers(.queue), words: store.words))
    }

    func testEachControlSaysWhyItIsRefused() {
        let model = model(Samples.now(hint: "This song has none."), .queue)
        XCTAssertEqual(model.key?.unavailable, "This song has none.")
        XCTAssertEqual(model.tempo?.unavailable, "This song has none.")
        XCTAssertEqual(model.melody?.unavailable, "This song has none.")
        XCTAssertEqual(model.volume?.value, 80, "the volume is the machine's, and always works")
        XCTAssertNil(model.noSong)
    }

    func testTheDemoIsOfferedWhenNothingPlays() {
        XCTAssertNil(model(Samples.now(), .control).demo)
        XCTAssertNil(model(Samples.now(""), .queue).demo, "a phone that may not use the transport")
        XCTAssertNotNil(model(Samples.now(""), .control).demo?.unavailable)
        XCTAssertNil(model(Samples.now("", canStartDemo: true), .control).demo?.unavailable)
    }
}

private final class Count: @unchecked Sendable {
    private let lock = NSLock()
    private var held = 0
    var value: Int { lock.withLock { held } }
    func add() { lock.withLock { held += 1 } }
}
