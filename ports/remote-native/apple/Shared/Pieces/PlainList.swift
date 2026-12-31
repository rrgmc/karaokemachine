import SwiftUI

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
}
