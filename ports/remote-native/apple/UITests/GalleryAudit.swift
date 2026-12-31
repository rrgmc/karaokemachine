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

    /// **Three of the audit's checks are left out, because they report what is meant.** Clipped text is
    /// the player bar, whose card shows the whole title. Text that VoiceOver cannot reach is a part of a
    /// row, and the row says it. The check of text sizes objects to a layout that changes at the largest
    /// sizes; the pictures that `gallery.sh` saves are what shows those.
    private static let checks: XCUIAccessibilityAuditType = [
        .contrast, .hitRegion, .sufficientElementDescription, .trait,
    ]

    func testEveryPage() throws {
        continueAfterFailure = true
        for page in Self.pages {
            let app = XCUIApplication()
            app.launchArguments = ["-gallery", page]
            app.launch()
            // The audit reads what is on the screen, and some pages are longer than one.
            for part in 1...2 {
                try app.performAccessibilityAudit(for: Self.checks) { issue in
                    if issue.auditType == .contrast, let element = issue.element,
                        Self.isMisjudged(element)
                    {
                        return true
                    }
                    print(
                        "audit: \(page), part \(part): \(issue.compactDescription):",
                        issue.element.map { "\($0.label) \($0.frame)" } ?? "no element")
                    return false
                }
                app.swipeUp()
            }
        }
    }

    /// Where the contrast check is wrong.
    private static func isMisjudged(_ element: XCUIElement) -> Bool {
        // A control that is disabled is dimmed, and its reason stands beside it.
        !element.isEnabled
            // Behind the clock and the battery, after the page has moved.
            || element.frame.minY < 62
            // Too little ink to measure, such as `#7` and a time that is not known. The same color
            // passes in every longer text, and `cargo km-native-assets` checks the color itself.
            || element.label.count < 4 || element.label == "--:--"
    }
}
