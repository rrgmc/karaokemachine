import XCTest

/// An iPad's window that is made narrow has the tabs in place of the sidebar, and keeps the list.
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

    private func drag(from: CGPoint, to: CGPoint) {
        let origin = XCUIApplication(bundleIdentifier: "com.apple.springboard")
            .coordinate(withNormalizedOffset: .zero)
        origin.withOffset(CGVector(dx: from.x, dy: from.y))
            .press(forDuration: 0.3, thenDragTo: origin.withOffset(CGVector(dx: to.x, dy: to.y)))
    }
}
