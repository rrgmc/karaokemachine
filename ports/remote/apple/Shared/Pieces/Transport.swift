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
                TransportButton(item: item, act: act) {
                    VStack(spacing: 4) {
                        Mark(item.icon, size: 24)
                        Text(verbatim: item.words.short).lineLimit(1).minimumScaleFactor(0.6)
                    }
                }
                .buttonStyle(.remote(item.kind, .tile))
            }
        }
    }
}

/// The four as round buttons, on the line of the title. `pressed` hears of each press.
private struct TransportButtons: View {
    let transport: Transport
    let act: PlayerHandler
    var pressed: () -> Void = {}
    /// The one that the keyboard is on.
    var focus: FocusState<String?>.Binding?

    var body: some View {
        HStack(spacing: 0) {
            ForEach(transport.items) { item in
                let button = TransportButton(item: item, act: act, pressed: pressed) { ButtonMark(item.icon) }
                    .buttonStyle(.round(item.kind))
                if let focus { button.focused(focus, equals: item.id) } else { button }
            }
        }
    }
}

private struct TransportButton<Label: View>: View {
    let item: Transport.Item
    let act: PlayerHandler
    var pressed: () -> Void = {}
    @ViewBuilder let label: Label

    var body: some View {
        Button {
            pressed()
            Task { await act(item.action) }
        } label: {
            label
        }
        .disabled(item.unavailable != nil)
        .accessibilityLabel(item.words.long)
        .accessibilityHint(item.unavailable ?? "")
        .help(item.words.long)
    }
}

/// What is on, with the transport beside it, or under it where the words would have no room.
private struct TitleAndButtons: View {
    let now: NowPlaying
    /// None while they are folded away, and for a phone that may not use them.
    let buttons: TransportButtons?
    var lineLimit: Int?

    /// The least that the words need beside the buttons.
    @ScaledMetric private var wordsWidth: CGFloat = 160

    var body: some View {
        if let buttons {
            ViewThatFits(in: .horizontal) {
                HStack(alignment: .top, spacing: 12) {
                    // The width decides, and never the title's length.
                    words(lineLimit).frame(minWidth: wordsWidth, idealWidth: wordsWidth, maxWidth: .infinity, alignment: .leading)
                    buttons
                }
                VStack(alignment: .leading, spacing: 4) {
                    words(nil).frame(maxWidth: .infinity, alignment: .leading)
                    buttons
                }
            }
        } else {
            words(lineLimit).frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    private func words(_ lines: Int?) -> some View {
        NowPlayingText(now: now, titleFont: .title3.weight(.semibold)).lineLimit(lines)
    }
}

/// What is on, with all four beside it: for a host in a wide window, who skips and stops all night.
struct OpenTransport: View {
    let now: NowPlaying
    var transport: Transport?
    let act: PlayerHandler

    var body: some View {
        TitleAndButtons(now: now, buttons: transport.map { TransportButtons(transport: $0, act: act) })
            .padding(.vertical, 8)
            .frame(minHeight: touchTarget + 16)
    }
}

/// What is on, above the queue of a wide window. The chevron shows the four beside the title.
///
/// **Nothing moves when they come or go**: not a row of the queue, and not the chevron, so two quick presses on
/// it only open and close. Only text so large that the four stand under the title moves the rows.
///
/// They fold away by themselves, because a tablet often stays on this screen. They stay while VoiceOver or Switch
/// Control is on, and while the keyboard is on one of them.
struct WideMiniTransport: View {
    /// How long the four stay after the last press on them.
    static let staysOpen = Duration.seconds(5)

    let now: NowPlaying
    /// None for a phone that may not use it: there is then nothing to unfold.
    var transport: Transport?
    let show: String
    let hide: String
    @Binding var isOpen: Bool
    /// A test makes it short.
    var staysOpen = Self.staysOpen
    let act: PlayerHandler

    @Environment(\.accessibilityVoiceOverEnabled) private var isSpoken
    @Environment(\.accessibilitySwitchControlEnabled) private var isSwitched
    @FocusState private var focused: String?
    @State private var presses = 0

    /// What starts the time again.
    private struct Moment: Equatable {
        let isOpen: Bool
        let presses: Int
        let isHeld: Bool
    }

    var body: some View {
        let moment = Moment(isOpen: isOpen, presses: presses, isHeld: isSpoken || isSwitched || focused != nil)
        HStack(alignment: .top, spacing: 12) {
            TitleAndButtons(
                now: now,
                buttons: isOpen
                    ? transport.map {
                        TransportButtons(transport: $0, act: act, pressed: { presses += 1 }, focus: $focused)
                    } : nil,
                // A long title would become higher beside the buttons.
                lineLimit: 1)
            if transport != nil { FoldButton(show: show, hide: hide, isOpen: isOpen) { isOpen.toggle() } }
        }
        .padding(.vertical, 8)
        .overlay(alignment: .bottom) { RowLine() }
        .task(id: moment) {
            guard moment.isOpen, !moment.isHeld else { return }
            if (try? await Task.sleep(for: staysOpen)) != nil { isOpen = false }
        }
    }
}

private struct FoldButton: View {
    let show: String
    let hide: String
    let isOpen: Bool
    let toggle: () -> Void

    var body: some View {
        IconButton(
            label: isOpen ? hide : show, icon: isOpen ? .unfolded : .folded, kind: isOpen ? .now : .plain,
            action: toggle
        )
        .accessibilityIdentifier("transport")
    }
}

/// What is on, above the queue of a phone, with the transport folded away under it. It ends somebody's turn, and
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
                    FoldButton(show: show, hide: hide, isOpen: isOpen) {
                        withAnimation(reduceMotion ? nil : .easeOut(duration: 0.2)) { isOpen.toggle() }
                    }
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

/// What is said while the machine does not answer.
enum MachineGap: Equatable {
    /// With nothing to report yet.
    case trying(String)
    case lost(reason: String, detail: String?)
}

/// What stands in the place of `PlayerBar` while there is no machine to play on.
struct PlayerAwayBar: View {
    let gap: MachineGap

    var body: some View {
        HStack(spacing: 12) {
            switch gap {
            case .trying(let text):
                ProgressView().controlSize(.small)
                Text(verbatim: text).foregroundStyle(Color(.textDim))
            case .lost(let reason, let detail):
                Mark(.alert, size: 24).foregroundStyle(Color(.alert))
                VStack(alignment: .leading, spacing: 2) {
                    Text(verbatim: reason).fontWeight(.semibold).foregroundStyle(Color(.text))
                    if let detail { Text(verbatim: detail).font(.detail).foregroundStyle(Color(.textDim)) }
                }
            }
        }
        .frame(maxWidth: .infinity, minHeight: 64, alignment: .leading)
        .padding(.horizontal, 16)
        .background(ground, ignoresSafeAreaEdges: [.bottom, .horizontal])
        .overlay(alignment: .top) { RowLine() }
        .accessibilityElement(children: .combine)
        .accessibilityIdentifier("player-away")
        .onChange(of: gap, initial: true) {
            if case .lost(let reason, _) = gap { AccessibilityNotification.Announcement(reason).post() }
        }
    }

    private var ground: Color {
        if case .lost = gap { Color(.alertSoft) } else { Color(.raised) }
    }
}

/// What plays, along the bottom of a wide screen, always visible.
///
/// **It has no transport**: this bar is on every screen, and a press there would stop somebody's song by a slip.
struct PlayerBar: View {
    let now: NowPlaying
    let position: Position
    /// The button that opens the whole card. Without an action its place stays empty, for the screen that
    /// shows the card already.
    let openLabel: String
    let open: (() -> Void)?

    @Environment(\.dynamicTypeSize) private var textSize

    var body: some View {
        // On one line where it fits, and else the position under the title.
        Group {
            if textSize.isAccessibilitySize {
                lines
            } else {
                ViewThatFits(in: .horizontal) {
                    // The width decides, and never the title's length.
                    line.frame(minWidth: 680, idealWidth: 680, maxWidth: .infinity)
                    lines
                }
            }
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 10)
        .background(Color(.raised), ignoresSafeAreaEdges: [.bottom, .horizontal])
        .overlay(alignment: .top) { RowLine() }
    }

    private var line: some View {
        HStack(spacing: 20) {
            words.frame(maxWidth: .infinity, alignment: .leading)
            PositionBar(position: position).frame(maxWidth: 420)
            openButton
        }
    }

    private var lines: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 8) {
                words.frame(maxWidth: .infinity, alignment: .leading)
                openButton
            }
            PositionBar(position: position)
        }
    }

    /// Shortened, so that the bar keeps its height. The card shows the whole of a long title.
    private var words: some View {
        NowPlayingText(now: now).lineLimit(textSize.isAccessibilitySize ? 2 : 1)
    }

    @ViewBuilder private var openButton: some View {
        if let open {
            IconButton(label: openLabel, icon: .unfolded, kind: .soft, action: open)
        } else {
            IconButton(label: openLabel, icon: .unfolded, kind: .soft) {}.hidden()
        }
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
            // A wide window, folded and open.
            wide(false)
            wide(true)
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

extension MiniTransportSamples {
    private func wide(_ isOpen: Bool) -> some View {
        WideMiniTransport(
            now: .init(title: "Paper Lanterns", artist: "The Tin Sparrows", singer: "for Nina"),
            transport: Samples.transport(isPlaying: true), show: "Show controls", hide: "Hide controls",
            isOpen: .constant(isOpen), act: { _ in })
    }
}

struct PlayerBarSamples: View {
    var body: some View {
        VStack(spacing: 24) {
            bar(.init(title: "Paper Lanterns", artist: "The Tin Sparrows", singer: "for Nina"))
            bar(.init(
                    title: "Quando a Chuva Voltar Pela Janela da Cozinha e Molhar Todas as Partituras",
                    artist: "Orquestra Popular dos Amigos do Bairro de Cima",
                    singer: "para Maria Eduarda da Conceição"))
            bar(.init(title: "Rua Sem Fim", artist: "Banda Maré Alta"))
        }
        // To the edges, as on a screen.
        .padding(.horizontal, -16)
    }

    private func bar(_ now: NowPlaying) -> some View {
        PlayerBar(
            now: now,
            position: .init(fraction: 0.32, elapsed: "1:12", total: "3:43", label: "How much has played"),
            openLabel: "Show the player", open: {})
    }
}

#Preview("Folded, light") { MiniTransportSamples().sample(.light) }
#Preview("Folded, dark") { MiniTransportSamples().sample(.dark) }
#Preview("Folded, largest text") { MiniTransportSamples().sample(.largest) }
#Preview("Bar, light", traits: .landscapeLeft) { PlayerBarSamples().sample(.light) }
#Preview("Bar, dark", traits: .landscapeLeft) { PlayerBarSamples().sample(.dark) }
#Preview("Bar, largest text", traits: .landscapeLeft) { PlayerBarSamples().sample(.largest) }
#endif
