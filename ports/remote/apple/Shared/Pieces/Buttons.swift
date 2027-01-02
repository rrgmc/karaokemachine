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

extension ButtonKind {
    fileprivate func ground(isPressed: Bool) -> Color {
        switch self {
        case .main: Color(isPressed ? .actionPressed : .action)
        case .soft: Color(isPressed ? .actionSoftPressed : .actionSoft)
        case .plain: Color(isPressed ? .surfacePressed : .surface)
        case .now: Color(isPressed ? .nowSoftPressed : .nowSoft)
        case .destructive: Color(isPressed ? .alertSoftPressed : .alertSoft)
        }
    }

    fileprivate var ink: Color {
        switch self {
        case .main: Color(.onAction)
        case .soft: Color(.actionText)
        case .plain: Color(.textDim)
        case .now: Color(.now)
        case .destructive: Color(.alert)
        }
    }

    /// A mark may be brighter than a word.
    fileprivate var markInk: Color { self == .now ? Color(.nowMark) : ink }
}

/// The outline of a button with words. One with an icon alone is a `RoundButtonStyle`.
enum ButtonForm {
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
            .foregroundStyle(kind.ink)
            .padding(.horizontal, sidePadding)
            .padding(.vertical, form == .tile ? 10 : 4)
            .frame(minWidth: side, maxWidth: isWide ? .infinity : nil, minHeight: side)
            .background(kind.ground(isPressed: isPressed), in: shape)
            .pointed(in: shape)
            .opacity(isEnabled ? 1 : 0.4)
            .scaleEffect(isPressed && !reduceMotion ? 0.95 : 1)
            .animation(.easeOut(duration: 0.1), value: isPressed)
            // The button is drawn smaller than the area that answers a finger.
            .frame(minWidth: touchTarget, minHeight: touchTarget)
            .contentShape(.rect)
    }

    private var isWide: Bool { form == .tile || form == .wide }

    private var sidePadding: CGFloat {
        switch form {
        case .tile: 4
        case .pill, .field, .wide: 14
        }
    }

    private var shape: AnyShape {
        switch form {
        case .pill: AnyShape(.capsule)
        case .field, .wide: AnyShape(.rect(cornerRadius: 12))
        case .tile: AnyShape(.rect(cornerRadius: 16))
        }
    }
}

/// An icon alone, in a circle.
///
/// **It has one size at every size of the text.** A mark in a circle is as easy to find at any of them, and
/// larger ones on every row push the words of the song away.
struct RoundButtonStyle: ButtonStyle {
    var kind = ButtonKind.plain

    func makeBody(configuration: Configuration) -> some View {
        RoundButtonFace(kind: kind, isPressed: configuration.isPressed) { configuration.label }
    }
}

extension ButtonStyle where Self == RoundButtonStyle {
    static func round(_ kind: ButtonKind) -> RoundButtonStyle { RoundButtonStyle(kind: kind) }
}

/// What a round button looks like. **It is on every row of a long list several times**, so it measures nothing.
struct RoundButtonFace<Label: View>: View {
    let kind: ButtonKind
    let isPressed: Bool
    @ViewBuilder let label: Label

    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        // Blue means that it can be pressed, so one that cannot is gray.
        let kind = isEnabled ? kind : .plain
        label
            .foregroundStyle(kind.markInk)
            .frame(width: circleSide, height: circleSide)
            .background(kind.ground(isPressed: isPressed), in: .circle)
            .pointed(in: .circle)
            .opacity(isEnabled ? 1 : 0.5)
            .scaleEffect(isPressed && !reduceMotion ? 0.95 : 1)
            .animation(.easeOut(duration: 0.1), value: isPressed)
            // The button is drawn smaller than the area that answers a finger.
            .frame(width: touchTarget, height: touchTarget)
            .contentShape(.rect)
    }
}

/// The icon in a round button, which keeps its size as the button does.
struct ButtonMark: View {
    let icon: ImageResource

    init(_ icon: ImageResource) { self.icon = icon }

    var body: some View {
        Image(icon)
            .resizable()
            .scaledToFit()
            .frame(width: besideText(20), height: besideText(20))
            .accessibilityHidden(true)
    }
}

/// A round button that is an icon alone. `label` is what VoiceOver says, and what a pointer shows.
struct IconButton: View {
    let label: String
    let icon: ImageResource
    var kind: ButtonKind = .plain
    /// Why it can do nothing now, or none.
    var unavailable: String?
    let action: () -> Void

    var body: some View {
        Button(action: action) { ButtonMark(icon) }
            .buttonStyle(.round(kind))
            .disabled(unavailable != nil)
            .accessibilityLabel(label)
            .accessibilityHint(unavailable ?? "")
            .help(unavailable ?? label)
    }
}

/// One of a row's actions, as a button of the row. VoiceOver reads why it can do nothing now.
struct ActionButton: View {
    let action: RowAction
    /// What VoiceOver says, where the title alone does not say which row it is on.
    var spoken: String?

    var body: some View {
        Button(action: action.perform) { if let icon = action.icon { ButtonMark(icon) } }
            .buttonStyle(.round(action.isDestructive ? .destructive : .soft))
            .disabled(!action.isEnabled || action.unavailable != nil)
            .accessibilityLabel(spoken ?? action.title)
            .accessibilityHint(action.unavailable ?? "")
            .help(action.unavailable ?? action.title)
    }
}

/// The ⋯ over a list, which shows the extra buttons on every row at once and hides them again. Amber says
/// that it is on.
struct ExtraSwitch: View {
    let label: String
    @Binding var isOn: Bool

    var body: some View {
        Button { isOn.toggle() } label: {
            ButtonMark(.more)
                .foregroundStyle(Color(isOn ? .nowMark : .textDim))
                .frame(width: circleSide, height: circleSide)
                .background(Color(isOn ? .nowSoft : .surface), in: .rect(cornerRadius: 12))
                .pointed(in: .rect(cornerRadius: 12))
                .frame(width: touchTarget, height: touchTarget)
                .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(label)
        .accessibilityAddTraits(isOn ? [.isToggle, .isSelected] : .isToggle)
        .accessibilityIdentifier("extra-switch")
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
                    round(kind, pressed: false)
                    round(kind, pressed: true)
                    round(kind, pressed: false).disabled(true)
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

    private func round(_ kind: ButtonKind, pressed: Bool) -> some View {
        RoundButtonFace(kind: kind, isPressed: pressed) { ButtonMark(icon(kind)) }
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
