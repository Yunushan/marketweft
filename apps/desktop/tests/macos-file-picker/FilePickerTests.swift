import Foundation
import XCTest

final class FilePickerTests: XCTestCase {
    @MainActor
    func testNativeImportAndWorkspaceUpgrade() throws {
        continueAfterFailure = false
        let testBundle = Bundle(for: Self.self)
        let appPath = try XCTUnwrap(testBundle.object(forInfoDictionaryKey: "MarketWeftApplicationPath") as? String)
        let csvPath = try XCTUnwrap(testBundle.object(forInfoDictionaryKey: "MarketWeftCSVPath") as? String)
        let candidatePath = try XCTUnwrap(testBundle.object(forInfoDictionaryKey: "MarketWeftCandidatePath") as? String)
        XCTAssertTrue(FileManager.default.isReadableFile(atPath: csvPath))

        let installed = URL(fileURLWithPath: appPath, isDirectory: true)
        let candidate = URL(fileURLWithPath: candidatePath, isDirectory: true)
        let app = XCUIApplication(url: installed)
        app.launch()
        defer { app.terminate() }
        try importFixture(app, csvPath: csvPath)
        let web = app.webViews.firstMatch
        verifyQuote(web)
        let indicators = web.buttons.matching(NSPredicate(format: "title == %@", "Indicators 1")).firstMatch
        XCTAssertTrue(indicators.waitForExistence(timeout: 10), web.debugDescription)
        indicators.click()
        let ema = web.checkBoxes.matching(NSPredicate(format: "title CONTAINS %@ OR label CONTAINS %@", "Exponential moving average", "Exponential moving average")).firstMatch
        XCTAssertTrue(ema.waitForExistence(timeout: 10), web.debugDescription)
        ema.click()
        web.buttons["Close dialog"].click()
        verifyWorkspace(app)

        app.terminate()
        app.launch()
        verifyWorkspace(app)
        app.terminate()

        // Move aside the previous bundle without touching the user's profile or its sibling files.
        let previous = installed.deletingLastPathComponent().appendingPathComponent("Previous.app")
        try FileManager.default.moveItem(at: installed, to: previous)
        try FileManager.default.moveItem(at: candidate, to: installed)
        let upgraded = XCUIApplication(url: installed)
        upgraded.launch()
        defer { upgraded.terminate() }
        verifyWorkspace(upgraded)
        print("Verified native macOS file selection and retained workspace after bundle replacement.")
    }

    @MainActor
    private func importFixture(_ app: XCUIApplication, csvPath: String) throws {
        let web = app.webViews.firstMatch
        let importButton = web.buttons["Import CSV"]
        XCTAssertTrue(importButton.waitForExistence(timeout: 30), app.debugDescription)
        importButton.click()

        let symbol = web.textFields.matching(
            NSPredicate(format: "label == %@ OR placeholderValue == %@", "Symbol", "e.g. ABC")
        ).firstMatch
        XCTAssertTrue(symbol.waitForExistence(timeout: 10), web.debugDescription)
        symbol.click()
        symbol.typeText("MACPICKER")

        let chooseFile = web.buttons.matching(NSPredicate(format: "value ==[c] %@", "no file selected")).firstMatch
        XCTAssertTrue(chooseFile.waitForExistence(timeout: 10), web.debugDescription)
        chooseFile.click()

        let openButton = app.buttons["Open"].firstMatch
        XCTAssertTrue(openButton.waitForExistence(timeout: 10), app.debugDescription)
        app.typeKey("g", modifierFlags: [.command, .shift])
        app.typeText(csvPath)
        app.typeKey(XCUIKeyboardKey.return, modifierFlags: [])
        let ready = XCTNSPredicateExpectation(
            predicate: NSPredicate(format: "enabled == true AND hittable == true"),
            object: openButton
        )
        XCTAssertEqual(XCTWaiter.wait(for: [ready], timeout: 10), .completed, app.debugDescription)
        openButton.click()

        let fixture = URL(fileURLWithPath: csvPath).lastPathComponent
        let chosen = web.buttons.matching(NSPredicate(format: "value == %@", fixture)).firstMatch
        XCTAssertTrue(chosen.waitForExistence(timeout: 10), web.debugDescription)
        let submit = web.buttons["Import to watchlist"]
        XCTAssertTrue(submit.waitForExistence(timeout: 10), web.debugDescription)
        submit.click()

    }

    @MainActor
    private func verifyWorkspace(_ app: XCUIApplication) {
        let web = app.webViews.firstMatch
        verifyQuote(web)
        XCTAssertTrue(readout(web, "EMA 9").waitForExistence(timeout: 10), web.debugDescription)
    }

    @MainActor
    private func verifyQuote(_ web: XCUIElement) {
        for value in ["MACPICKER", "27.00", "30.00", "26.00", "29.00", "800"] {
            XCTAssertTrue(readout(web, value).waitForExistence(timeout: 15), web.debugDescription)
        }
    }

    @MainActor
    private func readout(_ web: XCUIElement, _ value: String) -> XCUIElement {
        web.descendants(matching: .any).matching(NSPredicate(format: "label == %@ OR value == %@", value, value)).firstMatch
    }
}
