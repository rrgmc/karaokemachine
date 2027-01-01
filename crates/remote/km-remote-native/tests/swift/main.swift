// An app's first minutes, in Swift. `task test:remote-native:swift` runs it on a Mac.
//
// It is compiled as Swift 6, against bindings in the Swift 5 mode, as the app is. The one argument is
// the address of the double that `km-api`'s `dev_server` serves.

import Foundation
import KmRemoteNative

struct Failed: Error, CustomStringConvertible {
    let description: String
}

func check(_ held: Bool, _ what: String) throws {
    guard held else { throw Failed(description: what) }
    print("  ok  \(what)")
}

/// What an app's store is: on the main actor, and told one update at a time.
@MainActor
final class Store: SessionListener {
    private(set) var online = false
    private(set) var songs: Int32 = 0
    private(set) var queue: [QueueRow] = []
    private(set) var level: AccessLevel?

    func changed(update: Update) async {
        MainActor.assertIsolated()
        switch update {
        case .connection(let connection): online = connection.online
        case .queue(let queue): self.queue = queue
        case .access(let access): level = access.level
        case .copying(.done(let songs, _)): self.songs = songs
        default: break
        }
    }

    func wait(for what: String, until held: (Store) -> Bool) async throws {
        for _ in 0..<1000 {
            if held(self) { return try check(true, what) }
            try await Task.sleep(for: .milliseconds(10))
        }
        throw Failed(description: "never happened: \(what)")
    }
}

@MainActor
func run(machine: String) async throws {
    let words = Words.forLanguages(languages: ["pt-PT"])
    try check(words.language() == "pt-BR", "a language of the device is chosen")
    try check(
        words.textWith(key: "count-songs", values: ["count": .number(number: 2)]).contains("2"),
        "a sentence takes a value")
    try check(languages().contains { $0.tag == "en" }, "the languages are listed")
    try check(licenses().first?.title == "KaraokeMachine (MIT)", "the licenses are in the library")

    let folder = FileManager.default.temporaryDirectory
        .appending(path: "km-native-\(UUID().uuidString)")
    defer { try? FileManager.default.removeItem(at: folder) }
    let session = try await Session.open(
        config: SessionConfig(dataFolder: folder.path(), languages: ["en-US"]))
    let store = Store()
    try session.follow(listener: store)

    let nobody = try await session.connect(address: "127.0.0.1:1")
    try check(!nobody.card.connection.online, "nobody there is an answer: \(nobody.said.text)")
    do {
        _ = try await session.folderCode(folder: -1)
        throw Failed(description: "a code for a folder that is not there")
    } catch SessionError.Failed(let kind, let said) {
        try check(kind == .notFound, "a failure is typed, and says: \(said.text)")
    }

    // It is only read. A check would ask the release page.
    try check(session.updates() != nil, "no store updates this copy")

    _ = try await session.connect(address: machine)
    try await store.wait(for: "the machine is there") { $0.online && $0.level != nil }
    try await store.wait(for: "the song list was copied") { $0.songs > 0 }

    let page = try await session.browse(request: BrowseRequest(mode: .songs, text: ""))
    guard case .songs(let songs) = page.rows, let song = songs.first else {
        throw Failed(description: "no songs in \(page.summary)")
    }
    try check(true, "a page of songs: \(page.summary)")
    let answer = try await session.addSong(number: song.number, action: .plain, sure: false)
    guard case .added(_, _, let said) = answer else {
        throw Failed(description: "not added: \(answer)")
    }
    try check(said.tone == .good, "the song was added, and says: \(said.text)")
    let title = song.title
    try await store.wait(for: "the queue arrived") { $0.queue.contains { $0.title == title } }

    await session.shutdown()
    do {
        _ = try await session.queue()
        throw Failed(description: "a closed session answered")
    } catch SessionError.Failed(let kind, _) {
        try check(kind == .closed, "a closed session says so")
    }
}

guard let machine = CommandLine.arguments.dropFirst().first else {
    print("usage: km-native-test <address of a machine>")
    exit(2)
}
do {
    try await run(machine: machine)
} catch {
    print("  failed  \(error)")
    exit(1)
}
