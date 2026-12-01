import Foundation
import XCTest

final class SimulatorWorkspaceBackupTests: XCTestCase {
    private let identifier = "org.marketweft.terminal"
    private let quote = "IOSCSV OHLCV. Open 27.00, high 30.00, low 26.00, close 29.00, volume 800"

    @MainActor
    private func openBackupPanel(in web: XCUIElement) {
        let backup = web.buttons["Workspace backup"]
        let ready = XCTNSPredicateExpectation(
            predicate: NSPredicate(format: "exists == true AND enabled == true AND hittable == true"),
            object: backup
        )
        XCTAssertEqual(XCTWaiter.wait(for: [ready], timeout: 30), .completed, web.debugDescription)
        backup.tap()

        let export = web.buttons["Export workspace"]
        if !export.waitForExistence(timeout: 5), backup.isEnabled, backup.isHittable {
            backup.tap()
        }
        XCTAssertTrue(export.waitForExistence(timeout: 15), "Workspace backup panel did not open. \(web.debugDescription)")
    }

    @MainActor
    private func showVerifiedPreview(in web: XCUIElement) {
        let message = web.staticTexts.matching(NSPredicate(format: "label BEGINSWITH %@", "Checksums verified.")).firstMatch
        XCTAssertTrue(message.waitForExistence(timeout: 20), web.debugDescription)
        XCTAssertTrue(web.staticTexts["LOCAL:IOSCSV"].firstMatch.exists, web.debugDescription)
    }

    @MainActor
    func testExportsWorkspaceToFiles() throws {
        continueAfterFailure = false
        let app = XCUIApplication(bundleIdentifier: identifier)
        app.launch()
        defer { app.terminate() }
        let web = app.webViews.firstMatch
        openBackupPanel(in: web)
        web.buttons["Export workspace"].tap()
        XCTAssertTrue(web.staticTexts["Workspace backup prepared for download."].waitForExistence(timeout: 20), web.debugDescription)

        let format = ISO8601DateFormatter()
        format.formatOptions = [.withFullDate, .withDashSeparatorInDate]
        format.timeZone = TimeZone(secondsFromGMT: 0)
        let day = format.string(from: Date())
        chooseSimulatorFile(in: app, input: "Backup file", folders: ["MarketWeft", "Downloads"], filename: "marketweft-workspace-\(day).marketweft.json")
        showVerifiedPreview(in: web)
        print("Verified that the workspace backup is readable through Files and passes checksum verification.")
    }

    @MainActor
    func testRestoresWorkspaceIntoFreshInstall() throws {
        continueAfterFailure = false
        let app = XCUIApplication(bundleIdentifier: identifier)
        app.launch()
        defer { app.terminate() }
        let web = app.webViews.firstMatch
        let readout = web.descendants(matching: .any).matching(NSPredicate(format: "label == %@", quote)).firstMatch
        XCTAssertTrue(web.buttons["Workspace backup"].waitForExistence(timeout: 30), app.debugDescription)
        XCTAssertFalse(readout.exists, app.debugDescription)
        openBackupPanel(in: web)

        chooseSimulatorFile(in: app, input: "Backup file", folders: ["MarketWeft Test Files"], filename: "preserved-workspace.marketweft.json")
        showVerifiedPreview(in: web)
        let restore = web.buttons["Restore workspace"]
        XCTAssertTrue(restore.isEnabled, web.debugDescription)
        if !restore.isHittable { web.swipeUp() }
        restore.tap()
        XCTAssertTrue(readout.waitForExistence(timeout: 25), app.debugDescription)
        print("Verified a fresh iOS install restored the exported workspace and its exact original OHLCV.")
    }
}
