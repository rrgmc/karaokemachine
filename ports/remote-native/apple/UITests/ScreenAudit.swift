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
        app.open("artists", "Artists")
        try look("artists")
        app.descendants(matching: .any).matching(NSPredicate(format: "identifier BEGINSWITH 'artist-'"))
            .firstMatch.tap()
        try look("one artist")

        app.open("setup", "Setup")
        try look("setup")
        for part in 2...3 {
            app.swipeUp()
            try look("setup, part \(part)")
        }
        app.enterHostCode()

        app.open("queue", "Queue")
        if app.buttons["transport"].firstMatch.exists { app.buttons["transport"].firstMatch.tap() }
        try look("queue")
        app.open("host", "Host")
        try look("host, the queue")
        app.buttons["Singers"].firstMatch.tap()
        try look("host, the singers")
        app.swipeUp()
        try look("host, the singers, part 2")

        if app.buttons["Show the player"].exists { app.buttons["Show the player"].tap() } else { app.open("now", "Now") }
        try look("now")

        for stage in ["looking", "several", "denied", "copying", "lost"] {
            app.launchArguments = ["-AppleLanguages", "(en)", "-stage", stage]
            app.launch()
            // The first start searches after three seconds, and the strip waits for five.
            try await Task.sleep(for: .seconds(6))
            try app.audit("stage \(stage)")
        }
    }

    private func look(_ screen: String) throws {
        // The banner of the step before would hide what is under it.
        _ = app.descendants(matching: .any)["notice"].firstMatch.waitForNonExistence(timeout: 6)
        sleep(1)
        try app.audit(screen)
    }
}
