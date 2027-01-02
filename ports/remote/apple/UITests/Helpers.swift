import XCTest

extension XCUIApplication {
    /// Opens a screen by its tab, or by its entry in the sidebar of an iPad. `word` is what stands on it.
    /// On a phone, one of the three lists opens from the Songs tab.
    @MainActor func open(_ entry: String, _ word: String) {
        let inSidebar = descendants(matching: .any)["sidebar-\(entry)"].firstMatch
        if inSidebar.exists {
            inSidebar.tap()
        } else if ["songs", "artists", "favorites"].contains(entry) {
            // An artist or a folder stands over the lists.
            let back = navigationBars.buttons["BackButton"].firstMatch
            if back.exists { back.tap() }
            segmentedControls.buttons[word].tap()
        } else {
            buttons[word].firstMatch.tap()
        }
    }

    /// Everything that holds these words.
    @MainActor func saying(_ text: String) -> XCUIElement {
        descendants(matching: .any).matching(NSPredicate(format: "label CONTAINS %@", text)).firstMatch
    }

    /// Enters the code that opens the Host tab. Setup is on the screen.
    @MainActor func enterHostCode() {
        let unfold = buttons["code-open"]
        for _ in 0..<8 where !unfold.isHittable { swipeUp(velocity: .slow) }
        unfold.tap()
        let code = secureTextFields["access-code"]
        XCTAssertTrue(code.waitForExistence(timeout: 5))
        code.tap()
        code.typeText("\(Machine.hostCode)\n")
        XCTAssertTrue(buttons["code-forget"].waitForExistence(timeout: 10), "the code is taken")
    }

    /// Scrolls Setup to its last button.
    @MainActor func showTheEnd() {
        let last = descendants(matching: .any)["privacy"].firstMatch
        XCTAssertTrue(last.waitForExistence(timeout: 20))
        for _ in 0..<14 where !last.isHittable { swipeUp(velocity: .slow) }
    }

    /// The ⋯ over a list of songs, and the one of the queue. The system calls a button that stays pressed a switch.
    @MainActor var extraSwitch: XCUIElement { descendants(matching: .any)["extra-switch"].firstMatch }
    @MainActor var editQueue: XCUIElement { descendants(matching: .any)["edit-queue"].firstMatch }

    /// Closes the search, whose keyboard covers a phone's tabs.
    @MainActor func leaveSearch() {
        if buttons["Close"].exists { buttons["Close"].tap() }
    }
}

/// The karaoke machine of a test, asked over its API as another phone does.
struct Machine {
    let address: String

    /// The address that `app-test.sh` gives.
    static func fromEnvironment() throws -> Machine {
        guard let address = ProcessInfo.processInfo.environment["MACHINE"] else {
            throw XCTSkip("no MACHINE -- run task test:ios:remote-native")
        }
        return Machine(address: address)
    }

    static let hostCode = "for-one-night"

    /// Gives the machine the code above, and a venue's queue: one song for each singer, and the rest wait.
    /// A real machine in a trial has both already, and another owner's password.
    func takeHostCode() async throws {
        let access = try await call("GET", "/access")
        let rules = try await call("GET", "/singers/rules")
        if access["host_code"] as? Bool == true, rules["queue_order"] as? String == "turns" { return }
        let owner = try await logIn("/admin/login", "test-owner")
        try await call("PUT", "/admin/access/host-code", ["code": Self.hostCode], token: owner)
        try await queueSongs(by: "turns", owner)
    }

    /// Empties the queue and the requests, and queues each song at once again, because the next test has
    /// the same machine.
    func endTheEvening() async throws {
        try await call("POST", "/evening/reset", token: logIn("/login", Self.hostCode))
        try await queueSongs(by: "arrival", logIn("/admin/login", "test-owner"))
    }

    /// Ends the evening that a stopped test left behind. In it a second song waits, and is not queued.
    func endAnEveningLeftBehind() async throws {
        let rules = try await call("GET", "/singers/rules")
        if rules["queue_order"] as? String == "turns" { try await endTheEvening() }
    }

    private func queueSongs(by order: String, _ owner: String) async throws {
        var rules = try await call("GET", "/singers/rules")
        rules["queue_order"] = order
        try await call("PUT", "/admin/singers/rules", rules, token: owner)
    }

    private func logIn(_ path: String, _ password: String) async throws -> String {
        let answer = try await call("POST", path, ["password": password])
        return try XCTUnwrap(answer["token"] as? String)
    }

    /// An evening with a queue, two guests, and requests that wait for a turn.
    func startAnEvening() async throws {
        try await takeHostCode()
        let answer = try await call("GET", "/songs?limit=20")
        let songs = try XCTUnwrap(answer["songs"] as? [[String: Any]]).compactMap { $0["number"] as? String }
        for (name, first) in [("Ana", 0), ("Beto", 3)] {
            // The guest is there already when another look is pictured.
            guard let guest = try? await guest(name) else { continue }
            for song in songs[first..<first + 3] { try await ask(guest, for: song) }
        }
    }

    @discardableResult
    func call(
        _ method: String, _ path: String, _ body: [String: Any]? = nil, token: String? = nil
    ) async throws -> [String: Any] {
        let base = address.hasPrefix("http") ? address : "http://\(address)"
        var request = URLRequest(url: try XCTUnwrap(URL(string: "\(base)/api/v1\(path)")), timeoutInterval: 10)
        request.httpMethod = method
        if let token { request.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization") }
        if let body {
            request.httpBody = try JSONSerialization.data(withJSONObject: body)
            request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        }
        let (data, response) = try await URLSession.shared.data(for: request)
        let status = (response as? HTTPURLResponse)?.statusCode ?? 0
        guard (200..<300).contains(status) else {
            throw Refused(description: "\(method) \(path): \(status) \(String(decoding: data, as: UTF8.self))")
        }
        return (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] ?? [:]
    }

    struct Refused: Error, CustomStringConvertible { let description: String }

    /// A guest on another phone.
    struct Guest {
        let id: Int
        let token: String
    }

    func guest(_ name: String) async throws -> Guest {
        let answer = try await call("POST", "/singers", ["device": UUID().uuidString, "name": name])
        let singer = try XCTUnwrap(answer["singer"] as? [String: Any])
        return Guest(id: try XCTUnwrap(singer["id"] as? Int), token: try XCTUnwrap(answer["token"] as? String))
    }

    func ask(_ guest: Guest, for number: String) async throws {
        try await call("POST", "/requests", ["singer": guest.id, "token": guest.token, "number": number])
    }
}
