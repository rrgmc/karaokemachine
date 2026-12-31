import AppKit
import SwiftUI

@testable import KaraokeRemoteNative

/// A window that is laid out and drawn and is never on the screen.
@MainActor
final class MacWindow {
    let window: NSWindow

    init(_ content: some View, size: CGSize = CGSize(width: 1040, height: 720), isDark: Bool = false) {
        let host = NSHostingController(rootView: content)
        host.sceneBridgingOptions = [.title, .toolbars]
        window = NSWindow(contentViewController: host)
        window.styleMask = [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView]
        window.isReleasedWhenClosed = false
        window.appearance = NSAppearance(named: isDark ? .darkAqua : .aqua)
        window.setContentSize(size)
        window.layoutIfNeeded()
    }

    func close() { window.close() }

    /// Lets SwiftUI answer the last change.
    func settle(_ time: Duration = .milliseconds(300)) async {
        try? await Task.sleep(for: time)
        window.layoutIfNeeded()
    }

    /// The whole window with its title bar, at a Retina screen's scale.
    func picture() -> NSBitmapImageRep? {
        guard let frame = window.contentView?.superview else { return nil }
        let size = frame.bounds.size
        guard
            let picture = NSBitmapImageRep(
                bitmapDataPlanes: nil, pixelsWide: Int(size.width * 2), pixelsHigh: Int(size.height * 2),
                bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
                colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)
        else { return nil }
        picture.size = size
        frame.cacheDisplay(in: frame.bounds, to: picture)
        return picture
    }
}
