import KmRemoteNative
import Observation

/// Handing one folder to another device as a code, or taking one in.
///
/// The folder is settled before this opens, so no step asks for it. The merge only adds songs, and
/// reading a code twice changes nothing. So nothing here can be undone, and nothing needs to be.
@MainActor @Observable
final class ShareModel {
    enum Step: Hashable { case send, receive, confirm, done }

    /// A code that was read, and what it holds.
    struct Reading: Equatable {
        let code: String
        let name: String?
        let count: String
        let mismatch: String?
    }

    struct Merged: Equatable {
        let outcome: String
        let leftOut: String?
    }

    let folder: Int64
    let name: String
    var path: [Step] = [] { didSet { problem = nil } }
    private(set) var code: FolderCode?
    private(set) var reading: Reading?
    private(set) var merged: Merged?
    /// Why the last code was refused.
    private(set) var problem: String?

    private let store: RemoteStore
    private var isWorking = false

    init(folder: Int64, name: String, store: RemoteStore) {
        self.folder = folder
        self.name = name
        self.store = store
    }

    /// Makes the code, from what the folder holds now.
    func makeCode() async {
        await work { self.code = try await $0.folderCode(folder: self.folder) }
    }

    /// Looks at a code, from the camera or typed, and writes nothing.
    func read(_ code: String) async {
        let code = code.trimmingCharacters(in: .whitespacesAndNewlines)
        await work {
            switch try await $0.readCode(folder: self.folder, code: code) {
            case .folder(let name, let count, let mismatch):
                self.reading = Reading(code: code, name: name, count: count, mismatch: mismatch)
                // Only from the step that asked: somebody may have gone back in the meantime.
                if self.path.last == .receive { self.path.append(.confirm) }
            case .refused(let why):
                self.problem = why
            }
        }
    }

    /// Adds the songs that the code holds to the folder.
    func merge() async {
        guard let reading else { return }
        await work {
            switch try await $0.mergeCode(folder: self.folder, code: reading.code) {
            case .merged(let outcome, let leftOut):
                self.merged = Merged(outcome: outcome, leftOut: leftOut)
                self.path = [.done]
                self.store.songsChanged()
            case .refused(let why):
                self.problem = why
            }
        }
    }

    private func work(_ step: (Session) async throws -> Void) async {
        guard !isWorking, let session = store.session else { return }
        isWorking = true
        defer { isWorking = false }
        problem = nil
        do { try await step(session) } catch { problem = store.sentence(of: error).text }
    }
}

extension QRCode {
    init(_ picture: CodePicture) {
        self.init(side: Int(picture.side), squares: picture.modules.map { $0 == 1 })
    }
}
