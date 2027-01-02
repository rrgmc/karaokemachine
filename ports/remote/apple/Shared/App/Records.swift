import KmRemoteNative

// The rows of the Rust core whose names the views in `Pieces` have too. In this module, the plain name
// is the view.
typealias SongRecord = KmRemoteNative.SongRow
typealias QueueRecord = KmRemoteNative.QueueRow
typealias PositionRecord = KmRemoteNative.Position
typealias FolderPickerRecord = KmRemoteNative.FolderPicker

extension Notice {
    /// What the core said, as a banner.
    init(_ said: Said) {
        let level: Level =
            switch said.tone {
            case .good: .good
            case .info: .plain
            case .warn: .now
            case .bad: .alert
            }
        self.init(text: said.text, level: level)
    }
}

extension QueueRecord {
    /// The same entry in another place, for a row that somebody dragged.
    func at(place: Int32) -> Self {
        .init(
            id: id, place: place, title: title, artist: artist, singer: singer, singerId: singerId,
            singerColor: singerColor, wait: wait, canMoveUp: canMoveUp, canMoveDown: canMoveDown,
            canRemove: canRemove)
    }
}

extension Offers {
    /// A phone that has not heard from a machine yet.
    static let none = Offers(
        askForSongs: false, addWithoutASinger: false, adjustTheSong: false, interrupt: false,
        changeTheQueue: false, transport: false, runTheNight: false)

    /// Whether this phone may do one of the steps that the ⋯ over a list of songs shows.
    var extraSteps: Bool { interrupt || addWithoutASinger || runTheNight }
}

extension Connection {
    var place: String? { address?.withoutScheme }
}

extension String {
    /// A machine's address as a person writes it, with no `http://`.
    var withoutScheme: String { hasPrefix("http://") ? String(dropFirst(7)) : self }
}
