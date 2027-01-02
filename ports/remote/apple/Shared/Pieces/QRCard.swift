import SwiftUI

/// The squares of a QR code. The Rust core makes them, because it chooses how a folder is packed.
struct QRCode: Equatable {
    /// How many squares a side has, without the border.
    let side: Int
    /// Row by row from the top left, `side * side` of them. `true` is dark.
    let squares: [Bool]
}

/// A code for another device's camera. **Black on white in the dark set too**: a code is dark on
/// light, and many readers find no other kind.
struct QRCard: View {
    let code: QRCode
    /// What VoiceOver says, such as `Code for Duets`.
    let label: String

    /// The white border that a reader needs, in squares. The standard asks for four.
    private static let border = 4

    var body: some View {
        Canvas { context, size in
            // Whole pixels, or a dense code gets lines between its squares.
            let square = size.width / CGFloat(code.side + 2 * Self.border)
            var dark = Path()
            for (index, isDark) in code.squares.enumerated() where isDark {
                dark.addRect(
                    CGRect(
                        x: CGFloat(index % code.side + Self.border) * square,
                        y: CGFloat(index / code.side + Self.border) * square,
                        width: square, height: square))
            }
            context.fill(dark, with: .color(.black), style: FillStyle(antialiased: false))
        }
        .aspectRatio(1, contentMode: .fit)
        .background(.white, in: .rect(cornerRadius: 12))
        .overlay(RoundedRectangle(cornerRadius: 12).strokeBorder(Color(.divider)))
        .frame(maxWidth: 352)
        .frame(maxWidth: .infinity)
        .accessibilityElement()
        .accessibilityLabel(label)
        .accessibilityAddTraits(.isImage)
    }
}

#if DEBUG
import CoreImage.CIFilterBuiltins

extension QRCode {
    /// A code made by the system, for a sample. The app's own come from the Rust core.
    static func sample(_ text: String) -> QRCode {
        let filter = CIFilter.qrCodeGenerator()
        filter.message = Data(text.utf8)
        filter.correctionLevel = "L"
        // One pixel for each square, with a border of one.
        guard let image = filter.outputImage else { return QRCode(side: 0, squares: []) }
        let area = image.extent.insetBy(dx: 1, dy: 1)
        let side = Int(area.width)
        var pixels = [UInt8](repeating: 0, count: side * side)
        CIContext().render(
            image, toBitmap: &pixels, rowBytes: side, bounds: area, format: .R8,
            colorSpace: nil)
        return QRCode(side: side, squares: pixels.map { $0 < 128 })
    }
}

struct QRSamples: View {
    var body: some View {
        VStack(spacing: 24) {
            QRCard(code: .sample("KM Remote"), label: "Code for Duets")
            QRCard(code: .sample(String(repeating: "0123456789", count: 60)), label: "Código de Duetos")
        }
    }
}

#Preview("Light") { QRSamples().sample(.light) }
#Preview("Dark") { QRSamples().sample(.dark) }
#Preview("Largest text") { QRSamples().sample(.largest) }
#endif
