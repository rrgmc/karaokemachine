import KmRemoteNative
import SwiftUI

/// One folder of the list, which opens.
struct FolderLine: View {
    let folder: FolderRow

    var body: some View {
        NavigationLink(value: OpenedList.folder(folder.id, name: folder.name)) {
            HStack(spacing: 8) {
                NameRow(kind: .folder, name: folder.name, count: folder.count)
                Mark(.right, size: 16).foregroundStyle(Color(.textDim))
            }
            .padding(.vertical, 4)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("folder-\(folder.name)")
    }
}

/// What a folder holds and this machine cannot play. Without it, a folder would seem to have lost songs.
struct NotHere: View {
    let lines: [String]

    var body: some View {
        if !lines.isEmpty {
            VStack(alignment: .leading, spacing: 4) {
                ForEach(lines, id: \.self) { Text(verbatim: $0) }
            }
            .font(.footnote)
            .foregroundStyle(Color(.text))
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(12)
            .background(Color(.surface), in: .rect(cornerRadius: 12))
            .accessibilityElement(children: .combine)
            .accessibilityIdentifier("not-here")
        }
    }
}

/// Opens the share of a folder. It is there inside a folder alone, so that no step has to ask which one.
struct ShareButton: View {
    let folder: Int64
    let name: String

    @Environment(RemoteStore.self) private var store
    @State private var isOpen = false

    var body: some View {
        Button { isOpen = true } label: { Mark(.share) }
            .accessibilityLabel(store.words("share-link"))
            .help(store.words("share-link"))
            .accessibilityIdentifier("share")
            .sheet(isPresented: $isOpen) {
                ShareFlow(folder: folder, name: name, store: store).environment(store)
            }
    }
}
