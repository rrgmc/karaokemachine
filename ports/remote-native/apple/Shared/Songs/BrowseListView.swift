import KmRemoteNative
import SwiftUI

/// The rows of one list, and what narrows them above it. The top stays while the songs scroll, and the list
/// scrolls on by itself.
///
/// **It is a `List` with light rows, and no view here reads where it stands.** Three things made an old iPad
/// drop frames: a place that a view watched, a stack in place of the system's list, and a menu and a popover on
/// each row. `ListScroll` has the place.
struct BrowseListView<Header: View>: View {
    let list: BrowseList
    /// Opens the artist or the folder of the selected row.
    var open: (OpenedList) -> Void = { _ in }
    @ViewBuilder let header: Header

    @Environment(RemoteStore.self) private var store
    @State private var width: CGFloat = 0

    var body: some View {
        FixedTop {
            VStack(alignment: .leading, spacing: 8) {
                header
                ListFilters(list: list)
            }
            .padding(.top, headerSpace)
        } list: { top in
            rows(top)
                .modifier(Listening(list: list, open: open))
                // The rows of a narrower window are higher, and a top that joins the list is one more thing in it.
                .onChange(of: top == nil) { list.scroll.hold() }
        }
        .modifier(Unfiling(list: list))
        .background(Color(.screen))
        .searchable(text: text, placement: placement, prompt: Text(verbatim: prompt))
        .autocorrectionDisabled()
        #if os(iOS)
        .textInputAutocapitalization(.never)
        #endif
        .onGeometryChange(for: CGFloat.self, of: \.size.width) { width = $0 }
        .onChange(of: width) { list.scroll.hold() }
        #if os(iOS)
        // On the Mac the player bar says it, and nothing moves.
        .onChange(of: store.strip) { list.scroll.stay() }
        #endif
    }

    /// A Mac's title bar has a line under it, and no room of its own.
    private var headerSpace: CGFloat {
        #if os(macOS)
        12
        #else
        0
        #endif
    }

    private func rows(_ top: MeasuredTop<some View>?) -> some View {
        // Once for all rows: each word comes from the Rust core.
        let words = SongWords(store.words)
        return SongList(list: list) {
            Group {
                // The one row above the first song, at all times: `ListScroll` counts on it.
                VStack(alignment: .leading, spacing: 8) {
                    top
                    around
                }
                .frame(maxWidth: .infinity, minHeight: 8, alignment: .leading)
                .background(ListFinder(scroll: list.scroll))
                .listRowSeparator(.hidden)
                // By place and not by number: a list that is read again may have moved a song.
                ForEach(0..<list.count, id: \.self) { row in
                    // The stack makes it exactly one view. With a bare `if`, the `List` has to build every row
                    // that is loaded to count them, again with each page, and a long list stutters.
                    VStack(spacing: 0) { line(row, words) }
                        #if os(macOS)
                        .modifier(SelectableRow(list: list, row: row))
                        #endif
                        // A screen before the end, so that nobody meets it.
                        .onAppear { if row >= list.count - 15 { Task { await list.more() } } }
                }
                end.listRowSeparator(.hidden)
            }
            .plainRows()
        }
        .plainList()
        // Nobody sees the top of the list on the way to another place.
        .opacity(list.isOnItsWay ? 0 : 1)
        .task(id: list.isOnItsWay) { await list.goToItsPlace() }
    }

    @ViewBuilder private func line(_ row: Int, _ words: SongWords) -> some View {
        if list.songs.indices.contains(row) {
            SongLine(song: list.songs[row], list: list, words: words)
        } else if list.artists.indices.contains(row) {
            ArtistLine(artist: list.artists[row])
        } else if list.folders.indices.contains(row) {
            FolderLine(folder: list.folders[row])
        }
    }

    /// The count, the packages that the machine refused, or why there is nothing.
    @ViewBuilder private var around: some View {
        if let page = list.page {
            ForEach(page.packageProblems, id: \.self) { problem in
                Text(verbatim: problem)
                    .font(.detail)
                    .foregroundStyle(Color(.now))
                    .fixedSize(horizontal: false, vertical: true)
            }
            NotHere(lines: page.notHere)
            if list.count > 0 {
                Text(verbatim: page.summary)
                    .font(.detail)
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

private struct Listening: ViewModifier {
    let list: BrowseList
    let open: (OpenedList) -> Void

    func body(content: Content) -> some View {
        content
            .scrollDismissesKeyboard(.immediately)
            #if os(macOS)
            .modifier(ListKeys(list: list, open: open))
            #endif
    }
}

/// The language, the first letter and the tags, each only where there is a choice to make, and the ⋯ that shows
/// the extra buttons of the rows.
struct ListFilters: View {
    let list: BrowseList

    @Environment(RemoteStore.self) private var store

    private static let initials = ["#"] + "ABCDEFGHIJKLMNOPQRSTUVWXYZ".map(String.init)

    var body: some View {
        let words = store.words
        HStack(alignment: .top, spacing: 8) {
            pickers.frame(maxWidth: .infinity, alignment: .leading)
            if list.isOfSongs, store.offers.extraSteps {
                ExtraSwitch(
                    label: words("row-actions-extra"),
                    isOn: Binding { store.showsExtras } set: { store.showExtras($0) })
            }
        }
        // None of them narrows the folders, and they are back with the songs.
        if list.page != nil, narrows {
            FilterChips(
                tags: list.filters.tags, removeLabel: words("filter-tag-remove"),
                clear: words("filter-tags-clear"),
                remove: { tag in list.narrow { $0.tags.removeAll { $0 == tag } } },
                removeAll: { list.narrow { $0.tags = [] } })
        }
    }

    private var narrows: Bool { list.mode != .favorites || list.folder != nil }

    @ViewBuilder private var pickers: some View {
        let words = store.words
        if let page = list.page, narrows {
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
        }
    }

    private func choice(_ field: WritableKeyPath<BrowseList.Filters, String?>) -> Binding<String?> {
        Binding { list.filters[keyPath: field] } set: { value in list.narrow { $0[keyPath: field] = value } }
    }
}

/// The words of every row, read once for all of them.
private struct SongWords {
    let labels: SongRow.Labels
    let yes: String
    let no: String
    private let titles: [SongPress: String]

    init(_ words: Wording) {
        labels = .init(
            queue: words("song-queue"), favorite: words("song-favorite"), favorited: words("song-favorited"),
            link: SongPress.youtube.title(words))
        yes = words("ask-again-anyway")
        no = words("ask-again-no")
        titles = Dictionary(uniqueKeysWithValues: (SongPress.extras + [.unfile]).map { ($0, $0.title(words)) })
    }

    func title(_ press: SongPress) -> String { titles[press] ?? "" }
}

/// One song of a list, with what this phone may do with it.
private struct SongLine: View {
    let song: SongRecord
    let list: BrowseList
    let words: SongWords

    @Environment(RemoteStore.self) private var store
    @Environment(\.openURL) private var openURL

    var body: some View {
        SongRow(
            song: .init(
                title: song.title, artist: song.artist, number: "#\(song.number)", length: song.duration,
                isFavorite: song.starred),
            labels: words.labels,
            badge: store.badges[song.number],
            question: store.questions[song.number].map { text in
                RowQuestion(text: text, yes: words.yes, no: words.no) { store.answerQuestion(song.number, $0) }
            },
            queue: store.offers.askForSongs ? { Task { await store.add(song.number) } } : nil,
            queueRefusal: store.awayReason,
            star: { list.starred = song.number },
            filing: filing,
            link: store.offers(.youtube, for: song, in: nil) ? { press(.youtube) } : nil,
            extras: store.showsExtras ? SongPress.extras.compactMap(action) : [],
            // With the ⋯ off as well: a folder is this phone's own list, and nobody's turn depends on it.
            removal: action(.unfile)
        )
    }

    private var filing: RowPopover? {
        guard list.starred == song.number else { return nil }
        return RowPopover(isOpen: Binding { true } set: { if !$0 { list.starred = nil } }) {
            AnyView(FilingSheet(number: song.number, store: store).environment(store))
        }
    }

    private func press(_ press: SongPress) { store.press(press, on: song, in: list) { openURL($0) } }

    private func action(_ press: SongPress) -> RowAction? {
        guard store.offers(press, for: song, in: list.folder) else { return nil }
        return RowAction(
            title: words.title(press), icon: press.icon, isDestructive: press == .unfile,
            unavailable: store.refusal(of: press)
        ) { self.press(press) }
    }
}

private struct ArtistLine: View {
    let artist: ArtistRow

    var body: some View {
        NavigationLink(value: OpenedList.artist(artist.name)) {
            NameRow(kind: .artist, name: artist.name, count: artist.count).padding(.vertical, 4)
        }
        .accessibilityIdentifier("artist-\(artist.name)")
    }
}
