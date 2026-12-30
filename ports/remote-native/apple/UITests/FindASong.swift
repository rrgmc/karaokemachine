import XCTest

/// From the first start to a found song, in the real app against a machine on this computer.
///
/// `test.sh` gives the machine's address. The app begins with an address where nobody listens, so it
/// never looks at the network.
@MainActor
final class FindASong: XCTestCase {
    func testFromTheFirstStartToAFoundSong() throws {
        guard let machine = ProcessInfo.processInfo.environment["MACHINE"] else {
            throw XCTSkip("no MACHINE -- run task test:ios:remote-native")
        }
        continueAfterFailure = false
        let folder = "find-a-song-\(UUID().uuidString)"
        let arguments = ["-folder", folder, "-AppleLanguages", "(en)", "-machine"]
        let app = XCUIApplication()
        app.launchArguments = arguments + ["127.0.0.1:1"]
        app.launch()

        let address = app.textFields["machine-address"]
        XCTAssertTrue(address.waitForExistence(timeout: 20), "the first start asks for a machine")
        address.tap()
        address.typeText(machine)
        app.buttons["machine-save"].tap()

        // The double's songs are called by their numbers, from 1001.
        let search = app.searchFields.firstMatch
        XCTAssertTrue(search.waitForExistence(timeout: 30), "the songs are copied, and the tabs are there")
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 10))
        search.tap()
        search.typeText("Song 1042")
        let found = app.descendants(matching: .any).matching(
            NSPredicate(format: "label CONTAINS 'Song 1042'")
        ).firstMatch
        XCTAssertTrue(found.waitForExistence(timeout: 10), "the song is found")
        XCTAssertFalse(app.descendants(matching: .any).matching(
            NSPredicate(format: "label CONTAINS 'Song 1001'")).firstMatch.exists)

        // The same folder with nobody at the address: the songs and the search are still there.
        app.buttons["Now"].tap()
        app.buttons["Songs"].tap()
        app.terminate()
        app.launchArguments = arguments + ["127.0.0.1:1"]
        app.launch()
        XCTAssertTrue(found.waitForExistence(timeout: 20), "the search is there again, with the machine off")
    }
}
