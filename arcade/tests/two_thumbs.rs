//! Two thumbs never land quite together, nor lift together, and the bird flies
//! straight up all the same. Here thumbs press a screen, the controls make
//! wing beats of it, the rules fly them, and the bird is looked at every tick.
use struthio::host::{Phase, Signal, Tool};
use struthio::input::{Bird, Controls, Device, Mode, WingPads};
use struthio::sim::state::{Body, Flap, Shell, Side};
use struthio::sim::{Event, State, step};

const TICK_MS: f64 = 1000.0 / 60.0;
/// Each wing has a half of the frame.
const PADS: WingPads = WingPads {
    left: [0.0, 900.0, 384.0, 300.0],
    right: [384.0, 900.0, 384.0, 300.0],
    both: [0.0; 4],
};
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
    /// apart, the other way round. True if from the second thumb on the bird
    /// neither drifts nor turns, for half a second.
    fn press_both(&mut self, first: Side, lag: u32) -> bool {
        self.thumb(first, Phase::Down);
        (0..lag).for_each(|_| drop(self.tick()));
        self.thumb(first.other(), Phase::Down);
        (0..30).all(|tick| {
            if tick == 6 {
                self.thumb(first.other(), Phase::Up);
            }
            if tick == 6 + lag {
                self.thumb(first, Phase::Up);
            }
            self.tick();
            self.state.player.body.vx == 0 && self.state.player.facing == 1
        })
    }
}

#[test]
fn two_thumbs_out_of_time_fly_as_straight_as_two_in_time() {
    for first in [Side::Left, Side::Right] {
        let mut in_time = Flight::new();
        assert!(in_time.press_both(first, 0));
        for lag in 1..=6 {
            let mut late = Flight::new();
            assert!(
                late.press_both(first, lag),
                "{first:?} first, the other {lag} ticks later"
            );
            assert!(
                late.highest <= in_time.highest,
                "and it climbs as high, or higher"
            );
            assert_eq!(
                late.state.player.wing, in_time.state.player.wing,
                "for one beat of its wings"
            );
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
                flight.state.player.flap_cooldown = rest;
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
fn thumbs_further_apart_still_lift_it_straight_up() {
    for (first, lag) in [(Side::Left, 7), (Side::Right, 8), (Side::Left, 9)] {
        let mut flight = Flight::new();
        flight.thumb(first, Phase::Down);
        (0..lag).for_each(|_| drop(flight.tick()));
        flight.thumb(first.other(), Phase::Down);
        let events = flight.tick();
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Flap(Flap::Straight))),
            "{lag} ticks apart: {events:?}"
        );
        assert_eq!(
            (flight.state.player.body.vx, flight.state.player.facing),
            (0, 1)
        );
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
                    Event::FlapChord => Some(Flap::Straight),
                    _ => None,
                }
            }));
        }
    }
    assert_eq!(flown, [Flap::Left, Flap::Right, Flap::Left, Flap::Right]);
}
