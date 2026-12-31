import XCTest

/// The host's evening in the real app: a code opens the Host tab, a guest on another phone asks for songs,
/// and the host lets one into the queue, declines one, and adds one for somebody with no phone.
@MainActor
final class HostAnEvening: XCTestCase {
    private let app = XCUIApplication()

    func testARequestFromAnotherPhoneIsAccepted() async throws {
        let machine = try Machine.fromEnvironment()
        continueAfterFailure = false
        try await machine.takeHostCode()
        try await machine.call("DELETE", "/queue")

        app.launchArguments = [
            "-folder", "host-\(UUID().uuidString)", "-AppleLanguages", "(en)", "-machine", machine.address,
        ]
        app.launch()
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 60), "the songs are copied")
        XCTAssertFalse(app.buttons["Host"].exists, "a room never reaches the host's level")

        app.open("setup", "Setup")
        app.enterHostCode()
        app.open("host", "Host")
        XCTAssertTrue(app.saying("Nothing is waiting.").waitForExistence(timeout: 10))

        // The first of a guest's songs has its turn at once, and the others wait for theirs.
        let nina = try await machine.guest("Nina \(Int.random(in: 100...999))")
        for number in ["1021", "1022", "1023"] { try await machine.ask(nina, for: number) }
        XCTAssertTrue(request("Song 1022").waitForExistence(timeout: 10), "the request arrives by itself")
        XCTAssertTrue(request("Song 1023").exists)

        app.buttons.matching(identifier: "host-accept").firstMatch.tap()
        XCTAssertTrue(queued("Song 1022").waitForExistence(timeout: 10), "it is in the queue")
        XCTAssertTrue(request("Song 1022").waitForNonExistence(timeout: 5), "and waits no more")
        let queue = try await machine.call("GET", "/queue")
        XCTAssertTrue("\(queue)".contains("Song 1022"), "on the machine as well")

        app.buttons.matching(identifier: "host-decline").firstMatch.tap()
        XCTAssertTrue(app.saying("Nothing is waiting.").waitForExistence(timeout: 10), "the other is declined")

        // A slip of paper for somebody with no phone.
        app.buttons["Singers"].firstMatch.tap()
        let name = app.textFields["host-name"]
        XCTAssertTrue(name.waitForExistence(timeout: 5))
        name.tap()
        name.typeText("Otto\n")
        app.textFields["host-song"].typeText("Song 1031")
        let add = app.buttons["Add for this singer"].firstMatch
        XCTAssertTrue(add.waitForExistence(timeout: 10), "the song is found")
        add.tap()
        XCTAssertTrue(app.saying("Queued Song 1031 for Otto.").waitForExistence(timeout: 10))
        XCTAssertEqual(name.value as? String, "Otto", "the name stays for the next slip")

        // A new evening takes two presses.
        app.swipeDown()
        let end = app.buttons["new-evening"].firstMatch
        for _ in 0..<6 where !end.isHittable { app.swipeUp() }
        end.tap()
        app.buttons["Clear everything"].firstMatch.tap()
        XCTAssertTrue(app.saying("Nobody has asked for a song.").waitForExistence(timeout: 10))
        try await machine.endTheEvening()
    }

    /// The host closes the requests, moves one singer to another phone, merges two and removes the last.
    func testTheHostKeepsTheSingersInOrder() async throws {
        let machine = try Machine.fromEnvironment()
        continueAfterFailure = false
        try await machine.takeHostCode()
        let names = ["Lia", "Theo"].map { "\($0) \(Int.random(in: 100...999))" }
        for name in names {
            let guest = try await machine.guest(name)
            for number in ["1031", "1032"] { try await machine.ask(guest, for: number) }
        }
        app.launchArguments = [
            "-folder", "singers-\(UUID().uuidString)", "-AppleLanguages", "(en)", "-machine", machine.address,
        ]
        app.launch()
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 60), "the songs are copied")
        app.open("setup", "Setup")
        app.enterHostCode()
        app.open("host", "Host")
        app.buttons["Singers"].firstMatch.tap()

        app.buttons["host-accepting"].tap()
        XCTAssertTrue(app.saying("Requests are closed.").waitForExistence(timeout: 10))
        let refused = try? await machine.guest("Late")
        if let refused {
            let asked: Void? = try? await machine.ask(refused, for: "1033")
            XCTAssertNil(asked, "a phone cannot ask")
        }
        app.buttons["host-accepting"].tap()
        XCTAssertTrue(app.saying("Phones can ask for songs.").waitForExistence(timeout: 10))

        choose("Move to another phone", for: names[0])
        XCTAssertTrue(app.saying("Enter “\(names[0])” on the other phone.").waitForExistence(timeout: 10))

        choose("Merge into", for: names[0])
        app.buttons[names[1]].firstMatch.tap()
        XCTAssertTrue(singer(names[0]).waitForNonExistence(timeout: 10), "one singer is left of the two")
        XCTAssertTrue(app.saying("\(names[1]), 0 sung, 2 in the queue, 2 waiting").waitForExistence(timeout: 10))

        choose("Remove", for: names[1])
        XCTAssertTrue(app.saying("Remove \(names[1]) and their songs?").waitForExistence(timeout: 10))
        app.buttons.matching(NSPredicate(format: "label == 'Remove'")).allElementsBoundByIndex
            .last { $0.isHittable }?.tap()
        XCTAssertTrue(singer(names[1]).waitForNonExistence(timeout: 10), "and then none")
        try await machine.endTheEvening()
    }

    private func singer(_ name: String) -> XCUIElement {
        app.collectionViews.buttons.matching(NSPredicate(format: "label BEGINSWITH %@", name)).firstMatch
    }

    /// Opens a singer's ⋯ menu, and presses one of its entries.
    private func choose(_ action: String, for name: String) {
        let row = app.collectionViews.cells.containing(NSPredicate(format: "label BEGINSWITH %@", name)).firstMatch
        for _ in 0..<6 where !(row.exists && row.isHittable) { app.swipeUp(velocity: .slow) }
        row.buttons["Show more controls"].firstMatch.tap()
        app.buttons[action].firstMatch.tap()
    }

    /// With large text the box and its button share a line only while the box is narrow.
    func testACodeIsTypedInLargeText() async throws {
        let machine = try Machine.fromEnvironment()
        try await machine.takeHostCode()
        app.launchArguments = [
            "-UIPreferredContentSizeCategoryName", "UICTContentSizeCategoryAccessibilityXXXL",
            "-folder", "large-\(UUID().uuidString)", "-AppleLanguages", "(en)", "-machine", machine.address,
        ]
        app.launch()
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 60), "the songs are copied")
        app.open("setup", "Setup")
        app.enterHostCode()
        try await machine.endTheEvening()
    }

    /// A notice stands over the top of the screen for a few seconds. What is under it answers a finger.
    func testANoticeTakesNoTouch() async throws {
        let machine = try Machine.fromEnvironment()
        continueAfterFailure = false
        // With large text the notice is as high as the title and the search field together.
        app.launchArguments = [
            "-UIPreferredContentSizeCategoryName", "UICTContentSizeCategoryAccessibilityL",
            "-folder", "notice-\(UUID().uuidString)", "-AppleLanguages", "(en)", "-machine", machine.address,
        ]
        app.launch()
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 60), "the songs are copied")
        app.buttons["Add to queue"].firstMatch.tap()
        let notice = app.descendants(matching: .any)["notice"].firstMatch
        XCTAssertTrue(notice.waitForExistence(timeout: 5))
        // It has slid in.
        try await Task.sleep(for: .milliseconds(600))
        let search = app.searchFields.firstMatch
        XCTAssertTrue(notice.frame.intersects(search.frame), "it covers the search field")
        let middle = notice.frame.intersection(search.frame)
        app.coordinate(withNormalizedOffset: .zero)
            .withOffset(CGVector(dx: middle.midX, dy: middle.midY)).tap()
        XCTAssertTrue(notice.exists, "it is still there")
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5), "and the field took the touch")
        // The next test has the same machine, and starts with an empty queue.
        try await machine.call("DELETE", "/queue")
    }

    private func request(_ song: String) -> XCUIElement {
        // Words that start with the title: a song in the queue starts with its place.
        app.descendants(matching: .any).matching(NSPredicate(format: "label BEGINSWITH %@", song)).firstMatch
    }

    private func queued(_ song: String) -> XCUIElement {
        app.descendants(matching: .any).matching(
            NSPredicate(format: "label MATCHES %@", "[0-9]+, \(song),.*")
        ).firstMatch
    }
}
