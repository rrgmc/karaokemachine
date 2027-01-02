import KmRemoteNative
import Observation
import SwiftUI

/// The newer releases of this app.
@MainActor @Observable
final class UpdatesModel {
    /// None before it was read, and in an app that a store updates.
    private(set) var card: UpdatesCard?
    private(set) var isChecking = false

    private let store: RemoteStore

    init(store: RemoteStore) { self.store = store }

    func read() { card = store.session?.updates() }

    func check() async {
        guard !isChecking else { return }
        isChecking = true
        defer { isChecking = false }
        await ask { try await $0.checkForUpdates() }
    }

    func checkDaily(_ on: Bool) async {
        card = card.map { $0.with(daily: on, newer: $0.newer) }
        await ask { try await $0.checkDaily(on: on) }
    }

    func skip(_ version: String) async { await ask { try await $0.skipVersion(version: version) } }

    private func ask(_ work: @MainActor (Session) async throws -> UpdatesCard?) async {
        if let card = await store.ask(work) { self.card = card }
    }
}

extension UpdatesCard {
    func with(daily: Bool, newer: NewerVersion?) -> UpdatesCard {
        UpdatesCard(automatic: daily, declined: declined, outcome: outcome, checkedOn: checkedOn, newer: newer)
    }
}

/// The end of Setup: newer releases, and what the app is.
struct AboutSection: View {
    @Environment(RemoteStore.self) private var store
    @State private var updates: UpdatesModel

    init(store: RemoteStore) { _updates = State(initialValue: UpdatesModel(store: store)) }

    var body: some View {
        VStack(alignment: .leading, spacing: 28) {
            if let card = updates.card { UpdatesSection(card: card, model: updates) }
            VersionLine()
        }
        // The sentences are the session's. Another language makes another version of the songs.
        .task(id: store.songsVersion) { updates.read() }
    }
}

/// Setup's part about newer releases.
private struct UpdatesSection: View {
    let card: UpdatesCard
    let model: UpdatesModel

    @Environment(RemoteStore.self) private var store

    var body: some View {
        let words = store.words
        VStack(alignment: .leading, spacing: 10) {
            SectionTitle(text: words("updates-heading"))
            if let newer = card.newer { offer(newer) }
            if let said = model.isChecking ? words("updates-checking") : card.outcome { hint(said) }
            if let checkedOn = card.checkedOn { hint(checkedOn) }
            Button { Task { await model.check() } } label: { Text(verbatim: words("updates-check-now")) }
                .buttonStyle(.remote(.soft, .field))
                .disabled(model.isChecking)
                .accessibilityIdentifier("updates-check")
            Toggle(isOn: isDaily) {
                Text(verbatim: words("updates-automatic"))
                    .font(.label)
                    .foregroundStyle(Color(.text))
                    .frame(maxWidth: .infinity, minHeight: touchTarget, alignment: .leading)
                    .contentShape(.rect)
                    // The words press the switch as well, so the target is the whole row.
                    .onTapGesture { isDaily.wrappedValue.toggle() }
            }
            .toggleStyle(.switch)
            .tint(Color(.action))
            .accessibilityIdentifier("updates-daily")
            if card.declined { hint(words("updates-declined")) }
        }
    }

    private var isDaily: Binding<Bool> {
        Binding { card.automatic } set: { on in Task { await model.checkDaily(on) } }
    }

    @ViewBuilder private func offer(_ newer: NewerVersion) -> some View {
        let words = store.words
        Text(verbatim: newer.said)
            .font(.headline)
            .foregroundStyle(Color(.text))
            .fixedSize(horizontal: false, vertical: true)
            .accessibilityIdentifier("updates-newer")
        FlowLayout(spacing: 8) {
            if let page = URL(string: newer.page) {
                Link(destination: page) { Text(verbatim: words("updates-release-page")) }
                    .buttonStyle(.remote(.main, .field))
                    .accessibilityIdentifier("updates-page")
            }
            Button { Task { await model.skip(newer.version) } } label: { Text(verbatim: words("updates-skip")) }
                .buttonStyle(.remote(.plain, .field))
                .accessibilityIdentifier("updates-skip")
        }
    }

    private func hint(_ text: String) -> some View {
        Text(verbatim: text)
            .font(.detail)
            .foregroundStyle(Color(.textDim))
            .fixedSize(horizontal: false, vertical: true)
    }
}
