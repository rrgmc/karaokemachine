import XCTest

/// The iPad's sidebar. A window that is made narrow has the tabs in its place, and keeps the list.
@MainActor
final class NarrowWindow: XCTestCase {
    private let app = XCUIApplication()

    func testANarrowWindowHasTheTabs() async throws {
        let machine = try Machine.fromEnvironment()
        continueAfterFailure = false
        try XCTSkipIf(UIDevice.current.userInterfaceIdiom != .pad, "a phone has no windows")
        app.launchArguments = [
            "-folder", "narrow-\(UUID().uuidString)", "-AppleLanguages", "(en)", "-machine", machine.address,
        ]
        app.launch()
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 60), "the songs are copied")
        app.open("artists", "Artists")
        let artist = app.descendants(matching: .any).matching(
            NSPredicate(format: "identifier BEGINSWITH 'artist-'")
        ).firstMatch
        XCTAssertTrue(artist.waitForExistence(timeout: 10))

        // The handle in the window's corner.
        let window = app.windows.firstMatch.frame
        drag(from: CGPoint(x: window.maxX - 8, y: window.maxY - 8), to: CGPoint(x: 400, y: window.maxY - 8))
        XCTAssertTrue(app.tabBars.buttons["Queue"].waitForExistence(timeout: 10), "the tabs are there")
        XCTAssertFalse(app.descendants(matching: .any)["sidebar-queue"].exists)
        XCTAssertTrue(artist.exists, "the list is the one that was open")

        let narrow = app.windows.firstMatch.frame
        drag(from: CGPoint(x: narrow.maxX - 8, y: narrow.maxY - 8), to: CGPoint(x: window.maxX, y: window.maxY))
        XCTAssertTrue(app.descendants(matching: .any)["sidebar-queue"].waitForExistence(timeout: 10))
    }

    func testTheSidebarLeadsBackAndStepsAside() async throws {
        let machine = try Machine.fromEnvironment()
        continueAfterFailure = false
        try XCTSkipIf(UIDevice.current.userInterfaceIdiom != .pad, "a phone has no sidebar")
        app.launchArguments = [
            "-folder", "sidebar-\(UUID().uuidString)", "-AppleLanguages", "(en)", "-machine", machine.address,
        ]
        app.launch()
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 60), "the songs are copied")
        app.open("artists", "Artists")
        let artist = app.descendants(matching: .any).matching(
            NSPredicate(format: "identifier BEGINSWITH 'artist-'")
        ).firstMatch
        XCTAssertTrue(artist.waitForExistence(timeout: 10))
        artist.tap()
        let back = app.navigationBars.buttons["BackButton"].firstMatch
        XCTAssertTrue(back.waitForExistence(timeout: 10), "the artist is open")
        // The entry that is chosen already.
        app.open("artists", "Artists")
        XCTAssertTrue(back.waitForNonExistence(timeout: 10), "the entry leads back to its list")

        // What plays has an entry, and the button in the bar for every other screen.
        let player = app.buttons["Show the player"].firstMatch
        XCTAssertTrue(player.exists)
        app.open("now", "Now")
        XCTAssertTrue(app.navigationBars["Now"].waitForExistence(timeout: 10), "the entry opens the screen")
        XCTAssertTrue(player.waitForNonExistence(timeout: 10), "the card would stand over itself")

        let entry = app.descendants(matching: .any)["sidebar-queue"].firstMatch
        // The system's own button, whose name changes with what it does.
        let toggle = app.navigationBars.buttons.matching(NSPredicate(format: "label CONTAINS 'idebar'")).firstMatch
        XCTAssertTrue(toggle.exists, "the sidebar has its button")
        toggle.tap()
        XCTAssertTrue(entry.waitForNonExistence(timeout: 10), "the sidebar steps aside")
        toggle.tap()
        XCTAssertTrue(entry.waitForExistence(timeout: 10), "and comes back")
    }

    private func drag(from: CGPoint, to: CGPoint) {
        let origin = XCUIApplication(bundleIdentifier: "com.apple.springboard")
            .coordinate(withNormalizedOffset: .zero)
        origin.withOffset(CGVector(dx: from.x, dy: from.y))
            .press(forDuration: 0.3, thenDragTo: origin.withOffset(CGVector(dx: to.x, dy: to.y)))
    }
}
