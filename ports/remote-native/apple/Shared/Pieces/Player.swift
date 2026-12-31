import SwiftUI

/// Everything that the player's controls can ask for. One closure takes them all, and returns when
/// the machine has answered.
enum PlayerAction: Equatable {
    case play, pause, restart, skip, stop
    case keyDown, keyUp, keyReset
    case tempoDown, tempoUp, tempoReset
    /// From 0 to 100.
    case volume(Int)
    case melody(Bool)
    case demo
}

typealias PlayerHandler = @MainActor (PlayerAction) async -> Void

/// What is on, as every player view shows it.
struct NowPlaying: Equatable {
    /// The song's title, or the sentence for no song.
    let title: String
    var artist: String?
    /// The whole phrase, such as `for Nina`.
    var singer: String?
    /// A line of less weight, such as the hint under a demo song.
    var hint: String?
    /// A line that somebody has to see, such as the player being away.
    var warning: String?
}

/// How far the song is.
struct Position: Equatable {
    /// From 0 to 1.
    let fraction: Double
    /// `--:--` for a time that is not known.
    let elapsed: String
    let total: String
    /// What the bar is, for VoiceOver.
    let label: String
}

struct NowPlayingText: View {
    let now: NowPlaying
    var alignment = HorizontalAlignment.leading
    var titleFont = Font.headline

    var body: some View {
        VStack(alignment: alignment, spacing: 2) {
            Text(verbatim: now.title)
                .font(titleFont)
                .foregroundStyle(Color(.text))
            if let artist = now.artist {
                Text(verbatim: artist).foregroundStyle(Color(.textDim))
            }
            if let singer = now.singer {
                Text(verbatim: singer).foregroundStyle(Color(.now)).fontWeight(.medium)
            }
            if let hint = now.hint {
                Text(verbatim: hint).foregroundStyle(Color(.textDim))
            }
            if let warning = now.warning {
                Text(verbatim: warning).foregroundStyle(Color(.now))
            }
        }
        .font(.label)
        .multilineTextAlignment(alignment == .center ? .center : .leading)
        .accessibilityElement(children: .combine)
    }
}

struct PositionBar: View {
    let position: Position

    var body: some View {
        VStack(spacing: 4) {
            GeometryReader { space in
                Capsule().fill(Color(.divider))
                    .overlay(alignment: .leading) {
                        Capsule().fill(Color(.nowMark))
                            .frame(width: space.size.width * min(max(position.fraction, 0), 1))
                    }
                    .clipShape(.capsule)
            }
            .frame(height: 6)
            HStack {
                Text(verbatim: position.elapsed)
                Spacer()
                Text(verbatim: position.total)
            }
            .font(.caption.monospacedDigit())
            .foregroundStyle(Color(.textDim))
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(position.label)
        .accessibilityValue("\(position.elapsed) / \(position.total)")
    }
}

/// Everything on the *Now* tab: the song, how far it is, and the controls that change how it sounds.
///
/// A control that this phone may not use is left out of the model, and is not drawn. One that the song
/// refuses is drawn and disabled, with the reason.
struct PlayerCard: View {
    struct Step: Equatable {
        let label: String
        /// Such as `+2` or `95%`.
        let value: String
        let down: String
        let up: String
        let reset: String
        var unavailable: String?
    }

    struct Volume: Equatable {
        let label: String
        /// What VoiceOver says for it, where the label is short for something.
        var spoken: String?
        /// From 0 to 100.
        let value: Int
        var unavailable: String?
    }

    struct Melody: Equatable {
        let label: String
        let isOn: Bool
        var unavailable: String?
    }

    /// The offer to play something while nobody sings.
    struct Demo: Equatable {
        let label: String
        let button: String
        var unavailable: String?
    }

    struct Model: Equatable {
        let now: NowPlaying
        let position: Position
        var demo: Demo?
        var key: Step?
        var tempo: Step?
        var volume: Volume?
        var melody: Melody?
        /// Why the key, the tempo and the melody do nothing now, with no song on. The card's title shows it,
        /// so this is for VoiceOver alone.
        var noSong: String?
    }

    let model: Model
    let act: PlayerHandler

    var body: some View {
        VStack(spacing: 0) {
            VStack(spacing: 14) {
                NowPlayingText(now: model.now, alignment: .center, titleFont: .title2.weight(.semibold))
                PositionBar(position: model.position)
            }
            .padding(.bottom, 14)
            if let demo = model.demo {
                ControlRow(label: demo.label, unavailable: demo.unavailable) {
                    Button { send(.demo) } label: { Text(verbatim: demo.button) }
                        .buttonStyle(.remote(.soft))
                }
            }
            if let key = model.key {
                StepRow(step: key, down: { send(.keyDown) }, up: { send(.keyUp) }, reset: { send(.keyReset) })
                    .needsSong(model.noSong)
            }
            if let tempo = model.tempo {
                StepRow(
                    step: tempo, down: { send(.tempoDown) }, up: { send(.tempoUp) },
                    reset: { send(.tempoReset) }
                )
                .needsSong(model.noSong)
            }
            if let volume = model.volume {
                VolumeRow(volume: volume, act: act)
            }
            if let melody = model.melody {
                MelodyRow(melody: melody, act: act).needsSong(model.noSong)
            }
        }
    }

    private func send(_ action: PlayerAction) {
        Task { await act(action) }
    }
}

extension View {
    @ViewBuilder fileprivate func needsSong(_ reason: String?) -> some View {
        if let reason { disabled(true).accessibilityHint(reason) } else { self }
    }
}

/// A name, and its control at the other end, or under it where the two do not fit on one line.
private struct ControlRow<Control: View>: View {
    let label: String
    let unavailable: String?
    @ViewBuilder let control: Control

    var body: some View {
        VStack(spacing: 0) {
            RowLine()
            ViewThatFits(in: .horizontal) {
                HStack(spacing: 12) {
                    ControlLabel(text: label).fixedSize()
                    Spacer(minLength: 0)
                    // At its own width, or the row would break a short word to fit.
                    control.fixedSize()
                }
                VStack(alignment: .leading, spacing: 4) {
                    ControlLabel(text: label)
                    control
                }
            }
            .frame(maxWidth: .infinity, minHeight: touchTarget, alignment: .leading)
            .unavailable(unavailable)
            .padding(.vertical, 6)
        }
    }
}

private struct ControlLabel: View {
    let text: String

    var body: some View {
        Text(verbatim: text).font(.body.weight(.medium)).foregroundStyle(Color(.text))
    }
}

/// Minus, value and plus in one pill, with the way back beside it.
private struct StepRow: View {
    let step: PlayerCard.Step
    let down: () -> Void
    let up: () -> Void
    let reset: () -> Void

    @ScaledMetric private var valueWidth = besideText(52)

    var body: some View {
        ControlRow(label: step.label, unavailable: step.unavailable) {
            ViewThatFits(in: .horizontal) {
                HStack(spacing: 8) {
                    back
                    stepper
                }
                VStack(alignment: .leading, spacing: 4) {
                    stepper
                    back
                }
            }
        }
    }

    private var back: some View {
        Button(action: reset) { Text(verbatim: step.reset).font(.detail.weight(.semibold)) }
            .buttonStyle(.remote(.plain))
            .accessibilityLabel("\(step.label), \(step.reset)")
    }

    /// **The app's own, and not the system's `Stepper`**, whose two halves are 47 by 32 points and
    /// which has no room for the value.
    private var stepper: some View {
        HStack(spacing: 0) {
            side(.minus, step.down, down)
            StepValue(text: step.value)
                .frame(minWidth: valueWidth)
                .accessibilityLabel(step.label)
                .accessibilityValue(step.value)
            side(.plus, step.up, up)
        }
        .background(Color(.surface), in: .capsule)
    }

    private func side(_ icon: ImageResource, _ label: String, _ action: @escaping () -> Void) -> some View {
        Button(action: action) { Mark(icon) }
            .buttonStyle(StepButtonStyle())
            .accessibilityLabel(label)
            // Said again after each press, so nobody has to go and look for it.
            .accessibilityValue(step.value)
            .help(label)
    }
}

/// The value between the two buttons, dimmed with them.
private struct StepValue: View {
    let text: String

    @Environment(\.isEnabled) private var isEnabled

    var body: some View {
        Text(verbatim: text)
            .font(.body.weight(.semibold).monospacedDigit())
            .foregroundStyle(Color(.text))
            .fixedSize()
            .opacity(isEnabled ? 1 : 0.4)
    }
}

/// A white disc on the pill. In the dark set it is the tint of any other button.
private struct StepButtonStyle: ButtonStyle {
    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.colorScheme) private var colorScheme
    @ScaledMetric private var side = besideText(38)

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .foregroundStyle(Color(.actionText))
            .frame(width: min(side, 64), height: min(side, 64))
            .background(
                Color(configuration.isPressed ? .actionSoftPressed : colorScheme == .dark ? .actionSoft : .raised),
                in: .circle)
            .pointed(in: .circle)
            .shadow(color: .black.opacity(0.18), radius: 1.5, y: 1)
            .opacity(isEnabled ? 1 : 0.4)
            .frame(minWidth: touchTarget, minHeight: touchTarget)
            .contentShape(.rect)
    }
}

private struct VolumeRow: View {
    let volume: PlayerCard.Volume
    let act: PlayerHandler

    /// Where the finger has it. The machine's own updates must not pull the slider from under it.
    @State private var draft: Double?
    @State private var isDragging = false
    /// Counts the levels sent, so that only the answer to the last one gives the slider back.
    @State private var sent = 0

    @Environment(\.dynamicTypeSize) private var textSize

    var body: some View {
        VStack(spacing: 0) {
            RowLine()
            let layout =
                textSize.isAccessibilitySize
                ? AnyLayout(VStackLayout(alignment: .leading, spacing: 0))
                : AnyLayout(HStackLayout(spacing: 12))
            layout {
                ControlLabel(text: volume.label).accessibilityHidden(true)
                Slider(value: value, in: 0...100) { Text(verbatim: volume.spoken ?? volume.label) } onEditingChanged: {
                    isDragging = $0
                    if !isDragging { commit() }
                }
                .labelsHidden()
                .tint(Color(.action))
                .accessibilityValue(shown)
                .frame(minHeight: touchTarget)
                Text(verbatim: shown)
                    .font(.body.weight(.semibold).monospacedDigit())
                    .foregroundStyle(Color(.text))
                    .accessibilityHidden(true)
            }
            .unavailable(volume.unavailable)
            .padding(.vertical, 6)
        }
    }

    private var value: Binding<Double> {
        Binding {
            draft ?? Double(volume.value)
        } set: {
            draft = $0
            // VoiceOver moves the slider with no drag around it.
            if !isDragging { commit() }
        }
    }

    /// Steps of five, as the machine's other remotes take. A slider with a `step` would draw a mark at
    /// each one.
    private var level: Int { Int(((draft ?? Double(volume.value)) / 5).rounded()) * 5 }

    private var shown: String { (draft == nil ? volume.value : level).formatted(.percent) }

    private func commit() {
        guard draft != nil else { return }
        let level = level
        sent += 1
        let mine = sent
        Task {
            await act(.volume(level))
            if !isDragging, mine == sent { draft = nil }
        }
    }
}

private struct MelodyRow: View {
    let melody: PlayerCard.Melody
    let act: PlayerHandler

    /// The new position while the machine has not answered yet.
    @State private var pending: Bool?

    var body: some View {
        VStack(spacing: 0) {
            RowLine()
            Toggle(isOn: isOn) {
                ControlLabel(text: melody.label)
                    .frame(maxWidth: .infinity, minHeight: touchTarget, alignment: .leading)
                    .contentShape(.rect)
                    // The words press the switch as well, so the target is the whole row.
                    .onTapGesture { isOn.wrappedValue.toggle() }
            }
            .toggleStyle(.switch)
            // One press at a time: the machine has a switch and no *on*.
            .allowsHitTesting(pending == nil)
            // Amber, because it is on now.
            .tint(Color(.nowMark))
            .unavailable(melody.unavailable)
            .padding(.vertical, 6)
        }
    }

    private var isOn: Binding<Bool> {
        Binding {
            pending ?? melody.isOn
        } set: { on in
            pending = on
            Task {
                await act(.melody(on))
                pending = nil
            }
        }
    }
}

#if DEBUG
struct PlayerSamples: View {
    var body: some View {
        VStack(spacing: 32) {
            LivePlayer()
            // A video song, in Portuguese: three controls that it refuses, each with its reason.
            PlayerCard(
                model: .init(
                    now: .init(
                        title: "Quando a Chuva Voltar Pela Janela da Cozinha e Molhar Todas as Partituras",
                        artist: "Orquestra Popular dos Amigos do Bairro de Cima",
                        singer: "para Maria Eduarda da Conceição"),
                    position: .init(fraction: 0.05, elapsed: "0:31", total: "11:07", label: "Quanto da música já tocou"),
                    key: .init(
                        label: "Tom", value: "0", down: "Descer tom", up: "Subir tom", reset: "redefinir",
                        unavailable: "O tom não muda em uma música em vídeo."),
                    tempo: .init(
                        label: "Ritmo", value: "100%", down: "Mais devagar", up: "Mais rápido",
                        reset: "redefinir", unavailable: "O ritmo não muda em uma música em vídeo."),
                    volume: .init(label: "Música", value: 80),
                    melody: .init(
                        label: "Melodia guia", isOn: false,
                        unavailable: "Não foi possível encontrar a melodia guia nesta música.")),
                act: { _ in })
            PlayerCard(
                model: .init(
                    now: .init(title: "Nothing playing", warning: "The karaoke player is not connected."),
                    position: .init(fraction: 0, elapsed: "--:--", total: "--:--", label: "How much has played"),
                    demo: .init(label: "Demo song", button: "Play something"),
                    key: .init(label: "Key", value: "0", down: "Key down", up: "Key up", reset: "reset"),
                    volume: .init(label: "Music", value: 80), noSong: "Nothing is playing."),
                act: { _ in })
        }
    }
}

/// A card that answers, so that every control can be tried.
private struct LivePlayer: View {
    @State private var key = -2
    @State private var tempo = 100
    @State private var volume = 80
    @State private var melody = true

    var body: some View {
        PlayerCard(
            model: .init(
                now: .init(title: "Paper Lanterns", artist: "The Tin Sparrows", singer: "for Nina"),
                position: .init(fraction: 0.32, elapsed: "1:12", total: "3:43", label: "How much has played"),
                key: .init(
                    label: "Key", value: key > 0 ? "+\(key)" : "\(key)", down: "Key down", up: "Key up",
                    reset: "reset"),
                tempo: .init(
                    label: "Tempo", value: "\(tempo)%", down: "Slower", up: "Faster", reset: "reset"),
                volume: .init(label: "Music", value: volume),
                melody: .init(label: "Guide melody", isOn: melody)),
            act: { action in
                switch action {
                case .keyDown: key -= 1
                case .keyUp: key += 1
                case .keyReset: key = 0
                case .tempoDown: tempo -= 5
                case .tempoUp: tempo += 5
                case .tempoReset: tempo = 100
                case .volume(let level): volume = level
                case .melody(let on): melody = on
                case .play, .pause, .restart, .skip, .stop, .demo: break
                }
            })
    }
}

#Preview("Light") { PlayerSamples().sample(.light) }
#Preview("Dark") { PlayerSamples().sample(.dark) }
#Preview("Largest text") { PlayerSamples().sample(.largest) }
#endif
