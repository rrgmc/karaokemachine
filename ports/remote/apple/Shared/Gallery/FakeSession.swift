#if DEBUG
import Foundation
import KmRemoteNative

/// A session with no Rust core behind it, for a test, a preview or a picture.
///
/// **It answers only what is written here, and any other call ends the app.** A screen that calls
/// something new gets another override. Everything is set before the session is handed to a store, or
/// changed from the main actor.
final class FakeSession: Session, @unchecked Sendable {
    typealias Reader = @Sendable (BrowseRequest) async throws -> Browse

    var held = Connection(
        online: false, address: nil, name: nil, reason: "Looking for a karaoke machine…", hasDemo: false,
        hasSongBook: false)
    var how: String?
    var canSearch = true
    var inSight: [FoundMachine] = []
    /// Whether this device has the songs.
    var isCopied = false
    var startingPlace: ListPlace?
    var reader: Reader = { _ in Samples.browse(songs: []) }
    /// What a search, an address or a copy answers with. Without one, the step never answers.
    var machineAnswer: (@Sendable (FakeSession) async -> MachineAnswer)?
    /// Each address that was tried, oldest first.
    private(set) var tried: [String] = []

    /// What the calls of singing answer with. Without one, the call ends the test.
    var pressed: (@Sendable (Control) async throws -> ControlAnswer)!
    var moved: (@Sendable (Int64, QueueMove) async throws -> QueueAnswer)!
    var added: (@Sendable (Int32, SongAction, Bool) async throws -> SongAnswer)!
    var withdrawn: (@Sendable (Int64) async throws -> WithdrawAnswer)!
    var named: (@Sendable (String) async throws -> NamingAnswer)!
    var chosen: (@Sendable (Int64) async throws -> PhoneSingers)!
    var hosted: (@Sendable (HostPress) async throws -> HostAnswer)!
    var hostAdded: (@Sendable (Int32, String) async throws -> Said)!
    var hostFound: (@Sendable (String) async throws -> [SongRecord])!
    var coded: (@Sendable (String) async throws -> CodeAnswer)!

    private let lock = NSLock()
    private var listenerHeld: (any SessionListener)?
    private var placesHeld: [ListPlace] = []
    private var resumesHeld = 0
    private var opensHeld = 0

    /// A press of the host's.
    enum HostPress: Equatable {
        case request(Int64, RequestChange)
        case singer(Int64, SingerChange)
        case accept(Bool)
        case goOn, new
    }

    init() { super.init(noHandle: NoHandle()) }

    required init(unsafeFromHandle handle: UInt64) { fatalError("a fake has no handle") }

    var listener: (any SessionListener)? { lock.withLock { listenerHeld } }
    /// Each place that was kept, oldest first.
    var places: [ListPlace] { lock.withLock { placesHeld } }
    var resumes: Int { lock.withLock { resumesHeld } }
    /// How many times a screen was opened.
    var opens: Int { lock.withLock { opensHeld } }

    var card: MachineCard {
        MachineCard(
            connection: held, how: how, stays: false, songs: "394 songs saved on this device",
            canSearch: canSearch, webPage: held.address, songBook: nil)
    }

    /// Tells the store something, as the core does.
    func tell(_ update: Update) async {
        if case .connection(let connection) = update { held = connection }
        await listener?.changed(update: update)
    }

    var languages = ["en"]
    private var chosenTag: String?
    override func words() -> Words { Words.forLanguages(languages: languages) }
    override func connection() -> Connection { held }
    override func follow(listener: any SessionListener) throws { lock.withLock { listenerHeld = listener } }
    override func resume() { lock.withLock { resumesHeld += 1 } }
    override func screenOpened() { lock.withLock { opensHeld += 1 } }
    override func hasSongs() async throws -> Bool { isCopied }
    override func machine() async throws -> MachineCard { card }
    override func machinesInSight() -> [FoundMachine] { inSight }
    override func search() async throws -> MachineAnswer { try await answer() }
    override func connect(address: String) async throws -> MachineAnswer {
        tried.append(address)
        return try await answer()
    }
    override func useMachine(address: String) async throws -> MachineAnswer { try await answer() }
    override func copySongs() async throws -> MachineAnswer { try await answer() }
    override func browse(request: BrowseRequest) async throws -> Browse { try await reader(request) }
    override func control(control: Control) async throws -> ControlAnswer { try await pressed(control) }
    override func changeQueue(entry: Int64, change: QueueMove) async throws -> QueueAnswer {
        try await moved(entry, change)
    }
    override func addSong(number: Int32, action: SongAction, sure: Bool) async throws -> SongAnswer {
        try await added(number, action, sure)
    }
    override func withdraw(request: Int64) async throws -> WithdrawAnswer { try await withdrawn(request) }
    override func nameSinger(name: String) async throws -> NamingAnswer { try await named(name) }
    override func addSinger(name: String) async throws -> NamingAnswer { try await named(name) }
    override func chooseSinger(id: Int64) async throws -> PhoneSingers { try await chosen(id) }
    override func enterCode(code: String) async throws -> CodeAnswer { try await coded(code) }
    override func changeRequest(request: Int64, change: RequestChange) async throws -> HostAnswer {
        try await hosted(.request(request, change))
    }
    override func changeSinger(singer: Int64, change: SingerChange) async throws -> HostAnswer {
        try await hosted(.singer(singer, change))
    }
    override func acceptRequests(accepting: Bool) async throws -> HostAnswer {
        try await hosted(.accept(accepting))
    }
    override func continueEvening() async throws -> HostAnswer { try await hosted(.goOn) }
    override func newEvening() async throws -> HostAnswer { try await hosted(.new) }
    override func hostSongs(text: String) async throws -> [SongRecord] { try await hostFound(text) }
    override func hostAdd(number: Int32, singer: String) async throws -> Said {
        try await hostAdded(number, singer)
    }
    override func chosenLanguage() -> String? { chosenTag }
    override func setLanguage(tag: String?) async throws {
        chosenTag = tag
        languages = [tag ?? "en"]
    }
    var showsExtras = false
    override func extraActions() -> Bool { showsExtras }
    override func showExtraActions(shown: Bool) async throws { showsExtras = shown }
    override func place() -> ListPlace? { startingPlace }
    override func keepPlace(request: BrowseRequest, row: Int32) async throws {
        lock.withLock { placesHeld.append(ListPlace(request: request, row: row)) }
    }

    /// What Setup says about newer releases. None as in an app that a store updates.
    var updatesCard: UpdatesCard?
    /// What a check finds. Without one, it fails.
    var found: UpdatesCard?
    override func updates() -> UpdatesCard? { updatesCard }
    override func checkForUpdates() async throws -> UpdatesCard? {
        guard let found else {
            throw SessionError.Failed(kind: .broken, said: Said(tone: .bad, text: "That did not work."))
        }
        updatesCard = found
        return found
    }
    override func checkDaily(on: Bool) async throws -> UpdatesCard? {
        updatesCard = updatesCard.map { $0.with(daily: on, newer: $0.newer) }
        return updatesCard
    }
    override func skipVersion(version: String) async throws -> UpdatesCard? {
        updatesCard = updatesCard.map { $0.with(daily: $0.automatic, newer: nil) }
        return updatesCard
    }

    // MARK: The favorites

    /// The folders, and which of them hold the song that is being filed.
    var choices: [FolderChoice] = []
    var codeAnswer = FolderCode.refused(why: "There are no songs in this folder to share.")
    var readingAnswer = CodeReading.refused(why: "That is not a favorites code.")
    var mergeAnswer = MergeAnswer.refused(why: "That code is damaged. Scan or copy it again.")
    var backup = BackupFile(name: "km-favorites-2026-12-30.json", text: "{}")
    var restoreAnswer = RestoreAnswer.refused(why: "That is not a favorites file.")
    /// The codes that were merged and the texts that were restored, oldest first.
    private(set) var taken: [String] = []

    private var folders: FolderPickerRecord {
        FolderPickerRecord(
            title: "Paper Lanterns", artist: "The Tin Sparrows", starred: choices.contains(where: \.holds),
            folders: choices)
    }

    override func foldersFor(number: Int32) async throws -> FolderPickerRecord { folders }
    override func toggleFavorite(folder: Int64, number: Int32) async throws -> FilingAnswer {
        guard let index = choices.firstIndex(where: { $0.id == folder }) else {
            return FilingAnswer(picker: folders, done: false, said: Said(tone: .warn, text: "It is gone."))
        }
        let old = choices[index]
        choices[index] = FolderChoice(
            id: old.id, name: old.name, holds: !old.holds, songs: old.songs + (old.holds ? -1 : 1))
        let text = old.holds ? "Removed from \(old.name)." : "Added to \(old.name)."
        return FilingAnswer(picker: folders, done: true, said: Said(tone: .good, text: text))
    }
    override func fileInNewFolder(name: String, number: Int32) async throws -> FilingAnswer {
        guard !name.isEmpty else {
            return FilingAnswer(picker: folders, done: false, said: Said(tone: .warn, text: "Enter a name."))
        }
        choices.append(FolderChoice(id: Int64(choices.count + 1), name: name, holds: true, songs: 1))
        return FilingAnswer(picker: folders, done: true, said: Said(tone: .good, text: "Added to \(name)."))
    }
    override func folderCode(folder: Int64) async throws -> FolderCode { codeAnswer }
    override func readCode(folder: Int64, code: String) async throws -> CodeReading { readingAnswer }
    override func mergeCode(folder: Int64, code: String) async throws -> MergeAnswer {
        taken.append(code)
        return mergeAnswer
    }
    override func backupContents() async throws -> BackupContents {
        BackupContents(any: !choices.isEmpty, holds: "18 songs in 2 folders, as one file")
    }
    override func writeBackup() async throws -> BackupFile { backup }
    override func restoreBackup(text: String) async throws -> RestoreAnswer {
        taken.append(text)
        return restoreAnswer
    }

    private func answer() async throws -> MachineAnswer {
        if let machineAnswer { return await machineAnswer(self) }
        try await Task.sleep(for: .seconds(3600))
        throw CancellationError()
    }
}

extension Samples {
    /// A page of a list. `nonisolated`, because the fake answers from any thread.
    nonisolated static func browse(
        songs: [SongRecord], more: Bool = false, summary: String = "", empty: String = "Nothing matches.",
        languages: [LanguageChoice] = [], tags: [TagChoice] = [], initials: Bool = true,
        problems: [String] = []
    ) -> Browse {
        Browse(
            rows: .songs(songs: songs), more: more, total: nil, summary: summary, empty: empty,
            folderName: nil, notHere: [], languages: languages, tagChoices: tags, offersInitials: initials,
            packageProblems: problems)
    }

    /// What Setup says with a newer release out, or without one.
    nonisolated static func updates(newer: Bool = true) -> UpdatesCard {
        UpdatesCard(
            automatic: true, declined: false, outcome: nil,
            checkedOn: newer ? "Last checked on 2026-12-10." : nil,
            newer: newer
                ? NewerVersion(
                    version: "9.0.0", said: "Version 9.0.0 is out.", page: "https://example.invalid/tag/v9.0.0")
                : nil)
    }

    nonisolated static func song(_ number: Int32, _ title: String) -> SongRecord {
        SongRecord(
            number: number, title: title, artist: "The Tin Sparrows", duration: "3:45", language: "en",
            tags: [], starred: false, youtubeUrl: nil)
    }
}
#endif
