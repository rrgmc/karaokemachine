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
            BrowseListView(list: model.list, open: { model.path = [$0] }) {
                if !hasSidebar {
                    Picker(words("tab-songs"), selection: mode) {
                        ForEach([BrowseMode.songs, .artists, .favorites], id: \.self) {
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
            .navigationDestination(for: OpenedList.self) { opened in
                if let list = model.opened {
                    BrowseListView(list: list) { chooser }
                        .onAppear { list.start() }
                        .navigationTitle(Text(verbatim: title(opened, list)))
                        #if os(iOS)
                        .navigationBarTitleDisplayMode(.inline)
                        #endif
                        .toolbar {
                            if let folder = list.folder {
                                ShareButton(folder: folder, name: title(opened, list))
                            }
                        }
                }
            }
        }
        .onChange(of: model.list.top) { model.placeChanged() }
        .onChange(of: model.list.request) { model.placeChanged() }
        .onChange(of: model.opened?.top) { model.placeChanged() }
        .onChange(of: model.opened?.request) { model.placeChanged() }
        .onChange(of: model.opened?.isGone) { if model.opened?.isGone == true { model.path = [] } }
    }

    private func title(_ opened: OpenedList, _ list: BrowseList) -> String {
        switch opened {
        case .artist(let name): name
        case .folder(_, let name): list.page?.folderName ?? name
        }
    }

    /// Whom the `+` asks for, on a phone that may ask.
    @ViewBuilder private var chooser: some View {
        if store.offers.askForSongs { SingerChooser() }
    }

    private var mode: Binding<BrowseMode> {
        Binding { model.list.mode } set: { model.list.show($0) }
    }
}
