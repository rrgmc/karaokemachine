import AppKit
import KmRemoteNative
import SwiftUI
import XCTest

@testable import KaraokeRemoteNative

/// What the Mac's Settings window says about the app: newer releases, and the licenses.
@MainActor
final class MacAboutTests: XCTestCase {
    func testTheSettingsWindowOffersTheDailyCheck() async throws {
        let evening = await Evening.open(language: "en")
        evening.app.pane = .machine
        let settings = MacWindow(MacSettings(app: evening.app), size: MacSettings.size)
        defer { settings.close() }
        await settings.settle(.seconds(1))
        let daily = try XCTUnwrap(settings.views(of: NSSwitch.self).first)
        XCTAssertEqual(daily.state, .on)
        daily.performClick(nil)
        for _ in 0..<30 where evening.session.updatesCard?.automatic != false {
            await settings.settle(.milliseconds(100))
        }
        XCTAssertEqual(evening.session.updatesCard?.automatic, false)
        XCTAssertEqual(settings.views(of: NSSwitch.self).first?.state, .off)
    }

    func testAnAppThatAStoreUpdatesHasNoSwitch() async {
        let evening = await Evening.open(language: "en")
        evening.session.updatesCard = nil
        evening.app.pane = .machine
        let settings = MacWindow(MacSettings(app: evening.app), size: MacSettings.size)
        defer { settings.close() }
        await settings.settle(.seconds(1))
        XCTAssertTrue(settings.views(of: NSSwitch.self).isEmpty)
    }

    func testTheSheetListsEveryLicense() async throws {
        let evening = await Evening.open(language: "en")
        let sheet = MacWindow(LicensesSheet().environment(evening.app.store), size: LicensesSheet.size)
        defer { sheet.close() }
        await sheet.settle(.seconds(1))
        let list = try XCTUnwrap(sheet.views(of: NSTableView.self).first)
        XCTAssertEqual(list.numberOfRows, licenses().count)
        XCTAssertEqual(list.selectedRow, 0, "a text is there at once")
        list.selectRowIndexes([5], byExtendingSelection: false)
        await sheet.settle()
        XCTAssertEqual(list.selectedRow, 5)
    }
}
