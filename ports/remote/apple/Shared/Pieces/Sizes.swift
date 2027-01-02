import SwiftUI

// What a pointer and a Mac's smaller text need in another size than a finger does.

/// The smallest side of anything that can be pressed, in points: a finger's on iOS, and a pointer's on
/// the Mac.
#if os(macOS)
let touchTarget: CGFloat = 32
#else
let touchTarget: CGFloat = 44
#endif

/// The side of a round button's circle, at every size of the text.
let circleSide = besideText(36)

/// The least height of a row with two lines.
#if os(macOS)
let rowHeight: CGFloat = 44
#else
let rowHeight: CGFloat = 56
#endif

/// A size drawn for a phone, as large as it is beside this system's text. The Mac's is a fifth smaller.
func besideText(_ size: CGFloat) -> CGFloat {
    #if os(macOS)
    (size * 0.8).rounded()
    #else
    size
    #endif
}

extension Font {
    // **The Mac's own `footnote` is 10 points and its `subheadline` 11**, which is too small for a line that
    // somebody has to read.

    /// The second line of a row, a hint, and a reason.
    static var detail: Font {
        #if os(macOS)
        .subheadline
        #else
        .footnote
        #endif
    }

    /// The words of a button and of a heading over a list.
    static var label: Font {
        #if os(macOS)
        .callout
        #else
        .subheadline
        #endif
    }
}

extension View {
    /// Answers a pointer that stands on something that can be pressed. A finger has no such moment, so
    /// nothing changes on a phone.
    func pointed(in shape: some Shape) -> some View { modifier(Pointed(shape: AnyShape(shape))) }
}

private struct Pointed: ViewModifier {
    let shape: AnyShape

    #if os(macOS)
    @Environment(\.isEnabled) private var isEnabled
    @State private var isPointed = false

    func body(content: Content) -> some View {
        content
            .overlay {
                shape.fill(Color(.text)).opacity(isPointed && isEnabled ? 0.08 : 0).allowsHitTesting(false)
            }
            .onHover { isPointed = $0 }
    }
    #else
    func body(content: Content) -> some View { content }
    #endif
}
