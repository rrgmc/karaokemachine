import KmRemoteNative
import SwiftUI

/// The songs that wait for a turn, each with the host's three answers.
struct HostRequests: View {
    let waiting: [WaitingSong]

    @Environment(RemoteStore.self) private var store

    var body: some View {
        let count = waiting.isEmpty ? "" : " (\(waiting.count))"
        ListHead(text: store.words("host-waiting") + count)
        if waiting.isEmpty {
            HostNothing(text: store.words("host-waiting-none"))
        } else {
            ForEach(waiting, id: \.id) { HostRequest(song: $0) }
        }
    }
}

/// A list of the host's with nothing in it. Another list stands beside it, so this one takes one line.
struct HostNothing: View {
    let text: String

    var body: some View {
        Text(verbatim: text)
            .font(.subheadline)
            .foregroundStyle(Color(.textDim))
            .fixedSize(horizontal: false, vertical: true)
            .padding(.vertical, 8)
            .listRowSeparator(.hidden)
    }
}

private struct HostRequest: View {
    let song: WaitingSong

    @Environment(RemoteStore.self) private var store
    @Environment(\.dynamicTypeSize) private var textSize

    var body: some View {
        let layout =
            textSize.isAccessibilitySize
            ? AnyLayout(VStackLayout(alignment: .leading, spacing: 4)) : AnyLayout(HStackLayout(spacing: 8))
        layout {
            QueueRow(entry: .init(song, mine: store.ownSingers, words: store.words), moreLabel: "")
                .accessibilityIdentifier("host-request")
            // Apart from each other: the one that declines stands beside the two that accept.
            HStack(spacing: 8) {
                answer("host-accept-next", store.words("host-accept-next"), .up, .soft, .acceptNext)
                answer("host-accept", store.words("host-accept"), .plus, .main, .accept)
                answer("host-decline", store.words("host-decline"), .close, .destructive, .decline)
            }
            .fixedSize()
        }
        .accessibilityElement(children: .contain)
    }

    private func answer(
        _ identifier: String, _ label: String, _ icon: ImageResource, _ kind: ButtonKind,
        _ change: RequestChange
    ) -> some View {
        IconButton(label: label, icon: icon, kind: kind) { Task { await store.decide(song.id, change) } }
            .accessibilityIdentifier(identifier)
    }
}
