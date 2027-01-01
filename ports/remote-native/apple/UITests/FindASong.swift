import XCTest

/// The first start, the search and the list, in the real app against a machine on this computer.
///
/// `app-test.sh` gives the machine's address. The app always starts with an address, so it never looks at
/// the network.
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
        XCUIDevice.shared.press(.home)
        sleep(2)
        app.terminate()
        app.launchArguments = arguments + ["127.0.0.1:1"]
        app.launch()
        XCTAssertTrue(found.waitForExistence(timeout: 20), "the search is there again, with the machine off")
        // The strip about the machine moves everything down when it comes, and a tap meanwhile misses the box.
        XCTAssertTrue(
            app.descendants(matching: .any).matching(NSPredicate(format: "label CONTAINS 'is not answering'"))
                .firstMatch.waitForExistence(timeout: 20), "the strip says that the machine is off")
        sleep(1)
        let add = app.buttons["Add to queue"].firstMatch
        XCTAssertTrue(add.exists, "the song can still be seen to be one that can be asked for")
        XCTAssertFalse(add.isEnabled, "and not now")
        XCTAssertTrue(app.buttons["Add to favorites"].firstMatch.isEnabled, "the favorites are on the phone")
        // The box still says "Song 1042".
        search.tap()
        search.typeText(XCUIKeyboardKey.delete.rawValue + "7")
        XCTAssertTrue(
            app.descendants(matching: .any).matching(NSPredicate(format: "label CONTAINS 'Song 1047'"))
                .firstMatch.waitForExistence(timeout: 10), "another song is found without the machine")

        XCUIDevice.shared.press(.home)
        sleep(2)
        app.terminate()
        app.launchArguments = arguments + [machine]
        app.launch()
        XCTAssertTrue(add.waitForExistence(timeout: 20))
        expectation(for: NSPredicate(format: "isEnabled == true"), evaluatedWith: add)
        waitForExpectations(timeout: 20)
    }

    /// The list goes on by itself, and opens again at the same row, with the machine off.
    func testTheListGoesOnAndIsThereAgain() throws {
        guard let machine = ProcessInfo.processInfo.environment["MACHINE"] else {
            throw XCTSkip("no MACHINE -- run task test:ios:remote-native")
        }
        continueAfterFailure = false
        let arguments = ["-folder", "goes-on-\(UUID().uuidString)", "-AppleLanguages", "(en)", "-machine"]
        let app = XCUIApplication()
        app.launchArguments = arguments + [machine]
        app.launch()
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 30))

        // One query for all of them, because each costs a second.
        func rows(_ songs: String) -> XCUIElementQuery {
            app.descendants(matching: .any).matching(
                NSPredicate(format: "label MATCHES %@", ".*Song \(songs)\\b.*"))
        }
        // From the bar, which the strip about the machine moves together with the list.
        func height(_ song: String) -> CGFloat {
            rows(song).firstMatch.frame.minY - app.navigationBars.firstMatch.frame.maxY
        }

        // Two pages hold the songs up to 1100. More than one place, because a jump that is a guess is right
        // for some of them.
        for (songs, numbers) in [("1(10[5-9]|1[1-4][0-9])", 1085...1149), ("1(19[5-9]|2[0-3][0-9])", 1175...1239)] {
            let further = rows(songs)
            var swipes = 0
            while !further.firstMatch.exists, swipes < 40 {
                app.swipeUp()
                swipes += 1
            }
            // A tall screen knows rows that are still under its edge.
            app.swipeUp()
            // The rows stand still before one is read.
            sleep(2)
            let shown = try XCTUnwrap(
                numbers.first { rows("\($0)").firstMatch.exists && rows("\($0)").firstMatch.isHittable }
                    .map(String.init))
            let before = height(shown)

            XCUIDevice.shared.press(.home)
            sleep(2)
            app.terminate()
            app.launchArguments = arguments + ["127.0.0.1:1"]
            app.launch()
            XCTAssertTrue(
                rows(shown).firstMatch.waitForExistence(timeout: 20), "song \(shown) is on the screen again")
            sleep(2)
            // The list opens with a whole row at its top, which is up to half a row from where it was. On a
            // busy computer it can miss one move of the strip, whose two lines are 58 points high.
            XCTAssertEqual(height(shown), before, accuracy: 39 + 58, "and at the same height")
            XCTAssertFalse(rows("1001").firstMatch.exists)
        }
    }
}
