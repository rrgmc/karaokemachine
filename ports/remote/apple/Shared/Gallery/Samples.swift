#if DEBUG
import SwiftUI

/// The three looks that every piece is checked in.
enum SampleLook: String, CaseIterable, Identifiable {
    case light, dark, largest

    var id: Self { self }

    var colorScheme: ColorScheme { self == .dark ? .dark : .light }
    var textSize: DynamicTypeSize { self == .largest ? .accessibility5 : .large }
}

extension View {
    /// A piece's samples in one look, on the app's ground.
    func sample(_ look: SampleLook) -> some View {
        ScrollView { padding(16) }
            .background(Color(.screen))
            .environment(\.dynamicTypeSize, look.textSize)
            .preferredColorScheme(look.colorScheme)
    }
}

/// Words for the samples. The songs are invented. The app's own words come from the Rust catalogs.
@MainActor enum Samples {
    static let songLabels = SongRow.Labels(
        queue: "Add to the queue", favorite: "Add to favorites", favorited: "In a favorites folder",
        link: "Find it on YouTube")

    static let songExtras = [
        RowAction(title: "Add for a singer", icon: .person, perform: {}),
        RowAction(title: "Add with no singer", icon: .plusRing, perform: {}),
        RowAction(title: "Play next", icon: .up, perform: {}),
        RowAction(title: "Tocar agora", icon: .play, unavailable: "A máquina não está acessível.", perform: {}),
    ]

    static let songRemoval = RowAction(
        title: "Remove from this folder", icon: .close, isDestructive: true, perform: {})

    static let queueActions = [
        RowAction(title: "Move up", icon: .up, perform: {}),
        RowAction(title: "Move down", icon: .down, perform: {}),
        RowAction(title: "Remover", icon: .close, isDestructive: true, perform: {}),
    ]

    static func transport(isPlaying: Bool, noSong: String? = nil) -> Transport {
        Transport(
            isPlaying: isPlaying, play: .init(short: "Play", long: "Play"),
            pause: .init(short: "Pause", long: "Pause"),
            restart: .init(short: "Restart", long: "Restart the song"),
            skip: .init(short: "Skip", long: "Skip to the next song"), stop: .init(short: "Stop", long: "Stop"),
            noSong: noSong)
    }

    static let transportPortuguese = Transport(
        isPlaying: true, play: .init(short: "Tocar", long: "Tocar"),
        pause: .init(short: "Pausar", long: "Pausar"),
        restart: .init(short: "Reiniciar", long: "Reiniciar a música"),
        skip: .init(short: "Pular", long: "Pular para a próxima"), stop: .init(short: "Parar", long: "Parar"))
}
#endif
