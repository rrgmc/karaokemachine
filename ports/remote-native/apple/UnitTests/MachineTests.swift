import KmRemoteNative
import XCTest

@testable import KaraokeRemoteNative

/// Choosing a machine, on the first start and on the Setup screen.
@MainActor
final class MachineTests: XCTestCase {
    private let garage = FoundMachine(address: "http://192.168.1.6:8177", name: "Garage")
    private let attic = FoundMachine(address: "http://192.168.1.7:8177", name: nil)

    private func opened(_ session: FakeSession) async -> RemoteStore {
        let store = RemoteStore(languages: ["en"])
        await store.open { session }
        return store
    }

    func testSeveralMachinesAreOfferedAndNoneIsTaken() async {
        let session = FakeSession()
        let model = MachineModel(store: await opened(session))
        session.inSight = [garage]
        model.lookAround()
        XCTAssertTrue(model.others.isEmpty, "the session takes an only machine by itself")
        session.inSight = [garage, attic]
        model.lookAround()
        XCTAssertEqual(model.others, [garage, attic])
    }

    func testAStepShowsItsSentenceAndTheOthers() async {
        let session = FakeSession()
        let attic = attic
        session.machineAnswer = {
            MachineAnswer(card: $0.card, others: [attic], said: Said(tone: .good, text: "Found Garage."))
        }
        let store = await opened(session)
        let model = MachineModel(store: store)
        await model.search()
        XCTAssertEqual(model.others, [attic])
        XCTAssertEqual(store.notice?.text, "Found Garage.")
        XCTAssertNil(model.work)
    }

    func testAnAddressThatNobodyAnswersStaysInItsBox() async {
        let session = FakeSession()
        session.machineAnswer = {
            MachineAnswer(card: $0.card, others: [], said: Said(tone: .info, text: "Not yet."))
        }
        let store = await opened(session)
        let model = MachineModel(store: store, screenTells: true)
        model.address = "192.168.1.9"
        await model.connect()
        XCTAssertEqual(model.address, "192.168.1.9")
        XCTAssertNil(store.notice, "the first start says it itself")
        session.held = Connection(
            online: true, address: garage.address, name: nil, reason: nil, hasDemo: false, hasSongBook: false)
        await model.connect()
        XCTAssertEqual(model.address, "")
    }
}
