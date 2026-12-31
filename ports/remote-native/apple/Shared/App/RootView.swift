import SwiftUI

/// The whole app: the first start until this device holds a song list, and the tabs from then on.
struct RootView: View {
    let store: RemoteStore
    /// Opens the session again, after it could not be opened.
    var retry: () -> Void = {}

    @Environment(\.scenePhase) private var scene

    var body: some View {
        content
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(Color(.screen))
            .banners(
                // The first start says it on the screen itself.
                connection: store.phase == .open && store.hasSongs ? store.strip : nil,
                notice: store.notice
            )
            .environment(store)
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
                icon: .close, message: sentence,
                offer: .init(title: store.words("native-try-again"), perform: retry))
        case .open where !store.hasSongs:
            FirstStartScreen()
        case .open:
            Tabs(store: store)
        }
    }
}

private struct Tabs: View {
    @Bindable var store: RemoteStore

    var body: some View {
        TabView(selection: $store.tab) {
            ForEach(store.tabs, id: \.self) { tab in
                tab.screen
                    .tabItem { Label { Text(verbatim: tab.title(store.words)) } icon: { Image(tab.icon) } }
                    .badge(tab == .queue && store.reach == .here ? store.queue.count : 0)
                    .tag(tab)
            }
        }
        .tint(Color(.action))
    }
}

/// A tab whose screen is not built yet.
struct NotReadyScreen: View {
    let tab: AppTab

    @Environment(RemoteStore.self) private var store

    var body: some View {
        NavigationStack {
            ScrollView {
                EmptyState(
                    icon: tab.icon, message: store.words("native-not-ready"),
                    hint: store.words("native-not-ready-hint")
                )
                .padding(16)
            }
            .background(Color(.screen))
            .screenTitle(tab.title(store.words))
        }
    }
}
