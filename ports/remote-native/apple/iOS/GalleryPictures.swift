#if DEBUG
import SwiftUI
import UIKit

/// Saves a picture of each gallery page in each look, then ends the app. Each picture is as tall as
/// its page, so nothing has to be scrolled to be seen.
///
/// `tools/port/remote-native/apple/gallery.sh` starts it with `-gallery-pictures <folder>`. The
/// simulator lets an app write to the Mac's own folders, and a device does not.
@MainActor enum GalleryPictures {
    static func runIfAsked() {
        guard let folder = UserDefaults.standard.string(forKey: "gallery-pictures") else { return }
        Task {
            do {
                try await save(to: URL(filePath: folder, directoryHint: .isDirectory))
                exit(0)
            } catch {
                print("gallery: \(error)")
                exit(1)
            }
        }
    }

    private struct NoWindow: Error {}
    private struct NotDrawn: Error { let picture: String }

    /// The tallest picture. The system draws no window much taller than this, so a longer page
    /// becomes several.
    private static let tallest: CGFloat = 2400

    private static func save(to folder: URL) async throws {
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        // The app's own window comes first, and gives the width of the screen.
        var scene: UIWindowScene?
        for _ in 0..<100 where scene?.keyWindow == nil || scene?.activationState != .foregroundActive {
            try await Task.sleep(for: .milliseconds(100))
            scene = UIApplication.shared.connectedScenes.first as? UIWindowScene
        }
        guard let scene, let screen = scene.keyWindow else { throw NoWindow() }

        for page in GalleryPage.allCases {
            for look in SampleLook.allCases {
                try await save(page, look, scene: scene, width: screen.bounds.width, to: folder)
            }
        }
    }

    private static func save(
        _ page: GalleryPage, _ look: SampleLook, scene: UIWindowScene, width: CGFloat, to folder: URL
    ) async throws {
        let host = UIHostingController(rootView: page.samples.padding(16).background(Color(.screen)))
        host.safeAreaRegions = []
        host.view.backgroundColor = UIColor(resource: .screen)
        let holder = UIViewController()
        let window = UIWindow(windowScene: scene)
        window.rootViewController = holder
        window.overrideUserInterfaceStyle = look == .dark ? .dark : .light
        window.traitOverrides.preferredContentSizeCategory =
            look == .largest ? .accessibilityExtraExtraExtraLarge : .large
        window.isHidden = false
        holder.addChild(host)
        holder.view.addSubview(host.view)
        host.didMove(toParent: holder)
        window.layoutIfNeeded()

        let height = host.sizeThatFits(in: CGSize(width: width, height: .greatestFiniteMagnitude)).height
            .rounded(.up)
        let parts = Int((height / tallest).rounded(.up))
        for part in 0..<parts {
            let top = CGFloat(part) * tallest
            window.frame = CGRect(x: 0, y: 0, width: width, height: min(height - top, tallest))
            host.view.frame = CGRect(x: 0, y: -top, width: width, height: height)
            window.layoutIfNeeded()
            // Bars, menus and sliders settle after their first frame.
            try await Task.sleep(for: .milliseconds(400))
            let name = "\(page.rawValue)-\(look.rawValue)\(part == 0 ? "" : "-\(part + 1)").png"
            guard try await draw(window, to: folder.appending(path: name)) else {
                throw NotDrawn(picture: name)
            }
        }
        window.isHidden = true
    }

    /// The system refuses to draw a window while the app is not in front, as when the simulator has
    /// just started. The picture would be blank, so this tries again for ten seconds.
    private static func draw(_ window: UIWindow, to file: URL) async throws -> Bool {
        let format = UIGraphicsImageRendererFormat()
        // The screen's own scale. A smaller one loses some of the dividers, which are one pixel high.
        format.scale = window.screen.scale
        format.preferredRange = .standard
        for _ in 0..<20 {
            var isDrawn = false
            let picture = UIGraphicsImageRenderer(size: window.bounds.size, format: format).pngData { _ in
                isDrawn = window.drawHierarchy(in: window.bounds, afterScreenUpdates: true)
            }
            if isDrawn {
                try picture.write(to: file)
                return true
            }
            try await Task.sleep(for: .milliseconds(500))
        }
        return false
    }
}
#endif
