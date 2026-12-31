import KmRemoteNative
import Observation

/// One list of songs, artists or folders: its filters, the rows read so far, and the row at the top.
///
/// **A newer request always wins.** One question is out at a time. When its answer comes and the
/// filters have changed since, the answer is dropped and the newest question is asked. So a list never
/// shows an older answer over a newer one, and a fast typist never builds up a line of questions.
@MainActor @Observable
final class BrowseList {
    struct Filters: Equatable {
        var text = ""
        var language: String?
        var tags: [String] = []
        var initial: String?
    }

    private(set) var mode: BrowseMode
    let artist: String?
    let folder: Int64?
    private(set) var filters = Filters()

    private(set) var songs: [SongRecord] = []
    private(set) var artists: [ArtistRow] = []
    private(set) var folders: [FolderRow] = []
    /// The newest answer, for what stands around the rows: the choices, the count and the empty text.
    private(set) var page: Browse?
    /// Why the last question failed. The rows read before it are still there.
    private(set) var failure: String?
    /// The row at the top of the screen, counted from the top of the list. `header` is what stands
    /// above the first row, and setting it scrolls there.
    var top: Int? = header
    /// The row to scroll to as soon as rows are on the screen. **Not before**: a lazy stack that has drawn
    /// none guesses how high they are, and stops up to forty rows away, while `top` names the right one.
    private(set) var goal: Int?
    /// Whether the rows are drawn and the list still has to scroll to the place that somebody returns to.
    var isOnItsWay: Bool { goal != nil && count > 0 }
    /// The row that the keyboard and the menu bar act on, on the Mac.
    var selected: Int?
    /// The song whose folders are asked for from the menu bar, away from its own star.
    var filing: SongRecord?
    /// The song that somebody takes out of this folder, while the app asks.
    var removing: SongRecord?
    /// The place above the first row.
    nonisolated static let header = -1

    private let read: @MainActor (BrowseRequest) async throws -> Browse
    private let sentence: @MainActor (any Error) -> String
    /// Counts the questions, so that an answer knows whether it is still wanted.
    private var turn = 0
    private var wanted: Int32?
    private var reading: Task<Void, Never>?
    private var isReadingOn = false

    init(
        mode: BrowseMode, artist: String? = nil, folder: Int64? = nil,
        sentence: @escaping @MainActor (any Error) -> String,
        read: @escaping @MainActor (BrowseRequest) async throws -> Browse
    ) {
        self.mode = mode
        self.artist = artist
        self.folder = folder
        self.sentence = sentence
        self.read = read
    }

    var count: Int { songs.count + artists.count + folders.count }

    var selectedSong: SongRecord? { selected.flatMap { songs.indices.contains($0) ? songs[$0] : nil } }

    /// What the selected row opens: an artist or a folder.
    var selectedList: OpenedList? {
        guard let selected else { return nil }
        if artists.indices.contains(selected) { return .artist(artists[selected].name) }
        if folders.indices.contains(selected) {
            return .folder(folders[selected].id, name: folders[selected].name)
        }
        return nil
    }

    /// Selects the row that is `step` rows on, or the first one.
    func select(by step: Int) {
        guard count > 0 else { return }
        selected = selected.map { min(max($0 + step, 0), count - 1) } ?? 0
    }

    /// Whether the folder that this lists is gone. The core then answers with every folder.
    var isGone: Bool { folder != nil && page != nil && page?.folderName == nil }

    /// The row to return to.
    var row: Int32 { Int32(max(goal ?? top ?? 0, 0)) }

    /// The question for the first rows of the list as it is narrowed now.
    var request: BrowseRequest {
        BrowseRequest(
            mode: mode, text: filters.text, language: filters.language, tags: filters.tags,
            initial: filters.initial, artist: artist, folder: folder)
    }

    // MARK: Changing the list

    func narrow(_ change: (inout Filters) -> Void) {
        var changed = filters
        change(&changed)
        guard changed != filters else { return }
        filters = changed
        goal = nil
        top = Self.header
        selected = nil
        ask()
    }

    /// Shows songs, artists or folders. The letter goes, and the rest of the filters stay.
    func show(_ mode: BrowseMode) {
        guard mode != self.mode else { return }
        self.mode = mode
        filters.initial = nil
        goal = nil
        top = Self.header
        selected = nil
        ask()
    }

    /// Reads the first rows, if nothing was read yet.
    func start() {
        if page == nil && reading == nil { ask() }
    }

    /// Reads the rows again that are there now, because the songs changed.
    func again() { ask(rows: Int32(count)) }

    /// Goes back to where somebody was. The rows down to it are read at once, and a page after them:
    /// a page that arrives while the list still scrolls to its row leaves it at another one.
    func restore(_ place: ListPlace) {
        mode = place.request.mode
        filters = Filters(
            text: place.request.text, language: place.request.language, tags: place.request.tags,
            initial: place.request.initial)
        // The first row is the top of the list, with everything above it.
        top = Self.header
        goal = place.row > 0 ? Int(place.row) : nil
        ask(rows: place.request.count + 50)
    }

    /// Goes on to the place that somebody returns to. The view calls it when rows are on the screen.
    func drawn() {
        guard let goal else { return }
        self.goal = nil
        top = goal
    }

    // MARK: Reading

    /// Waits until no question is out. For a test.
    func settled() async { await reading?.value }

    private func ask(rows: Int32 = 0) {
        turn += 1
        wanted = rows
        if reading == nil { reading = Task { await self.answerNewest() } }
    }

    private func answerNewest() async {
        while let rows = wanted {
            wanted = nil
            let mine = turn
            var question = request
            question.count = rows
            do {
                let answer = try await read(question)
                guard mine == turn else { continue }
                failure = nil
                songs = []
                artists = []
                folders = []
                take(answer)
                if let row = top, row >= count { top = Self.header }
                if let row = goal, row >= count { goal = nil }
                // What stands above the rows can be higher than the screen. The first row is right below it,
                // so this is no guess, and it brings rows onto the screen.
                if goal != nil { top = 0 }
                if let row = selected, row >= count { selected = nil }
            } catch {
                if mine == turn { failure = sentence(error) }
            }
        }
        reading = nil
    }

    /// Reads the next page, when the rows near the end appear.
    func more() async {
        guard page?.more == true, !isReadingOn, reading == nil else { return }
        isReadingOn = true
        defer { isReadingOn = false }
        let mine = turn
        var question = request
        question.offset = Int32(count)
        do {
            let answer = try await read(question)
            guard mine == turn else { return }
            failure = nil
            take(answer)
        } catch {
            if mine == turn { failure = sentence(error) }
        }
    }

    private func take(_ answer: Browse) {
        page = answer
        switch answer.rows {
        case .songs(let rows): songs += rows
        case .artists(let rows): artists += rows
        case .folders(let rows): folders += rows
        }
    }
}
