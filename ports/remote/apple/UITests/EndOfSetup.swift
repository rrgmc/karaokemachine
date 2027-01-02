import XCTest

/// The end of Setup: the notice about a newer release, and the licenses. There is no machine here, and no
/// network is asked for anything.
@MainActor
final class EndOfSetup: XCTestCase {
    private let app = XCUIApplication()

    override func setUp() async throws {
        continueAfterFailure = false
        app.launchArguments = ["-AppleLanguages", "(en)", "-stage", "newer"]
        app.launch()
        app.showTheEnd()
    }

    func testANewerReleaseIsShownSkippedAndSwitchedOff() {
        let newer = app.staticTexts["updates-newer"]
        XCTAssertEqual(newer.label, "Version 9.0.0 is out.")
        XCTAssertTrue(app.descendants(matching: .any)["updates-page"].exists)
        app.buttons["updates-skip"].tap()
        XCTAssertTrue(newer.waitForNonExistence(timeout: 5))

        let daily = app.switches["updates-daily"].firstMatch
        XCTAssertEqual(daily.value as? String, "1")
        daily.switches.firstMatch.tap()
        let isOff = expectation(for: NSPredicate(format: "value == '0'"), evaluatedWith: daily)
        wait(for: [isOff], timeout: 5)
        // Somebody who asks still gets an answer.
        app.buttons["updates-check"].tap()
        XCTAssertTrue(newer.waitForExistence(timeout: 5))
    }

    func testALicenseOpensAndLeadsBack() {
        app.buttons["licenses"].tap()
        let own = app.buttons["license-0"]
        XCTAssertTrue(own.waitForExistence(timeout: 10))
        XCTAssertEqual(own.label, "KaraokeMachine (MIT)")
        own.tap()
        XCTAssertTrue(app.saying("Permission is hereby granted").waitForExistence(timeout: 5))
        for _ in 0..<2 { app.navigationBars.buttons["BackButton"].firstMatch.tap() }
        XCTAssertTrue(app.buttons["licenses"].waitForExistence(timeout: 5))
    }
}
