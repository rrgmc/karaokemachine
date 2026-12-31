import SwiftUI

/// A song of the queue, as a list selects it. It is a type of its own, so that no other row of the same
/// list can be selected.
struct SelectedEntry: Hashable {
    let id: Int64
}

/// A list that holds the queue. On the Mac one of its songs can be selected, for the menu bar.
struct QueueList<Rows: View>: View {
    @ViewBuilder let rows: Rows

    #if os(macOS)
    @Environment(ScreenModels.self) private var screens

    var body: some View {
        @Bindable var screens = screens
        List(selection: $screens.queueEntry) { Group { rows }.plainRows() }.plainList()
    }
    #else
    var body: some View { List { Group { rows }.plainRows() }.plainList() }
    #endif
}

extension View {
    /// A list on the app's own ground. The rows bring their own space above and below.
    func plainList() -> some View {
        listStyle(.plain)
            .scrollContentBackground(.hidden)
            .environment(\.defaultMinListRowHeight, 0)
    }

    /// The rows of a `plainList`: put it on a `Group` around all of them.
    func plainRows() -> some View {
        listRowInsets(EdgeInsets(top: 0, leading: 16, bottom: 0, trailing: 16))
            .listRowBackground(Color(.screen))
            .listRowSeparatorTint(Color(.divider))
            .alignmentGuide(.listRowSeparatorLeading) { _ in 0 }
    }

    /// The box around a text field.
    func fieldBox() -> some View {
        textFieldStyle(.plain)
            .autocorrectionDisabled()
            .foregroundStyle(Color(.text))
            .padding(.horizontal, 12)
            .frame(minHeight: touchTarget)
            .background(Color(.surface), in: .rect(cornerRadius: 12))
            .overlay(RoundedRectangle(cornerRadius: 12).strokeBorder(Color(.divider)))
    }

    /// A text field that shares its line with a button when `ViewThatFits` finds room. The width it asks
    /// for does not follow its text. Otherwise the choice would change while somebody types, and the
    /// field of the other layout has neither the keyboard nor the key that was just pressed.
    func besideItsButton(_ width: CGFloat) -> some View {
        frame(minWidth: width, idealWidth: width, maxWidth: .infinity)
    }
}
