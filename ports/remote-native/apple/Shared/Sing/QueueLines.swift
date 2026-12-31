import KmRemoteNative
import SwiftUI

/// Everybody's queue, as rows of a list. While `isEditing`, a phone that may change the queue has the buttons for
/// it on every row, and can drag a row or swipe it. Otherwise a row only says something, so that a finger that
/// slips changes nobody's turn.
struct QueueLines: View {
    let isEditing: Bool

    @Environment(RemoteStore.self) private var store

    var body: some View {
        let words = store.words
        if store.queue.isEmpty {
            EmptyState(
                icon: .queue, message: "\(words("queue-empty-hint")) +.",
                offer: .init(title: words("native-find-song")) { store.tab = .songs }
            )
            .listRowSeparator(.hidden)
        } else {
            ForEach(store.queue, id: \.id) {
                row($0).tag(SelectedEntry(id: $0.id)).modifier(EntryGround(id: $0.id))
            }
            .onMove(perform: canChange ? { store.dragQueue(from: $0, to: $1) } : nil)
        }
    }

    private var canChange: Bool { isEditing && store.offers.changeTheQueue }

    private func row(_ entry: QueueRecord) -> some View {
        let actions = actions(entry)
        return QueueRow(
            entry: .init(entry, mine: store.ownSingers, words: store.words), actions: actions
        )
        .swipeActions(edge: .trailing, allowsFullSwipe: false) {
            // Not on a full swipe: this may be somebody else's turn.
            if let remove = actions.last, remove.isEnabled {
                SwipeAway(title: remove.title, act: remove.perform)
            }
        }
    }

    /// *Remove* is the last of them.
    private func actions(_ entry: QueueRecord) -> [RowAction] {
        guard canChange else { return [] }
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

/// The red button that a swipe uncovers.
struct SwipeAway: View {
    let title: String
    let act: () -> Void

    var body: some View {
        Button(role: .destructive, action: act) { Text(verbatim: title) }.tint(Color(.alert))
    }
}

extension RemoteStore {
    /// The machine's ids of the singers on this phone.
    var ownSingers: [Int64] { mySongs?.singers ?? [] }
}

extension QueueRow.Entry {
    init(_ entry: QueueRecord, mine singers: [Int64], words: Wording) {
        self.init(
            place: Int(entry.place), title: entry.title, artist: entry.artist,
            singer: entry.singer.map { Singer(name: $0, color: entry.singerColor.map(Int.init)) },
            wait: entry.wait,
            mine: entry.singerId.map(singers.contains) == true ? words("mine-heading") : nil)
    }

    /// A request, which has no place yet.
    init(_ song: WaitingSong, mine singers: [Int64], words: Wording) {
        self.init(
            title: song.title, singer: .init(name: song.singer, color: Int(song.singerColor)),
            mine: singers.contains(song.singerId) ? words("mine-heading") : nil)
    }
}
