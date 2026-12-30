import KmRemoteNative
import SwiftUI

/// The box for a machine's address, and what an address typed here means.
struct AddressField: View {
    @Bindable var model: MachineModel

    @Environment(RemoteStore.self) private var store

    var body: some View {
        let words = store.words
        VStack(alignment: .leading, spacing: 8) {
            Text(verbatim: words("machine-address"))
                .font(.subheadline.weight(.medium))
                .foregroundStyle(Color(.text))
                .accessibilityHidden(true)
            ViewThatFits(in: .horizontal) {
                HStack(spacing: 8) {
                    field.frame(minWidth: 180)
                    save
                }
                VStack(alignment: .leading, spacing: 8) {
                    field
                    save
                }
            }
            Text(verbatim: words("machine-pin-hint"))
                .font(.footnote)
                .foregroundStyle(Color(.textDim))
                .fixedSize(horizontal: false, vertical: true)
        }
    }

    private var field: some View {
        TextField(
            store.words("machine-address"), text: $model.address,
            prompt: Text(verbatim: store.words("machine-address-example")).foregroundStyle(Color(.textDim))
        )
        .textFieldStyle(.plain)
        .autocorrectionDisabled()
        #if os(iOS)
        .textInputAutocapitalization(.never)
        .keyboardType(.URL)
        #endif
        .submitLabel(.go)
        .onSubmit(connect)
        .foregroundStyle(Color(.text))
        .padding(.horizontal, 12)
        .frame(minHeight: touchTarget)
        .background(Color(.surface), in: .rect(cornerRadius: 12))
        .overlay(RoundedRectangle(cornerRadius: 12).strokeBorder(Color(.divider)))
        .accessibilityIdentifier("machine-address")
    }

    private var save: some View {
        Button(action: connect) {
            Text(verbatim: store.words("machine-save"))
                .opacity(model.work == .connecting ? 0 : 1)
                .overlay { if model.work == .connecting { ProgressView() } }
        }
        .buttonStyle(.remote(.main, .field))
        .disabled(model.work != nil)
        .accessibilityIdentifier("machine-save")
    }

    private func connect() { Task { await model.connect() } }
}

/// The other machines that a search found, each with a button that moves to it.
struct OtherMachines: View {
    let model: MachineModel
    /// Whether this phone has a machine that the others stand beside.
    var hasOne = true

    @Environment(RemoteStore.self) private var store

    var body: some View {
        if !model.others.isEmpty {
            VStack(alignment: .leading, spacing: 0) {
                if hasOne {
                    Text(verbatim: store.words("machine-also-on-network"))
                        .font(.subheadline.weight(.medium))
                        .foregroundStyle(Color(.text))
                        .padding(.bottom, 4)
                        .accessibilityAddTraits(.isHeader)
                }
                ForEach(model.others, id: \.address) { machine in
                    row(machine)
                    RowLine()
                }
            }
        }
    }

    private func row(_ machine: FoundMachine) -> some View {
        ViewThatFits(in: .horizontal) {
            HStack(spacing: 8) {
                MachineName(name: machine.name, address: place(machine))
                Spacer(minLength: 0)
                button(machine).fixedSize()
            }
            VStack(alignment: .leading, spacing: 8) {
                MachineName(name: machine.name, address: place(machine))
                button(machine)
            }
        }
        .padding(.vertical, 8)
    }

    private func button(_ machine: FoundMachine) -> some View {
        Button { Task { await model.use(machine) } } label: {
            Text(verbatim: use)
        }
        .buttonStyle(.remote(.soft, .field))
        .disabled(model.work != nil)
        .accessibilityLabel("\(use), \(machine.name ?? place(machine))")
    }

    private var use: String { hasOne ? store.words("machine-use-instead") : store.words("machine-use") }

    private func place(_ machine: FoundMachine) -> String { machine.address.withoutScheme }
}

/// A machine: the name that its owner gave it, and the address under it.
struct MachineName: View {
    let name: String?
    let address: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            if let name {
                Text(verbatim: name).font(.headline).foregroundStyle(Color(.text))
            }
            if let address {
                Text(verbatim: address)
                    .font(name == nil ? .headline : .footnote)
                    .foregroundStyle(Color(name == nil ? .text : .textDim))
            }
        }
        .fixedSize(horizontal: false, vertical: true)
        .accessibilityElement(children: .combine)
    }
}

/// How far the copy of the song list is. It draws nothing while nothing is copied.
struct CopyingState: View {
    let progress: CopyProgress

    @Environment(RemoteStore.self) private var store

    var body: some View {
        let words = store.words
        switch progress {
        case .asking:
            LoadingState(message: words("native-copy-asking"))
        case .songs(let copied, let of?) where of > 0:
            LoadingState(
                message: words("native-copy-songs-of", ["copied": .count(copied), "of": .count(of)]),
                fraction: Double(copied) / Double(of))
        case .songs(let copied, _):
            LoadingState(message: words("native-copy-songs", ["copied": .count(copied)]))
        case .idle, .done, .failed:
            EmptyView()
        }
    }
}

/// The system refuses this app the local network, and where that is changed.
struct NetworkDenied: View {
    @Environment(RemoteStore.self) private var store
    @Environment(\.openURL) private var open

    var body: some View {
        EmptyState(
            icon: .close, message: store.words("native-network-denied"),
            hint: store.words("native-network-denied-hint"),
            offer: .init(title: store.words("native-open-settings")) { open(LocalNetwork.settings) })
    }
}
