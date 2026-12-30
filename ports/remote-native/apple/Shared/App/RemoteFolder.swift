import Foundation

/// The app's own folder, for the copy of the song list, the favorites and the preferences.
enum RemoteFolder {
    static let standard = URL.applicationSupportDirectory.appending(path: "remote", directoryHint: .isDirectory)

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
