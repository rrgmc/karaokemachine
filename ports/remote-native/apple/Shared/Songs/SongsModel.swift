import KmRemoteNative
import Observation

/// The Songs tab: the list of songs or artists, the artist that is open, and the place to return to.
@MainActor @Observable
final class SongsModel {
    let list: BrowseList
    /// The artists that are open, which is one at most.
    var path: [String] = [] { didSet { openArtist() } }
    private(set) var artist: BrowseList?

    private let store: RemoteStore
    /// Set until the place was read, so that the empty list of a new screen does not overwrite it.
    private var isStarting = true
    private var keeping: Task<Void, Never>?

    init(store: RemoteStore) {
        self.store = store
        list = Self.list(store, mode: .songs)
    }

    /// Goes back to where somebody was in the last two hours, or starts at the top.
    func start() async {
        guard isStarting else { return }
        if let place = store.session?.place() {
            if let name = place.request.artist {
                list.show(.artists)
                path = [name]
                artist?.restore(place)
            } else if place.request.mode != .favorites {
                list.restore(place)
            }
        }
        list.start()
        isStarting = false
    }

    /// Reads the lists again, because the songs on this device changed.
    func songsChanged() {
        list.again()
        artist?.again()
    }

    /// Shows one of the lists, with nothing open over it.
    func show(_ mode: BrowseMode) {
        path = []
        list.show(mode)
    }

    /// Keeps the place a moment after the last change of it. A list that is being scrolled changes it
    /// with every row.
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
        let shown = artist ?? list
        // Not `ask`: a place that could not be kept is not worth a banner.
        try? await store.session?.keepPlace(request: shown.request, row: shown.row)
    }

    private func openArtist() {
        guard let name = path.last else {
            artist = nil
            placeChanged()
            return
        }
        guard artist?.artist != name else { return }
        artist = Self.list(store, mode: .artists, artist: name)
        placeChanged()
    }

    private static func list(_ store: RemoteStore, mode: BrowseMode, artist: String? = nil) -> BrowseList {
        BrowseList(mode: mode, artist: artist, sentence: { store.sentence(of: $0).text }) { request in
            // The tabs are drawn only while there is a session.
            guard let session = store.session else { throw CancellationError() }
            return try await session.browse(request: request)
        }
    }
}
