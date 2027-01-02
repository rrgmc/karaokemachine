import SwiftUI

/// A song that this phone asked for, and where it stands.
struct MySongRow: View {
    let title: String
    /// Whose it is, on a phone with several singers.
    var singer: String?
    /// Such as `In the queue, place 2`.
    let state: String
    let cancelLabel: String
    /// None for a song that can no longer be taken back.
    var cancel: (() -> Void)?

    var body: some View {
        HStack(spacing: 8) {
            VStack(alignment: .leading, spacing: 2) {
                Text(verbatim: title).font(.headline).foregroundStyle(Color(.text))
                Text(verbatim: [singer, state].compactMap(\.self).joined(separator: " · "))
                    .font(.detail)
                    .foregroundStyle(Color(.textDim))
            }
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)
            .accessibilityElement(children: .combine)
            if let cancel {
                IconButton(label: cancelLabel, icon: .close, kind: .destructive, action: cancel)
            }
        }
        .padding(.vertical, 6)
        .frame(minHeight: rowHeight)
        .contentShape(.rect)
        .pointerMenu(cancel.map { [RowAction(title: cancelLabel, icon: .close, isDestructive: true, perform: $0)] } ?? [])
    }
}

/// The heading of one part of a long list. With `isOpen` it also folds that part.
struct ListHead: View {
    let text: String
    var isOpen: Binding<Bool>?

    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        if let isOpen {
            Button {
                withAnimation(reduceMotion ? nil : .easeOut(duration: 0.2)) { isOpen.wrappedValue.toggle() }
            } label: {
                HStack(spacing: 6) {
                    words
                    Mark(isOpen.wrappedValue ? .unfolded : .folded, size: 16)
                        .foregroundStyle(Color(.actionText))
                    Spacer(minLength: 0)
                }
                .headSpace()
                .contentShape(.rect)
            }
            .buttonStyle(.plain)
        } else {
            words.headSpace()
        }
    }

    private var words: some View {
        Text(verbatim: text)
            .font(.label.weight(.semibold))
            .foregroundStyle(Color(.textDim))
            .fixedSize(horizontal: false, vertical: true)
            .accessibilityAddTraits(.isHeader)
    }
}

extension View {
    fileprivate func headSpace() -> some View { padding(.top, 12).frame(minHeight: touchTarget) }
}
