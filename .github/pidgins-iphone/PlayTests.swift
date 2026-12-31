import XCTest

/// Plays PIDGINS on an iPhone with one thumb, and keeps a picture of every screen it comes to.
/// The app is on the phone already: the test knows it only by name.
final class PlayTests: XCTestCase {
    private let app = XCUIApplication(bundleIdentifier: "com.peddycoart.pidgins.nativegame")

    /// What an iPhone with a home bar hides at the bottom of the screen, and one with a Dynamic Island at the top.
    private let bar = 34.0
    private let island = 62.0

    func testAFlight() {
        app.launch()
        look("01 the title", after: 8)
        at(195, fromBottom: 170).tap()
        look("02 the prologue", after: 3)
        at(195, fromBottom: 330).press(forDuration: 1.3)
        look("03 the first room", after: 3)
        for _ in 0..<12 { at(195, fromBottom: 40).tap() }
        look("04 both wings", after: 0)
        for _ in 0..<8 { at(299, fromBottom: 70).tap() }
        look("05 the right wing", after: 0)
        for _ in 0..<8 { at(91, fromBottom: 70).tap() }
        look("06 the left wing", after: 0)
        at(299, fromBottom: 70).press(forDuration: 1.5)
        look("07 the right wing held", after: 0)
        at(195, fromBottom: 105).tap()
        look("08 paused", after: 1)
        XCUIDevice.shared.press(.home)
        app.activate()
        look("09 back from the Home Screen", after: 2)
        at(195, fromMiddle: -61).tap()
        look("10 flying again", after: 2)
        app.terminate()
        app.launch()
        look("11 the flight is kept", after: 8)
    }

    /// The game lays itself out 390 units wide, inside what the island and the bar leave of the screen.
    private var unit: Double {
        let screen = app.frame
        return min(screen.width / 390, (screen.height - island - bar) / 700)
    }

    /// A place in the game's own units, counted up from the foot of its layout.
    private func at(_ x: Double, fromBottom y: Double) -> XCUICoordinate {
        point(x, app.frame.height - bar - y * unit)
    }

    /// A place in the game's own units, counted down from the middle of its layout.
    private func at(_ x: Double, fromMiddle y: Double) -> XCUICoordinate {
        point(x, (island + app.frame.height - bar) / 2 + y * unit)
    }

    private func point(_ x: Double, _ down: Double) -> XCUICoordinate {
        let across = (app.frame.width - 390 * unit) / 2 + x * unit
        return app.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: across, dy: down))
    }

    private func look(_ name: String, after seconds: TimeInterval) {
        XCTAssert(app.wait(for: .runningForeground, timeout: 60))
        Thread.sleep(forTimeInterval: seconds)
        let picture = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        picture.name = name
        picture.lifetime = .keepAlways
        add(picture)
    }
}
