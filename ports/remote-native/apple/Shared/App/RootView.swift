import KmRemoteNative
import SwiftUI

/// The whole app: the first start until this device holds a song list, and the tabs from then on.
struct RootView: View {
    let store: RemoteStore
    /// Opens the session again, after it could not be opened.
    let retry: () -> Void

    @Environment(\.scenePhase) private var scene
    #if os(iOS)
    @Environment(\.horizontalSizeClass) private var width
    @Environment(\.verticalSizeClass) private var height
    @Environment(\.dynamicTypeSize) private var textSize
    #endif
    @State private var screens: ScreenModels

    /// `screens` is for the Mac, whose menu bar acts on them too.
    init(store: RemoteStore, screens: ScreenModels? = nil, retry: @escaping () -> Void = {}) {
        self.store = store
        self.retry = retry
        _screens = State(initialValue: screens ?? ScreenModels(store: store))
    }

    var body: some View {
        content
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(Color(.screen))
            .banner(store.notice)
            .environment(store)
            .environment(screens)
            .onChange(of: scene) { before, _ in
                // Not on `active`, which also comes after a look at the notifications.
                if before == .background { store.resume() }
            }
    }

    @ViewBuilder private var content: some View {
        switch store.phase {
        case .opening:
            // Opening takes no time worth a word.
            Color.clear
        case .failed(let sentence):
            EmptyState(
                icon: .alert, message: sentence,
                offer: .init(title: store.words("native-try-again"), perform: retry))
        case .open where !store.hasSongs:
            FirstStartScreen()
        case .open:
            if isWide { SidebarLayout(store: store, screens: screens) } else { Tabs(store: store, screens: screens) }
        }
    }

    /// Whether there is room for the sidebar. An iPad in a narrow split window has the tabs of a phone, and
    /// so has a large phone on its side, which is as wide and has no height for the player bar.
    ///
    /// The five largest sizes of text have the tabs too: a sidebar breaks each of its words there, and the
    /// player bar takes a third of the screen.
    private var isWide: Bool {
        #if os(iOS)
        width == .regular && height == .regular && !textSize.isAccessibilitySize
        #else
        true
        #endif
    }
}

private struct Tabs: View {
    @Bindable var store: RemoteStore
    let screens: ScreenModels

    var body: some View {
        TabView(selection: $store.tab) {
            ForEach(store.tabs, id: \.self) { tab in
                tab.screen(screens)
                    .tabItem { Label { Text(verbatim: tab.title(store.words)) } icon: { Image(tab.icon) } }
                    .badge(badge(tab))
                    .tag(tab)
            }
        }
        .tint(Color(.action))
        .onChange(of: store.awayReason != nil) { _, isAway in
            // Once. The other screens have nothing else to show, and say it themselves.
            guard isAway, store.tab == .songs || store.tab == .setup else { return }
            store.say(Said(tone: .info, text: store.lostReason))
        }
    }

    private func badge(_ tab: AppTab) -> Text? {
        switch tab {
        case .queue where store.queueCount > 0: Text(verbatim: "\(store.queueCount)")
        // The screen behind this tab says why, and can try again.
        case .now where store.awayReason != nil: Text(verbatim: "!")
        default: nil
        }
    }
}
