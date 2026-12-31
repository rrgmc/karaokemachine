import XCTest

/// Stars a song, files it in a new folder, finds it in Favorites, queues it there and takes it out again, in
/// the real app against a machine on this computer.
@MainActor
final class KeepASong: XCTestCase {
    private let app = XCUIApplication()

    func testASongIsKeptInAFolderAndFoundThere() throws {
        guard let machine = ProcessInfo.processInfo.environment["MACHINE"] else {
            throw XCTSkip("no MACHINE -- run task test:ios:remote-native")
        }
        continueAfterFailure = false
        app.launchArguments = [
            "-folder", "keep-a-song-\(UUID().uuidString)", "-AppleLanguages", "(en)", "-machine", machine,
        ]
        app.launch()
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 60), "the songs are copied")

        let search = app.searchFields.firstMatch
        search.tap()
        search.typeText("Song 1042\n")
        XCTAssertTrue(song("Song 1042").waitForExistence(timeout: 10))
        app.buttons["Add to favorites"].firstMatch.tap()

        // A new folder takes the song at once.
        let box = app.textFields["new-folder"]
        XCTAssertTrue(box.waitForExistence(timeout: 10), "the star asks for a folder")
        box.tap()
        // Return and not the button, which moves up while the keyboard arrives.
        box.typeText("Duets\n")
        XCTAssertTrue(box.waitForNonExistence(timeout: 10), "one tap is enough")
        XCTAssertTrue(app.buttons["In a favorites folder"].firstMatch.waitForExistence(timeout: 10))
        search.buttons.firstMatch.tap()

        app.open("favorites", "Favorites")
        let folder = app.buttons["folder-Duets"]
        XCTAssertTrue(folder.waitForExistence(timeout: 10))
        folder.tap()
        XCTAssertTrue(song("Song 1042").waitForExistence(timeout: 10), "the song is in its folder")

        app.buttons["Add to queue"].firstMatch.tap()
        XCTAssertTrue(app.staticTexts["queued"].waitForExistence(timeout: 10), "it is queued from its folder")

        app.buttons["share"].tap()
        app.buttons["share-send"].tap()
        XCTAssertTrue(app.buttons["fallback"].waitForExistence(timeout: 10), "the folder has a code")
        app.buttons["share-close"].firstMatch.tap()

        // The answer to the press stands there until it goes.
        XCTAssertTrue(app.buttons["Show more controls"].firstMatch.waitForExistence(timeout: 10))
        app.buttons["Show more controls"].firstMatch.tap()
        app.buttons["Remove from this folder"].firstMatch.tap()
        app.alerts.buttons["Remove from this folder"].tap()
        XCTAssertTrue(song("Song 1042").waitForNonExistence(timeout: 10), "and out of it")

        // The next test has the same machine, and starts with an empty queue.
        app.open("queue", "Queue")
        app.buttons["Cancel this song"].firstMatch.tap()
        XCTAssertTrue(app.buttons["Cancel this song"].firstMatch.waitForNonExistence(timeout: 10))
    }

    private func song(_ title: String) -> XCUIElement {
        // In the list, because an iPad's player bar names the song that is next.
        app.collectionViews.staticTexts.matching(NSPredicate(format: "label CONTAINS %@", title)).firstMatch
    }
}
