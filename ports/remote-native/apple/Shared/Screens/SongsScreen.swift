import KmRemoteNative
import SwiftUI

struct SongsScreen: View {
    @Environment(RemoteStore.self) private var store
    @Environment(\.scenePhase) private var scene
    let screens: ScreenModels

    var body: some View {
        let model = screens.songs
        Group {
            if let model { Songs(model: model) } else { Color(.screen).ignoresSafeArea() }
        }
        .task {
            await screens.openSongs()
            showAsked()
        }
        .onChange(of: store.askedMode) { showAsked() }
        .onChange(of: store.songsVersion) { model?.songsChanged() }
        .onChange(of: scene) { _, now in
            if now == .background { Task { await model?.keepPlace() } }
        }
    }

    /// The sidebar or another tab asked for one of the lists.
    private func showAsked() {
        guard let model = screens.songs, let mode = store.askedMode else { return }
        model.show(mode)
        store.askedMode = nil
    }
}

private struct Songs: View {
    @Bindable var model: SongsModel

    @Environment(RemoteStore.self) private var store
    @Environment(\.hasSidebar) private var hasSidebar

    var body: some View {
        let words = store.words
        NavigationStack(path: $model.path) {
            BrowseListView(list: model.list) {
                if !hasSidebar {
                    Picker(words("tab-songs"), selection: mode) {
                        // Milestone 5 adds the favorites here.
                        ForEach([BrowseMode.songs, .artists], id: \.self) {
                            Text(verbatim: $0.title(words)).tag($0)
                        }
                    }
                    .pickerStyle(.segmented)
                    .labelsHidden()
                }
                chooser
            }
            .navigationTitle(Text(verbatim: hasSidebar ? model.list.mode.title(words) : words("tab-songs")))
            #if os(iOS)
            // The search and the filters are what the top of this tab is for.
            .navigationBarTitleDisplayMode(.inline)
            #endif
            .navigationDestination(for: String.self) { name in
                if let artist = model.artist {
                    BrowseListView(list: artist) { chooser }
                        .onAppear { artist.start() }
                        .navigationTitle(Text(verbatim: name))
                        #if os(iOS)
                        .navigationBarTitleDisplayMode(.inline)
                        #endif
                }
            }
        }
        .onChange(of: model.list.top) { model.placeChanged() }
        .onChange(of: model.list.request) { model.placeChanged() }
        .onChange(of: model.artist?.top) { model.placeChanged() }
        .onChange(of: model.artist?.request) { model.placeChanged() }
    }

    /// Whom the `+` asks for, on a phone that may ask.
    @ViewBuilder private var chooser: some View {
        if store.offers.askForSongs { SingerChooser() }
    }

    private var mode: Binding<BrowseMode> {
        Binding { model.list.mode } set: { model.list.show($0) }
    }
}
