import SwiftUI

/// Play or pause, restart, skip and stop.
struct Transport: Equatable {
    struct Words: Equatable {
        /// Under the icon.
        let short: String
        /// For VoiceOver and a pointer.
        let long: String
    }

    let isPlaying: Bool
    let play: Words
    let pause: Words
    let restart: Words
    let skip: Words
    let stop: Words
    /// Why restart and stop do nothing now, with no song on.
    var noSong: String?

    fileprivate struct Item: Identifiable {
        let words: Words
        let icon: ImageResource
        let kind: ButtonKind
        let action: PlayerAction
        var unavailable: String?

        var id: String { words.long }
    }

    fileprivate var items: [Item] {
        [
            isPlaying
                ? Item(words: pause, icon: .pause, kind: .main, action: .pause)
                : Item(words: play, icon: .play, kind: .main, action: .play),
            Item(words: restart, icon: .restart, kind: .soft, action: .restart, unavailable: noSong),
            Item(words: skip, icon: .skip, kind: .soft, action: .skip),
            Item(words: stop, icon: .stop, kind: .destructive, action: .stop, unavailable: noSong),
        ]
    }
}

/// The four as equal tiles, each with its name: nobody can take back a press on one.
struct TransportTiles: View {
    let transport: Transport
    let act: PlayerHandler

    @Environment(\.dynamicTypeSize) private var textSize

    var body: some View {
        let columns = Array(
            repeating: GridItem(.flexible(), spacing: 8), count: textSize.isAccessibilitySize ? 2 : 4)
        LazyVGrid(columns: columns, spacing: 8) {
            ForEach(transport.items) { item in
                TransportButton(item: item, form: .tile, act: act) {
                    VStack(spacing: 4) {
                        Mark(item.icon, size: 24)
                        Text(verbatim: item.words.short).lineLimit(1).minimumScaleFactor(0.6)
                    }
                }
            }
        }
    }
}

private struct TransportButton<Label: View>: View {
    let item: Transport.Item
    let form: ButtonForm
    let act: PlayerHandler
    @ViewBuilder let label: Label

    var body: some View {
        Button {
            Task { await act(item.action) }
        } label: {
            label
        }
        .buttonStyle(.remote(item.kind, form))
        .disabled(item.unavailable != nil)
        .accessibilityLabel(item.words.long)
        .accessibilityHint(item.unavailable ?? "")
        .help(item.words.long)
    }
}

/// What is on, above the queue, with the transport folded away under it. It ends somebody's turn, and
/// this is a phone in a dark room.
struct MiniTransport: View {
    let now: NowPlaying
    /// None for a phone that may not use it: there is then nothing to unfold.
    var transport: Transport?
    /// The button's label while folded, and while open.
    let show: String
    let hide: String
    @Binding var isOpen: Bool
    let act: PlayerHandler

    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(alignment: .top, spacing: 8) {
                NowPlayingText(now: now, titleFont: .title3.weight(.semibold))
                    .frame(maxWidth: .infinity, alignment: .leading)
                if transport != nil {
                    IconButton(
                        label: isOpen ? hide : show, icon: isOpen ? .unfolded : .folded,
                        kind: isOpen ? .now : .plain
                    ) {
                        withAnimation(reduceMotion ? nil : .easeOut(duration: 0.2)) { isOpen.toggle() }
                    }
                    .accessibilityIdentifier("transport")
                }
            }
            if let transport, isOpen {
                TransportTiles(transport: transport, act: act)
            }
        }
        .padding(.vertical, 8)
        .overlay(alignment: .bottom) { RowLine() }
    }
}

/// The player along the bottom of a wide screen, always visible.
struct PlayerBar: View {
    let now: NowPlaying
    let position: Position
    /// None for a phone that may not use it.
    var transport: Transport?
    /// The button that opens the whole card.
    let openLabel: String
    /// None while there is no card to open.
    var open: (() -> Void)?
    let act: PlayerHandler

    @Environment(\.dynamicTypeSize) private var textSize

    var body: some View {
        // Three columns where they fit, and two lines where they do not: a narrow window on an iPad.
        Group {
            if textSize.isAccessibilitySize {
                lines
            } else {
                ViewThatFits(in: .horizontal) {
                    // The width decides, and never the title's length.
                    columns.frame(minWidth: 680, idealWidth: 680, maxWidth: .infinity)
                    lines
                }
            }
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 10)
        .background(Color(.raised), ignoresSafeAreaEdges: [.bottom, .horizontal])
        .overlay(alignment: .top) { RowLine() }
    }

    private var columns: some View {
        HStack(spacing: 20) {
            words.frame(maxWidth: .infinity, alignment: .leading)
            buttons
            HStack(spacing: 12) {
                PositionBar(position: position)
                openButton
            }
            .frame(maxWidth: .infinity)
        }
    }

    private var lines: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 8) {
                words.frame(maxWidth: .infinity, alignment: .leading)
                if !textSize.isAccessibilitySize { buttons }
                openButton
            }
            if textSize.isAccessibilitySize { buttons }
            PositionBar(position: position)
        }
    }

    /// Shortened, so that the bar keeps its height. The card shows the whole of a long title.
    private var words: some View {
        NowPlayingText(now: now).lineLimit(textSize.isAccessibilitySize ? 2 : 1)
    }

    @ViewBuilder private var buttons: some View {
        if let transport {
            HStack(spacing: textSize.isAccessibilitySize ? 8 : 4) {
                ForEach(transport.items) { item in
                    TransportButton(item: item, form: .round, act: act) { Mark(item.icon) }
                }
            }
        }
    }

    private var openButton: some View {
        IconButton(label: openLabel, icon: .unfolded, kind: .soft) { open?() }.disabled(open == nil)
    }
}

#if DEBUG
struct MiniTransportSamples: View {
    @State private var isOpen = true
    @State private var isPlaying = true

    var body: some View {
        VStack(spacing: 24) {
            mini(.init(title: "Paper Lanterns", artist: "The Tin Sparrows", singer: "for Nina"),
                 Samples.transport(isPlaying: isPlaying), $isOpen)
            mini(.init(
                    title: "Quando a Chuva Voltar Pela Janela da Cozinha e Molhar Todas as Partituras",
                    artist: "Orquestra Popular dos Amigos do Bairro de Cima",
                    singer: "para Maria Eduarda da Conceição"),
                 Samples.transportPortuguese, .constant(true))
            mini(.init(title: "Rua Sem Fim", artist: "Banda Maré Alta", singer: "para Beto"),
                 Samples.transportPortuguese, .constant(false))
            mini(.init(title: "Nothing playing"),
                 Samples.transport(isPlaying: false, noSong: "Nothing is playing."), .constant(true))
        }
    }

    private func mini(_ now: NowPlaying, _ transport: Transport, _ isOpen: Binding<Bool>) -> some View {
        MiniTransport(
            now: now, transport: transport, show: "Show controls", hide: "Hide controls", isOpen: isOpen
        ) { action in
            if action == .play { isPlaying = true }
            if action == .pause { isPlaying = false }
        }
    }
}

struct PlayerBarSamples: View {
    var body: some View {
        VStack(spacing: 24) {
            bar(.init(title: "Paper Lanterns", artist: "The Tin Sparrows", singer: "for Nina"),
                Samples.transport(isPlaying: true))
            bar(.init(
                    title: "Quando a Chuva Voltar Pela Janela da Cozinha e Molhar Todas as Partituras",
                    artist: "Orquestra Popular dos Amigos do Bairro de Cima",
                    singer: "para Maria Eduarda da Conceição"),
                Samples.transportPortuguese)
            bar(.init(title: "Rua Sem Fim", artist: "Banda Maré Alta"), nil)
        }
        // To the edges, as on a screen.
        .padding(.horizontal, -16)
    }

    private func bar(_ now: NowPlaying, _ transport: Transport?) -> some View {
        PlayerBar(
            now: now,
            position: .init(fraction: 0.32, elapsed: "1:12", total: "3:43", label: "How much has played"),
            transport: transport, openLabel: "Show the player", open: {}, act: { _ in })
    }
}

#Preview("Folded, light") { MiniTransportSamples().sample(.light) }
#Preview("Folded, dark") { MiniTransportSamples().sample(.dark) }
#Preview("Folded, largest text") { MiniTransportSamples().sample(.largest) }
#Preview("Bar, light", traits: .landscapeLeft) { PlayerBarSamples().sample(.light) }
#Preview("Bar, dark", traits: .landscapeLeft) { PlayerBarSamples().sample(.dark) }
#Preview("Bar, largest text", traits: .landscapeLeft) { PlayerBarSamples().sample(.largest) }
#endif
