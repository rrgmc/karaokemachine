import KmRemoteNative
import Observation
import SwiftUI

/// Filing one song: its folders, and what a tap on one does.
@MainActor @Observable
final class FilingModel {
    private(set) var picker: FolderPickerRecord?
    /// Why the last step did nothing.
    private(set) var problem: String?
    /// Whether the list stays open after a tap.
    var isMany = false

    private let number: Int32
    private let store: RemoteStore
    private var isWorking = false
    private var hasChanged = false

    init(number: Int32, store: RemoteStore) {
        self.number = number
        self.store = store
    }

    func open() async {
        guard let session = store.session else { return }
        do { picker = try await session.foldersFor(number: number) } catch {
            problem = store.sentence(of: error).text
        }
    }

    /// Answers whether the list is done with.
    func toggle(_ folder: Int64) async -> Bool {
        await file { try await $0.toggleFavorite(folder: folder, number: self.number) }
    }

    /// Answers whether the list is done with.
    func make(_ name: String) async -> Bool {
        await file { try await $0.fileInNewFolder(name: name, number: self.number) }
    }

    /// The list is gone. **The rows are read again now and not at each tap**, because a song that leaves
    /// the folder on the screen would take the open list with it.
    func closed() {
        if hasChanged { store.songsChanged() }
        hasChanged = false
    }

    private func file(_ work: (Session) async throws -> FilingAnswer) async -> Bool {
        // A second tap on the same folder would take the song out again.
        guard !isWorking, let session = store.session else { return false }
        isWorking = true
        defer { isWorking = false }
        do {
            // Not `ask`: the banner is behind this list.
            let answer = try await work(session)
            picker = answer.picker
            problem = answer.done ? nil : answer.said.text
            guard answer.done else { return false }
            hasChanged = true
            store.say(answer.said)
            return !isMany
        } catch {
            problem = store.sentence(of: error).text
            return false
        }
    }
}

/// The folders for one song, as the star opens them: a popover on a wide screen, and a sheet on a phone.
struct FilingSheet: View {
    @State private var model: FilingModel

    @Environment(RemoteStore.self) private var store
    @Environment(\.dismiss) private var dismiss

    init(number: Int32, store: RemoteStore) {
        _model = State(initialValue: FilingModel(number: number, store: store))
    }

    var body: some View {
        let words = store.words
        ScrollView {
            Group {
                if let picker = model.picker {
                    FolderPicker(
                        title: picker.title, artist: picker.artist,
                        folders: picker.folders.map {
                            .init(id: $0.id, name: $0.name, holds: $0.holds, songs: Int($0.songs))
                        },
                        labels: .init(
                            newFolder: words("folder-new"), newFolderName: words("folder-new-name"),
                            add: words("folder-add"), more: words("song-more-folders"),
                            done: words("folder-done"), close: words("folder-close")),
                        problem: model.problem, isMany: model.isMany,
                        toggle: { folder in act { await model.toggle(folder) } },
                        make: { name in act { await model.make(name) } },
                        more: { model.isMany = true }, close: { dismiss() })
                } else if let problem = model.problem {
                    EmptyState(icon: .close, message: problem)
                } else {
                    // Until the folders are read. A popover takes its side of the star by its first height, and
                    // one that was empty then stays where only half of it fits.
                    Color.clear.frame(height: 280)
                }
            }
            .padding(16)
        }
        .scrollBounceBehavior(.basedOnSize)
        .frame(minWidth: 320, idealWidth: 380)
        #if os(macOS)
        // The menu bar opens it as a sheet, which has no height of its own.
        .frame(minHeight: 300, idealHeight: 380)
        #endif
        .background(Color(.raised))
        .presentationDetents([.medium, .large])
        .presentationBackground(Color(.raised))
        .task { await model.open() }
        .onDisappear { model.closed() }
    }

    private func act(_ step: @escaping () async -> Bool) {
        Task { if await step() { dismiss() } }
    }
}

/// Taking a song out of the folder that lists it, after a question.
struct Unfiling: ViewModifier {
    let list: BrowseList

    @Environment(RemoteStore.self) private var store

    func body(content: Content) -> some View {
        content.alert(
            question, isPresented: Binding { list.removing != nil } set: { if !$0 { list.removing = nil } },
            presenting: list.removing
        ) { song in
            Button(store.words("song-unfavorite"), role: .destructive) { Task { await remove(song) } }
            Button(store.words("ask-again-no"), role: .cancel) {}
        }
    }

    private var question: Text {
        Text(verbatim: list.removing.flatMap { store.session?.removeFavoriteQuestion(title: $0.title) } ?? "")
    }

    private func remove(_ song: SongRecord) async {
        guard let folder = list.folder else { return }
        let answer = await store.ask { try await $0.removeFavorite(folder: folder, number: song.number) }
        if let answer {
            store.say(answer.said)
            if answer.done { store.songsChanged() }
        }
    }
}
