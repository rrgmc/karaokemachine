import KmRemoteNative
import SwiftUI

/// Whether phones may ask for songs, and the switch. What waits already keeps its turn.
struct HostDoor: View {
    let accepting: Bool

    @Environment(RemoteStore.self) private var store

    var body: some View {
        let words = store.words
        VStack(alignment: .leading, spacing: 8) {
            Text(verbatim: accepting ? words("host-accepting-on") : words("host-accepting-off"))
                .font(.label)
                .foregroundStyle(Color(accepting ? .textDim : .now))
                .fixedSize(horizontal: false, vertical: true)
            Button { Task { await store.acceptRequests(!accepting) } } label: {
                Text(verbatim: accepting ? words("host-accepting-stop") : words("host-accepting-start"))
            }
            .buttonStyle(.remote(accepting ? .plain : .main, .field))
            .accessibilityIdentifier("host-accepting")
        }
        .padding(.top, 20)
        .padding(.bottom, 8)
        .listRowSeparator(.hidden)
    }
}

/// Everybody who sings tonight. A tap on a name puts it in the form.
struct HostSingers: View {
    let model: HostModel
    let singers: [HostSinger]

    @Environment(RemoteStore.self) private var store

    var body: some View {
        ListHead(text: store.words("host-singers"))
        if singers.isEmpty {
            HostNothing(text: store.words("host-singers-none"))
        } else {
            ForEach(singers, id: \.id) { singer in
                HostSingerRow(singer: singer, others: singers.filter { $0.id != singer.id }) {
                    model.name = singer.label
                }
            }
        }
    }
}

private struct HostSingerRow: View {
    let singer: HostSinger
    /// The singers that this one can be merged into.
    let others: [HostSinger]
    let pick: () -> Void

    @Environment(RemoteStore.self) private var store
    @State private var isAsking = false

    var body: some View {
        let words = store.words
        HStack(spacing: 8) {
            if singer.named {
                Button(action: pick) { name }
                    .buttonStyle(.plain)
                    .accessibilityHint(words("host-pick-singer"))
                    .help(words("host-pick-singer"))
            } else {
                // The form finds a singer by name, so a guest with none is not picked for it.
                name
            }
            MoreMenu(label: words("row-actions-extra"), actions: actions)
        }
        .padding(.vertical, 6)
        .frame(minHeight: rowHeight)
        .contentShape(.rect)
        .pointerMenu(actions)
        .confirmationDialog(question, isPresented: $isAsking, titleVisibility: .visible) {
            Button(role: .destructive) { Task { await store.changeSinger(singer.id, .remove) } } label: {
                Text(verbatim: words("host-remove"))
            }
            Button(role: .cancel) {} label: { Text(verbatim: words("native-cancel")) }
        }
    }

    private var question: String {
        store.words("native-singer-remove", ["name": .text(text: singer.label)])
    }

    private var name: some View {
        VStack(alignment: .leading, spacing: 2) {
            Singer(name: singer.label, color: Int(singer.color)).text.font(.headline)
            Text(verbatim: [singer.phone ? nil : store.words("host-no-phone"), singer.counts]
                .compactMap(\.self).joined(separator: " · "))
                .font(.detail)
                .foregroundStyle(Color(.textDim))
        }
        .multilineTextAlignment(.leading)
        .fixedSize(horizontal: false, vertical: true)
        .frame(maxWidth: .infinity, alignment: .leading)
        .contentShape(.rect)
        .accessibilityElement(children: .combine)
    }

    private var actions: [RowAction] {
        let words = store.words
        var actions: [RowAction] = []
        if singer.named {
            actions.append(
                RowAction(title: words("host-reissue"), icon: .person) {
                    Task { await store.moveToAnotherPhone(singer) }
                })
        }
        if !others.isEmpty {
            actions.append(
                RowAction(
                    title: words("host-merge"), icon: .right,
                    choices: others.map { other in
                        RowAction(key: other.id, title: other.label) {
                            Task { await store.changeSinger(singer.id, .merge(into: other.id)) }
                        }
                    }))
        }
        actions.append(
            RowAction(title: words("host-remove"), icon: .close, isDestructive: true) { isAsking = true })
        return actions
    }
}
