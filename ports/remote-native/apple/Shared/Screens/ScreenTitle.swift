import SwiftUI

extension View {
    /// The title of a screen whose content is a column: large on a phone. On an iPad it stands over the
    /// column, which is in the middle there.
    func screenTitle(_ text: String) -> some View { modifier(ScreenTitle(text: text)) }
}

private struct ScreenTitle: ViewModifier {
    let text: String

    #if os(iOS)
    @Environment(\.horizontalSizeClass) private var width
    #endif

    func body(content: Content) -> some View {
        content
            .navigationTitle(Text(verbatim: text))
            #if os(iOS)
            .navigationBarTitleDisplayMode(width == .regular ? .inline : .large)
            #endif
    }
}
