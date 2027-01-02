//! Two thumbs never land quite together, nor lift together, and the bird flies
//! straight up all the same. Here thumbs press a screen, the controls make
//! wing beats of it, the rules fly them, and the bird is looked at every tick.
use struthio::host::{Phase, Signal, Tool};
use struthio::input::{Bird, Controls, Device, Mode, WingPads};
use struthio::sim::rules::FLAP_COOLDOWN;
use struthio::sim::state::{Body, Flap, Shell, Side};
use struthio::sim::{Event, State, step};

const TICK_MS: f64 = 1000.0 / 60.0;
/// Each wing has a half of the frame.
const PADS: WingPads = WingPads {
    left: [0.0, 900.0, 384.0, 300.0],
    right: [384.0, 900.0, 384.0, 300.0],
    both: [0.0; 4],
};
/// A thumb that is left down of two does not steer for this many ticks.
const QUIET_TICKS: u32 = 6;
/// The bird flies to the right, this fast, when the thumbs come down.
const SPEED: i64 = 300;

struct Flight {
    state: State,
    controls: Controls,
    now_ms: f64,
    /// The top of its climb so far. Up is less.
    highest: i64,
}

impl Flight {
    fn new() -> Flight {
        let mut state = State::new(9);
        state.shell = Shell::Play;
        for _ in 0..5 {
            step(&mut state, &Default::default());
        }
        state.actors.clear();
        state.player.body =
            Body { x: 128 * 256, y: 200 * 256, vx: SPEED, vy: 0 };
        state.player.grounded = None;
        state.player.facing = 1;
        let mut controls = Controls::new(Device::Touch);
        controls.set_wing_pads(PADS);
        controls.set_mode(Mode::Flying);
        Flight { highest: state.player.body.y, state, controls, now_ms: 0.0 }
    }

    fn thumb(&mut self, side: Side, phase: Phase) {
        let (id, x) = if side == Side::Left { (1, 190.0) } else { (2, 578.0) };
        self.controls.hear(
            &Signal::Pointer { id, phase, tool: Tool::Finger, x, y: 1000.0 },
            self.now_ms,
        );
    }

    fn tick(&mut self) -> Vec<Event> {
        self.now_ms += TICK_MS;
        let input = self.controls.tick(Bird::of(&self.state));
        let events = step(&mut self.state, &input);
        self.highest = self.highest.min(self.state.player.body.y);
        events
    }

    /// One thumb comes down, and the other `lag` ticks later. They lift as far
    /// apart, the other way round, or in the last tick before the one that is
    /// left would steer. True if from the second thumb on the bird neither
    /// drifts nor turns, for half a second.
    fn press_both(&mut self, first: Side, lag: u32) -> bool {
        self.thumb(first, Phase::Down);
        (0..lag).for_each(|_| drop(self.tick()));
        self.thumb(first.other(), Phase::Down);
        let apart = lag.min(QUIET_TICKS);
        (0..30).all(|tick| {
            if tick == 6 {
                self.thumb(first.other(), Phase::Up);
            }
            if tick == 6 + apart {
                self.thumb(first, Phase::Up);
            }
            self.tick();
            self.state.player.body.vx == 0 && self.state.player.facing == 1
        })
    }
}

#[test]
fn two_thumbs_out_of_time_are_one_beat_straight_up() {
    let mut in_time = Flight::new();
    in_time.press_both(Side::Left, 0);
    for first in [Side::Left, Side::Right] {
        for lag in 0..=9 {
            let mut flight = Flight::new();
            // The last breath it has is enough for both wings.
            flight.state.player.wing = 1;
            assert!(
                flight.press_both(first, lag),
                "{first:?} first, the other {lag} ticks later"
            );
            assert_eq!(flight.state.player.wing, 0, "for one breath");
            let lower = flight.highest - in_time.highest;
            // Up to six ticks it climbs as high, or higher; later ones cost it
            // a pixel or so.
            let most = if lag <= 6 { 0 } else { 300 };
            assert!(lower <= most, "{lag} ticks later, {lower} lower");
        }
    }
}

/// Taps and presses, on wings that are rested or still coming down. The first
/// thumb is down for so many ticks; the second lands so many after it, and
/// stays for four.
#[test]
fn two_thumbs_that_are_one_beat_leave_the_bird_looking_as_it_did() {
    let one_beat = |down: u32, lag: u32| {
        let second_finds_it_down = down > lag;
        lag <= if second_finds_it_down { 9 } else { 5 }
    };
    for (first, looks) in
        [(Side::Left, 1), (Side::Left, -1), (Side::Right, 1), (Side::Right, -1)]
    {
        for rest in 0..=7 {
            for (down, lag) in (1..=14).flat_map(|down| {
                (0..=9).map(move |lag| (down, lag)).filter(|&(down, lag)| {
                    one_beat(down, lag) && down < lag + 4 + 6
                })
            }) {
                let mut flight = Flight::new();
                flight.state.player.facing = looks;
                flight.state.player.since_beat = FLAP_COOLDOWN - rest;
                flight.thumb(first, Phase::Down);
                for tick in 0..lag + 20 {
                    if tick == down {
                        flight.thumb(first, Phase::Up);
                    }
                    if tick == lag {
                        flight.thumb(first.other(), Phase::Down);
                    }
                    if tick == lag + 4 {
                        flight.thumb(first.other(), Phase::Up);
                    }
                    flight.tick();
                    assert!(
                        tick < lag || flight.state.player.facing == looks,
                        "{first:?} for {down} ticks, the other after {lag}; \
                         wings that rest for {rest}"
                    );
                }
            }
        }
    }
}

#[test]
fn one_thumb_alone_is_not_kept_waiting() {
    let mut flight = Flight::new();
    flight.thumb(Side::Left, Phase::Down);
    let events = flight.tick();
    assert!(
        events.iter().any(|event| matches!(event, Event::Flap(Flap::Left)))
    );
    assert!(
        flight.state.player.body.vx < SPEED && flight.state.player.facing == -1
    );
}

#[test]
fn a_thumb_that_stays_down_steers_again_after_a_moment() {
    let mut flight = Flight::new();
    flight.thumb(Side::Left, Phase::Down);
    flight.thumb(Side::Right, Phase::Down);
    flight.tick();
    flight.thumb(Side::Left, Phase::Up);
    let still = (0..30).take_while(|_| {
        flight.tick();
        flight.state.player.body.vx == 0
    });
    assert_eq!(still.count(), 6);
    assert!(flight.state.player.body.vx > 0);
}

#[test]
fn taps_from_side_to_side_stay_what_they_are() {
    let mut flight = Flight::new();
    let mut flown = Vec::new();
    for side in [Side::Left, Side::Right, Side::Left, Side::Right] {
        flight.thumb(side, Phase::Down);
        for tick in 0..8 {
            if tick == 5 {
                flight.thumb(side, Phase::Up);
            }
            flown.extend(flight.tick().into_iter().filter_map(|event| {
                match event {
                    Event::Flap(flap) => Some(flap),
                    _ => None,
                }
            }));
        }
    }
    assert_eq!(flown, [Flap::Left, Flap::Right, Flap::Left, Flap::Right]);
}
