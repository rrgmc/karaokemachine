import KmRemoteNative
import SwiftUI

/// What plays, this phone's own songs, everybody's queue, and the songs that wait for a turn.
struct QueueScreen: View {
    @Environment(RemoteStore.self) private var store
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
            .navigationTitle(Text(verbatim: store.words("tab-queue")))
        }
        .onDisappear { showsTransport = false }
    }

    private func list(_ now: NowCard) -> some View {
        List {
            Group {
                playing(now)
                mine
                queue
                waiting
            }
            // The rows bring their own space above and below.
            .listRowInsets(EdgeInsets(top: 0, leading: 16, bottom: 0, trailing: 16))
            .listRowBackground(Color(.screen))
            .listRowSeparatorTint(Color(.divider))
            .alignmentGuide(.listRowSeparatorLeading) { _ in 0 }
        }
        .listStyle(.plain)
        .scrollContentBackground(.hidden)
        .environment(\.defaultMinListRowHeight, 0)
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
                if let cancel { swipe(label, cancel) }
            }
    }

    @ViewBuilder private var queue: some View {
        let words = store.words
        if store.queue.isEmpty {
            EmptyState(
                icon: .queue, message: "\(words("queue-empty-hint")) +.",
                offer: .init(title: words("native-find-song")) { store.tab = .songs }
            )
            .listRowSeparator(.hidden)
        } else {
            ForEach(store.queue, id: \.id) { row($0) }
                .onMove(perform: store.offers.changeTheQueue ? { store.dragQueue(from: $0, to: $1) } : nil)
        }
    }

    private func row(_ entry: QueueRecord) -> some View {
        let actions = actions(entry)
        return QueueRow(
            entry: .init(entry, mine: ownSingers, words: store.words),
            moreLabel: store.words("row-actions-extra"), actions: actions
        )
        .swipeActions(edge: .trailing, allowsFullSwipe: false) {
            // Not on a full swipe: this may be somebody else's turn.
            if let remove = actions.last, remove.isEnabled { swipe(remove.title, remove.perform) }
        }
    }

    @ViewBuilder private var waiting: some View {
        if !store.waiting.isEmpty {
            ListHead(
                text: "\(store.words("host-waiting")) (\(store.waiting.count))", isOpen: $showsWaiting)
            if showsWaiting {
                ForEach(store.waiting, id: \.id) { song in
                    QueueRow(
                        entry: .init(
                            title: song.title,
                            singer: .init(name: song.singer, color: Int(song.singerColor)),
                            mine: ownSingers.contains(song.singerId) ? store.words("mine-heading") : nil),
                        moreLabel: "")
                }
            }
        }
    }

    private var ownSingers: [Int64] { store.mySongs?.singers ?? [] }

    private func swipe(_ title: String, _ act: @escaping () -> Void) -> some View {
        Button(role: .destructive, action: act) { Text(verbatim: title) }.tint(Color(.alert))
    }

    /// *Remove* is the last of them.
    private func actions(_ entry: QueueRecord) -> [RowAction] {
        guard store.offers.changeTheQueue else { return [] }
        let words = store.words
        func change(_ change: QueueMove) -> () -> Void {
            { Task { await store.change(entry.id, change) } }
        }
        return [
            RowAction(
                title: words("queue-move-up"), icon: .up, isEnabled: entry.canMoveUp, perform: change(.up)),
            RowAction(
                title: words("queue-move-down"), icon: .down, isEnabled: entry.canMoveDown,
                perform: change(.down)),
            RowAction(
                title: words("queue-remove"), icon: .close, isDestructive: true, isEnabled: entry.canRemove,
                perform: change(.remove)),
        ]
    }
}

extension QueueRow.Entry {
    init(_ entry: QueueRecord, mine singers: [Int64], words: Wording) {
        self.init(
            place: Int(entry.place), title: entry.title, artist: entry.artist,
            singer: entry.singer.map { Singer(name: $0, color: entry.singerColor.map(Int.init)) },
            wait: entry.wait,
            mine: entry.singerId.map(singers.contains) == true ? words("mine-heading") : nil)
    }
}
