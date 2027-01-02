import Foundation
import KmRemoteNative

/// What a debug build can be started with. A release build ignores all of it.
///
/// | Argument | Does |
/// |---|---|
/// | `-machine <address>` | uses that machine and looks for none, so a test leaves the network alone |
/// | `-folder <name>` | keeps the data in a temporary folder of that name, or in the folder of a whole path |
/// | `-tab <name>` | opens on that tab, such as `queue` |
/// | `-gallery <page>` | opens one page of the gallery, or its list for a name that is no page |
/// | `-dark YES` | is dark, whatever the system says |
/// | `-camera <what>` | has a stand-in for the camera, from `Shared/Gallery/StandIns.swift` |
/// | `-stage <name>` | opens a screen with a session that is made up, from `Stage` |
@MainActor enum Launch {
    #if DEBUG
    static let machine = UserDefaults.standard.string(forKey: "machine")
    static let galleryPage = UserDefaults.standard.string(forKey: "gallery")
    static let tab = UserDefaults.standard.string(forKey: "tab").flatMap { name in
        AppTab.allCases.first { "\($0)" == name }
    }
    static let stage = UserDefaults.standard.string(forKey: "stage").flatMap(Stage.init)
    static let isDark = UserDefaults.standard.bool(forKey: "dark")
    static let isUnitTest = ProcessInfo.processInfo.environment["XCTestConfigurationFilePath"] != nil
    static let folder: URL? = {
        guard let name = UserDefaults.standard.string(forKey: "folder") else { return nil }
        return name.hasPrefix("/")
            ? URL(filePath: name, directoryHint: .isDirectory)
            : URL.temporaryDirectory.appending(path: name, directoryHint: .isDirectory)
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

extension RemoteStore {
    /// The store of an app that was started for real. The network is watched only where it is searched.
    static func launched() -> RemoteStore {
        RemoteStore(
            languages: Locale.preferredLanguages, network: Launch.looksAtNetwork ? LocalNetwork() : nil)
    }

    /// Opens the session in this app's own folder.
    func launch() async {
        #if DEBUG
        if let tab = Launch.tab { self.tab = tab }
        #endif
        await open(Launch.folder ?? RemoteFolder.standard, machine: Launch.machine)
    }

    /// Opens the session over the data in `folder`, which the web-based remote may have left.
    func open(_ folder: URL, machine: String? = nil, webRemote: WebRemoteData = WebRemoteData()) async {
        await open {
            let session = try await Session.open(
                config: SessionConfig(
                    dataFolder: folder.path(percentEncoded: false), languages: Locale.preferredLanguages,
                    machine: machine, webRemote: await webRemote.waiting(in: folder)))
            RemoteFolder.leaveSongListOutOfBackups(in: folder)
            return session
        }
    }
}
