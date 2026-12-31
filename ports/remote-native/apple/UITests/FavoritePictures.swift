import XCTest

/// The part of `ScreenPictures` about the favorites. It ends on the list of songs.
extension ScreenPictures {
    func favorites(_ app: XCUIApplication, _ arguments: [String]) throws {
        let star = app.buttons.matching(
            NSPredicate(format: "label == 'Add to favorites' OR label == 'Adicionar às favoritas'"))
        star.firstMatch.tap()
        XCTAssertTrue(app.textFields["new-folder"].waitForExistence(timeout: 10))
        try save("filing-first")
        name("Duets", app)
        try save("filed")
        star.firstMatch.tap()
        XCTAssertTrue(app.buttons["folder-Duets"].waitForExistence(timeout: 10))
        try save("filing")
        app.buttons["folder-Duets"].tap()
        sleep(1)
        star.firstMatch.tap()
        name("Friday night", app)
        sleep(5)

        app.segmentedControls.buttons.element(boundBy: 2).tap()
        sleep(1)
        try save("favorites")
        app.buttons["folder-Duets"].tap()
        sleep(1)
        try save("folder")

        app.buttons["share"].tap()
        XCTAssertTrue(app.buttons["share-send"].waitForExistence(timeout: 10))
        try save("share")
        app.buttons["share-send"].tap()
        sleep(1)
        try save("share-send")
        let digits = app.staticTexts["share-digits"]
        reveal(app.buttons["fallback"], app)
        app.buttons["fallback"].tap()
        XCTAssertTrue(digits.waitForExistence(timeout: 10))
        let code = digits.label
        app.swipeUp()
        try save("share-send-text")
        back(app)
        app.buttons["share-receive"].tap()
        sleep(1)
        try save("share-receive-no-camera")
        reveal(app.buttons["fallback"], app)
        app.buttons["fallback"].tap()
        paste("12345", app)
        try save("share-receive-refused")
        // Another visit has an empty box.
        back(app)
        app.buttons["share-receive"].tap()
        reveal(app.buttons["fallback"], app)
        app.buttons["fallback"].tap()
        paste(code, app)
        XCTAssertTrue(app.buttons["share-add"].waitForExistence(timeout: 10))
        try save("share-confirm")
        app.buttons["share-add"].tap()
        sleep(1)
        try save("share-done")
        app.buttons["share-close"].firstMatch.tap()

        // The place is kept, so the app opens in the folder again.
        sleep(1)
        XCUIDevice.shared.press(.home)
        sleep(1)
        for camera in ["refused", "starting"] {
            app.terminate()
            app.launchArguments = arguments + ["-camera", camera]
            app.launch()
            XCTAssertTrue(app.buttons["share"].waitForExistence(timeout: 20))
            app.buttons["share"].tap()
            app.buttons["share-receive"].tap()
            try save("share-camera-\(camera)")
        }
        app.terminate()
        app.launchArguments = arguments
        app.launch()
        XCTAssertTrue(app.buttons["share"].waitForExistence(timeout: 20))
        back(app)
        app.segmentedControls.buttons.element(boundBy: 0).tap()
        sleep(1)
    }

    /// From the Setup tab, and back to it.
    func backup(_ app: XCUIApplication) throws {
        reveal(app.buttons["backup"], app)
        app.buttons["backup"].tap()
        XCTAssertTrue(app.buttons["backup-save"].waitForExistence(timeout: 10))
        try save("backup")
        app.buttons["backup-restore"].tap()
        XCTAssertTrue(app.buttons["backup-choose"].waitForExistence(timeout: 10))
        try save("backup-restore")
        reveal(app.buttons["fallback"], app)
        app.buttons["fallback"].tap()
        paste("no backup", app)
        try save("backup-refused")
        back(app)
        back(app)
    }

    private func name(_ folder: String, _ app: XCUIApplication) {
        let box = app.textFields["new-folder"]
        XCTAssertTrue(box.waitForExistence(timeout: 10))
        reveal(box, app)
        box.tap()
        box.typeText("\(folder)\n")
        XCTAssertTrue(box.waitForNonExistence(timeout: 10))
    }

    private func paste(_ text: String, _ app: XCUIApplication) {
        let box = app.textViews["paste-box"]
        reveal(box, app)
        box.tap()
        box.typeText(text)
        reveal(app.buttons["paste-send"], app)
        app.buttons["paste-send"].tap()
    }

    private func back(_ app: XCUIApplication) {
        // Under a sheet on an iPad stands a second one, which nothing can press.
        app.navigationBars.buttons.matching(identifier: "BackButton").allElementsBoundByIndex
            .first { $0.isHittable }?.tap()
        sleep(1)
    }

    /// With the largest text, what comes next is often under the edge.
    private func reveal(_ element: XCUIElement, _ app: XCUIApplication) {
        for _ in 0..<20 where !(element.exists && element.isHittable) { app.swipeUp(velocity: .slow) }
    }
}
