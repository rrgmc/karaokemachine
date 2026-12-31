import Observation

/// What the screens remember on their own. It is apart from them, because a window that changes its width
/// changes between the tabs and the sidebar, and each has screens of its own.
@MainActor @Observable
final class ScreenModels {
    let host: HostModel
    /// None until the place where the list was left has been read.
    private(set) var songs: SongsModel?

    private let store: RemoteStore
    private var isOpening = false

    init(store: RemoteStore) {
        self.store = store
        host = HostModel(store: store)
    }

    func openSongs() async {
        guard songs == nil, !isOpening else { return }
        isOpening = true
        let model = SongsModel(store: store)
        await model.start()
        songs = model
    }
}
