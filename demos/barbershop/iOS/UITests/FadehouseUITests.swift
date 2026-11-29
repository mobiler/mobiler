import XCTest

// Behavioral regression test for the generic Mobiler iOS shell, driven through barbershop (moved here from
// the coffee demo when coffee became CLI-managed, ADR-0063: the template can't carry a second Xcode target).
// Guards the bug fixed in coffee's build 4: an in-body "Back" button sitting directly above an image had its
// taps swallowed by the image's hit-testable `Color.clear` (`.allowsHitTesting(false)` on images is the fix).
// A unit test can't catch it — only a real tap routed through the view hierarchy does — so this runs on the
// simulator via `xcodebuild test`. Barbershop's phone Services screen is the same shape: the selected
// service's detail shows an in-body Back right above the service's image.
final class FadehouseUITests: XCTestCase {

    func testInBodyBackButtonNavigatesBack() throws {
        let app = XCUIApplication(bundleIdentifier: "dev.mobiler.barbershop")
        app.launch()

        let services = app.buttons["Services"]
        XCTAssertTrue(services.waitForExistence(timeout: 20), "the Services tab should appear")
        services.tap()

        // Open a service (its card is labelled with the service's name).
        let card = app.buttons.matching(NSPredicate(format: "label CONTAINS[c] 'Classic Cut'")).firstMatch
        XCTAssertTrue(card.waitForExistence(timeout: 20), "the Classic Cut card should appear")
        card.tap()

        // The detail shows the in-body Back above the service's image (barbershop names it "Back to shop" through
        // ShellLabels, so match the start).
        let back = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Back'")).firstMatch
        XCTAssertTrue(back.waitForExistence(timeout: 20), "the detail should show the in-body Back button")
        XCTAssertTrue(app.buttons["Book this"].exists, "the detail's Book this button should show")

        // Tapping it must return to the grid — the regression under test.
        back.tap()
        XCTAssertTrue(card.waitForExistence(timeout: 20), "tapping Back should return to the services grid")
        XCTAssertFalse(app.buttons["Book this"].exists, "the detail should be gone once back on the grid")
    }

    /// ADR-0076: a push to an untabbed screen with a bottom bar and back. The whole screen moves, bars included:
    /// the pushed screen shows its title and Done without the tabs, and back on the root the tabs return.
    func testPushWithoutTabsAndBackRestoresTabs() throws {
        let app = XCUIApplication(bundleIdentifier: "dev.mobiler.barbershop")
        app.launch()

        let profile = app.buttons["Profile"]
        XCTAssertTrue(profile.waitForExistence(timeout: 20), "the Profile tab should appear")
        profile.tap()

        let push = app.buttons["Push without tabs"]
        XCTAssertTrue(push.waitForExistence(timeout: 20), "the Transitions card should appear")
        push.tap()

        let done = app.buttons["Done"]
        XCTAssertTrue(done.waitForExistence(timeout: 20), "the pushed screen's bottom bar should show Done")
        XCTAssertTrue(app.staticTexts["Transition check"].exists, "the pushed screen's title should show")
        XCTAssertFalse(app.buttons["Profile"].exists, "the pushed screen has no tabs")

        done.tap()
        XCTAssertTrue(profile.waitForExistence(timeout: 20), "back on the root, the tabs return")
        XCTAssertFalse(app.buttons["Done"].exists, "the pushed screen should be gone")
    }
}
