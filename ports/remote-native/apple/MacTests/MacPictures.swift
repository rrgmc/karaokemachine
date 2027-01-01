import KmRemoteNative
import SwiftUI
import XCTest

@testable import KaraokeRemoteNative

/// Saves a picture of each screen of the Mac app, in light and in dark, with invented songs.
///
/// `mac-test.sh --pictures <folder>` names the folder. The windows are drawn in memory: this Mac's screen is not
/// read, which would need a permission. **What the system draws behind a window, such as the glass of the
/// sidebar, is a plain ground here.**
@MainActor
final class MacPictures: XCTestCase {
    private var folder = URL.temporaryDirectory

    func testTakePictures() async throws {
        guard let path = ProcessInfo.processInfo.environment["PICTURES"], !path.isEmpty else {
            throw XCTSkip("no folder for the pictures")
        }
        folder = URL(filePath: path, directoryHint: .isDirectory)
        for isDark in [false, true] { try await takeAll(isDark: isDark) }
    }

    private func takeAll(isDark: Bool) async throws {
        let look = isDark ? "dark" : "light"
        let evening = await Evening.open(language: isDark ? "pt-BR" : "en")
        let app = evening.app
        let window = MacWindow(MainView(app: app), isDark: isDark)
        defer { window.close() }
        func save(_ name: String) async throws {
            await window.settle(.milliseconds(700))
            try write(window, "macos-\(name)-\(look)")
        }

        app.screens.songs?.list.selected = 2
        try await save("songs")
        app.store.showExtras(true)
        try await save("songs-more")
        app.store.showExtras(false)
        app.store.show(.artists)
        try await save("artists")
        app.store.show(.favorites)
        try await save("folders")
        app.screens.songs?.path = [.folder(1, name: "Duets")]
        await window.settle(.seconds(1))
        try await save("favorites")
        app.store.tab = .now
        try await save("now")
        app.store.tab = .queue
        app.screens.queueEntry = SelectedEntry(id: 11)
        try await save("queue")
        app.store.tab = .host
        try await save("host")
        await evening.session.tell(
            .connection(
                connection: Connection(
                    online: false, address: "http://192.168.1.5:8177", name: "Living Room", reason: "It is off.",
                    hasDemo: true, hasSongBook: true)))
        app.store.show(.songs)
        try await Task.sleep(for: .seconds(6))
        try await save("away")
        await evening.session.tell(.connection(connection: Evening.home))

        for (pane, name) in [
            (MacModel.Pane.machine, "machine"), (.singers, "singers"), (.backup, "backup"),
        ] {
            app.pane = pane
            let settings = MacWindow(MacSettings(app: app), size: MacSettings.size, isDark: isDark)
            await settings.settle(.milliseconds(700))
            try write(settings, "macos-settings-\(name)-\(look)")
            settings.close()
        }

        // The Settings window shows it after a scroll.
        let size = CGSize(width: MacSettings.size.width, height: 300)
        let about = MacWindow(
            AboutSection(store: app.store).padding(20).frame(width: size.width, height: size.height, alignment: .top)
                .background(Color(.screen)).environment(app.store),
            size: size, isDark: isDark)
        await about.settle(.milliseconds(700))
        try write(about, "macos-settings-about-\(look)")
        about.close()
        let licenses = MacWindow(
            LicensesSheet().environment(app.store).tint(Color(.action)), size: LicensesSheet.size, isDark: isDark)
        await licenses.settle(.seconds(1))
        try write(licenses, "macos-licenses-\(look)")
        licenses.close()

        // A Mac with no camera says so, and still takes a code that is pasted. Not kept: `register` lasts as
        // long as the tests.
        UserDefaults.standard.register(defaults: ["camera": "missing"])
        evening.session.codeAnswer = .ready(
            code: "0123456789", picture: Evening.code(), count: Samples.songCount(4, isDark ? "pt-BR" : "en"))
        for (step, name) in [(ShareModel.Step.receive, "no-camera"), (.send, "share")] {
            let share = MacWindow(
                ShareFlow(folder: 1, name: "Duets", store: app.store, path: [step]).environment(app.store),
                size: CGSize(width: 460, height: 640), isDark: isDark)
            await share.settle(.milliseconds(700))
            try write(share, "macos-\(name)-\(look)")
            share.close()
        }

        let player = MacWindow(
            NowCardView().environment(app.store).tint(Color(.action)).background(Color(.screen)),
            size: CGSize(width: 480, height: 560), isDark: isDark)
        await player.settle(.milliseconds(700))
        try write(player, "macos-player-\(look)")
        player.close()
    }

    private func write(_ window: MacWindow, _ name: String) throws {
        let picture = try XCTUnwrap(window.picture()?.representation(using: .png, properties: [:]))
        try picture.write(to: folder.appending(path: "\(name).png"))
    }
}

/// An evening that never was: invented songs, singers and folders.
@MainActor
struct Evening {
    let app: MacModel
    let session: FakeSession

    static let home = Connection(
        online: true, address: "http://192.168.1.5:8177", name: "Living Room", reason: nil, hasDemo: true,
        hasSongBook: true)

    static func code() -> CodePicture {
        let code = QRCode.sample(String(repeating: "0123456789", count: 6))
        return CodePicture(side: Int32(code.side), modules: Data(code.squares.map { $0 ? 1 : 0 }))
    }

    static func open(language: String) async -> Evening {
        let session = FakeSession()
        session.languages = [language]
        session.isCopied = true
        session.updatesCard = Samples.updates()
        session.choices = [FolderChoice(id: 1, name: "Duets", holds: true, songs: 4)]
        session.reader = { Samples.library($0, language) }
        let app = MacModel(store: RemoteStore(languages: [language]))
        await app.store.open { session }
        await session.tell(.connection(connection: home))
        await session.tell(
            .access(
                access: AccessState(
                    level: .host, label: language == "en" ? "Host the evening" : "Ser o anfitrião da noite",
                    room: .host, offers: Samples.offers(.host), takesACode: true)))
        await session.tell(.now(now: Samples.now("Paper Lanterns")))
        await session.tell(.queue(queue: Samples.queue("Harbor", "Kite Season", "Neon Orchard", "Half Past Summer")))
        await session.tell(.singers(singers: Samples.singers("Ana", "Otto")))
        await session.tell(.host(host: Samples.evening()))
        await app.screens.openSongs()
        await app.screens.songs?.list.settled()
        return Evening(app: app, session: session)
    }
}
