#if DEBUG
import KmRemoteNative
import SwiftUI

/// A moment of the app that a real machine does not bring about when it is wanted. `-stage <name>`
/// opens one, and `UITests/ScreenPictures.swift` saves a picture of each.
enum Stage: String, CaseIterable {
    case looking, none, several, denied, copying, failed, lost, songs, songsAway
    /// A newer release is out, on the Setup tab.
    case newer

    @MainActor fileprivate func open(_ store: RemoteStore) async {
        let session = FakeSession()
        session.languages = Locale.preferredLanguages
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
            session.inSight = [
                FoundMachine(address: "http://192.168.1.6:8177", name: "Garage"),
                FoundMachine(address: "http://192.168.1.5:8177", name: "Living Room"),
                FoundMachine(address: "http://192.168.1.7:8177", name: nil),
            ]
        case .songs, .songsAway:
            session.isCopied = true
            session.reader = { Samples.library($0, "en") }
            session.showsExtras = self == .songsAway
        case .newer:
            session.isCopied = true
            session.updatesCard = Samples.updates()
            session.found = session.updatesCard
            store.tab = .setup
        case .lost:
            session.isCopied = true
            session.held = Connection(
                online: false, address: home.address, name: home.name,
                reason: "The karaoke machine is not answering.", hasDemo: true, hasSongBook: false)
            store.tab = .now
        }
        await store.open { session }
        switch self {
        case .looking, .none, .several, .denied: break
        case .newer: await session.tell(.connection(connection: home))
        case .lost:
            // It was there a moment ago, so the store holds a song and a queue that it must not show.
            let away = session.held
            await session.tell(.connection(connection: home))
            await session.tell(.now(now: Samples.now()))
            await session.tell(.queue(queue: Samples.queue("Kite Season", "Harbor")))
            await session.tell(.connection(connection: away))
        case .songs, .songsAway:
            await session.tell(.connection(connection: home))
            await session.tell(.access(access: Samples.access(.control)))
            await session.tell(.now(now: Samples.now()))
            await session.tell(.queue(queue: Samples.queue("Harbor", "Kite Season", "Neon Orchard", "Cardboard Crown")))
            await session.tell(.singers(singers: Samples.singers("Ana", "Otto")))
            guard self == .songsAway else { return }
            // It says its last level again, and the buttons turn gray after five seconds.
            await session.tell(
                .connection(
                    connection: Connection(
                        online: false, address: home.address, name: home.name, reason: nil, hasDemo: true,
                        hasSongBook: false)))
            await session.tell(.access(access: Samples.access(.control, remembered: true)))
            await session.tell(.now(now: Samples.now(online: false)))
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
        _store = State(initialValue: RemoteStore(languages: Locale.preferredLanguages, network: stage.network))
    }

    var body: some View {
        RootView(store: store).task { await stage.open(store) }
    }
}
#endif
