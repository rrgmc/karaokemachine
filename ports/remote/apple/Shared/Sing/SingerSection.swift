import KmRemoteNative
import SwiftUI

/// Setup's part about the people on this phone: who is singing, another singer, and what the phone may do.
struct SingerSection: View {
    @Environment(RemoteStore.self) private var store
    @State private var isNaming = false
    @State private var isAdding = false

    var body: some View {
        let words = store.words
        let name = store.singers?.singingAs ?? ""
        VStack(alignment: .leading, spacing: 14) {
            SectionTitle(text: words("singing-as"))
            if name.isEmpty || isNaming {
                // Folded away once there is a name, so that a stray tap does not edit it.
                OneFieldForm(
                    label: words("singer-name"), example: words("singer-placeholder"),
                    button: words("machine-save"), kind: .name, start: name
                ) { typed in
                    let isDone = await store.nameSinger(typed)
                    if isDone { isNaming = false }
                    return isDone
                }
            } else {
                HStack(spacing: 12) {
                    Text(verbatim: name).font(.headline).foregroundStyle(Color(.text))
                        .fixedSize(horizontal: false, vertical: true)
                    Spacer(minLength: 0)
                    Button { isNaming = true } label: { Text(verbatim: words("singer-change")) }
                        .buttonStyle(.remote(.plain, .field))
                        .accessibilityIdentifier("singer-change")
                }
            }
            SingerChooser()
            if store.singers?.singers.isEmpty == false {
                UnfoldingForm(title: words.addASinger, identifier: "singer-open", isOpen: $isAdding) {
                    OneFieldForm(
                        label: words.addASinger, example: words("singer-add-placeholder"),
                        button: words("singer-add-use"), kind: .name
                    ) { typed in
                        let isDone = await store.addSinger(typed)
                        if isDone { isAdding = false }
                        return isDone
                    }
                }
            }
        }
    }
}

/// What this phone may do, and the box for a code that raises it. A machine that is away takes no code, and
/// what it said last is not said as the present.
struct AccessSection: View {
    @Environment(RemoteStore.self) private var store
    /// Few guests ever type a code, and an open box reads as a step that everybody must take.
    @State private var isEntering = false

    var body: some View {
        let words = store.words
        if let access = store.access {
            let isPresent = !access.remembered && store.awayReason == nil
            VStack(alignment: .leading, spacing: 14) {
                VStack(alignment: .leading, spacing: 4) {
                    SectionTitle(text: words.accessLevel)
                    Text(verbatim: isPresent ? access.label : store.awayReason ?? words("reconnecting"))
                        .foregroundStyle(Color(isPresent ? .text : .textDim))
                        .fixedSize(horizontal: false, vertical: true)
                        .accessibilityIdentifier("access-level")
                }
                if !isPresent {
                    EmptyView()
                } else if access.level != access.room {
                    // An empty code takes back what a code gave.
                    Button { Task { _ = await store.enterCode("") } } label: {
                        Text(verbatim: words("native-code-forget"))
                    }
                    .buttonStyle(.remote(.plain, .field))
                    .accessibilityIdentifier("code-forget")
                } else if access.takesACode {
                    UnfoldingForm(title: words("access-code-open"), identifier: "code-open", isOpen: $isEntering) {
                        OneFieldForm(
                            label: words("access-code"), example: words("access-code-placeholder"),
                            button: words("access-code-use"), kind: .code
                        ) { code in
                            let isTaken = await store.enterCode(code)
                            if isTaken { isEntering = false }
                            return isTaken
                        }
                    }
                }
            }
        }
    }
}

/// Whom the `+` on a song asks for, on a phone that several people sing with. One singer needs no choice.
struct SingerChooser: View {
    @Environment(RemoteStore.self) private var store
    @Environment(\.dynamicTypeSize) private var textSize

    var body: some View {
        let words = store.words
        if let singers = store.singers?.singers, singers.count > 1 {
            let layout =
                textSize.isAccessibilitySize
                ? AnyLayout(VStackLayout(alignment: .leading, spacing: 4)) : AnyLayout(HStackLayout(spacing: 12))
            let current = singers.first(where: \.current)
            layout {
                Text(verbatim: words("singer-choose"))
                    .font(.label)
                    .foregroundStyle(Color(.textDim))
                    .accessibilityHidden(true)
                Menu {
                    Picker(words("singer-choose"), selection: choice(current?.id)) {
                        ForEach(singers, id: \.id) { Text(verbatim: $0.label).tag(Optional($0.id)) }
                    }
                    .pickerStyle(.inline)
                    .labelsHidden()
                } label: {
                    HStack(spacing: 6) {
                        Singer(name: current?.label ?? "–", color: current.map { Int($0.color) }).text
                        Mark(.folded, size: 14).foregroundStyle(Color(.textDim))
                    }
                }
                .menuStyle(.button)
                .menuIndicator(.hidden)
                .buttonStyle(.remote(.plain, .field))
                .accessibilityLabel(words("singer-choose"))
                .accessibilityValue(current?.label ?? "")
                .accessibilityIdentifier("singer-choose")
            }
        }
    }

    private func choice(_ current: Int64?) -> Binding<Int64?> {
        Binding { current } set: { id in
            if let id { Task { await store.chooseSinger(id) } }
        }
    }
}

/// A form that few people need, behind a button that says what it is for.
private struct UnfoldingForm<Form: View>: View {
    let title: String
    let identifier: String
    @Binding var isOpen: Bool
    @ViewBuilder let form: Form

    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Button {
                withAnimation(reduceMotion ? nil : .easeOut(duration: 0.2)) { isOpen.toggle() }
            } label: {
                HStack(spacing: 6) {
                    Text(verbatim: title)
                    Mark(isOpen ? .unfolded : .folded, size: 14)
                }
            }
            .buttonStyle(.remote(.plain, .field))
            .accessibilityIdentifier(identifier)
            if isOpen { form }
        }
    }
}

/// One box with its button beside it, or under it where the two do not fit.
private struct OneFieldForm: View {
    enum Kind { case name, code }

    let label: String
    let example: String
    let button: String
    let kind: Kind
    var start = ""
    /// Answers whether the box is done with, which empties it.
    let send: (String) async -> Bool

    @State private var text = ""
    @State private var isSending = false
    @FocusState private var isTyping: Bool
    @Environment(\.scroller) private var scroller
    @Namespace private var place

    var body: some View {
        ViewThatFits(in: .horizontal) {
            HStack(spacing: 8) {
                field.besideItsButton(160)
                submit
            }
            VStack(alignment: .leading, spacing: 8) {
                field
                submit
            }
        }
        .id(place)
        .onAppear { text = start }
        .onChange(of: isTyping) {
            guard isTyping else { return }
            Task {
                // The system brings the text above the keyboard, and leaves the button under it.
                try? await Task.sleep(for: .milliseconds(350))
                withAnimation { scroller?.scrollTo(place, anchor: .center) }
            }
        }
    }

    private var field: some View {
        let prompt = Text(verbatim: example).foregroundStyle(Color(.textDim))
        return Group {
            switch kind {
            case .name:
                TextField(label, text: $text, prompt: prompt)
                    #if os(iOS)
                    .textInputAutocapitalization(.words)
                    #endif
            case .code:
                SecureField(label, text: $text, prompt: prompt)
            }
        }
        .focused($isTyping)
        .submitLabel(.done)
        .onSubmit(act)
        .fieldBox()
        .accessibilityLabel(label)
        .accessibilityIdentifier(kind == .name ? "singer-name" : "access-code")
    }

    private var submit: some View {
        Button(action: act) { Text(verbatim: button) }
            .buttonStyle(.remote(.main, .field))
            .disabled(isSending)
    }

    private func act() {
        guard !isSending else { return }
        isSending = true
        Task {
            let isDone = await send(text)
            // A code is never shown, so one that was refused cannot be corrected, only typed again.
            if isDone || kind == .code { text = "" }
            isSending = false
        }
    }
}
