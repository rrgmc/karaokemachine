import XCTest

/// Saves a picture of each screen: in light, in dark with Portuguese, with the largest text, and on its side.
///
/// `app-test.sh --pictures <folder>` runs it. **A new screen gets a step here.**
@MainActor
final class ScreenPictures: XCTestCase {
    private var folder = URL.temporaryDirectory
    private var look = ""
    private let app = XCUIApplication()

    private var isPortuguese: Bool { look == "dark" }

    /// Also after a failure: the next test starts upright.
    override func tearDown() async throws {
        XCUIDevice.shared.orientation = .portrait
    }

    func testTakePictures() async throws {
        guard let path = ProcessInfo.processInfo.environment["PICTURES"], !path.isEmpty else {
            throw XCTSkip("no folder for the pictures")
        }
        let machine = try Machine.fromEnvironment()
        folder = URL(filePath: path, directoryHint: .isDirectory)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        XCUIDevice.shared.appearance = .light
        try await machine.startAnEvening()

        let looks = ProcessInfo.processInfo.environment["LOOKS"].flatMap { $0.isEmpty ? nil : $0 }
        for look in (looks ?? "light dark largest side").split(separator: " ").map(String.init) {
            self.look = look
            var arguments = ["-AppleLanguages", isPortuguese ? "(pt-BR)" : "(en)"]
            // An iPad's simulator does not follow `XCUIDevice.appearance`.
            if look == "dark" { arguments += ["-dark", "YES"] }
            if look == "largest" {
                arguments += ["-UIPreferredContentSizeCategoryName", "UICTContentSizeCategoryAccessibilityXXXL"]
            }
            try walk(arguments + ["-machine", machine.address, "-folder", "pictures-\(UUID().uuidString)"])
            for stage in ["looking", "none", "several", "denied", "copying", "failed"] {
                app.launchArguments = arguments + ["-stage", stage]
                launch()
                // The first start searches after three seconds, and its answer is what counts.
                if stage == "none" || stage == "several" { try await Task.sleep(for: .seconds(5)) }
                try save("first-start-\(stage)")
            }
            app.launchArguments = arguments + ["-stage", "songsAway"]
            launch()
            // The message comes after five seconds, and stays for about four.
            try await Task.sleep(for: .seconds(6.5))
            try save("songs-away")
            app.launchArguments = arguments + ["-stage", "songs"]
            launch()
            try await Task.sleep(for: .seconds(2))
            try save("evening-songs")
            app.extraSwitch.tap()
            try save("evening-songs-more")
            open("queue", "Queue", "Fila")
            try save("evening-queue")
            app.launchArguments = arguments + ["-stage", "newer"]
            launch()
            app.showTheEnd()
            try save("setup-updates")
            app.buttons["licenses"].tap()
            try save("licenses")
            app.buttons["license-0"].tap()
            try save("license")
            app.launchArguments = arguments + ["-stage", "lost"]
            launch()
            // A machine is called away after five seconds.
            try await Task.sleep(for: .seconds(6))
            try save("lost")
        }
    }

    /// Starts the app upright and then turns the device. An app that starts while the device turns gets no
    /// touches from a test.
    func launch() {
        XCUIDevice.shared.orientation = .portrait
        app.launch()
        if look == "side" { XCUIDevice.shared.orientation = .landscapeLeft }
    }

    private func walk(_ arguments: [String]) throws {
        app.launchArguments = arguments
        launch()
        XCTAssertTrue(app.staticTexts["list-count"].waitForExistence(timeout: 60))
        try save("songs")
        scroll()
        try save("songs-scrolled")
        app.swipeDown(velocity: .fast)
        app.swipeDown(velocity: .fast)
        app.extraSwitch.tap()
        try save("songs-more")
        app.extraSwitch.tap()

        let search = app.searchFields.firstMatch
        search.tap()
        search.typeText("lantern")
        try save("songs-search")
        search.typeText("zzz")
        try save("songs-nothing")
        search.buttons.firstMatch.tap()
        app.leaveSearch()

        try favorites(app, arguments)
        open("artists", "Artists", "Artistas")
        try save("artists")
        app.descendants(matching: .any).matching(NSPredicate(format: "identifier BEGINSWITH 'artist-'"))
            .firstMatch.tap()
        try save("artist")

        open("setup", "Setup", "Configuração")
        try save("setup")
        app.enterHostCode()
        try save("setup-singer")
        for _ in 0..<(look == "largest" ? 8 : 3) { scroll() }
        try save("setup-end")
        try backup(app)

        let player = app.buttons[isPortuguese ? "Mostrar o player" : "Show the player"].firstMatch
        if player.exists {
            player.tap()
            try save("player")
            app.buttons[isPortuguese ? "Fechar" : "Close"].firstMatch.tap()
        }
        open("now", "Now", "Tocando")
        try save("now")
        open("queue", "Queue", "Fila")
        try save("queue")
        let transport = app.collectionViews.buttons["transport"].firstMatch
        if transport.exists {
            transport.tap()
            try save("queue-transport")
            transport.tap()
        }
        app.editQueue.tap()
        try save("queue-editing")
        scroll()
        try save("queue-scrolled")
        open("host", "Host", "Anfitrião")
        try save("host")
        scroll()
        try save("host-scrolled")
        let singers = app.buttons[isPortuguese ? "Cantores" : "Singers"].firstMatch
        for _ in 0..<8 where !(singers.exists && singers.isHittable) { scroll(back: true) }
        singers.tap()
        try save("host-singers")
        scroll()
        try save("host-singers-scrolled")
    }

    /// Not `swipeUp`, which starts on the tab bar of a phone that lies on its side.
    private func scroll(back: Bool = false) {
        let low = app.coordinate(withNormalizedOffset: CGVector(dx: 0.55, dy: 0.7))
        let high = app.coordinate(withNormalizedOffset: CGVector(dx: 0.55, dy: 0.25))
        (back ? high : low).press(forDuration: 0.02, thenDragTo: back ? low : high)
    }

    /// Opens a screen by its word, in the language of this look.
    func open(_ entry: String, _ english: String, _ portuguese: String) {
        app.open(entry, isPortuguese ? portuguese : english)
    }

    func save(_ screen: String) throws {
        // Bars and menus settle, and the keyboard arrives.
        Thread.sleep(forTimeInterval: 1.2)
        try XCUIScreen.main.screenshot().pngRepresentation.write(
            to: folder.appending(path: "\(screen)-\(look).png"))
    }
}
