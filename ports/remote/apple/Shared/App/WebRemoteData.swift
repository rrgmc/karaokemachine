import KmRemoteNative
import WebKit

/// What the web-based remote, which this app replaces, left outside the data folder: the cookies of its web
/// view, and the address that somebody typed. The Rust core says what becomes of them. **Nothing of it is
/// changed or deleted here.**
@MainActor struct WebRemoteData {
    /// The page of the web-based remote, whose server was in the app itself. A cookie has no port.
    static let host = "127.0.0.1"
    static let machineKey = "machine_address"

    /// A web view that never answers does not keep the app closed. The name and the code are then typed again.
    private static let patience = Duration.seconds(5)

    /// A closure, because the store starts a process of WebKit's when somebody asks for it.
    var cookies = { WKWebsiteDataStore.default().httpCookieStore }
    var settings = UserDefaults.standard

    /// That data, when `folder` still waits for it. A new app and every later start ask WebKit for nothing.
    func waiting(in folder: URL) async -> WebRemote? {
        guard webRemoteWaits(dataFolder: folder.path(percentEncoded: false)) else { return nil }
        let found = await allCookies().filter { $0.domain == Self.host }.map {
            WebCookie(name: $0.name, value: $0.value, ends: $0.expiresDate.map { Int64($0.timeIntervalSince1970) })
        }
        return WebRemote(cookies: found, machine: settings.string(forKey: Self.machineKey))
    }

    private func allCookies() async -> [HTTPCookie] {
        let store = cookies()
        return await withCheckedContinuation { waiting in
            let answer = FirstAnswer(waiting)
            store.getAllCookies { answer.give($0) }
            Task {
                try? await Task.sleep(for: Self.patience)
                answer.give([])
            }
        }
    }
}

/// Resumes once, with whatever comes first.
@MainActor private final class FirstAnswer<Answer: Sendable> {
    private var waiting: CheckedContinuation<Answer, Never>?

    init(_ waiting: CheckedContinuation<Answer, Never>) { self.waiting = waiting }

    func give(_ answer: Answer) {
        waiting?.resume(returning: answer)
        waiting = nil
    }
}
