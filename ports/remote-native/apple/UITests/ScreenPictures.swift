import XCTest

/// Saves a picture of each screen, in light, in dark and with the largest text.
///
/// `app-test.sh --pictures <folder>` runs it. **A new screen gets a step here.**
@MainActor
final class ScreenPictures: XCTestCase {
    private var folder = URL.temporaryDirectory
    private var look = ""

    func testTakePictures() throws {
        let environment = ProcessInfo.processInfo.environment
        guard let machine = environment["MACHINE"], let path = environment["PICTURES"], !path.isEmpty else {
            throw XCTSkip("no folder for the pictures")
        }
        folder = URL(filePath: path, directoryHint: .isDirectory)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { XCUIDevice.shared.appearance = .light }

        for look in ["light", "dark", "largest"] {
            self.look = look
            XCUIDevice.shared.appearance = look == "dark" ? .dark : .light
            var arguments = ["-AppleLanguages", look == "dark" ? "(pt-BR)" : "(en)"]
            if look == "largest" {
                arguments += ["-UIPreferredContentSizeCategoryName", "UICTContentSizeCategoryAccessibilityXXXL"]
            }
            try walk(arguments + ["-machine", machine, "-folder", "pictures-\(UUID().uuidString)"])
            for stage in ["looking", "none", "several", "denied", "copying", "failed"] {
                let app = XCUIApplication()
                app.launchArguments = arguments + ["-stage", stage]
                app.launch()
                // The first start searches after three seconds, and its answer is what counts.
                if stage == "none" || stage == "several" { sleep(5) }
                try save("first-start-\(stage)")
            }
            let app = XCUIApplication()
            app.launchArguments = arguments + ["-stage", "lost"]
            app.launch()
            // The strip waits for five seconds.
            sleep(6)
            try save("lost")
        }
    }

    private func walk(_ arguments: [String]) throws {
        let app = XCUIApplication()
        app.launchArguments = arguments
        app.launch()
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 60))
        try save("songs")
        app.swipeUp()
        try save("songs-scrolled")
        app.swipeDown(velocity: .fast)

        let search = app.searchFields.firstMatch
        search.tap()
        search.typeText("lantern")
        try save("songs-search")
        search.typeText("zzz")
        try save("songs-nothing")
        search.buttons.firstMatch.tap()

        app.segmentedControls.buttons.element(boundBy: 1).tap()
        sleep(1)
        try save("artists")
        app.scrollViews.buttons.matching(NSPredicate(format: "identifier BEGINSWITH 'artist-'")).firstMatch.tap()
        try save("artist")

        // The bar at the bottom of an iPhone, and at the top of an iPad.
        let tabs = app.tabBars.firstMatch
        tabs.buttons.element(boundBy: 1).tap()
        try save("now")
        tabs.buttons.element(boundBy: 2).tap()
        try save("queue")
        let transport = app.collectionViews.buttons["transport"].firstMatch
        if transport.exists {
            transport.tap()
            try save("queue-transport")
        }
        app.swipeUp()
        try save("queue-scrolled")
        tabs.buttons.element(boundBy: tabs.buttons.count - 1).tap()
        try save("setup")
        app.swipeUp()
        try save("setup-packages")
    }

    private func save(_ screen: String) throws {
        // Bars and menus settle, and the keyboard arrives.
        Thread.sleep(forTimeInterval: 1.2)
        try XCUIScreen.main.screenshot().pngRepresentation.write(
            to: folder.appending(path: "\(screen)-\(look).png"))
    }
}
