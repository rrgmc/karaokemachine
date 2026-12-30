import KmRemoteNative
import SwiftUI

struct SongsScreen: View {
    @Environment(RemoteStore.self) private var store
    @Environment(\.scenePhase) private var scene
    @State private var model: SongsModel?

    var body: some View {
        Group {
            if let model { Songs(model: model) } else { Color(.screen).ignoresSafeArea() }
        }
        .task {
            guard model == nil else { return }
            let model = SongsModel(store: store)
            await model.start()
            self.model = model
        }
        .onChange(of: store.songsVersion) { model?.songsChanged() }
        .onChange(of: scene) { _, now in
            if now == .background { Task { await model?.keepPlace() } }
        }
    }
}

private struct Songs: View {
    @Bindable var model: SongsModel

    @Environment(RemoteStore.self) private var store

    var body: some View {
        let words = store.words
        NavigationStack(path: $model.path) {
            BrowseListView(list: model.list) {
                // Milestone 5 adds the favorites here.
                Picker(words("tab-songs"), selection: mode) {
                    Text(verbatim: words("mode-songs")).tag(BrowseMode.songs)
                    Text(verbatim: words("mode-artists")).tag(BrowseMode.artists)
                }
                .pickerStyle(.segmented)
                .labelsHidden()
                chooser
            }
            .navigationTitle(Text(verbatim: words("tab-songs")))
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
