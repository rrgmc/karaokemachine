import CoreImage
import KmRemoteNative
import SwiftUI
import XCTest

@testable import KaraokeRemoteNative

/// The star, the folders, and the two ways that favorites travel.
@MainActor
final class FavoriteTests: XCTestCase {
    private let session = FakeSession()

    private func store(_ session: Session? = nil) async -> RemoteStore {
        let store = RemoteStore(languages: ["en"])
        let session = session ?? self.session
        await store.open { session }
        return store
    }

    private func choice(_ id: Int64, _ name: String, holds: Bool = false) -> FolderChoice {
        FolderChoice(id: id, name: name, holds: holds, songs: 3)
    }

    // MARK: The star

    func testOneTapFilesASongAndClosesTheList() async {
        session.choices = [choice(1, "Duets"), choice(2, "Friday")]
        let store = await store()
        let model = FilingModel(number: 1001, store: store)
        await model.open()
        let isDone = await model.toggle(2)
        XCTAssertTrue(isDone)
        XCTAssertEqual(model.picker?.folders.map(\.holds), [false, true])
        XCTAssertEqual(store.notice?.text, "Added to Friday.")
        XCTAssertEqual(store.songsVersion, 0, "the rows wait until the list is gone")
        model.closed()
        XCTAssertEqual(store.songsVersion, 1)
        model.closed()
        XCTAssertEqual(store.songsVersion, 1)
    }

    func testTheListStaysForMoreFolders() async {
        session.choices = [choice(1, "Duets"), choice(2, "Friday")]
        let model = FilingModel(number: 1001, store: await store())
        await model.open()
        model.isMany = true
        let first = await model.toggle(1)
        let second = await model.toggle(2)
        XCTAssertFalse(first || second)
        XCTAssertEqual(model.picker?.starred, true)
    }

    func testAFolderWithNoNameLeavesTheListOpenWithTheReason() async {
        let store = await store()
        let model = FilingModel(number: 1001, store: store)
        await model.open()
        let isDone = await model.make("")
        XCTAssertFalse(isDone)
        XCTAssertEqual(model.problem, "Enter a name.")
        XCTAssertNil(store.notice, "a banner would be behind the list")
        let isMade = await model.make("Duets")
        XCTAssertTrue(isMade)
        XCTAssertNil(model.problem)
    }

    // MARK: The folders in the Songs tab

    private func folderPage(_ name: String?, _ songs: [SongRecord]) -> Browse {
        let rows: Rows =
            name == nil
            ? .folders(folders: [FolderRow(id: 1, name: "Duets", count: "3 songs")]) : .songs(songs: songs)
        return Browse(
            rows: rows, more: false, total: nil, summary: "", empty: "", folderName: name, notHere: [],
            languages: [], tagChoices: [], offersInitials: false, packageProblems: [])
    }

    func testTheTabOpensInTheFolderWhereItWasLeft() async {
        session.startingPlace = ListPlace(
            request: BrowseRequest(mode: .favorites, folder: 7, count: 50), row: 0)
        let page = folderPage("Duets", [Samples.song(1, "One")])
        session.reader = { _ in page }
        let model = SongsModel(store: await store())
        await model.start()
        XCTAssertEqual(model.path, [.folder(7, name: "")])
        XCTAssertEqual(model.list.mode, .favorites, "the way back leads to the folders")
        await model.opened?.settled()
        XCTAssertEqual(model.opened?.page?.folderName, "Duets")
        XCTAssertEqual(model.opened?.isGone, false)
        await model.keepPlace()
        XCTAssertEqual(session.places.last?.request.folder, 7)
        model.show(.favorites)
        XCTAssertNil(model.opened)
    }

    func testAFolderThatIsGoneSaysSo() async {
        let page = folderPage(nil, [])
        session.reader = { _ in page }
        let model = SongsModel(store: await store())
        await model.start()
        model.path = [.folder(7, name: "Duets")]
        model.opened?.start()
        await model.opened?.settled()
        XCTAssertEqual(model.opened?.isGone, true)
    }

    // MARK: The code

    func testARefusedCodeStaysAtTheCamera() async {
        let model = ShareModel(folder: 1, name: "Duets", store: await store())
        model.path = [.receive]
        await model.read("https://example.com")
        XCTAssertEqual(model.path, [.receive])
        XCTAssertEqual(model.problem, "That is not a favorites code.")
        await model.merge()
        XCTAssertTrue(session.taken.isEmpty, "nothing was read, so nothing is added")
    }

    func testACodeIsShownBeforeItsSongsAreAdded() async {
        session.readingAnswer = .folder(name: "Friday", count: "18 songs", mismatch: "Another name.")
        session.mergeAnswer = .merged(outcome: "18 songs added", leftOut: nil)
        let store = await store()
        let model = ShareModel(folder: 1, name: "Duets", store: store)
        model.path = [.receive]
        await model.read(" 123\n")
        XCTAssertEqual(model.path, [.receive, .confirm])
        XCTAssertEqual(model.reading?.name, "Friday")
        XCTAssertTrue(session.taken.isEmpty)
        await model.merge()
        XCTAssertEqual(session.taken, ["123"])
        XCTAssertEqual(model.path, [.done], "the way back does not lead to a code that was used")
        XCTAssertEqual(store.songsVersion, 1)
    }

    /// The real core makes the code, the card draws it, and the system's detector reads it off the picture.
    func testTheCodeThatIsDrawnIsTheCodeThatIsRead() async throws {
        let folder = URL.temporaryDirectory.appending(path: "code-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: folder) }
        let core = try await Session.open(
            config: SessionConfig(
                dataFolder: folder.path(percentEncoded: false), languages: ["en"], machine: "127.0.0.1:1"))
        for number in 1001...1060 {
            _ = try await core.fileInNewFolder(name: "Duets", number: Int32(number))
        }
        let folders = try await core.foldersFor(number: 1001).folders
        let duets = try XCTUnwrap(folders.first { $0.name == "Duets" })
        XCTAssertEqual(duets.songs, 60)
        guard case .ready(let code, let picture?, _) = try await core.folderCode(folder: duets.id) else {
            return XCTFail("sixty songs fit in one picture")
        }
        for scheme in [ColorScheme.light, .dark] {
            let card = QRCard(code: QRCode(picture), label: "").frame(width: 352).environment(\.colorScheme, scheme)
            let renderer = ImageRenderer(content: card)
            renderer.scale = 3
            let image = try XCTUnwrap(renderer.cgImage)
            XCTAssertEqual(CodePictures.read(CIImage(cgImage: image)), code)
        }
        await core.shutdown()
    }

    // MARK: The file

    func testTheBackupIsAFileWithItsDayInTheName() async throws {
        session.choices = [choice(1, "Duets")]
        session.backup = BackupFile(name: "km-favorites-2026-12-30.json", text: "{\"é\": 1}")
        let folder = URL.temporaryDirectory.appending(path: "backup-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: folder) }
        let model = BackupModel(store: await store(), folder: folder)
        await model.prepare()
        let file = try XCTUnwrap(model.file)
        XCTAssertEqual(file.lastPathComponent, "km-favorites-2026-12-30.json")
        XCTAssertEqual(try String(contentsOf: file, encoding: .utf8), "{\"é\": 1}")
        session.choices = []
        await model.prepare()
        XCTAssertNil(model.file, "there is nothing to save")
    }

    func testAFileIsReadAndItsReportIsShown() async throws {
        session.restoreAnswer = .restored(
            added: "18 songs added", detail: "18 read from 2 folders", leftOut: "One was left out.",
            unplaced: ["It is in a package."], unreadable: nil, formatNote: "A newer version made it.")
        let file = URL.temporaryDirectory.appending(path: "restore-\(UUID().uuidString).json")
        defer { try? FileManager.default.removeItem(at: file) }
        try Data("the text".utf8).write(to: file)
        let store = await store()
        let model = BackupModel(store: store)
        model.path = [.choices, .restore]
        await model.restore(from: file)
        XCTAssertEqual(session.taken, ["the text"])
        XCTAssertEqual(model.path, [.choices, .done])
        XCTAssertEqual(
            model.restored?.notes, ["One was left out.", "It is in a package.", "A newer version made it."])
        XCTAssertEqual(store.songsVersion, 1)
    }

    func testAFileThatIsNoBackupIsRefused() async {
        let model = BackupModel(store: await store())
        model.path = [.choices, .restore]
        await model.restore(from: URL(filePath: "/no/such/file"))
        XCTAssertEqual(session.taken, [""], "the core says what is wrong with it")
        XCTAssertEqual(model.path, [.choices, .restore])
        XCTAssertEqual(model.problem, "That is not a favorites file.")
        model.path = [.choices]
        XCTAssertNil(model.problem)
    }

    func testOpenFavoritesGoesToTheOtherTab() async {
        let store = await store()
        store.tab = .setup
        store.show(.favorites)
        XCTAssertEqual(store.tab, .songs)
        XCTAssertEqual(store.askedMode, .favorites)
    }
}
