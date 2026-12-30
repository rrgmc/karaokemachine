import KmRemoteNative
import SwiftUI

/// The app before it holds a song list: it looks for a machine, offers to type an address, and shows
/// the list arriving. The tabs take its place by themselves.
struct FirstStartScreen: View {
    /// How long the session looks by itself before this screen searches. The session tells nobody that
    /// it found nothing.
    static let firstLook = 3

    @Environment(RemoteStore.self) private var store
    @State private var model: MachineModel?
    @State private var hasLooked = false

    var body: some View {
        NavigationStack {
            ScrollView {
                if let model {
                    VStack(spacing: 16) {
                        state(model)
                        if !isCopying {
                            OtherMachines(model: model, hasOne: store.connection.address != nil)
                            AddressField(model: model)
                        }
                    }
                    .frame(maxWidth: 480)
                    .padding(16)
                    .frame(maxWidth: .infinity)
                }
            }
            .scrollDismissesKeyboard(.interactively)
            .background(Color(.screen))
            .navigationTitle(Text(verbatim: store.words("tab-machine")))
        }
        .task {
            let model = MachineModel(store: store, screenTells: true)
            self.model = model
            await model.read()
            hasLooked = !model.canSearch
            // Until a machine is in hand. The session goes on looking, and tells nobody of several.
            var seconds = 0
            while store.connection.address == nil, !Task.isCancelled {
                model.lookAround()
                if seconds == Self.firstLook, model.canSearch, model.others.isEmpty {
                    await model.search()
                    hasLooked = true
                }
                seconds += 1
                try? await Task.sleep(for: .seconds(1))
            }
        }
    }

    private var isCopying: Bool {
        switch store.copying {
        case .asking: store.connection.online
        case .songs: true
        case .idle, .done, .failed: false
        }
    }

    @ViewBuilder private func state(_ model: MachineModel) -> some View {
        let connection = store.connection
        if isCopying {
            if let name = connection.name ?? connection.place {
                MachineName(name: name, address: nil)
            }
            CopyingState(progress: store.copying)
        } else if store.isNetworkDenied {
            NetworkDenied()
        } else if connection.address == nil && !model.others.isEmpty && model.work == nil {
            Text(verbatim: store.words("native-several-found"))
                .font(.body)
                .foregroundStyle(Color(.text))
                .fixedSize(horizontal: false, vertical: true)
                .frame(maxWidth: .infinity, alignment: .leading)
        } else if model.work == .searching || (!hasLooked && connection.address == nil) {
            LoadingState(message: store.words("connection-looking"))
        } else if connection.online, case .failed(let said) = store.copying {
            EmptyState(
                icon: .close, message: said.text,
                offer: .init(title: store.words("native-try-again")) { Task { await model.copySongs() } })
        } else if connection.online || model.work == .connecting {
            LoadingState(message: store.words("connection-connecting"))
        } else {
            EmptyState(
                icon: .search,
                message: connection.address == nil
                    ? store.words("offline-none-found") : store.words("offline-not-answering"),
                hint: connection.place,
                offer: model.canSearch
                    ? .init(title: store.words("machine-rescan-button")) { Task { await model.search() } }
                    : nil)
        }
    }
}
