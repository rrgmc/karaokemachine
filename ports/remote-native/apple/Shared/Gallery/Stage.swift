#if DEBUG
import KmRemoteNative
import SwiftUI

/// A moment of the app that a real machine does not bring about when it is wanted. `-stage <name>`
/// opens one, and `screens.sh` saves a picture of each.
enum Stage: String, CaseIterable {
    case looking, none, several, denied, copying, failed

    @MainActor fileprivate func open(_ store: RemoteStore) async {
        let session = FakeSession()
        let home = Connection(
            online: true, address: "http://192.168.1.5:8177", name: "Living Room", reason: nil,
            hasDemo: true, hasSongBook: false)
        switch self {
        case .looking, .copying, .failed, .denied: break
        case .none:
            session.machineAnswer = {
                MachineAnswer(
                    card: $0.card, others: [],
                    said: Said(tone: .info, text: "No machines answered on the network."))
            }
        case .several:
            session.machineAnswer = {
                $0.held = Connection(
                    online: false, address: "http://192.168.1.5:8177", name: "Living Room", reason: nil,
                    hasDemo: true, hasSongBook: false)
                return MachineAnswer(
                    card: $0.card,
                    others: [
                        FoundMachine(address: "http://192.168.1.6:8177", name: "Garage"),
                        FoundMachine(address: "http://192.168.1.7:8177", name: nil),
                    ],
                    said: Said(tone: .good, text: "Found Living Room at http://192.168.1.5:8177. 2 more available."))
            }
        }
        await store.open { session }
        switch self {
        case .looking, .none, .several, .denied: break
        case .copying:
            await session.tell(.connection(connection: home))
            await session.tell(.copying(progress: .songs(copied: 460, of: 1200)))
        case .failed:
            await session.tell(.connection(connection: home))
            await session.tell(
                .copying(progress: .failed(said: Said(tone: .bad, text: "That did not work. Try again."))))
        }
    }

    @MainActor fileprivate var network: LocalNetwork? { self == .denied ? DeniedNetwork() : nil }
}

private final class DeniedNetwork: LocalNetwork {
    override func watch(_ told: @escaping @MainActor (Bool) -> Void) { told(true) }
}

struct StageView: View {
    let stage: Stage
    @State private var store: RemoteStore

    init(stage: Stage) {
        self.stage = stage
        _store = State(initialValue: RemoteStore(languages: ["en"], network: stage.network))
    }

    var body: some View {
        RootView(store: store).task { await stage.open(store) }
    }
}
#endif
