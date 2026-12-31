import XCTest

/// Queues songs in the real app, and moves and removes them, against a machine on this computer.
@MainActor
final class SingASong: XCTestCase {
    private let app = XCUIApplication()

    func testASongIsQueuedMovedAndRemoved() throws {
        guard let machine = ProcessInfo.processInfo.environment["MACHINE"] else {
            throw XCTSkip("no MACHINE -- run task test:ios:remote-native")
        }
        continueAfterFailure = false
        app.launchArguments = [
            "-folder", "sing-a-song-\(UUID().uuidString)", "-AppleLanguages", "(en)", "-machine", machine,
        ]
        app.launch()
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 60), "the songs are copied")

        // The first of them plays, or stands at the head of the queue, and the other three wait.
        let songs = ["Song 1011", "Song 1012", "Song 1013", "Song 1014"]
        let search = app.searchFields.firstMatch
        for song in songs {
            search.tap()
            search.typeText(song)
            XCTAssertTrue(
                app.staticTexts.matching(NSPredicate(format: "label CONTAINS %@", song)).firstMatch
                    .waitForExistence(timeout: 10), "\(song) is found")
            app.buttons["Add to queue"].firstMatch.tap()
            XCTAssertTrue(app.staticTexts["queued"].waitForExistence(timeout: 10), "\(song) says it is queued")
            search.buttons.firstMatch.tap()
        }

        app.leaveSearch()
        app.open("queue", "Queue")
        XCTAssertTrue(row(songs[3]).waitForExistence(timeout: 10), "the last song waits")
        XCTAssertTrue(stands(songs[2], above: songs[3]))

        // Up by the menu.
        more(songs[3]).tap()
        app.buttons["Move up"].tap()
        XCTAssertTrue(stands(songs[3], above: songs[2]), "the menu moved it up")

        // Up again by dragging, over the upper edge of the row: its middle is where the two change places.
        // **The finger moves when the row has lifted, as a person's does.** The first drag after a start of
        // the device waits for the system's drag service, which took up to 1.2 seconds here, and a finger
        // that is up again by then moves nothing.
        let middle = CGVector(dx: 0.5, dy: 0.5)
        row(songs[3]).coordinate(withNormalizedOffset: middle).press(
            forDuration: 2.5, thenDragTo: row(songs[1]).coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0)),
            withVelocity: .slow, thenHoldForDuration: 0.5)
        XCTAssertTrue(stands(songs[3], above: songs[1]), "the drag moved it up")

        // Out of the queue, by a swipe.
        row(songs[3]).swipeLeft()
        app.buttons["Remove"].firstMatch.tap()
        XCTAssertTrue(row(songs[3]).waitForNonExistence(timeout: 10), "it is gone")
        XCTAssertTrue(row(songs[2]).exists, "and only that one")
    }

    /// The row in the queue. This phone's own songs are above it, and their words start with no place.
    private func row(_ song: String) -> XCUIElement {
        app.collectionViews.otherElements.matching(inTheQueue(song)).firstMatch
    }

    private func more(_ song: String) -> XCUIElement {
        app.collectionViews.cells.containing(inTheQueue(song)).firstMatch.buttons["Show more controls"].firstMatch
    }

    private func inTheQueue(_ song: String) -> NSPredicate {
        NSPredicate(format: "label MATCHES %@", "[0-9]+, \(song),.*")
    }

    /// Waits, because the machine answers first.
    private func stands(_ upper: String, above lower: String) -> Bool {
        for _ in 0..<50 {
            if row(upper).exists, row(lower).exists, row(upper).frame.minY < row(lower).frame.minY {
                return true
            }
            Thread.sleep(forTimeInterval: 0.1)
        }
        return false
    }
}
