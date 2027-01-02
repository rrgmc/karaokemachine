import XCTest

/// Saves the pictures that the manual and the site show. `app-test.sh --published <folder>` runs it, with the
/// evening of `dev_server --evening` in the machine: a song plays, six singers wait, and every title is invented.
@MainActor
final class PublishedPictures: XCTestCase {
    private var folder = URL.temporaryDirectory
    private let app = XCUIApplication()

    // Of the catalog in `crates/machine/km-api/src/testing/evening.rs`. The first two are on the first page.
    private let favorites = [
        "All My Maps Are Wrong", "Back Porch Astronomers", "Garden Party for Ghosts", "Kite Season",
        "Raincoat Romance", "Quarter to Forever", "Spare Key Lullaby", "Velvet Rope Runaway",
    ]

    override func tearDown() async throws {
        XCUIDevice.shared.orientation = .portrait
    }

    func testTheEvening() async throws {
        guard let path = ProcessInfo.processInfo.environment["PICTURES"], !path.isEmpty else {
            throw XCTSkip("no folder for the pictures")
        }
        folder = URL(filePath: path, directoryHint: .isDirectory)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let machine = try Machine.fromEnvironment().address
        continueAfterFailure = false
        XCUIDevice.shared.appearance = .light
        let arguments = [
            "-folder", "published-\(UUID().uuidString)", "-AppleLanguages", "(en)", "-AppleLocale", "en_US",
            "-machine", machine,
        ]
        app.launchArguments = arguments
        app.launch()
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 60), "the songs are copied")
        favorites.forEach(file)

        // The app opens where it was, so the empty search is kept before the new start.
        try await Task.sleep(for: .seconds(2))
        app.terminate()
        app.launchArguments = arguments + ["-tab", "songs"]
        app.launch()
        let isTablet = app.frame.width > 700
        if isTablet { XCUIDevice.shared.orientation = .landscapeLeft }
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 60))
        if isTablet {
            // The sidebar starts with the keyboard's focus ring. A search takes the focus away from it.
            let search = app.searchFields.firstMatch
            search.tap()
            search.typeText("Kite Season\n")
            search.buttons.firstMatch.tap()
            XCTAssertTrue(
                app.staticTexts.matching(NSPredicate(format: "label CONTAINS 'A Lantern for Tuesday'"))
                    .firstMatch.waitForExistence(timeout: 10), "every song is back")
        }
        try save("songs")
        app.open("queue", "Queue")
        try save("queue")
        app.open("now", "Now")
        try save("now")
        // On an iPhone, the lists are on the Songs tab.
        if !app.descendants(matching: .any)["sidebar-favorites"].firstMatch.exists {
            app.buttons["Songs"].firstMatch.tap()
        }
        app.open("favorites", "Favorites")
        app.buttons["folder-Friday night"].tap()
        XCTAssertTrue(app.buttons["share"].waitForExistence(timeout: 10))
        try save("favorites")
        app.buttons["share"].tap()
        app.buttons["share-send"].tap()
        XCTAssertTrue(app.buttons["fallback"].waitForExistence(timeout: 10), "the folder has a code")
        try save("share")
    }

    /// Finds a song and puts it in the folder. The first one makes the folder.
    private func file(_ title: String) {
        let search = app.searchFields.firstMatch
        search.tap()
        search.typeText("\(title)\n")
        XCTAssertTrue(
            app.collectionViews.descendants(matching: .any).matching(NSPredicate(format: "label CONTAINS %@", title))
                .firstMatch.waitForExistence(timeout: 10), "\(title) is found")
        // The rows of the question before are gone when one star is left.
        let stars = app.buttons.matching(NSPredicate(format: "label == 'Add to favorites'"))
        let isAlone = expectation(for: NSPredicate(format: "count == 1"), evaluatedWith: stars)
        wait(for: [isAlone], timeout: 10)
        stars.firstMatch.tap()
        let box = app.textFields["new-folder"]
        XCTAssertTrue(box.waitForExistence(timeout: 10), "the star asks for a folder")
        let there = app.buttons["folder-Friday night"]
        if there.exists {
            there.tap()
        } else {
            box.tap()
            box.typeText("Friday night\n")
        }
        XCTAssertTrue(app.buttons["In a favorites folder"].firstMatch.waitForExistence(timeout: 10))
        search.buttons.firstMatch.tap()
    }

    private func save(_ screen: String) throws {
        // Bars and menus settle.
        Thread.sleep(forTimeInterval: 2)
        try XCUIScreen.main.screenshot().pngRepresentation.write(to: folder.appending(path: "\(screen).png"))
    }
}
