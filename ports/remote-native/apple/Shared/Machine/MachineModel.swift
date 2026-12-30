import KmRemoteNative
import Observation

/// Finding, naming and copying from the machine, for the first start and for the Setup screen.
@MainActor @Observable
final class MachineModel {
    enum Work { case searching, connecting, copying }

    /// The machine as it is now, or none before it was read.
    private(set) var card: MachineCard?
    /// The other machines that a search found, for the person to pick from.
    private(set) var others: [FoundMachine] = []
    private(set) var work: Work?
    /// What is typed in the address box.
    var address = ""

    private let store: RemoteStore
    /// Whether the screen itself shows what a step came to, so that only a refusal needs the banner.
    private let screenTells: Bool

    init(store: RemoteStore, screenTells: Bool = false) {
        self.store = store
        self.screenTells = screenTells
    }

    var canSearch: Bool { card?.canSearch ?? false }

    func read() async {
        if let card = await store.ask({ try await $0.machine() }) { self.card = card }
    }

    /// Reads which machines the session has seen by itself. It takes none of several.
    func lookAround() {
        guard work == nil, let seen = store.session?.machinesInSight(), seen.count > 1 else { return }
        others = seen
    }

    func search() async { await act(.searching) { try await $0.search() } }

    /// Uses the address in the box, and empties the box when somebody answers there.
    func connect() async {
        let address = address
        await act(.connecting) { try await $0.connect(address: address) }
        if card?.connection.online == true || store.hasSongs { self.address = "" }
    }

    func use(_ machine: FoundMachine) async {
        await act(.connecting) { try await $0.useMachine(address: machine.address) }
    }

    func copySongs() async { await act(.copying) { try await $0.copySongs() } }

    private func act(_ work: Work, _ step: @MainActor (Session) async throws -> MachineAnswer) async {
        guard self.work == nil else { return }
        self.work = work
        defer { self.work = nil }
        guard let answer = await store.ask(step) else { return }
        card = answer.card
        others = answer.others
        if !screenTells || answer.said.tone == .warn || answer.said.tone == .bad { store.say(answer.said) }
    }
}
