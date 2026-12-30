import SwiftUI

/// One of the generated icons, sized with the text around it.
///
/// VoiceOver never reads it: the control or the row that it stands in has the words.
struct Mark: View {
    private let icon: ImageResource
    private let limit: CGFloat
    @ScaledMetric private var size: CGFloat

    /// `size` is the icon's size at the standard text size. It grows with the text, up to twice that:
    /// a mark is a shape, and stays clear long before the largest text does.
    init(_ icon: ImageResource, size: CGFloat = 20) {
        self.icon = icon
        limit = size * 2
        _size = ScaledMetric(wrappedValue: size, relativeTo: .body)
    }

    var body: some View {
        Image(icon)
            .resizable()
            .scaledToFit()
            .frame(width: min(size, limit), height: min(size, limit))
            .accessibilityHidden(true)
    }
}

/// The smallest side of anything that can be touched, in points.
let touchTarget: CGFloat = 44

/// The line between two rows, one point high as on the web page. `Divider` is one pixel, and at some
/// heights it is rounded away.
struct RowLine: View {
    var body: some View {
        Rectangle().fill(Color(.divider)).frame(height: 1).accessibilityHidden(true)
    }
}
