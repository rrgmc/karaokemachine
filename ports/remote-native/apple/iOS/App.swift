import KmRemoteNative
import SwiftUI

@main
struct KaraokeRemoteNativeApp: App {
    @State private var store = RemoteStore(
        languages: Locale.preferredLanguages, network: Launch.looksAtNetwork ? LocalNetwork() : nil)

    #if DEBUG
    init() { GalleryPictures.runIfAsked() }
    #endif

    var body: some Scene {
        WindowGroup {
            #if DEBUG
            Group {
                if Launch.isUnitTest {
                    // The tests make stores of their own, and this one would look for a machine.
                    Color.clear
                } else if let page = Launch.galleryPage {
                    if let page = GalleryPage(rawValue: page) { GalleryPageView(page: page) } else { Gallery() }
                } else if let stage = Launch.stage {
                    StageView(stage: stage)
                } else {
                    app
                }
            }
            .preferredColorScheme(Launch.isDark ? .dark : nil)
            #else
            app
            #endif
        }
    }

    private var app: some View {
        RootView(store: store) { Task { await open() } }.task { await open() }
    }

    private func open() async {
        let folder = Launch.folder ?? RemoteFolder.standard
        await store.open {
            let session = try await Session.open(
                config: SessionConfig(
                    dataFolder: folder.path(percentEncoded: false), languages: Locale.preferredLanguages,
                    machine: Launch.machine))
            RemoteFolder.leaveSongListOutOfBackups(in: folder)
            return session
        }
    }
}

/// What a debug build can be started with. A release build ignores all of it.
///
/// | Argument | Does |
/// |---|---|
/// | `-machine <address>` | uses that machine and looks for none, so a test leaves the network alone |
/// | `-folder <name>` | keeps the data in a temporary folder of that name |
/// | `-gallery <page>` | opens one page of the gallery, or its list for a name that is no page |
/// | `-dark YES` | is dark, whatever the system says |
/// | `-camera <what>` | has a stand-in for the camera, from `Shared/Gallery/StandIns.swift` |
/// | `-stage <name>` | opens a screen with a session that is made up, from `Stage` |
@MainActor private enum Launch {
    #if DEBUG
    static let machine = UserDefaults.standard.string(forKey: "machine")
    static let galleryPage = UserDefaults.standard.string(forKey: "gallery")
    static let stage = UserDefaults.standard.string(forKey: "stage").flatMap(Stage.init)
    static let isDark = UserDefaults.standard.bool(forKey: "dark")
    static let isUnitTest = ProcessInfo.processInfo.environment["XCTestConfigurationFilePath"] != nil
    static let folder: URL? = {
        guard let name = UserDefaults.standard.string(forKey: "folder") else { return nil }
        return URL.temporaryDirectory.appending(path: name, directoryHint: .isDirectory)
    }()
    #else
    static let machine: String? = nil
    static let folder: URL? = nil
    #endif

    static var looksAtNetwork: Bool {
        #if DEBUG
        machine == nil && galleryPage == nil && stage == nil && !isUnitTest
        #else
        true
        #endif
    }
}
