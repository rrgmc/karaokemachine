import KmRemoteNative
import SwiftUI

/// An entry of the sidebar. The three lists of the Songs tab are entries of their own, and there is none
/// for the player, which stands along the bottom.
enum SidebarEntry: Hashable {
    case list(BrowseMode)
    case screen(AppTab)

    /// The entries of a phone that reaches these tabs.
    static func entries(_ tabs: [AppTab]) -> [SidebarEntry] {
        tabs.flatMap { tab -> [SidebarEntry] in
            switch tab {
            case .songs: [.list(.songs), .list(.artists), .list(.favorites)]
            case .now: []
            case .queue, .host: [.screen(tab)]
            case .setup: hasSettingsWindow ? [] : [.screen(tab)]
            }
        }
    }

    /// Whether *Setup* is the Mac's Settings window.
    private static var hasSettingsWindow: Bool {
        #if os(macOS)
        true
        #else
        false
        #endif
    }

    /// The entry of the screen that is shown. The queue stands in for *Now*, which only the tabs have.
    static func shown(_ tab: AppTab, _ list: BrowseMode) -> SidebarEntry {
        switch tab {
        case .songs: .list(list)
        case .now: .screen(.queue)
        case .queue, .host, .setup: .screen(tab)
        }
    }

    var icon: ImageResource {
        switch self {
        case .list(.songs): .search
        case .list(.artists): .person
        case .list(.favorites): .star
        case .screen(let tab): tab.icon
        }
    }

    func title(_ words: Wording) -> String {
        switch self {
        case .list(let mode): mode.title(words)
        case .screen(let tab): tab.title(words)
        }
    }
}

extension BrowseMode {
    func title(_ words: Wording) -> String {
        switch self {
        case .songs: words("mode-songs")
        case .artists: words("mode-artists")
        case .favorites: words("mode-favorites")
        }
    }
}

/// The whole app in a wide window: the screens in a sidebar, and the player along the bottom, with its
/// full card one tap away. It is the iPad's layout and the Mac's.
struct SidebarLayout: View {
    let store: RemoteStore
    @Bindable var screens: ScreenModels

    /// The system's button in the bar hides the sidebar and brings it back.
    @State private var columns = NavigationSplitViewVisibility.all

    var body: some View {
        VStack(spacing: 0) {
            NavigationSplitView(columnVisibility: $columns) {
                sidebar
            } detail: {
                (store.tab == .now ? AppTab.queue : store.tab).screen(screens)
            }
            .navigationSplitViewStyle(.balanced)
            player
        }
        // The keyboard covers the player bar, which would take a sixth of what is left above it. The
        // screens move out of the keyboard's way on their own.
        .ignoresSafeArea(.keyboard, edges: .bottom)
        .environment(\.hasSidebar, true)
        .tint(Color(.action))
        .sheet(isPresented: $screens.showsPlayer) {
            PlayerSheet().environment(store)
        }
    }

    /// The ground of the entry that is shown. A Mac draws its own under it, 10 points from the edges, and this
    /// one covers it.
    private static var ground: (corner: CGFloat, margin: CGFloat) {
        #if os(macOS)
        (6, 9)
        #else
        (12, 0)
        #endif
    }

    private var sidebar: some View {
        let shown = SidebarEntry.shown(store.tab, screens.songs?.list.mode ?? .songs)
        return List(selection: Binding<SidebarEntry?> { shown } set: { if let entry = $0 { open(entry) } }) {
            ForEach(SidebarEntry.entries(store.tabs), id: \.self) { entry in
                SidebarRow(
                    title: entry.title(store.words), icon: entry.icon,
                    count: entry == .screen(.queue) ? store.queueCount : 0, isShown: entry == shown
                )
                .tag(entry)
                .listRowBackground(
                    RoundedRectangle(cornerRadius: Self.ground.corner)
                        .fill(Color(.action))
                        .opacity(entry == shown ? 1 : 0)
                        .padding(.horizontal, Self.ground.margin)
                )
                .accessibilityElement(children: .combine)
                .accessibilityIdentifier("sidebar-\(entry.name)")
            }
        }
        .listStyle(.sidebar)
        #if os(macOS)
        .safeAreaInset(edge: .bottom) { SetupLink(title: store.words("tab-setup")) }
        #endif
        .navigationSplitViewColumnWidth(min: 200, ideal: 240, max: 320)
    }

    private func open(_ entry: SidebarEntry) {
        switch entry {
        case .list(let mode):
            // Another list on the same tab is another screen too.
            if store.tab == .songs { store.screenOpened() }
            store.show(mode)
        case .screen(let tab):
            store.tab = tab
        }
    }

    @ViewBuilder private var player: some View {
        if store.reach == .here, let now = store.now {
            player(now)
        } else {
            #if os(macOS)
            PlayerAwayBar()
            #endif
        }
    }

    private func player(_ now: NowCard) -> some View {
        let words = store.words
        return PlayerBar(
            now: NowPlaying(now, next: store.queue.first, words: words),
            position: Position(store.position ?? now.position, words: words),
            transport: Transport(now, offers: store.offers, words: words),
            openLabel: words("native-player-show"), open: { screens.showsPlayer = true }, act: store.press)
    }
}

#if os(macOS)
/// What stands in the player bar's place while there is nothing to play on: the strip that a phone has at
/// the top. **There it would push the title bar's own controls down**, and a window that kept no bar would
/// change the height of its lists each time the machine goes away.
private struct PlayerAwayBar: View {
    @Environment(RemoteStore.self) private var store

    var body: some View {
        let state = store.strip ?? .trying(store.words("reconnecting"))
        HStack(spacing: 12) {
            switch state {
            case .trying(let text):
                ProgressView().controlSize(.small)
                Text(verbatim: text).foregroundStyle(Color(.textDim))
            case .lost(let reason, let detail):
                Mark(.alert, size: 24).foregroundStyle(Color(.alert))
                VStack(alignment: .leading, spacing: 2) {
                    Text(verbatim: reason).fontWeight(.semibold).foregroundStyle(Color(.text))
                    if let detail { Text(verbatim: detail).font(.detail).foregroundStyle(Color(.textDim)) }
                }
            }
        }
        .frame(maxWidth: .infinity, minHeight: 64, alignment: .leading)
        .padding(.horizontal, 16)
        .background(Color(.raised))
        .overlay(alignment: .top) { RowLine() }
        .accessibilityElement(children: .combine)
        .accessibilityIdentifier("player-away")
        .onChange(of: store.strip, initial: true) {
            if case .lost(let reason, _) = store.strip {
                AccessibilityNotification.Announcement(reason).post()
            }
        }
    }
}

/// The way to the Settings window for somebody who does not look in the menu bar.
private struct SetupLink: View {
    let title: String

    var body: some View {
        SettingsLink {
            Label { Text(verbatim: title) } icon: { Mark(.gear).foregroundStyle(Color(.action)) }
                .frame(maxWidth: .infinity, minHeight: touchTarget, alignment: .leading)
                .padding(.horizontal, 10)
                .contentShape(.rect(cornerRadius: 8))
                .pointed(in: .rect(cornerRadius: 8))
        }
        .buttonStyle(.plain)
        .foregroundStyle(Color(.text))
        .padding(10)
        .accessibilityIdentifier("sidebar-setup")
    }
}
#endif

extension SidebarEntry {
    /// For a test.
    fileprivate var name: String {
        switch self {
        case .list(let mode): "\(mode)"
        case .screen(let tab): "\(tab)"
        }
    }
}

/// One entry. On the blue of the entry that is shown, the words and the icon have the ink of every other
/// blue button, which is dark in the dark set. The system's own is white in both, so the entry draws its
/// ground as well: the system does not say which ground it draws.
private struct SidebarRow: View {
    let title: String
    let icon: ImageResource
    let count: Int
    let isShown: Bool

    var body: some View {
        HStack(spacing: 8) {
            Label {
                Text(verbatim: title).foregroundStyle(Color(isShown ? .onAction : .text))
            } icon: {
                Image(icon).foregroundStyle(Color(isShown ? .onAction : .action))
            }
            Spacer(minLength: 0)
            if count > 0 { CountBadge(count: count) }
        }
    }
}

/// How many songs are in the queue, in the blue of what can be pressed: red would mean that something is
/// wrong.
private struct CountBadge: View {
    let count: Int

    var body: some View {
        Text(verbatim: "\(count)")
            .font(.detail.weight(.semibold).monospacedDigit())
            .foregroundStyle(Color(.onAction))
            .padding(.horizontal, 8)
            .padding(.vertical, 2)
            .background(Color(.action), in: .capsule)
    }
}

/// The whole player card, over whatever screen is open.
private struct PlayerSheet: View {
    @Environment(RemoteStore.self) private var store
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            NowCardView()
                .background(Color(.screen))
                .navigationTitle(Text(verbatim: store.words("tab-now")))
                #if os(iOS)
                .navigationBarTitleDisplayMode(.inline)
                #endif
                .toolbar {
                    ToolbarItem(placement: .confirmationAction) {
                        Button { dismiss() } label: { Text(verbatim: store.words("native-close")) }
                    }
                }
        }
        // A sheet stands over the app's banners.
        .banners(connection: nil, notice: store.notice)
        #if os(macOS)
        .frame(minWidth: 480, minHeight: 480)
        #endif
    }
}

extension EnvironmentValues {
    /// Whether the window has the sidebar and the player bar, so that no screen draws a second way to the
    /// lists or a second player.
    @Entry var hasSidebar = false
}
