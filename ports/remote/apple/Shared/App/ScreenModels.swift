import Observation

/// What the screens remember on their own. It is apart from them, because a window that changes its width
/// changes between the tabs and the sidebar, and each has screens of its own.
@MainActor @Observable
final class ScreenModels {
    let host: HostModel
    /// Whether the whole player card stands over the window with the sidebar.
    var showsPlayer = false
    /// The song of the queue that the menu bar acts on, on the Mac.
    var queueEntry: SelectedEntry?
    /// Whether the menu bar asked for a new evening, which is asked about first.
    var asksForNewEvening = false
    /// None until the place where the list was left has been read.
    private(set) var songs: SongsModel?

    /// The list of the Songs tab that is on the screen: an opened artist or folder, or the tab's own.
    var shownList: BrowseList? { songs.map { $0.opened ?? $0.list } }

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
