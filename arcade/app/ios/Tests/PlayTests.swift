import XCTest

/// Plays the game with a thumb or two, and keeps a picture of every screen it comes to.
final class PlayTests: XCTestCase {
    private let app = XCUIApplication()

    func testAFlight() {
        app.launch()
        look("1 it plays to itself", after: 30)
        tap(0.5, 0.5)
        look("2 the title", after: 2)
        tap(0.5, 0.835)
        look("3 a run begins", after: 1)
        for _ in 0..<8 { tap(0.5, 0.91) }
        look("4 both wings", after: 0)
        for _ in 0..<3 { tap(0.25, 0.91) }
        look("5 one wing", after: 0)
        XCUIDevice.shared.press(.home)
        app.activate()
        look("6 the run waits", after: 2)
        // An iPad's picture turns with it; an iPhone's stays upright.
        XCUIDevice.shared.orientation = .landscapeLeft
        look("7 on its side", after: 3)
    }

    /// A place on the screen, as parts of its width and height.
    private func tap(_ x: Double, _ y: Double) {
        app.coordinate(withNormalizedOffset: CGVector(dx: x, dy: y)).tap()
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
