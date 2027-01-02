import SwiftUI

/// The tabs, in the order of the bar. `RemoteStore.tabs` says which of them this phone shows.
enum AppTab: CaseIterable, Hashable {
    case songs, now, queue, host, setup

    var icon: ImageResource {
        switch self {
        case .songs: .search
        case .now: .note
        case .queue: .queue
        case .host: .checklist
        case .setup: .gear
        }
    }

    func title(_ words: Wording) -> String {
        switch self {
        case .songs: words("tab-songs")
        case .now: words("tab-now")
        case .queue: words("tab-queue")
        case .host: words("tab-host")
        case .setup: words("tab-setup")
        }
    }

    @MainActor @ViewBuilder func screen(_ screens: ScreenModels) -> some View {
        switch self {
        case .songs: SongsScreen(screens: screens)
        case .now: NowScreen()
        case .queue: QueueScreen()
        case .host: HostScreen(model: screens.host)
        case .setup: SetupScreen()
        }
    }
}
