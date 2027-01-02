import KmRemoteNative
import Observation
import SwiftUI
import UniformTypeIdentifiers

/// The favorites as one file: saving it, and reading one back.
@MainActor @Observable
final class BackupModel {
    enum Step: Hashable { case choices, restore, done }

    struct Restored: Equatable {
        let added: String
        let detail: String
        /// What was not added, and what would bring it, a sentence to a line.
        let notes: [String]
    }

    /// The step on the screen, inside Setup.
    var path: [Step] = [] { didSet { problem = nil } }
    private(set) var contents: BackupContents?
    /// The file, ready for the system's share sheet.
    private(set) var file: URL?
    private(set) var restored: Restored?
    /// Why the last file was refused.
    private(set) var problem: String?

    private let store: RemoteStore
    private let folder: URL
    private var isWorking = false

    init(store: RemoteStore, folder: URL = .temporaryDirectory.appending(path: "backup")) {
        self.store = store
        self.folder = folder
    }

    /// Writes the file, from what the favorites are now. **Before somebody asks for it**, because the
    /// system's share button takes a file that is there.
    func prepare() async {
        contents = await store.ask { try await $0.backupContents() }
        guard contents?.any == true else {
            file = nil
            return
        }
        file = await store.ask {
            let backup = try await $0.writeBackup()
            // An older one would keep its day in its name.
            try? FileManager.default.removeItem(at: folder)
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
            let file = folder.appending(path: backup.name)
            try Data(backup.text.utf8).write(to: file, options: .atomic)
            return file
        }
    }

    /// Reads a file that somebody chose, wherever it is.
    func restore(from file: URL) async {
        let isScoped = file.startAccessingSecurityScopedResource()
        defer { if isScoped { file.stopAccessingSecurityScopedResource() } }
        let text = await Task.detached { Self.text(of: file) }.value
        // Empty for a file that cannot be read, and the core has a sentence for that.
        await restore(text ?? "")
    }

    func restore(_ text: String) async {
        guard !isWorking, let session = store.session else { return }
        isWorking = true
        defer { isWorking = false }
        problem = nil
        do {
            switch try await session.restoreBackup(text: text) {
            case .restored(let added, let detail, let leftOut, let unplaced, let unreadable, let formatNote):
                let notes = [leftOut].compactMap(\.self) + unplaced + [unreadable, formatNote].compactMap(\.self)
                restored = Restored(added: added, detail: detail, notes: notes)
                path = [.choices, .done]
                store.songsChanged()
            case .refused(let why):
                problem = why
            }
        } catch {
            problem = store.sentence(of: error).text
        }
    }

    /// The whole text, or a little more than the core takes of a file that is no backup at all. A film
    /// chosen by mistake is then refused and not read.
    private nonisolated static func text(of file: URL) -> String? {
        guard let handle = try? FileHandle(forReadingFrom: file) else { return nil }
        defer { try? handle.close() }
        guard let data = try? handle.read(upToCount: 4 << 20) else { return nil }
        return String(decoding: data, as: UTF8.self)
    }
}

/// Setup's part about the backup, which opens it.
struct BackupSection: View {
    @Environment(RemoteStore.self) private var store

    var body: some View {
        NavigationLink(value: BackupModel.Step.choices) {
            BigChoice(icon: .download, name: store.words("backup-link"), detail: store.words("backup-setup-sub"))
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("backup")
    }
}

/// The Setup tab with the steps of the backup, which open over it.
struct SetupStack<Content: View>: View {
    @State private var backup: BackupModel
    private let content: Content

    init(store: RemoteStore, @ViewBuilder content: () -> Content) {
        _backup = State(initialValue: BackupModel(store: store))
        self.content = content()
    }

    var body: some View {
        NavigationStack(path: $backup.path) {
            content.navigationDestination(for: BackupModel.Step.self) { BackupStep(step: $0, model: backup) }
        }
    }
}

private struct BackupStep: View {
    let step: BackupModel.Step
    let model: BackupModel

    @Environment(RemoteStore.self) private var store
    @State private var isChoosing = false
    @State private var isPasting = false

    var body: some View {
        let words = store.words
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                switch step {
                case .choices: choices
                case .restore: restore
                case .done: done
                }
            }
            .stepColumn()
        }
        .scrollDismissesKeyboard(.interactively)
        .background(Color(.screen))
        .navigationTitle(Text(verbatim: step == .choices ? words("backup-title") : words("backup-restore-title")))
        #if os(iOS)
        .navigationBarTitleDisplayMode(.inline)
        #endif
    }

    @ViewBuilder private var choices: some View {
        let words = store.words
        if let contents = model.contents, contents.any {
            let save = BigChoice(icon: .download, name: words("backup-save"), detail: contents.holds)
            if let file = model.file {
                ShareLink(item: file) { save }
                    .buttonStyle(.plain)
                    .accessibilityIdentifier("backup-save")
            } else {
                save
            }
        } else if model.contents != nil {
            StepNote(text: words("backup-nothing"))
        }
        NavigationLink(value: BackupModel.Step.restore) {
            BigChoice(icon: .upload, name: words("backup-restore"), detail: words("backup-restore-sub"))
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("backup-restore")
        // Here, because this button is always drawn. A view that draws nothing yet starts no task.
        .task(id: store.songsVersion) { await model.prepare() }
        StepNote(text: words("backup-add-only"))
    }

    @ViewBuilder private var restore: some View {
        let words = store.words
        if let problem = model.problem, !isPasting { StepNote(text: problem, isWarning: true) }
        StepNote(text: words("backup-choose-hint"))
        Button { isChoosing = true } label: { Text(verbatim: words("backup-restore")) }
            .buttonStyle(.remote(.main, .wide))
            .accessibilityIdentifier("backup-choose")
            // Any text, because a file that came through a chat may have lost its ending.
            .fileImporter(isPresented: $isChoosing, allowedContentTypes: [.json, .text]) { chosen in
                if case .success(let file) = chosen { Task { await model.restore(from: file) } }
            }
        Fallback(title: words("backup-paste"), isOpen: $isPasting) {
            PasteBox(
                hint: words("backup-paste-hint"), button: words("backup-restore-button"), problem: model.problem
            ) { text in
                Task { await model.restore(text) }
            }
        }
    }

    @ViewBuilder private var done: some View {
        let words = store.words
        if let restored = model.restored {
            Outcome(name: restored.added, detail: restored.detail)
            ForEach(restored.notes, id: \.self) { StepNote(text: $0) }
            Button {
                model.path = []
                store.show(.favorites)
            } label: {
                Text(verbatim: words("backup-open-favorites"))
            }
            .buttonStyle(.remote(.main, .wide))
            .accessibilityIdentifier("backup-open-favorites")
            StepNote(text: words("backup-unchanged"))
        }
    }
}
