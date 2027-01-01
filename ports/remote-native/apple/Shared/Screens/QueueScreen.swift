import KmRemoteNative
import SwiftUI

/// What plays with what ends it, this phone's own songs, everybody's queue, and the songs that wait for a turn.
struct QueueScreen: View {
    @Environment(RemoteStore.self) private var store
    @Environment(\.hasSidebar) private var hasSidebar
    /// The transport ends somebody's turn, so it is folded away again whenever the tab is left.
    @State private var showsTransport = false
    /// So is this: a phone that goes back into a pocket changes nobody's turn.
    @State private var isEditing = false
    @State private var showsWaiting = false

    private var canChange: Bool {
        store.reach == .here && store.offers.changeTheQueue && !store.queue.isEmpty
    }

    var body: some View {
        NavigationStack {
            Group {
                if store.reach == .here, let now = store.now { list(now) } else { MachineAway() }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(Color(.screen))
            .screenTitle(store.words("tab-queue"))
            .toolbar { if canChange { ToolbarItem(placement: .primaryAction) { editSwitch } } }
        }
        .onDisappear {
            showsTransport = false
            isEditing = false
        }
    }

    /// The one ⋯ of the queue. In the bar it stays while the queue scrolls.
    private var editSwitch: some View {
        let label = store.words("row-actions")
        return Toggle(isOn: $isEditing) { ButtonMark(.more) }
            .toggleStyle(.button)
            .tint(Color(isEditing ? .nowMark : .textDim))
            .accessibilityLabel(label)
            .accessibilityIdentifier("edit-queue")
            .help(label)
    }

    private func list(_ now: NowCard) -> some View {
        QueueList {
            playing(now)
            mine
            QueueLines(isEditing: isEditing)
            waiting
        }
    }

    private func playing(_ now: NowCard) -> some View {
        let words = store.words
        let card = NowPlaying(now, words: words)
        let transport = Transport(now, offers: store.offers, words: words)
        let show = words("transport-show")
        let hide = words("native-transport-hide")
        return Group {
            if hasSidebar {
                WideMiniTransport(
                    now: card, transport: transport, show: show, hide: hide, isOpen: $showsTransport, act: store.press)
            } else {
                MiniTransport(
                    now: card, transport: transport, show: show, hide: hide, isOpen: $showsTransport, act: store.press)
            }
        }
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
                    QueueRow(entry: .init(song, mine: store.ownSingers, words: store.words))
                }
            }
        }
    }
}
