import XCTest

/// Another language on Setup changes every screen at once, and is there again after a start.
@MainActor
final class ChangeTheLanguage: XCTestCase {
    private let app = XCUIApplication()

    func testTheAppChangesItsLanguage() throws {
        let machine = try Machine.fromEnvironment()
        continueAfterFailure = false
        app.launchArguments = [
            "-folder", "language-\(UUID().uuidString)", "-AppleLanguages", "(en)", "-machine", machine.address,
        ]
        app.launch()
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 60), "the songs are copied")
        app.open("setup", "Setup")
        choose("Português")
        XCTAssertTrue(app.saying("Cantando como").waitForExistence(timeout: 10))
        XCTAssertEqual(app.descendants(matching: .any)["privacy"].firstMatch.label, "Política de privacidade")
        app.open("queue", "Fila")
        XCTAssertTrue(app.navigationBars.staticTexts["Fila"].waitForExistence(timeout: 10))

        app.launch()
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 20))
        app.open("setup", "Configuração")
        choose("Igual ao aparelho")
        XCTAssertTrue(app.saying("Singing as").waitForExistence(timeout: 10))
        XCTAssertEqual(app.descendants(matching: .any)["privacy"].firstMatch.label, "Privacy policy")
    }

    private func choose(_ language: String) {
        let menu = app.buttons["language"].firstMatch
        for _ in 0..<6 where !menu.isHittable { app.swipeUp(velocity: .slow) }
        menu.tap()
        app.buttons.matching(NSPredicate(format: "label BEGINSWITH %@", language)).firstMatch.tap()
    }
}
