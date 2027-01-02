import SwiftUI

// A list of songs without a mouse, on the Mac: the arrows select a row, as in every Mac's list, Return does
// what the row is for, and the menu bar acts on the selected row. A phone has none of this.

#if os(macOS)
/// The list itself, one row of which can be selected.
struct SongList<Rows: View>: View {
    @Bindable var list: BrowseList
    @ViewBuilder let rows: Rows

    var body: some View { List(selection: $list.selected) { rows } }
}

struct ListKeys: ViewModifier {
    let list: BrowseList
    let open: (OpenedList) -> Void

    @Environment(RemoteStore.self) private var store
    @FocusState private var isFocused: Bool

    func body(content: Content) -> some View {
        content
            .focused($isFocused)
            .environment(\.isListFocused, isFocused)
            // Not left to the system's list: it scrolls to a row whose height it only guesses, and stops with
            // half of the selected row under the edge.
            .onKeyPress(.downArrow) { move(1) }
            .onKeyPress(.upArrow) { move(-1) }
            .onKeyPress(.return) {
                if let opened = list.selectedList {
                    open(opened)
                } else if let song = list.selectedSong, store.offers.askForSongs, store.awayReason == nil {
                    Task { await store.add(song.number) }
                } else {
                    return .ignored
                }
                return .handled
            }
            // The text stays, and the arrows go through what it found.
            .onSubmit(of: .search) {
                isFocused = true
                if list.selected == nil { list.select(by: 1) }
            }
            .onAppear { isFocused = true }
            .onChange(of: list.selected) { _, row in if let row { list.scroll.reveal(row) } }
            .sheet(item: Binding { list.filing } set: { list.filing = $0 }) { song in
                FilingSheet(number: song.number, store: store).environment(store)
            }
    }

    private func move(_ step: Int) -> KeyPress.Result {
        list.select(by: step)
        return .handled
    }
}

extension SongRecord: @retroactive Identifiable {
    public var id: Int32 { number }
}

/// The ground of a row that is selected, or under the pointer. The rows of a `plainList` have the screen's own
/// ground, which hides the system's.
struct SelectableRow: ViewModifier {
    let list: BrowseList
    let row: Int

    @Environment(\.isListFocused) private var isFocused
    @State private var isPointed = false

    func body(content: Content) -> some View {
        let isSelected = list.selected == row
        content
            .contentShape(.rect)
            .onHover { isPointed = $0 }
            .listRowBackground(
                ZStack {
                    Color(.screen)
                    RoundedRectangle(cornerRadius: 8)
                        .fill(Color(isSelected && isFocused ? .actionSoft : .surface))
                        .opacity(isSelected ? 1 : isPointed ? 0.6 : 0)
                        .padding(.horizontal, 8)
                })
    }
}

extension EnvironmentValues {
    /// Whether the keyboard is in the list of songs.
    @Entry fileprivate var isListFocused = false
}
#else
struct SongList<Rows: View>: View {
    let list: BrowseList
    @ViewBuilder let rows: Rows

    var body: some View { List { rows } }
}
#endif
