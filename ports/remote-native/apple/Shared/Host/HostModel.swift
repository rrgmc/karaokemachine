import KmRemoteNative
import Observation

/// The Host tab's form: a singer's name, a song that is searched for, and the add.
@MainActor @Observable
final class HostModel {
    /// The two halves of the tab. One screen with both held too much to read at a glance.
    enum Part: Hashable { case queue, singers }

    var part = Part.queue
    /// The name stays between two songs, so a pile of slips for one singer is typed once.
    var name = ""
    var text = "" { didSet { if text != oldValue { textChanged() } } }
    /// The songs that match, or none before anything was searched for.
    private(set) var found: [SongRecord]?
    private(set) var adding: Int32?

    private let store: RemoteStore
    private let wait: Duration
    private var searching: Task<Void, Never>?
    /// The text of a song that somebody picked already, which is not searched for.
    private var picked: String?

    /// `wait` is how long the box is quiet before a search.
    init(store: RemoteStore, wait: Duration = .milliseconds(250)) {
        self.store = store
        self.wait = wait
    }

    /// Takes a song from the Songs tab. It is the song itself: a search for its title could find another.
    func take(_ song: SongRecord) {
        part = .singers
        picked = song.title
        text = song.title
        found = [song]
    }

    private func textChanged() {
        searching?.cancel()
        guard text != picked else { return }
        picked = nil
        let text = text.trimmingCharacters(in: .whitespaces)
        guard !text.isEmpty else {
            found = nil
            return
        }
        searching = Task {
            try? await Task.sleep(for: wait)
            guard !Task.isCancelled else { return }
            let songs = await store.ask { try await $0.hostSongs(text: text) }
            if !Task.isCancelled, let songs { found = songs }
        }
    }

    /// Adds a song for the name in the box. It answers whether the form is ready for the next song.
    @discardableResult
    func add(_ number: Int32) async -> Bool {
        guard adding == nil else { return false }
        adding = number
        defer { adding = nil }
        let singer = name
        guard let said = await store.ask({ try await $0.hostAdd(number: number, singer: singer) }) else {
            return false
        }
        store.say(said)
        guard said.tone == .good || said.tone == .info else { return false }
        text = ""
        return true
    }
}
