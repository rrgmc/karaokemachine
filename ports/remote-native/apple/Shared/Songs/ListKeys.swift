import SwiftUI

// A list of songs without a mouse, on the Mac: the arrows select a row, Return does what the row is for,
// and the menu bar acts on the selected row. A phone has none of this.

#if os(macOS)
struct ListKeys: ViewModifier {
    let list: BrowseList
    let open: (OpenedList) -> Void

    @Environment(RemoteStore.self) private var store
    @FocusState private var isFocused: Bool

    /// The rows that Page Up and Page Down pass. It is a little less than a window shows.
    private static let page = 8

    func body(content: Content) -> some View {
        ScrollViewReader { scroller in
            content
                .focusable()
                .focusEffectDisabled()
                .focused($isFocused)
                .environment(\.isListFocused, isFocused)
                .onKeyPress(keys: [.upArrow, .downArrow, .pageUp, .pageDown, .home, .end]) { press in
                    // With ⌘ and the others it is a command of the menu bar.
                    guard press.modifiers.isDisjoint(with: [.command, .option, .control, .shift]) else { return .ignored }
                    switch press.key {
                    case .upArrow: list.select(by: -1)
                    case .downArrow: list.select(by: 1)
                    case .pageUp: list.select(by: -Self.page)
                    case .pageDown: list.select(by: Self.page)
                    case .home: list.select(by: -list.count)
                    default: list.select(by: list.count)
                    }
                    return .handled
                }
                .onKeyPress(.return) {
                    if let opened = list.selectedList {
                        open(opened)
                    } else if let song = list.selectedSong, store.offers.askForSongs {
                        Task { await store.add(song.number) }
                    } else {
                        return .ignored
                    }
                    return .handled
                }
                // The text stays, and the arrows go through what it found.
                .onSubmit(of: .search) {
                    isFocused = true
                    if list.selected == nil { list.select(by: 0) }
                }
                .onChange(of: list.selected) {
                    // No anchor: a row that is on the screen already does not move.
                    if let row = list.selected { scroller.scrollTo(row) }
                }
                .onAppear { isFocused = true }
                .sheet(item: Binding { list.filing } set: { list.filing = $0 }) { song in
                    FilingSheet(number: song.number, store: store).environment(store)
                }
        }
    }
}

extension SongRecord: @retroactive Identifiable {
    public var id: Int32 { number }
}

/// The ground of a row that is selected, and a click that selects it.
struct SelectableRow: ViewModifier {
    let list: BrowseList
    let row: Int

    @Environment(\.isListFocused) private var isFocused
    @State private var isPointed = false

    func body(content: Content) -> some View {
        let isSelected = list.selected == row
        content
            .background {
                RoundedRectangle(cornerRadius: 8)
                    .fill(Color(isSelected && isFocused ? .actionSoft : .surface))
                    .opacity(isSelected ? 1 : isPointed ? 0.6 : 0)
                    .padding(.horizontal, -8)
            }
            .onHover { isPointed = $0 }
            // Beside the row's own buttons and links, which go on working.
            .simultaneousGesture(TapGesture().onEnded { list.selected = row })
            .accessibilityAddTraits(isSelected ? .isSelected : [])
    }
}

extension EnvironmentValues {
    /// Whether the keyboard is in the list of songs.
    @Entry fileprivate var isListFocused = false
}
#else
struct ListKeys: ViewModifier {
    let list: BrowseList
    let open: (OpenedList) -> Void

    func body(content: Content) -> some View { content }
}

struct SelectableRow: ViewModifier {
    let list: BrowseList
    let row: Int

    func body(content: Content) -> some View { content }
}
#endif
