import Foundation

/// The app's own folder, for the copy of the song list, the favorites and the preferences.
enum RemoteFolder {
    static let standard = inside(.applicationSupportDirectory)

    static func inside(_ parent: URL) -> URL { parent.appending(path: name, directoryHint: .isDirectory) }

    /// **On the Mac every program shares the parent folder**, and the current remote's is `km-remote` in it.
    /// On a phone the parent is the app's own already.
    private static var name: String {
        #if os(macOS)
        "km-remote-native"
        #else
        "remote"
        #endif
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
