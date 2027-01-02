import Foundation

/// The app's own folder, for the copy of the song list, the favorites and the preferences. **It is the one
/// that the web-based remote used**, so an update keeps what is in it.
enum RemoteFolder {
    static let standard = URL.applicationSupportDirectory.appending(path: name, directoryHint: .isDirectory)

    /// On a phone the parent is the app's own, and every build of the app has the one folder in it.
    private static var name: String {
        #if os(macOS)
        name(forApp: Bundle.main.bundleIdentifier)
        #else
        "km-remote-pages"
        #endif
    }

    /// **On the Mac every program shares the parent folder.** Only the released app, which is known by its ID,
    /// opens the favorites of the person whose Mac it is. Every other build has a folder for trials.
    static func name(forApp id: String?) -> String {
        id == "com.karaokemachine.remote" ? "km-remote" : "km-remote-dev"
    }

    /// Keeps the copy of the song list out of the device's backups, and the favorites in. The machine
    /// has the list, and nobody else has the favorites.
    ///
    /// On every start, because the flag belongs to a file and the files come later than the app.
    static func leaveSongListOutOfBackups(in folder: URL) {
        for name in ["catalog.sqlite", "catalog.sqlite-wal", "catalog.sqlite-shm"] {
            var file = folder.appending(path: name)
            var values = URLResourceValues()
            values.isExcludedFromBackup = true
            try? file.setResourceValues(values)
        }
    }
}
