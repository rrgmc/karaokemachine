import KmRemoteNative
import SwiftUI

/// What plays, this phone's own songs, everybody's queue, and the songs that wait for a turn.
struct QueueScreen: View {
    @Environment(RemoteStore.self) private var store
    @Environment(\.hasSidebar) private var hasSidebar
    /// The transport ends somebody's turn, so it is folded away again whenever the tab is left.
    @State private var showsTransport = false
    @State private var showsWaiting = false

    var body: some View {
        NavigationStack {
            Group {
                if store.reach == .here, let now = store.now { list(now) } else { MachineAway() }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(Color(.screen))
            .screenTitle(store.words("tab-queue"))
        }
        .onDisappear { showsTransport = false }
    }

    private func list(_ now: NowCard) -> some View {
        List {
            Group {
                if !hasSidebar { playing(now) }
                mine
                QueueLines()
                waiting
            }
            .plainRows()
        }
        .plainList()
    }

    private func playing(_ now: NowCard) -> some View {
        let words = store.words
        return MiniTransport(
            now: NowPlaying(now, words: words),
            transport: Transport(now, offers: store.offers, words: words), show: words("transport-show"),
            hide: words("native-transport-hide"), isOpen: $showsTransport, act: store.press
        )
        .listRowSeparator(.hidden)
    }

    @ViewBuilder private var mine: some View {
        let words = store.words
        if let mine = store.mySongs, !mine.songs.isEmpty {
            ListHead(text: words("mine-heading"))
            ForEach(mine.songs, id: \.id) { row($0, singer: mine.several ? $0.singer : nil) }
            // The queue is everybody's, and with no heading it would read as more of these.
            ListHead(text: words("mine-queue-heading"))
        }
    }

    private func row(_ song: MySong, singer: String?) -> some View {
        let label = store.words("mine-withdraw")
        var cancel: (() -> Void)?
        if song.open, store.offers.askForSongs {
            cancel = { Task { await store.withdraw(song.id) } }
        }
        return MySongRow(title: song.title, singer: singer, state: song.state, cancelLabel: label, cancel: cancel)
            .swipeActions(edge: .trailing, allowsFullSwipe: false) {
                if let cancel { SwipeAway(title: label, act: cancel) }
            }
    }

    @ViewBuilder private var waiting: some View {
        if !store.waiting.isEmpty {
            ListHead(
                text: "\(store.words("host-waiting")) (\(store.waiting.count))", isOpen: $showsWaiting)
            if showsWaiting {
                ForEach(store.waiting, id: \.id) { song in
                    QueueRow(entry: .init(song, mine: store.ownSingers, words: store.words), moreLabel: "")
                }
            }
        }
    }
}
