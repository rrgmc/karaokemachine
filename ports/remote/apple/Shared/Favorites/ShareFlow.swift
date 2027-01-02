import KmRemoteNative
import SwiftUI

/// The steps of a share, over the folder that it is about. The ✕ is on every one of them, because they
/// run several deep.
struct ShareFlow: View {
    @State private var model: ShareModel

    @Environment(RemoteStore.self) private var store
    @Environment(\.dismiss) private var dismiss

    /// `path` is for a picture of a later step.
    init(folder: Int64, name: String, store: RemoteStore, path: [ShareModel.Step] = []) {
        let model = ShareModel(folder: folder, name: name, store: store)
        model.path = path
        _model = State(initialValue: model)
    }

    var body: some View {
        let words = store.words
        NavigationStack(path: $model.path) {
            step(words("share-title", folder)) { start }
                .navigationDestination(for: ShareModel.Step.self) { step in
                    switch step {
                    case .send: self.step(words("share-send")) { ShareSend(model: model) }
                    case .receive: self.step(words("share-receive")) { ShareReceive(model: model) }
                    case .confirm: self.step(words("share-receive")) { confirm }
                    case .done: self.step(words("share-receive")) { done }
                    }
                }
        }
        #if os(macOS)
        .frame(minWidth: 420, minHeight: 560)
        #endif
    }

    private var folder: [String: WordValue] { ["folder": .text(text: model.name)] }

    private func step(_ title: String, @ViewBuilder content: () -> some View) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                #if os(macOS)
                StepHead(title: title, label: store.words("native-back"), isFirst: model.path.isEmpty) {
                    _ = model.path.popLast()
                }
                #endif
                content()
            }
            .stepColumn()
        }
        .scrollDismissesKeyboard(.interactively)
        .background(Color(.screen))
        .navigationTitle(Text(verbatim: title))
        #if os(iOS)
        .navigationBarTitleDisplayMode(.inline)
        #endif
        .toolbar {
            ToolbarItem(placement: Self.closing) {
                Button { dismiss() } label: {
                    #if os(macOS)
                    Text(verbatim: store.words("folder-close"))
                    #else
                    Mark(.close)
                    #endif
                }
                .accessibilityLabel(store.words("folder-close"))
                .accessibilityIdentifier("share-close")
            }
        }
    }

    /// Away from the button back, which every step but the first has.
    private static var closing: ToolbarItemPlacement {
        #if os(iOS)
        .topBarTrailing
        #else
        .cancellationAction
        #endif
    }

    /// Which of the two devices this is comes first. A screen with both halves would never ask it.
    @ViewBuilder private var start: some View {
        let words = store.words
        NavigationLink(value: ShareModel.Step.send) {
            BigChoice(icon: .send, name: words("share-send"), detail: words("share-send-sub"))
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("share-send")
        NavigationLink(value: ShareModel.Step.receive) {
            BigChoice(icon: .receive, name: words("share-receive"), detail: words("share-receive-sub", folder))
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("share-receive")
        StepNote(text: words("share-one-way", folder))
    }

    /// What was read, before anything is written. The name shows a code scanned by mistake.
    @ViewBuilder private var confirm: some View {
        let words = store.words
        if let reading = model.reading {
            Outcome(name: reading.name, detail: reading.count)
            if let mismatch = reading.mismatch { StepNote(text: mismatch) }
            if let problem = model.problem { StepNote(text: problem, isWarning: true) }
            Button { Task { await model.merge() } } label: {
                Text(verbatim: words("share-confirm-add", folder))
            }
            .buttonStyle(.remote(.main, .wide))
            .accessibilityIdentifier("share-add")
            Button { model.path = [.receive] } label: { Text(verbatim: words("share-scan-another")) }
                .buttonStyle(.remote(.plain, .wide))
        }
    }

    @ViewBuilder private var done: some View {
        let words = store.words
        if let merged = model.merged {
            Outcome(name: model.name, detail: merged.outcome)
            if let leftOut = merged.leftOut { StepNote(text: leftOut) }
            Button { dismiss() } label: { Text(verbatim: words("share-open-folder", folder)) }
                .buttonStyle(.remote(.main, .wide))
            // A merge goes one way, and half of the songs would be missing on the other device.
            StepNote(text: words("share-return-leg"))
            Button { model.path.append(.send) } label: { Text(verbatim: words("share-show-code")) }
                .buttonStyle(.remote(.soft, .wide))
        }
    }
}

/// The folder's code, for the other device's camera, and as text for one that has none.
private struct ShareSend: View {
    let model: ShareModel

    @Environment(RemoteStore.self) private var store
    @State private var isTyped = false
    @State private var isCopied = false

    var body: some View {
        let words = store.words
        // Not a `Group`: a view that draws nothing yet starts no task.
        VStack(alignment: .leading, spacing: 16) {
            switch model.code {
            case .ready(let code, let picture, let count):
                StepNote(text: "\(count). \(words("share-code-hint"))")
                if let picture {
                    QRCard(
                        code: QRCode(picture),
                        label: words("share-code-alt", ["folder": .text(text: model.name)]))
                } else {
                    StepNote(text: words("share-too-dense"), isWarning: true)
                }
                Fallback(title: words("share-cant-scan"), isOpen: $isTyped) { digits(code) }
                    .onAppear { if picture == nil { isTyped = true } }
            case .refused(let why):
                EmptyState(icon: .folder, message: why)
            case nil:
                if let problem = model.problem { EmptyState(icon: .close, message: problem) }
            }
        }
        .task { await model.makeCode() }
    }

    private func digits(_ code: String) -> some View {
        let words = store.words
        return VStack(alignment: .leading, spacing: 8) {
            StepNote(text: words("share-code-copy"))
            Text(verbatim: code)
                .font(.detail.monospaced())
                .foregroundStyle(Color(.text))
                // Thousands of digits, for a full folder. The button takes all of them.
                .lineLimit(4)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(12)
                .background(Color(.surface), in: .rect(cornerRadius: 12))
                .accessibilityIdentifier("share-digits")
            Button {
                Pasteboard.copy(code)
                isCopied = true
            } label: {
                Text(verbatim: isCopied ? words("native-code-copied") : words("native-copy-code"))
            }
            .buttonStyle(.remote(.soft, .field))
        }
    }
}

/// The camera, and the box for a code that somebody pastes.
private struct ShareReceive: View {
    let model: ShareModel

    @Environment(RemoteStore.self) private var store
    @Environment(\.openURL) private var openURL
    @State private var camera = CodeCamera.standard
    @State private var isTyping = false

    var body: some View {
        let words = store.words
        VStack(alignment: .leading, spacing: 16) {
            // With the box open, it stands there.
            if let problem = model.problem, !isTyping { StepNote(text: problem, isWarning: true) }
            CameraPanel(
                state: camera.state,
                labels: .init(
                    starting: words("share-camera-starting"), refused: words("share-camera-refused"),
                    missing: words("share-camera-none"), failed: words("share-camera-failed"),
                    openSettings: words("native-open-settings")),
                picture: camera.picture, openSettings: { openURL(CodeCamera.settings) })
            StepNote(text: words.pointAt(["folder": .text(text: model.name)]))
            Fallback(title: words("share-cant-scan"), isOpen: $isTyping) {
                PasteBox(
                    hint: words("share-paste-hint"), button: words("share-continue"), problem: model.problem
                ) { code in
                    Task { await model.read(code) }
                }
            }
        }
        // Somebody on this screen came for the camera. The system asks for it the first time.
        .onAppear { camera.start { code in Task { await model.read(code) } } }
        .onDisappear { camera.stop() }
        .sensoryFeedback(.success, trigger: model.reading)
    }
}
