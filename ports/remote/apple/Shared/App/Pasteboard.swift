#if os(macOS)
import AppKit
#else
import UIKit
#endif

/// The system's clipboard, for which SwiftUI has no button with the app's own look.
@MainActor enum Pasteboard {
    static func copy(_ text: String) {
        #if os(macOS)
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(text, forType: .string)
        #else
        UIPasteboard.general.string = text
        #endif
    }
}
