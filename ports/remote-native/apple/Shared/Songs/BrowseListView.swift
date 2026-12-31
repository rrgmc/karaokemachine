import KmRemoteNative
import SwiftUI

/// The rows of one list with everything around them: the filters above, the count, and what an empty
/// list says. It scrolls on by itself.
struct BrowseListView<Header: View>: View {
    @Bindable var list: BrowseList
    @ViewBuilder let header: Header

    @Environment(RemoteStore.self) private var store

    var body: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 0) {
                VStack(alignment: .leading, spacing: 8) {
                    header
                    ListFilters(list: list)
                    around
                }
                .padding(.bottom, 4)
                .id(BrowseList.header)
                // By place and not by number: a list that is read again may have moved a song. **One
                // `ForEach` for every kind of row**, because a lazy stack takes two rows with one id for
                // the same row, and goes on drawing the first.
                ForEach(0..<list.count, id: \.self) { row in
                    VStack(spacing: 0) {
                        if list.songs.indices.contains(row) {
                            SongLine(song: list.songs[row], folder: list.folder)
                        } else if list.artists.indices.contains(row) {
                            ArtistLine(artist: list.artists[row])
                        } else if list.folders.indices.contains(row) {
                            FolderLine(folder: list.folders[row])
                        }
                        RowLine()
                    }
                    .onAppear {
                        // A screen before the end, so that nobody meets it.
                        if row >= list.count - 15 { Task { await list.more() } }
                    }
                }
                end
            }
            .scrollTargetLayout()
            .padding(.horizontal, 16)
        }
        .scrollPosition(id: $list.top, anchor: .top)
        .scrollDismissesKeyboard(.immediately)
        .background(Color(.screen))
        .searchable(text: text, placement: placement, prompt: Text(verbatim: prompt))
        .autocorrectionDisabled()
        #if os(iOS)
        .textInputAutocapitalization(.never)
        #endif
    }

    /// The count, the packages that the machine refused, or why there is nothing.
    @ViewBuilder private var around: some View {
        if let page = list.page {
            ForEach(page.packageProblems, id: \.self) { problem in
                Text(verbatim: problem)
                    .font(.footnote)
                    .foregroundStyle(Color(.now))
                    .fixedSize(horizontal: false, vertical: true)
            }
            NotHere(lines: page.notHere)
            if list.count > 0 {
                Text(verbatim: page.summary)
                    .font(.footnote)
                    .foregroundStyle(Color(.textDim))
                    .accessibilityIdentifier("list-count")
            } else if list.failure == nil {
                EmptyState(icon: list.mode == .favorites ? .star : .search, message: page.empty)
            }
        }
    }

    @ViewBuilder private var end: some View {
        if let failure = list.failure {
            EmptyState(
                icon: .alert, message: failure,
                offer: .init(title: store.words("native-try-again")) {
                    if list.count > 0 { Task { await list.more() } } else { list.again() }
                })
        } else if list.page?.more == true {
            ProgressView().frame(maxWidth: .infinity, minHeight: touchTarget)
        }
    }

    private var text: Binding<String> {
        Binding { list.filters.text } set: { text in list.narrow { $0.text = text } }
    }

    private var prompt: String {
        switch list.mode {
        case .artists where list.artist == nil: store.words("search-placeholder-artists")
        case .favorites where list.folder == nil: store.words("search-placeholder-favorites")
        case .songs, .artists, .favorites: store.words("search-placeholder-songs")
        }
    }

    private var placement: SearchFieldPlacement {
        #if os(iOS)
        // Always there: finding a song is what the tab is for.
        .navigationBarDrawer(displayMode: .always)
        #else
        .automatic
        #endif
    }
}

/// The language, the first letter and the tags, each only where there is a choice to make.
struct ListFilters: View {
    let list: BrowseList

    @Environment(RemoteStore.self) private var store

    private static let initials = ["#"] + "ABCDEFGHIJKLMNOPQRSTUVWXYZ".map(String.init)

    var body: some View {
        let words = store.words
        // None of them narrows the folders, and they are back with the songs.
        if let page = list.page, list.mode != .favorites || list.folder != nil {
            FlowLayout {
                if !page.languages.isEmpty {
                    FilterMenu(
                        name: words("filter-language"), all: words("filter-language"),
                        options: page.languages.map { .init(id: $0.code, title: "\($0.name) (\($0.songs))") },
                        choice: choice(\.language))
                }
                if page.offersInitials {
                    FilterMenu(
                        name: words("filter-initial"), all: "A–Z",
                        options: Self.initials.map { .init(id: $0, title: $0 == "#" ? "0–9" : $0) },
                        choice: choice(\.initial))
                }
                if !page.tagChoices.isEmpty {
                    AddFilterMenu(
                        title: words("filter-tag-add"),
                        options: page.tagChoices.map { .init(id: $0.tag, title: "\($0.tag) (\($0.songs))") },
                        add: { tag in list.narrow { $0.tags.append(tag) } })
                }
            }
            FilterChips(
                tags: list.filters.tags, removeLabel: words("filter-tag-remove"),
                clear: words("filter-tags-clear"),
                remove: { tag in list.narrow { $0.tags.removeAll { $0 == tag } } },
                removeAll: { list.narrow { $0.tags = [] } })
        }
    }

    private func choice(_ field: WritableKeyPath<BrowseList.Filters, String?>) -> Binding<String?> {
        Binding { list.filters[keyPath: field] } set: { value in list.narrow { $0[keyPath: field] = value } }
    }
}

/// One song of a list, with what this phone may do with it.
struct SongLine: View {
    let song: SongRecord
    /// The folder that lists it, which it can be taken out of.
    var folder: Int64?

    @Environment(RemoteStore.self) private var store
    @Environment(\.openURL) private var openURL
    @State private var isFiling = false
    @State private var isRemoving = false

    var body: some View {
        let words = store.words
        SongRow(
            song: .init(
                title: song.title, artist: song.artist, number: "#\(song.number)", length: song.duration,
                isFavorite: song.starred),
            labels: .init(
                queue: words("song-queue"), favorite: words("song-favorite"),
                favorited: words("song-favorited"), more: words("row-actions-extra")),
            badge: store.badges[song.number],
            question: store.questions[song.number].map { text in
                RowQuestion(text: text, yes: words("ask-again-anyway"), no: words("ask-again-no")) {
                    store.answerQuestion(song.number, $0)
                }
            },
            queue: store.offers.askForSongs ? { add(.ask) } : nil,
            star: { isFiling = true },
            filing: RowPopover(isOpen: $isFiling) {
                AnyView(FilingSheet(number: song.number, store: store).environment(store))
            },
            actions: actions
        )
        .modifier(Unfiling(song: song, folder: folder, isAsking: $isRemoving))
    }

    private func add(_ action: SongAction) { Task { await store.add(song.number, action) } }

    private var actions: [RowAction] {
        let words = store.words
        // The machine is asked by each of these. The link needs only the song.
        let away = store.reach == .lost ? words("banner-unreachable") : nil
        var actions: [RowAction] = []
        if store.offers.interrupt {
            actions += [
                RowAction(title: words("song-play-next"), icon: .up, unavailable: away) { add(.next) },
                RowAction(title: words("song-play-now"), icon: .play, unavailable: away) { add(.now) },
            ]
        }
        if store.offers.addWithoutASinger {
            actions.append(
                RowAction(title: words("song-plain"), icon: .plusRing, unavailable: away) { add(.plain) })
        }
        if store.offers.runTheNight {
            actions.append(
                RowAction(title: words("song-for-singer"), icon: .person, unavailable: away) {
                    store.addForSinger(song)
                })
        }
        if let link = song.youtubeUrl.flatMap(URL.init) {
            actions.append(RowAction(title: words("youtube-link"), icon: .youtube) { openURL(link) })
        }
        if folder != nil {
            actions.append(
                RowAction(title: words("song-unfavorite"), icon: .close, isDestructive: true) {
                    isRemoving = true
                })
        }
        return actions
    }
}

private struct ArtistLine: View {
    let artist: ArtistRow

    var body: some View {
        NavigationLink(value: OpenedList.artist(artist.name)) {
            HStack(spacing: 8) {
                NameRow(kind: .artist, name: artist.name, count: artist.count)
                Mark(.right, size: 16).foregroundStyle(Color(.textDim))
            }
            .padding(.vertical, 4)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("artist-\(artist.name)")
    }
}
