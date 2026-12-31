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
        XCUIDevice.shared.appearance = .light

        for look in ["light", "dark", "largest"] {
            self.look = look
            var arguments = ["-AppleLanguages", look == "dark" ? "(pt-BR)" : "(en)"]
            // An iPad's simulator does not follow `XCUIDevice.appearance`.
            if look == "dark" { arguments += ["-dark", "YES"] }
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

        try favorites(app, arguments)
        app.segmentedControls.buttons.element(boundBy: 1).tap()
        sleep(1)
        try save("artists")
        app.descendants(matching: .any).matching(NSPredicate(format: "identifier BEGINSWITH 'artist-'"))
            .firstMatch.tap()
        try save("artist")

        // By its word, because the bar at the top of an iPad is not a tab bar to a test.
        func tab(_ english: String, _ portuguese: String) {
            app.buttons[look == "dark" ? portuguese : english].firstMatch.tap()
        }
        tab("Now", "Tocando")
        try save("now")
        tab("Queue", "Fila")
        try save("queue")
        let transport = app.collectionViews.buttons["transport"].firstMatch
        if transport.exists {
            transport.tap()
            try save("queue-transport")
        }
        app.swipeUp()
        try save("queue-scrolled")
        tab("Setup", "Configuração")
        try save("setup")
        app.swipeUp()
        try save("setup-packages")
        try backup(app)
    }

    func save(_ screen: String) throws {
        // Bars and menus settle, and the keyboard arrives.
        Thread.sleep(forTimeInterval: 1.2)
        try XCUIScreen.main.screenshot().pngRepresentation.write(
            to: folder.appending(path: "\(screen)-\(look).png"))
    }
}
