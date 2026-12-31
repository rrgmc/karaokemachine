import XCTest

/// Apple's accessibility audit over each gallery page: contrast, touch targets, and missing labels and
/// traits.
@MainActor
final class GalleryAudit: XCTestCase {
    /// `GalleryPage`'s cases. A test of the interface runs beside the app and cannot see its types.
    private static let pages = [
        "buttons", "songs", "queue", "names", "filters", "banners", "player", "transport", "bar", "states",
        "qr", "folders", "steps", "camera", "screen",
    ]

    func testEveryPage() throws {
        continueAfterFailure = true
        for page in Self.pages {
            let app = XCUIApplication()
            app.launchArguments = ["-gallery", page]
            app.launch()
            // The audit reads what is on the screen, and some pages are longer than one.
            for part in 1...2 {
                try app.audit("\(page), part \(part)")
                app.swipeUp()
            }
        }
    }
}
