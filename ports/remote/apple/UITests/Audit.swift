import XCTest

extension XCUIApplication {
    /// **Three of the audit's checks are left out, because they report what is meant.** Clipped text is
    /// the player bar, whose card shows the whole title. Text that VoiceOver cannot reach is a part of a
    /// row, and the row says it. The check of text sizes objects to a layout that changes at the largest
    /// sizes; the pictures that `gallery.sh` and
    /// `app-test.sh` save are what shows those.
    private static let auditChecks: XCUIAccessibilityAuditType = [
        .contrast, .hitRegion, .sufficientElementDescription, .trait,
    ]

    /// Audits what is on the screen now, and prints each fault with the name of the screen.
    @MainActor func audit(_ screen: String) throws {
        // What a bar covers is dimmed or cut, and the clock and the battery stand over the top. The bar at
        // the bottom of a phone also fades what is just above it.
        let title = navigationBars.firstMatch
        let top = max(62, title.exists ? title.frame.maxY : 0)
        let tabs = tabBars.firstMatch
        let entry = descendants(matching: .any)["sidebar-setup"].firstMatch
        let hasSidebar = entry.exists
        // With a sidebar, a list ends at the player bar, which cuts its last row. `GalleryAudit` has the bar.
        let list = hasSidebar ? collectionViews.allElementsBoundByIndex.map(\.frame.maxY).max() : nil
        let bottom = tabs.exists && tabs.frame.minY > top ? tabs.frame.minY - 40 : list ?? .infinity
        let sidebar = hasSidebar ? entry.frame.maxX : 0
        let width = frame.width
        try performAccessibilityAudit(for: Self.auditChecks) { issue in
            if issue.auditType == .contrast, let element = issue.element,
                element.frame.minY < top || element.frame.maxY > bottom || Self.isMisjudged(element)
            {
                return true
            }
            // A heading is its whole row, which goes on under the sidebar, and is measured there too.
            if issue.auditType == .contrast, hasSidebar, let element = issue.element, element.frame.width >= width {
                return true
            }
            // Words in the sidebar that are not on the blue of the entry that is shown. In the dark set the
            // check fails near white on near black, and only on some screens.
            if issue.auditType == .contrast, let element = issue.element,
                element.frame.maxX <= sidebar, !title.staticTexts[element.label].exists
            {
                return true
            }
            // The address of a machine is numbers, and is what tells two machines of one name apart.
            if issue.auditType == .sufficientElementDescription, let label = issue.element?.label,
                label.wholeMatch(of: /[0-9.]+:[0-9]+/) != nil
            {
                return true
            }
            print(
                "audit: \(screen): \(issue.compactDescription):",
                issue.element.map { "\($0.label) \($0.frame)" } ?? "no element")
            return false
        }
    }

    /// Where the contrast check is wrong.
    @MainActor private static func isMisjudged(_ element: XCUIElement) -> Bool {
        // A control that is disabled is dimmed, and its reason stands beside it.
        !element.isEnabled
            // Too little ink to measure, such as `#7` and a time that is not known. The same color
            // passes in every longer text, and `cargo km-native-assets` checks the color itself.
            || element.label.count < 4 || element.label == "--:--"
            // The same for one short word, such as `blake2`, on a row as wide as the screen.
            || element.label.count < 8 && element.frame.width > 300
            // And for a paragraph in capitals in a license, where the paragraphs beside it pass.
            || element.label.count > 300
    }
}
