import SwiftUI

/// What stands above a list and stays there while the list scrolls.
///
/// **In a window with no room for a few rows under it, the top is the list's first row** and scrolls with it:
/// a phone on its side, or one with the largest text. `list` then gets the top, and draws it above everything
/// else.
struct FixedTop<Top: View, Rows: View>: View {
    @ViewBuilder let top: Top
    @ViewBuilder let list: (_ first: MeasuredTop<Top>?) -> Rows

    /// About three songs. It grows with the text.
    @ScaledMetric private var room: CGFloat = 200
    @State private var window: CGFloat = 0
    @State private var height: CGFloat = 0

    private var isLow: Bool { window > 0 && window - height < min(room, 300) }

    var body: some View {
        let measured = MeasuredTop(top: top) { height = $0 }
        VStack(spacing: 0) {
            if !isLow {
                measured.padding(.horizontal, 16)
                RowLine()
            }
            list(isLow ? measured : nil)
        }
        .onGeometryChange(for: CGFloat.self, of: \.size.height) { window = $0 }
    }
}

/// A top that tells how high it is, wherever it is drawn.
struct MeasuredTop<Top: View>: View {
    let top: Top
    let tell: @MainActor (CGFloat) -> Void

    var body: some View {
        top
            .padding(.bottom, 8)
            .frame(maxWidth: .infinity, alignment: .leading)
            .onGeometryChange(for: CGFloat.self, of: \.size.height) { tell($0) }
    }
}
