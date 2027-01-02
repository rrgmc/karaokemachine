import XCTest

/// Apple's accessibility audit over the app's own screens, with an evening on the machine.
@MainActor
final class ScreenAudit: XCTestCase {
    private let app = XCUIApplication()

    func testEveryScreen() async throws {
        let machine = try Machine.fromEnvironment()
        continueAfterFailure = true
        try await machine.startAnEvening()
        app.launchArguments = [
            "-folder", "audit-\(UUID().uuidString)", "-AppleLanguages", "(en)", "-machine", machine.address,
        ]
        app.launch()
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 60), "the songs are copied")
        try look("songs")
        app.extraSwitch.tap()
        try look("songs, with the extra buttons")
        app.open("artists", "Artists")
        try look("artists")
        app.descendants(matching: .any).matching(NSPredicate(format: "identifier BEGINSWITH 'artist-'"))
            .firstMatch.tap()
        try look("one artist")

        try favorites()

        app.open("setup", "Setup")
        try look("setup")
        for part in 2...3 {
            app.swipeUp()
            try look("setup, part \(part)")
        }
        app.enterHostCode()

        app.open("queue", "Queue")
        try look("queue")
        app.editQueue.tap()
        // On a wide screen the four fold away by themselves.
        app.buttons["transport"].firstMatch.tap()
        try look("queue, with its buttons")
        app.open("host", "Host")
        try look("host, the queue")
        app.buttons["Singers"].firstMatch.tap()
        try look("host, the singers")
        app.swipeUp()
        try look("host, the singers, part 2")

        if app.buttons["Show the player"].exists {
            app.buttons["Show the player"].tap()
            try look("the player over a screen")
            app.buttons["Close"].firstMatch.tap()
        }
        app.open("now", "Now")
        try look("now")

        // The dark set has colors of its own, and the sidebar's chosen entry has the system's ground.
        app.launchArguments += ["-dark", "YES"]
        app.launch()
        for (entry, word) in [
            ("songs", "Songs"), ("favorites", "Favorites"), ("now", "Now"), ("queue", "Queue"), ("host", "Host"),
            ("setup", "Setup"),
        ] {
            app.open(entry, word)
            try look("\(entry), dark")
        }

        app.launchArguments = ["-AppleLanguages", "(en)", "-stage", "newer"]
        app.launch()
        app.showTheEnd()
        try look("newer releases")
        app.buttons["licenses"].tap()
        try look("the licenses")
        app.buttons["license-0"].tap()
        try look("one license")

        for stage in ["looking", "several", "denied", "copying", "lost"] {
            app.launchArguments = ["-AppleLanguages", "(en)", "-stage", stage]
            app.launch()
            // The first start searches after three seconds, and a machine is called away after five.
            try await Task.sleep(for: .seconds(6))
            try app.audit("stage \(stage)")
        }
        try await machine.endTheEvening()
    }

    /// The star's sheet, the folders, one of them, and the steps that share it.
    private func favorites() throws {
        app.open("songs", "Songs")
        app.buttons["Add to favorites"].firstMatch.tap()
        let box = app.textFields["new-folder"]
        XCTAssertTrue(box.waitForExistence(timeout: 10))
        try look("the star's sheet")
        box.tap()
        box.typeText("Duets\n")
        XCTAssertTrue(box.waitForNonExistence(timeout: 10))
        app.open("favorites", "Favorites")
        try look("favorites")
        app.buttons["folder-Duets"].tap()
        try look("a folder")
        app.buttons["share"].tap()
        try look("sharing")
        app.buttons["share-send"].tap()
        try look("sharing, the code")
        app.buttons["share-close"].firstMatch.tap()
    }

    private func look(_ screen: String) throws {
        // The banner of the step before would hide what is under it.
        _ = app.descendants(matching: .any)["notice"].firstMatch.waitForNonExistence(timeout: 6)
        sleep(1)
        try app.audit(screen)
    }
}
