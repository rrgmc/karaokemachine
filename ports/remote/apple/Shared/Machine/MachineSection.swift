import KmRemoteNative
import SwiftUI

/// Setup's part about the machine: which one, another search, another address, and the song list again.
struct MachineSection: View {
    @Environment(RemoteStore.self) private var store
    @State private var model: MachineModel

    /// `model` is for the Mac, whose menu bar searches too.
    init(store: RemoteStore, model: MachineModel? = nil) {
        _model = State(initialValue: model ?? MachineModel(store: store))
    }

    var body: some View {
        let words = store.words
        VStack(alignment: .leading, spacing: 14) {
            SectionTitle(text: words("tab-machine"))
            if store.isNetworkDenied { NetworkDenied() }
            machine
            FlowLayout {
                if model.canSearch {
                    button(words("machine-rescan-button"), .searching) { await model.search() }
                }
                button(words("machine-refresh"), .copying) { await model.copySongs() }
                // Both are the machine's own pages, so they need it to answer.
                if store.connection.online {
                    link(words("machine-open-browser"), model.card?.webPage)
                    link(words("book-link"), model.card?.songBook)
                }
            }
            CopyingState(progress: store.copying)
            OtherMachines(model: model)
            AddressField(model: model)
        }
        // The card says how this phone came to the machine, and the count of its songs.
        .task(id: store.connection) { await model.read() }
        .onChange(of: store.songsVersion) { Task { await model.read() } }
    }

    private var machine: some View {
        let words = store.words
        let connection = store.connection
        return VStack(alignment: .leading, spacing: 4) {
            HStack(spacing: 8) {
                Circle()
                    .fill(Color(connection.online ? .good : .alert))
                    .frame(width: 10, height: 10)
                    .accessibilityHidden(true)
                Text(verbatim: connection.online ? words("machine-connected") : words("not-connected"))
                    .font(.label)
                    .foregroundStyle(Color(connection.online ? .good : .alert))
            }
            MachineName(name: connection.name, address: connection.place ?? words("machine-none"))
            if model.card?.stays == true {
                HStack(spacing: 6) {
                    Mark(.check, size: 14)
                    Text(verbatim: words("pinned"))
                }
                .font(.detail)
                .foregroundStyle(Color(.textDim))
            }
            if let card = model.card {
                Text(verbatim: [card.how, card.songs].compactMap(\.self).joined(separator: " · "))
                    .font(.detail)
                    .foregroundStyle(Color(.textDim))
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .accessibilityElement(children: .combine)
    }

    @ViewBuilder private func link(_ title: String, _ address: String?) -> some View {
        if let address = address.flatMap(URL.init(string:)) {
            Link(destination: address) { Text(verbatim: title) }.buttonStyle(.remote(.plain, .field))
        }
    }

    private func button(_ title: String, _ work: MachineModel.Work, _ act: @escaping () async -> Void)
        -> some View
    {
        Button { Task { await act() } } label: {
            Text(verbatim: title)
                .opacity(model.work == work ? 0 : 1)
                .overlay { if model.work == work { ProgressView() } }
        }
        .buttonStyle(.remote(.soft, .field))
        .disabled(model.work != nil)
    }
}
