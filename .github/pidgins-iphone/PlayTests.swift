import XCTest

/// Plays PIDGINS on an iPhone with two thumbs, and keeps a picture of every screen it comes to.
/// The app is on the phone already: the test knows it only by name.
final class PlayTests: XCTestCase {
    private let app = XCUIApplication(bundleIdentifier: "com.peddycoart.pidgins.nativegame")

    /// What an iPhone with a home bar hides at the bottom of the screen, and one with a Dynamic Island at the top.
    private let bar = 34.0
    private let island = 62.0

    /// The screen, asked for once: every question put to the app takes a fifth of a second.
    private lazy var screen = app.frame.size

    func testAFlight() {
        app.launch()
        look("01 the title", after: 8)
        at(place(195, fromBottom: 170)).tap()
        look("02 the prologue", after: 3)
        at(place(195, fromBottom: 330)).press(forDuration: 1.3)
        look("03 the first room", after: 3)
        fly()
        at(place(195, fromBottom: 105)).tap()
        look("08 paused", after: 1)
        XCUIDevice.shared.press(.home)
        app.activate()
        look("09 back from the Home Screen", after: 2)
        at(place(195, fromMiddle: -61)).tap()
        look("10 flying again", after: 2)
        app.terminate()
        app.launch()
        look("11 the flight is kept", after: 8)
    }

    /// A climb on the strip between the wings, a climb with a thumb on each wing, and a turn each way.
    /// A bird that is not tapped again within a third of a second is on its way down.
    private func fly() {
        let strip = beats(28, every: 0.16) { [thumb(195, 40, at: $0)] }
        let both = beats(22, every: 0.18) { [thumb(91, 70, at: $0), thumb(299, 70, at: $0 + 0.03)] }
        let right = beats(12, every: 0.16) { [thumb(299, 70, at: $0)] }
        let left = beats(12, every: 0.16) { [thumb(91, 70, at: $0)] }
        do {
            try Thumbs.play(strip)
            look("04 up the strip", after: 0)
            try Thumbs.play(both)
            look("05 a thumb on each wing", after: 0)
            try Thumbs.play(right)
            look("06 the right wing", after: 0)
            try Thumbs.play(left)
            look("07 the left wing", after: 0)
        } catch {
            note("No quick thumbs here, \(error): one slow tap for each wing instead.")
            at(place(195, fromBottom: 40)).tap()
            at(place(299, fromBottom: 70)).tap()
            at(place(91, fromBottom: 70)).tap()
            look("04 slow taps", after: 0)
        }
    }

    /// The same touches over and over, a steady time apart.
    private func beats(_ count: Int, every gap: TimeInterval, _ touches: (TimeInterval) -> [Thumbs.Touch]) -> [Thumbs.Touch] {
        (0..<count).flatMap { touches(Double($0) * gap) }
    }

    /// A thumb that comes down on a place in the game's own units, counted up from the foot of its layout, and lifts at once.
    private func thumb(_ x: Double, _ y: Double, at time: TimeInterval) -> Thumbs.Touch {
        Thumbs.Touch(place: place(x, fromBottom: y), down: time, up: time + 0.06)
    }

    /// The game lays itself out 390 units wide, inside what the island and the bar leave of the screen.
    private var unit: Double {
        min(Double(screen.width) / 390, (Double(screen.height) - island - bar) / 700)
    }

    /// A place in the game's own units, counted up from the foot of its layout.
    private func place(_ x: Double, fromBottom y: Double) -> CGPoint {
        CGPoint(x: across(x), y: Double(screen.height) - bar - y * unit)
    }

    /// A place in the game's own units, counted down from the middle of its layout.
    private func place(_ x: Double, fromMiddle y: Double) -> CGPoint {
        CGPoint(x: across(x), y: (island + Double(screen.height) - bar) / 2 + y * unit)
    }

    private func across(_ x: Double) -> Double {
        (Double(screen.width) - 390 * unit) / 2 + x * unit
    }

    /// A place on the screen as XCTest's own, slower finger takes it.
    private func at(_ place: CGPoint) -> XCUICoordinate {
        app.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: place.x, dy: place.y))
    }

    /// A line for whoever reads the run afterwards.
    private func note(_ line: String) {
        print(line)
        let kept = XCTAttachment(string: line)
        kept.name = "a note"
        kept.lifetime = .keepAlways
        add(kept)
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

/// Thumbs as quick as a player's. XCTest's own taps each wait for the app to come to rest, and a game
/// never rests, so each of them takes seconds. XCTest can also play a whole score of touches as one
/// event. It keeps that to itself, so the score is handed over by name; where a name is not answered,
/// nothing is played and the caller hears which.
private enum Thumbs {
    /// A finger that comes down at a place on the screen and lifts again, in seconds from the start.
    struct Touch {
        let place: CGPoint
        let down: TimeInterval
        let up: TimeInterval
    }

    /// The name this XCTest did not answer to, or the trouble it told of.
    struct Unplayed: Error {
        let why: String
    }

    /// Plays the touches as written and comes back when the last has lifted.
    static func play(_ touches: [Touch]) throws {
        let event = try record(of: touches)
        let synthesizer = NSSelectorFromString("eventSynthesizer")
        let synthesize = NSSelectorFromString("synthesizeEvent:completion:")
        guard XCUIDevice.shared.responds(to: synthesizer),
              let player = XCUIDevice.shared.perform(synthesizer)?.takeUnretainedValue()
        else { throw Unplayed(why: "eventSynthesizer") }
        guard player.responds(to: synthesize) else { throw Unplayed(why: "synthesizeEvent:completion:") }
        let over = XCTestExpectation(description: "the last thumb has lifted")
        var trouble: NSError?
        // What comes first differs from one Xcode to the next, so it is taken as a bare number and left alone.
        let heard: @convention(block) (UInt, NSError?) -> Void = { _, error in
            trouble = error
            over.fulfill()
        }
        _ = player.perform(synthesize, with: event, with: unsafeBitCast(heard, to: AnyObject.self))
        let length = touches.map(\.up).max() ?? 0
        guard XCTWaiter().wait(for: [over], timeout: length + 30) == .completed else {
            throw Unplayed(why: "no word that the thumbs had lifted")
        }
        if let trouble { throw Unplayed(why: trouble.localizedDescription) }
    }

    /// The touches as XCTest writes them down: a path for each finger, and all the paths one event.
    private static func record(of touches: [Touch]) throws -> AnyObject {
        typealias Begin = @convention(c) (AnyObject, Selector, CGPoint, TimeInterval) -> Unmanaged<AnyObject>?
        typealias Lift = @convention(c) (AnyObject, Selector, TimeInterval) -> Void
        typealias Name = @convention(c) (AnyObject, Selector, NSString, Int) -> Unmanaged<AnyObject>?
        let paths = try kind("XCPointerEventPath")
        let events = try kind("XCSynthesizedEventRecord")
        let (begin, beginning) = try method("initForTouchAtPoint:offset:", of: paths)
        let (lift, lifting) = try method("liftUpAtOffset:", of: paths)
        let (name, naming) = try method("initWithName:interfaceOrientation:", of: events)
        let (add, _) = try method("addPointerEventPath:", of: events)
        let beginTouch = unsafeBitCast(beginning, to: Begin.self)
        let liftUp = unsafeBitCast(lifting, to: Lift.self)
        let nameEvent = unsafeBitCast(naming, to: Name.self)
        let portrait = 1
        guard let event = nameEvent(blank(events), name, "thumbs" as NSString, portrait)?.takeRetainedValue() else {
            throw Unplayed(why: "an event that would not be made")
        }
        for touch in touches {
            guard let path = beginTouch(blank(paths), begin, touch.place, touch.down)?.takeRetainedValue() else {
                throw Unplayed(why: "a touch that would not be made")
            }
            liftUp(path, lift, touch.up)
            _ = event.perform(add, with: path)
        }
        return event
    }

    private static func kind(_ name: String) throws -> AnyClass {
        guard let kind = NSClassFromString(name) else { throw Unplayed(why: name) }
        return kind
    }

    private static func method(_ name: String, of kind: AnyClass) throws -> (Selector, IMP) {
        let selector = NSSelectorFromString(name)
        guard let method = class_getInstanceMethod(kind, selector) else { throw Unplayed(why: name) }
        return (selector, method_getImplementation(method))
    }

    /// An object made and not yet set up. Setting it up takes over its keeping.
    private static func blank(_ kind: AnyClass) -> AnyObject {
        (kind as AnyObject).perform(NSSelectorFromString("alloc")).takeUnretainedValue()
    }
}
