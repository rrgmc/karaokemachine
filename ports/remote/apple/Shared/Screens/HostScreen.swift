import KmRemoteNative
import SwiftUI

/// The host's evening. It has two halves: the queue with the requests that wait for a turn, and the
/// singers with the form that adds a song for one of them. A window as wide as a tablet shows each half
/// in two columns.
struct HostScreen: View {
    let model: HostModel

    @Environment(RemoteStore.self) private var store

    var body: some View {
        NavigationStack {
            Group {
                if store.reach == .here, let now = store.now, let evening = store.host {
                    HostEvening(model: model, now: now, evening: evening)
                } else if store.reach == .here {
                    ProgressView().controlSize(.large)
                } else {
                    MachineAway()
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(Color(.screen))
            .screenTitle(store.words("tab-host"))
        }
        .onChange(of: store.songForHost, initial: true) {
            guard let song = store.songForHost else { return }
            store.songForHost = nil
            model.take(song)
        }
    }
}

private struct HostEvening: View {
    @Bindable var model: HostModel
    let now: NowCard
    let evening: HostLists

    @Environment(RemoteStore.self) private var store
    @Environment(\.hasSidebar) private var hasSidebar
    @State private var width: CGFloat = 0

    /// From here a request can be read beside the queue. Only a window with a sidebar has two columns: a
    /// phone on its side is as wide, and what stands above the columns would leave them no height.
    private static let twoColumns: CGFloat = 700

    var body: some View {
        Group {
            if hasSidebar, width >= Self.twoColumns { wide } else { narrow }
        }
        .onGeometryChange(for: CGFloat.self, of: \.size.width) { width = $0 }
        .scrollDismissesKeyboard(.interactively)
    }

    private var narrow: some View {
        QueueList {
            player
            kept
            parts
            switch model.part {
            case .queue:
                // Always with its buttons, and with no switch for them: to correct the queue is what this tab is for.
                ListHead(text: store.words("tab-queue"))
                QueueLines(isEditing: true)
                HostRequests(waiting: evening.waiting)
            case .singers:
                HostForm(model: model, singers: evening.singers)
                HostDoor(accepting: evening.accepting)
                HostSingers(model: model, singers: evening.singers)
                HostReset()
            }
        }
    }

    private var wide: some View {
        VStack(spacing: 0) {
            VStack(spacing: 0) {
                OpenTransport(now: .init(now, words: store.words), transport: transport, act: store.press)
                RowLine()
                kept
                parts
            }
            .padding(.horizontal, 16)
            HStack(spacing: 8) {
                switch model.part {
                case .queue:
                    column {
                        ListHead(text: store.words("tab-queue"))
                        QueueLines(isEditing: true)
                    }
                    column { HostRequests(waiting: evening.waiting) }
                case .singers:
                    column {
                        HostForm(model: model, singers: evening.singers)
                        HostDoor(accepting: evening.accepting)
                        HostReset()
                    }
                    column { HostSingers(model: model, singers: evening.singers) }
                }
            }
        }
    }

    private func column<Rows: View>(@ViewBuilder _ rows: () -> Rows) -> some View {
        QueueList { rows() }
    }

    private var transport: Transport? { Transport(now, offers: store.offers, words: store.words) }

    /// It never folds here: a host skips and stops all night.
    private var player: some View {
        VStack(alignment: .leading, spacing: 8) {
            NowPlayingText(now: .init(now, words: store.words), titleFont: .title3.weight(.semibold))
            if let transport { TransportTiles(transport: transport, act: store.press) }
        }
        .padding(.vertical, 8)
        .listRowSeparator(.hidden)
    }

    @ViewBuilder private var kept: some View {
        if evening.kept { KeptEvening().padding(.vertical, 8).listRowSeparator(.hidden) }
    }

    private var parts: some View {
        let words = store.words
        return Picker(words("tab-host"), selection: $model.part) {
            Text(verbatim: words("tab-queue")).tag(HostModel.Part.queue)
            Text(verbatim: words("host-singers")).tag(HostModel.Part.singers)
        }
        .pickerStyle(.segmented)
        .labelsHidden()
        .frame(maxWidth: 480)
        .frame(maxWidth: .infinity)
        .padding(.vertical, 8)
        .listRowSeparator(.hidden)
    }
}

/// A machine that kept an evening plays nothing until the host answers, so the question stands above
/// both halves.
private struct KeptEvening: View {
    @Environment(RemoteStore.self) private var store

    var body: some View {
        let words = store.words
        VStack(alignment: .leading, spacing: 12) {
            Text(verbatim: words("host-kept"))
                .foregroundStyle(Color(.text))
                .fixedSize(horizontal: false, vertical: true)
            FlowLayout {
                Button { Task { await store.continueEvening() } } label: {
                    Text(verbatim: words("host-kept-continue"))
                }
                .buttonStyle(.remote(.main, .field))
                NewEveningButton()
            }
        }
        .padding(14)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Color(.nowSoft), in: .rect(cornerRadius: 16))
    }
}

/// Starts a new evening, after a question: it takes everybody's songs away.
struct NewEveningButton: View {
    @Environment(RemoteStore.self) private var store
    @State private var isAsking = false

    var body: some View {
        let words = store.words
        Button { isAsking = true } label: { Text(verbatim: words("host-reset")) }
            .buttonStyle(.remote(.destructive, .field))
            .accessibilityIdentifier("new-evening")
            .modifier(NewEveningQuestion(isAsking: $isAsking))
    }
}

struct NewEveningQuestion: ViewModifier {
    @Binding var isAsking: Bool

    @Environment(RemoteStore.self) private var store

    func body(content: Content) -> some View {
        let words = store.words
        content.confirmationDialog(words("host-reset"), isPresented: $isAsking, titleVisibility: .visible) {
            Button(role: .destructive) { Task { await store.startNewEvening() } } label: {
                Text(verbatim: words("host-reset-confirm"))
            }
            Button(role: .cancel) {} label: { Text(verbatim: words("native-cancel")) }
        } message: {
            Text(verbatim: words("host-reset-hint"))
        }
    }
}

private struct HostReset: View {
    @Environment(RemoteStore.self) private var store

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text(verbatim: store.words("host-reset-hint"))
                .font(.detail)
                .foregroundStyle(Color(.textDim))
                .fixedSize(horizontal: false, vertical: true)
            NewEveningButton()
        }
        .padding(.top, 24)
        .padding(.bottom, 16)
        .listRowSeparator(.hidden)
    }
}
