import XCTest

/// Somebody uses release 1.42.0, whose remote is web pages in a web view, and then installs this app over it.
///
/// `update-test.sh` runs the first test with the released app on the simulator, and the others with this
/// app, over the same data.
@MainActor
final class UpdateFromRelease: XCTestCase {
    private let app = XCUIApplication()
    private let environment = ProcessInfo.processInfo.environment

    override func setUp() async throws {
        continueAfterFailure = false
        guard let library = environment["LOOPBACK_ONLY"] else {
            throw XCTSkip("no LOOPBACK_ONLY -- run tools/port/remote/apple/update-test.sh")
        }
        // The app must not find a machine of this house.
        app.launchEnvironment = ["DYLD_INSERT_LIBRARIES": library, "KM_NO_MDNS": "1"]
    }

    func testUseTheReleasedApp() async throws {
        let machine = try Machine.fromEnvironment()
        try await machine.takeHostCode()
        app.launch()
        let address = app.textFields.firstMatch
        XCTAssertTrue(address.waitForExistence(timeout: 60), "it asks for a machine")
        address.tap()
        address.typeText(machine.address)
        app.buttons["Save and try again"].tap()
        // Its page does not change by itself when the copy of the songs arrives.
        for _ in 0..<20 where !app.saying("Song 1001").exists { press("Songs") }
        XCTAssertTrue(app.saying("Song 1001").waitForExistence(timeout: 10), "the songs are copied")

        for folder in ["Duets", "Slow songs"] {
            // The first star that is still empty: of song 1001, and then of song 1002.
            press("Add to favorites")
            let name = app.textFields["New folder name"]
            type(folder, in: name)
            press("Add")
            XCTAssertTrue(name.waitForNonExistence(timeout: 10), folder)
            XCTAssertTrue(app.staticTexts["Added to \(folder)."].waitForExistence(timeout: 10), folder)
            // A press is lost while the sheet and the keyboard go away.
            sleep(1)
            press("Songs")
            sleep(1)
        }

        // What follows is in the cookies of its web view.
        press("Setup")
        type("Ana", in: app.textFields["Your name in the queue"])
        press("Save")
        XCTAssertTrue(app.staticTexts["Ana"].waitForExistence(timeout: 10))
        press("Songs")
        press("Add to queue")
        sleep(2)
        press("Setup")
        press("Add another singer on this phone")
        type("Beto", in: app.textFields["Add another singer on this phone"])
        press("Add")
        XCTAssertTrue(app.saying("Who is singing").waitForExistence(timeout: 10))
        press("Enter a code")
        type(Machine.hostCode, in: app.secureTextFields.firstMatch)
        press("Use")
        XCTAssertNotNil(pressable("Host"), "the code is taken")
        press("Songs")
        press("Show more controls")
        press("Setup")
        press("Language")
        press("Português (Brasil)")
        XCTAssertNotNil(pressable("Configuração"), "the pages change their language")
        keep("released")
        // WebKit writes its cookies a moment later.
        XCUIDevice.shared.press(.home)
        sleep(5)
    }

    func testNothingIsLost() throws {
        let machine = try Machine.fromEnvironment()
        app.launch()
        try look(machine)
        // What was taken over once is not taken over again.
        app.extraSwitch.tap()
        app.open("setup", "Configuração")
        choose("English")
        XCTAssertTrue(app.saying("Singing as").waitForExistence(timeout: 10))
        XCUIDevice.shared.press(.home)
        sleep(2)
        app.terminate()
        app.launch()
        XCTAssertTrue(app.saying("Song 1001").waitForExistence(timeout: 20))
        XCTAssertEqual(app.extraSwitch.value as? String, "0", "the switch stays off")
        app.open("setup", "Setup")
        XCTAssertTrue(app.saying("Singing as").waitForExistence(timeout: 10), "the language stays")
    }

    private func look(_ machine: Machine) throws {
        XCTAssertTrue(app.saying("Song 1001").waitForExistence(timeout: 30), "no first start")
        XCTAssertEqual(app.extraSwitch.value as? String, "1", "the switch is on")
        keep("songs")
        app.open("favorites", "Favoritas")
        for folder in ["Duets", "Slow songs"] {
            XCTAssertTrue(app.buttons["folder-\(folder)"].waitForExistence(timeout: 10), folder)
        }
        app.buttons["folder-Duets"].tap()
        XCTAssertTrue(app.saying("Song 1001").waitForExistence(timeout: 10), "the song is in its folder")
        keep("folder")
        app.open("songs", "Músicas")
        app.open("setup", "Configuração")
        keep("setup")
        let port = String(try XCTUnwrap(machine.address.split(separator: ":").last))
        for words in [port, "Beto", "Quem está cantando"] { find(words) }
        // The second singer was the last one to sing, and the first one is in the menu.
        let chooser = app.buttons.matching(NSPredicate(format: "label CONTAINS 'Quem está cantando'")).firstMatch
        for _ in 0..<6 where !chooser.isHittable { app.swipeUp(velocity: .slow) }
        chooser.tap()
        XCTAssertTrue(app.buttons["Ana"].waitForExistence(timeout: 5), app.debugDescription)
        app.buttons["Ana"].tap()
        find("Esquecer o código")
        XCTAssertTrue(app.buttons["Anfitrião"].firstMatch.exists, "the code opens the host's tab")
        // The tab, which shows the list of songs again.
        app.buttons["Músicas"].firstMatch.tap()
    }

    /// Something on the page, which may be under the edge of the screen.
    private func find(_ words: String) {
        let found = app.saying(words)
        for _ in 0..<8 where !found.exists { app.swipeUp(velocity: .slow) }
        XCTAssertTrue(found.exists, words)
    }

    /// What a finger can press on a page. A switch comes last, because the page draws some of its own and keeps
    /// the real one two points wide behind it.
    private func pressable(_ name: String, within seconds: Int = 20) -> XCUIElement? {
        for _ in 0..<seconds * 2 {
            for kind in [XCUIElement.ElementType.link, .button, .other, .switch] {
                let found = app.descendants(matching: kind)
                    .matching(NSPredicate(format: "label == %@", name)).firstMatch
                if found.exists { return found }
            }
            usleep(500_000)
        }
        return nil
    }

    private func press(_ name: String) {
        guard let what = pressable(name) else { return XCTFail("no \(name)\n\(app.debugDescription)") }
        // By its place, because the web view says of a label that nothing can press it.
        for _ in 0..<6 where what.frame.maxY > app.frame.maxY * 0.85 && what.elementType != .link {
            app.swipeUp(velocity: .slow)
        }
        what.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
    }

    private func type(_ text: String, in box: XCUIElement) {
        XCTAssertTrue(box.waitForExistence(timeout: 10), app.debugDescription)
        box.tap()
        box.typeText(text)
    }

    private func choose(_ language: String) {
        let menu = app.buttons["language"].firstMatch
        for _ in 0..<6 where !menu.isHittable { app.swipeUp(velocity: .slow) }
        menu.tap()
        app.buttons.matching(NSPredicate(format: "label BEGINSWITH %@", language)).firstMatch.tap()
    }

    /// A picture that stays in the result of the test.
    private func keep(_ name: String) {
        let picture = XCTAttachment(screenshot: app.screenshot())
        picture.name = name
        picture.lifetime = .keepAlways
        add(picture)
    }
}
