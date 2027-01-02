import KmRemoteNative
import Observation

/// What is open over the Songs tab's own list.
enum OpenedList: Hashable {
    case artist(String)
    /// The name is the one it had when it was opened.
    case folder(Int64, name: String)
}

/// The Songs tab: the list of songs, artists or folders, what is open over it, and the place to return to.
@MainActor @Observable
final class SongsModel {
    let list: BrowseList
    /// The artist or the folder that is open, which is one at most.
    var path: [OpenedList] = [] { didSet { openList() } }
    private(set) var opened: BrowseList?

    private let store: RemoteStore
    /// Set until the place was read, so that the empty list of a new screen does not overwrite it.
    private var isStarting = true
    private var keeping: Task<Void, Never>?

    init(store: RemoteStore) {
        self.store = store
        list = Self.list(store, mode: .songs)
        follow(list)
    }

    /// Goes back to where somebody was in the last two hours, or starts at the top.
    func start() async {
        guard isStarting else { return }
        if let place = store.session?.place() {
            if let name = place.request.artist {
                list.show(.artists)
                path = [.artist(name)]
                opened?.restore(place)
            } else if let folder = place.request.folder {
                list.show(.favorites)
                path = [.folder(folder, name: "")]
                opened?.restore(place)
            } else {
                list.restore(place)
            }
        }
        list.start()
        isStarting = false
    }

    /// Reads the lists again, because the songs on this device changed.
    func songsChanged() {
        list.again()
        opened?.again()
    }

    /// Shows one of the three lists, with nothing open over it.
    func show(_ mode: BrowseMode) {
        path = []
        list.show(mode)
    }

    /// Keeps the place whenever the list stands still.
    private func follow(_ list: BrowseList?) {
        list?.scroll.settled = { [weak self] in Task { await self?.keepPlace() } }
    }

    /// Keeps the place a moment after the last change of the question. Somebody may still be typing.
    func placeChanged() {
        guard !isStarting else { return }
        keeping?.cancel()
        keeping = Task {
            try? await Task.sleep(for: .milliseconds(400))
            if !Task.isCancelled { await keepPlace() }
        }
    }

    func keepPlace() async {
        guard !isStarting else { return }
        let shown = opened ?? list
        // Not `ask`: a place that could not be kept is not worth a banner.
        try? await store.session?.keepPlace(request: shown.request, row: shown.row)
    }

    private func openList() {
        switch path.last {
        case nil: opened = nil
        case .artist(let name):
            guard opened?.artist != name else { return }
            opened = Self.list(store, mode: .artists, artist: name)
        case .folder(let id, _):
            guard opened?.folder != id else { return }
            opened = Self.list(store, mode: .favorites, folder: id)
        }
        follow(opened)
        placeChanged()
    }

    private static func list(
        _ store: RemoteStore, mode: BrowseMode, artist: String? = nil, folder: Int64? = nil
    ) -> BrowseList {
        BrowseList(mode: mode, artist: artist, folder: folder, sentence: { store.sentence(of: $0).text }) { request in
            // The tabs are drawn only while there is a session.
            guard let session = store.session else { throw CancellationError() }
            return try await session.browse(request: request)
        }
    }
}
