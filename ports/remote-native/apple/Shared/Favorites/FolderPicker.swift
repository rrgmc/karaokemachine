import SwiftUI

/// Which folders a song goes in: each folder with a star, and a box for a new one.
///
/// One tap files the song, and the same tap takes it out again. The list closes after it, unless somebody
/// asked for more folders.
struct FolderPicker: View {
    struct Folder: Identifiable, Equatable {
        let id: Int64
        let name: String
        /// Whether the song is in it.
        let holds: Bool
        let songs: Int
    }

    struct Labels {
        let newFolder: String
        /// What VoiceOver says for the box.
        let newFolderName: String
        let add: String
        let more: String
        let done: String
        let close: String
    }

    let title: String
    let artist: String?
    let folders: [Folder]
    let labels: Labels
    /// Why nothing was filed. The list then stays open.
    var problem: String?
    /// Whether the list stays open for another folder.
    var isMany = false
    let toggle: (Int64) -> Void
    /// Makes a folder with the song in it.
    let make: (String) -> Void
    let more: () -> Void
    let close: () -> Void

    @State private var name = ""
    @FocusState private var isNaming: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            heading
            if let problem {
                Text(verbatim: problem)
                    .font(.subheadline)
                    .foregroundStyle(Color(.alert))
                    .fixedSize(horizontal: false, vertical: true)
            }
            VStack(spacing: 0) {
                ForEach(folders) { folder in
                    row(folder)
                    RowLine()
                }
            }
            box
            Button(action: isMany ? close : more) { Text(verbatim: isMany ? labels.done : labels.more) }
                .buttonStyle(.remote(isMany ? .main : .plain, .field))
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        // With no folder, a name is the only thing to give.
        .onAppear { if folders.isEmpty { isNaming = true } }
    }

    private var heading: some View {
        HStack(alignment: .top, spacing: 8) {
            VStack(alignment: .leading, spacing: 2) {
                Text(verbatim: title).font(.headline).foregroundStyle(Color(.text))
                if let artist {
                    Text(verbatim: artist).font(.subheadline).foregroundStyle(Color(.textDim))
                }
            }
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, minHeight: touchTarget, alignment: .leading)
            .accessibilityElement(children: .combine)
            .accessibilityAddTraits(.isHeader)
            IconButton(label: labels.close, icon: .close, action: close)
        }
    }

    private func row(_ folder: Folder) -> some View {
        Button { toggle(folder.id) } label: {
            HStack(spacing: 12) {
                Mark(folder.holds ? .starOn : .star, size: 22)
                    .foregroundStyle(Color(folder.holds ? .nowMark : .textDim))
                Text(verbatim: folder.name)
                    .font(.body.weight(folder.holds ? .semibold : .regular))
                    .foregroundStyle(Color(.text))
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                    .frame(maxWidth: .infinity, alignment: .leading)
                Text(verbatim: "\(folder.songs)")
                    .font(.footnote.monospacedDigit())
                    .foregroundStyle(Color(.textDim))
            }
            .padding(.vertical, 6)
            .frame(minHeight: touchTarget)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(folder.holds ? .isSelected : [])
        .accessibilityIdentifier("folder-\(folder.name)")
    }

    private var box: some View {
        ViewThatFits(in: .horizontal) {
            HStack(spacing: 8) {
                field.besideItsButton(160)
                add
            }
            VStack(alignment: .leading, spacing: 8) {
                field
                add
            }
        }
    }

    private var field: some View {
        TextField(
            labels.newFolderName, text: $name,
            prompt: Text(verbatim: labels.newFolder).foregroundStyle(Color(.textDim))
        )
        .textFieldStyle(.plain)
        #if os(iOS)
        .textInputAutocapitalization(.words)
        #endif
        .focused($isNaming)
        .submitLabel(.done)
        .onSubmit(send)
        .foregroundStyle(Color(.text))
        .padding(.horizontal, 12)
        .frame(minHeight: touchTarget)
        .background(Color(.surface), in: .rect(cornerRadius: 12))
        .overlay(RoundedRectangle(cornerRadius: 12).strokeBorder(Color(.divider)))
        .accessibilityLabel(labels.newFolderName)
        .accessibilityIdentifier("new-folder")
    }

    private var add: some View {
        Button(action: send) { Text(verbatim: labels.add) }
            .buttonStyle(.remote(.soft, .field))
            .accessibilityIdentifier("new-folder-add")
    }

    private func send() {
        make(name)
        // An empty name stays, with the reason above it.
        if !name.trimmingCharacters(in: .whitespaces).isEmpty { name = "" }
    }
}

#if DEBUG
struct FolderPickerSamples: View {
    @State private var held: Set<Int64> = [2]
    @State private var isMany = false

    private static let labels = FolderPicker.Labels(
        newFolder: "New folder…", newFolderName: "New folder name", add: "Add", more: "Add to more folders…",
        done: "Done", close: "Close")

    var body: some View {
        VStack(alignment: .leading, spacing: 40) {
            picker(
                "Paper Lanterns", "The Tin Sparrows",
                [(1, "Duets", 12), (2, "Para cantar em dupla", 8), (3, "Friday", 41)])
            picker(
                "Quando a Chuva Voltar Pela Janela da Cozinha e Molhar Todas as Partituras",
                "Orquestra Popular dos Amigos do Bairro de Cima",
                [(4, "Songs that everybody at the table knows by heart", 1134)], problem: "Enter a name.")
        }
    }

    private func picker(
        _ title: String, _ artist: String, _ folders: [(Int64, String, Int)], problem: String? = nil
    ) -> some View {
        FolderPicker(
            title: title, artist: artist,
            folders: folders.map { .init(id: $0.0, name: $0.1, holds: held.contains($0.0), songs: $0.2) },
            labels: Self.labels, problem: problem, isMany: isMany,
            toggle: { held.formSymmetricDifference([$0]) }, make: { _ in }, more: { isMany = true },
            close: { isMany = false })
    }
}

#Preview("Light") { FolderPickerSamples().sample(.light) }
#Preview("Dark") { FolderPickerSamples().sample(.dark) }
#Preview("Largest text") { FolderPickerSamples().sample(.largest) }
#endif
