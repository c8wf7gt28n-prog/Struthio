import XCTest

/// Plays the game with a thumb or two, and keeps a picture of every screen it comes to.
final class PlayTests: XCTestCase {
    private let app = XCUIApplication()

    func testAFlight() {
        app.launch()
        look("1 the title", after: 6)
        look("2 it plays to itself", after: 26)
        tap(0.5, 0.5)
        look("3 the title again", after: 2)
        tap(0.5, 0.86)
        look("4 a run begins", after: 2)
        for _ in 0..<6 { tap(0.25, 0.9) }
        look("5 one wing", after: 0)
        XCUIDevice.shared.press(.home)
        app.activate()
        look("6 the run waits", after: 2)
    }

    /// A place on the screen, as parts of its width and height.
    private func tap(_ x: Double, _ y: Double) {
        app.coordinate(withNormalizedOffset: CGVector(dx: x, dy: y)).tap()
    }

    private func look(_ name: String, after seconds: TimeInterval) {
        Thread.sleep(forTimeInterval: seconds)
        XCTAssertEqual(app.state, .runningForeground)
        let picture = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        picture.name = name
        picture.lifetime = .keepAlways
        add(picture)
    }
}
