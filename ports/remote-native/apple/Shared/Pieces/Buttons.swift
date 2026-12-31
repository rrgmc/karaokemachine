import SwiftUI

/// What a button is for, which decides its color.
enum ButtonKind: CaseIterable {
    /// The one main action of a row or a screen: filled blue.
    case main
    /// An action on what the button stands beside: a blue tint.
    case soft
    /// Everything else: gray, so that the filled one is seen.
    case plain
    /// A switch that is on, such as the star of a favorite: amber.
    case now
    /// It removes or ends something: red.
    case destructive
}

/// The outline of a button.
enum ButtonForm {
    /// Round around an icon.
    case round
    /// A pill around a word.
    case pill
    /// The shape of a field, for a button beside one, and for a menu.
    case field
    /// An icon over its name, as wide as it may be.
    case tile
    /// `field`, as wide as it may be: the one button of a screen.
    case wide
}

struct RemoteButtonStyle: ButtonStyle {
    var kind: ButtonKind = .soft
    var form: ButtonForm = .pill

    func makeBody(configuration: Configuration) -> some View {
        RemoteButtonFace(kind: kind, form: form, isPressed: configuration.isPressed) {
            configuration.label
        }
    }
}

extension ButtonStyle where Self == RemoteButtonStyle {
    static func remote(_ kind: ButtonKind, _ form: ButtonForm = .pill) -> RemoteButtonStyle {
        RemoteButtonStyle(kind: kind, form: form)
    }
}

/// What a button looks like. It is apart from the style so that the gallery can draw the pressed look.
struct RemoteButtonFace<Label: View>: View {
    let kind: ButtonKind
    let form: ButtonForm
    let isPressed: Bool
    @ViewBuilder let label: Label

    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @ScaledMetric private var side = besideText(36)

    var body: some View {
        label
            .font(form == .tile ? .caption.weight(.semibold) : .label.weight(.semibold))
            .multilineTextAlignment(.center)
            .foregroundStyle(ink)
            .padding(.horizontal, sidePadding)
            .padding(.vertical, form == .tile ? 10 : 4)
            .frame(minWidth: visibleSide, maxWidth: isWide ? .infinity : nil, minHeight: visibleSide)
            .background(tint, in: shape)
            .pointed(in: shape)
            .opacity(isEnabled ? 1 : 0.4)
            .scaleEffect(isPressed && !reduceMotion ? 0.95 : 1)
            .animation(.easeOut(duration: 0.1), value: isPressed)
            // The button is drawn smaller than the area that answers a finger.
            .frame(minWidth: touchTarget, minHeight: touchTarget)
            .contentShape(.rect)
    }

    /// The circle stops growing where its icon does.
    private var visibleSide: CGFloat { min(side, 64) }

    private var isWide: Bool { form == .tile || form == .wide }

    private var sidePadding: CGFloat {
        switch form {
        case .round: 0
        case .tile: 4
        case .pill, .field, .wide: 14
        }
    }

    private var shape: AnyShape {
        switch form {
        case .round, .pill: AnyShape(.capsule)
        case .field, .wide: AnyShape(.rect(cornerRadius: 12))
        case .tile: AnyShape(.rect(cornerRadius: 16))
        }
    }

    private var tint: Color {
        switch kind {
        case .main: Color(isPressed ? .actionPressed : .action)
        case .soft: Color(isPressed ? .actionSoftPressed : .actionSoft)
        case .plain: Color(isPressed ? .surfacePressed : .surface)
        case .now: Color(isPressed ? .nowSoftPressed : .nowSoft)
        case .destructive: Color(isPressed ? .alertSoftPressed : .alertSoft)
        }
    }

    private var ink: Color {
        switch kind {
        case .main: Color(.onAction)
        case .soft: Color(.actionText)
        case .plain: Color(.textDim)
        // A mark may be brighter than a word.
        case .now: Color(form == .round ? .nowMark : .now)
        case .destructive: Color(.alert)
        }
    }
}

/// A round button that is an icon alone. `label` is what VoiceOver says, and what a pointer shows.
struct IconButton: View {
    let label: String
    let icon: ImageResource
    var kind: ButtonKind = .plain
    let action: () -> Void

    var body: some View {
        Button(action: action) { Mark(icon) }
            .buttonStyle(.remote(kind, .round))
            .accessibilityLabel(label)
            .help(label)
    }
}

extension View {
    /// Disables a control that the song or the machine refuses, and says why under it.
    ///
    /// The control stays in its place. One that came and went with each song would have no visible
    /// cause. With no reason, nothing changes.
    func unavailable(_ reason: String?) -> some View {
        modifier(Unavailable(reason: reason))
    }
}

private struct Unavailable: ViewModifier {
    let reason: String?

    func body(content: Content) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            content
                .disabled(reason != nil)
                .accessibilityHint(reason ?? "")
            if let reason {
                Text(reason)
                    .font(.detail)
                    .foregroundStyle(Color(.textDim))
                    .fixedSize(horizontal: false, vertical: true)
                    // The control's hint says it already.
                    .accessibilityHidden(true)
            }
        }
    }
}

#if DEBUG
struct ButtonSamples: View {
    var body: some View {
        VStack(alignment: .leading, spacing: 20) {
            ForEach(ButtonKind.allCases, id: \.self) { kind in
                FlowLayout(spacing: 12) {
                    face(kind, .pill, pressed: false) { Text(verbatim: "Adicionar") }
                    face(kind, .pill, pressed: true) { Text(verbatim: "Pressed") }
                    face(kind, .pill, pressed: false) { Text(verbatim: "Disabled") }.disabled(true)
                    face(kind, .round, pressed: false) { Mark(icon(kind)) }
                    face(kind, .round, pressed: true) { Mark(icon(kind)) }
                    face(kind, .round, pressed: false) { Mark(icon(kind)) }.disabled(true)
                }
            }
            Button(action: {}) { Text(verbatim: "Play something") }
                .buttonStyle(.remote(.soft))
                .unavailable("The queue is not empty, so the machine plays the next song.")
            Button(action: {}) { Text(verbatim: "Procurar a máquina outra vez") }
                .buttonStyle(.remote(.main, .wide))
        }
    }

    private func face<Label: View>(
        _ kind: ButtonKind, _ form: ButtonForm, pressed: Bool, @ViewBuilder label: () -> Label
    ) -> some View {
        RemoteButtonFace(kind: kind, form: form, isPressed: pressed, label: label)
    }

    private func icon(_ kind: ButtonKind) -> ImageResource {
        switch kind {
        case .main: .plus
        case .soft: .person
        case .plain: .star
        case .now: .starOn
        case .destructive: .close
        }
    }
}

#Preview("Light") { ButtonSamples().sample(.light) }
#Preview("Dark") { ButtonSamples().sample(.dark) }
#Preview("Largest text") { ButtonSamples().sample(.largest) }
#endif
