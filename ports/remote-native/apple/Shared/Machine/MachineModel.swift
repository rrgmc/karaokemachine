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
    /// The address that somebody entered while another step ran. A later one takes its place.
    private var waiting: String?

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
    ///
    /// **During another step the address waits for its end.** A search that ends later could move away from
    /// the machine that somebody named, and a press that did nothing would say so to nobody.
    func connect() async {
        guard work == nil else {
            waiting = address
            return
        }
        await connect(to: address)
    }

    private func connect(to typed: String) async {
        await act(.connecting) { try await $0.connect(address: typed) }
        // Another address may be in the box by now.
        if address == typed, card?.connection.online == true || store.hasSongs { address = "" }
    }

    func use(_ machine: FoundMachine) async {
        await act(.connecting) { try await $0.useMachine(address: machine.address) }
    }

    func copySongs() async { await act(.copying) { try await $0.copySongs() } }

    private func act(_ work: Work, _ step: @MainActor (Session) async throws -> MachineAnswer) async {
        guard self.work == nil else { return }
        self.work = work
        await take(step)
        self.work = nil
        if let next = waiting {
            waiting = nil
            await connect(to: next)
        }
    }

    private func take(_ step: @MainActor (Session) async throws -> MachineAnswer) async {
        guard let answer = await store.ask(step) else { return }
        card = answer.card
        others = answer.others
        if !screenTells || answer.said.tone == .warn || answer.said.tone == .bad { store.say(answer.said) }
    }
}
