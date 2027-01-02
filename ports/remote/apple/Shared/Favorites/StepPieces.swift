import SwiftUI

/// One of the few things that a step offers, as wide as the screen. It is the face alone: a button, a
/// link or a share button goes around it.
struct BigChoice: View {
    let icon: ImageResource
    let name: String
    let detail: String

    @Environment(\.dynamicTypeSize) private var textSize

    var body: some View {
        HStack(spacing: 14) {
            Mark(icon, size: 24).foregroundStyle(Color(.action))
            VStack(alignment: .leading, spacing: 2) {
                Text(verbatim: name).font(.headline).foregroundStyle(Color(.text))
                Text(verbatim: detail).font(.detail).foregroundStyle(Color(.textDim))
            }
            .multilineTextAlignment(.leading)
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)
            if !textSize.isAccessibilitySize {
                Mark(.right, size: 16).foregroundStyle(Color(.textDim))
            }
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 14)
        .background(Color(.surface), in: .rect(cornerRadius: 16))
        .contentShape(.rect(cornerRadius: 16))
        .accessibilityElement(children: .combine)
    }
}

#if os(macOS)
/// The title of a step and the way back. A sheet on a Mac has no title bar, so the system shows neither.
struct StepHead: View {
    let title: String
    /// What VoiceOver says for the button.
    let label: String
    let isFirst: Bool
    let back: () -> Void

    var body: some View {
        HStack(spacing: 8) {
            if !isFirst { IconButton(label: label, icon: .left, action: back) }
            Text(verbatim: title)
                .font(.title3.weight(.semibold))
                .foregroundStyle(Color(.text))
                .accessibilityAddTraits(.isHeader)
        }
        .frame(minHeight: touchTarget)
    }
}
#endif

/// What a step did or read, beside a green check.
struct Outcome: View {
    let name: String?
    let detail: String

    @ScaledMetric private var side: CGFloat = 40

    var body: some View {
        HStack(spacing: 14) {
            Mark(.check, size: 20)
                .foregroundStyle(Color(.good))
                .frame(width: min(side, 64), height: min(side, 64))
                .background(Color(.goodSoft), in: .circle)
            VStack(alignment: .leading, spacing: 2) {
                if let name {
                    Text(verbatim: name).font(.title3.weight(.semibold)).foregroundStyle(Color(.text))
                }
                Text(verbatim: detail).font(.label).foregroundStyle(Color(.textDim))
            }
            .fixedSize(horizontal: false, vertical: true)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .accessibilityElement(children: .combine)
    }
}

/// A sentence between the controls of a step.
struct StepNote: View {
    let text: String
    /// For the reason that nothing happened.
    var isWarning = false

    var body: some View {
        Text(verbatim: text)
            .font(.label)
            .foregroundStyle(Color(isWarning ? .alert : .textDim))
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// The way for whoever cannot take the ordinary one. It is folded until somebody asks for it.
struct Fallback<Content: View>: View {
    let title: String
    @Binding var isOpen: Bool
    @ViewBuilder let content: Content

    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Button {
                withAnimation(reduceMotion ? nil : .easeOut(duration: 0.2)) { isOpen.toggle() }
            } label: {
                HStack(spacing: 6) {
                    Text(verbatim: title)
                    Mark(isOpen ? .unfolded : .folded, size: 14)
                }
            }
            .buttonStyle(.remote(.plain, .field))
            .accessibilityIdentifier("fallback")
            if isOpen { content }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// A box for a long text that somebody pastes, and the button that reads it.
struct PasteBox: View {
    let hint: String
    let button: String
    /// Why the last text was refused.
    var problem: String?
    /// The text stays in the box, so one that is refused can be corrected.
    let send: (String) -> Void

    @State private var text = ""
    @FocusState private var isTyping: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            StepNote(text: hint)
            TextEditor(text: $text)
                .focused($isTyping)
                .font(.detail.monospaced())
                .foregroundStyle(Color(.text))
                .scrollContentBackground(.hidden)
                .autocorrectionDisabled()
                #if os(iOS)
                .textInputAutocapitalization(.never)
                #endif
                .padding(8)
                .frame(height: 120)
                .background(Color(.surface), in: .rect(cornerRadius: 12))
                .overlay(RoundedRectangle(cornerRadius: 12).strokeBorder(Color(.divider)))
                .accessibilityLabel(hint)
                .accessibilityIdentifier("paste-box")
            if let problem { StepNote(text: problem, isWarning: true) }
            Button {
                // The keyboard would cover the answer.
                isTyping = false
                send(text)
            } label: {
                Text(verbatim: button)
            }
            .buttonStyle(.remote(.main, .field))
            .disabled(text.isEmpty)
            .accessibilityIdentifier("paste-send")
        }
    }
}

extension View {
    /// The column that every step stands in.
    func stepColumn() -> some View {
        frame(maxWidth: 560, alignment: .leading)
            .padding(16)
            .frame(maxWidth: .infinity)
    }
}

#if DEBUG
struct StepSamples: View {
    @State private var isOpen = true

    var body: some View {
        VStack(alignment: .leading, spacing: 20) {
            BigChoice(icon: .send, name: "Send", detail: "Show a code for the other device to read")
            BigChoice(
                icon: .upload, name: "Restaurar de um arquivo",
                detail: "Adicionar às suas favoritas o que há em um backup salvo")
            Outcome(name: "Songs that everybody at the table knows by heart", detail: "18 songs added, 4 already here")
            Outcome(name: nil, detail: "12 músicas")
            StepNote(text: "Songs are only added, never removed, and scanning the same code twice does nothing.")
            StepNote(text: "That code is damaged. Scan or copy it again.", isWarning: true)
            Fallback(title: "Can't scan it?", isOpen: $isOpen) {
                PasteBox(
                    hint: "Paste the text shown under the code on the other device.", button: "Continue",
                    send: { _ in })
            }
        }
    }
}

#Preview("Light") { StepSamples().sample(.light) }
#Preview("Dark") { StepSamples().sample(.dark) }
#Preview("Largest text") { StepSamples().sample(.largest) }
#endif
