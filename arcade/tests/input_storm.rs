//! Whatever a host sends, in whatever order, the controls neither panic nor
//! get stuck. A wing is down as long as anything holds it, and no longer: once
//! every finger has lifted, every key is up and every pad is unplugged, both
//! are up.
use std::collections::BTreeMap;

use struthio::host::{Phase, Signal, Tool};
use struthio::input::{Bird, Controls, Device, Mode, WingPads};
use struthio::sim::state::Side;

/// A small generator of random numbers, the same on every run.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u32) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as u32) % sides
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.roll(from.len() as u32) as usize]
    }
}

const CODES: [&str; 18] = [
    "ArrowLeft",
    "ArrowRight",
    "ArrowUp",
    "ArrowDown",
    "KeyA",
    "KeyD",
    "KeyW",
    "KeyS",
    "Space",
    "Enter",
    "Escape",
    "MetaLeft",
    "MetaRight",
    "KeyQ",
    "",
    "arrowleft",
    "Unidentified",
    "\u{1F985}",
];

const PLACES: [f32; 14] = [
    -1.0e30,
    -40.0,
    0.0,
    24.0,
    100.0,
    383.5,
    384.0,
    600.0,
    912.0,
    1000.0,
    1100.0,
    1700.0,
    f32::INFINITY,
    f32::NAN,
];

const AXES: [f32; 12] = [
    0.0,
    0.1,
    -0.3,
    0.6,
    -0.6,
    1.0,
    -1.0,
    9.0 / 7.0,
    -3.0 / 7.0,
    f32::NAN,
    f32::NEG_INFINITY,
    1.0e30,
];

const PHASES: [Phase; 5] =
    [Phase::Down, Phase::Down, Phase::Move, Phase::Up, Phase::Cancel];
const TOOLS: [Tool; 3] = [Tool::Finger, Tool::Pen, Tool::Mouse];

const TIMES_MS: [f64; 7] =
    [0.0, 16.0, 100.0, -5000.0, 1.0e300, f64::NAN, f64::INFINITY];
const FINGERS: u32 = 6;
const PADS: u8 = 3;

fn any_signal(dice: &mut Dice) -> Signal {
    match dice.roll(10) {
        0..=3 => {
            let (x, y) = (dice.pick(&PLACES), dice.pick(&PLACES));
            Signal::Pointer {
                id: dice.roll(FINGERS),
                phase: dice.pick(&PHASES),
                tool: dice.pick(&TOOLS),
                x,
                y,
            }
        }
        4..=6 => Signal::Key {
            code: dice.pick(&CODES).into(),
            down: dice.roll(2) == 0,
            repeat: dice.roll(4) == 0,
        },
        7..=8 => {
            let axes = (0..dice.roll(9)).map(|_| dice.pick(&AXES)).collect();
            let buttons = if dice.roll(3) == 0 {
                0
            } else {
                1 << dice.roll(32) | 1 << dice.roll(32)
            };
            Signal::Pad {
                index: dice.roll(u32::from(PADS)) as u8,
                standard: dice.roll(2) == 0,
                buttons,
                axes,
            }
        }
        _ => match dice.roll(6) {
            0 => Signal::PadGone { index: 0 },
            1 => Signal::PadGone { index: 200 },
            2 => Signal::Focus(false),
            3 => Signal::Focus(true),
            4 => Signal::Entropy(1),
            _ => Signal::Room { width: 0.0, height: f32::NAN },
        },
    }
}

/// Lifts every finger, releases every key and unplugs every pad.
fn release_everything(controls: &mut Controls, now_ms: f64) {
    for id in 0..FINGERS {
        controls.hear(
            &Signal::Pointer {
                id,
                phase: Phase::Up,
                tool: Tool::Finger,
                x: 0.0,
                y: 0.0,
            },
            now_ms,
        );
    }
    for code in CODES {
        controls.hear(
            &Signal::Key { code: code.into(), down: false, repeat: false },
            now_ms,
        );
    }
    for index in 0..PADS {
        controls.hear(&Signal::PadGone { index }, now_ms);
    }
}

fn storm(seed: u64, signals: usize) {
    let mut dice = Dice(seed);
    let mut controls = Controls::new(Device::Touch);
    let mut now_ms = 0.0;
    for count in 1..=signals {
        match dice.roll(40) {
            0 => controls.set_mode(dice.pick(&[Mode::Flying, Mode::Menu])),
            1 => controls.let_go(),
            2 => {
                let [left, right, both] = std::array::from_fn(|_| {
                    std::array::from_fn(|_| dice.pick(&PLACES))
                });
                controls.set_wing_pads(WingPads { left, right, both });
            }
            3 => now_ms = dice.pick(&TIMES_MS),
            4..=12 => {
                let bird = Bird {
                    can_flap: dice.roll(3) > 0,
                    facing: dice.pick(&[Side::Left, Side::Right]),
                };
                let input = controls.tick(bird);
                assert!(
                    !(input.left && input.right),
                    "both wings cannot steer at once"
                );
                assert!(
                    input.flap.is_some() || !input.chord,
                    "a chord is a kind of flap"
                );
            }
            13 => drop(controls.moves()),
            _ => controls.hear(&any_signal(&mut dice), now_ms),
        }
        if count % 500 == 0 {
            release_everything(&mut controls, now_ms);
            let held = (
                controls.wing_held(Side::Left),
                controls.wing_held(Side::Right),
                controls.darting(),
            );
            assert_eq!(
                held,
                (false, false, false),
                "stuck after {count} signals of storm {seed}"
            );
            // The first tick may still turn the bird back from a beat of two.
            let bird = Bird { can_flap: false, facing: Side::Left };
            let [_, input] = [(); 2].map(|()| controls.tick(bird));
            assert!(
                !input.left && !input.right,
                "steering after {count} signals of storm {seed}"
            );
        }
    }
}

/// Each wing has a half of the frame, and the spot for both lies between them.
const WINGS: WingPads = WingPads {
    left: [0.0, 900.0, 384.0, 400.0],
    right: [384.0, 900.0, 384.0, 400.0],
    both: [290.0, 1100.0, 188.0, 200.0],
};

/// Where a finger may land on them, and the wings it holds there: the left and
/// the right.
const LANDINGS: [([f32; 2], [bool; 2]); 4] = [
    ([100.0, 1000.0], [true, false]),
    ([600.0, 1000.0], [false, true]),
    ([384.0, 1200.0], [true, true]),
    ([384.0, 100.0], [false, false]),
];

/// The wings a key holds.
const WING_KEYS: [(&str, [bool; 2]); 6] = [
    ("ArrowLeft", [true, false]),
    ("KeyA", [true, false]),
    ("ArrowRight", [false, true]),
    ("KeyD", [false, true]),
    ("Space", [true, true]),
    ("KeyW", [true, true]),
];

/// Left and right on a controller's d-pad.
const D_PAD: [u32; 2] = [1 << 14, 1 << 15];

/// A player with a keyboard, a controller and a screen to touch.
struct Hands {
    controls: Controls,
    /// The buttons that are down on the d-pad.
    pushed: [bool; 2],
    /// What came down in flight and has not been let go of since, and the
    /// wings it holds.
    holding: BTreeMap<String, [bool; 2]>,
}

impl Hands {
    fn touch(&mut self, dice: &mut Dice) {
        let id = dice.roll(3);
        let phase = dice.pick(&PHASES);
        let ([x, y], wings) = dice.pick(&LANDINGS);
        let tool = Tool::Finger;
        self.controls.hear(&Signal::Pointer { id, phase, tool, x, y }, 0.0);
        let finger = format!("finger {id}");
        match phase {
            Phase::Down => drop(self.holding.insert(finger, wings)),
            Phase::Move => {}
            Phase::Up | Phase::Cancel => drop(self.holding.remove(&finger)),
        }
    }

    fn press_a_key(&mut self, dice: &mut Dice) {
        let (code, wings) = dice.pick(&WING_KEYS);
        let down = dice.roll(2) == 0;
        let key = Signal::Key { code: code.into(), down, repeat: false };
        self.controls.hear(&key, 0.0);
        if down {
            self.holding.insert(code.into(), wings);
        } else {
            self.holding.remove(code);
        }
    }

    /// Pushes the d-pad some other way, or pulls its plug.
    fn push_the_d_pad(&mut self, dice: &mut Dice) {
        let before = self.pushed;
        if dice.roll(8) == 0 {
            self.pushed = [false; 2];
            self.controls.hear(&Signal::PadGone { index: 0 }, 0.0);
        } else {
            self.pushed = [(); 2].map(|()| dice.roll(2) == 0);
            let down = (0..2).filter(|&side| self.pushed[side]);
            let buttons = down.map(|side| D_PAD[side]).sum();
            let axes = vec![0.0, 0.0];
            self.controls.hear(
                &Signal::Pad { index: 0, standard: true, buttons, axes },
                0.0,
            );
        }
        for side in 0..2 {
            let button = format!("d-pad {side}");
            if !self.pushed[side] {
                self.holding.remove(&button);
            } else if !before[side] {
                self.holding.insert(button, [side == 0, side == 1]);
            }
        }
    }

    /// Something after which what is held is held no more.
    fn let_go(&mut self, dice: &mut Dice) {
        match dice.roll(4) {
            0 => self.controls.let_go(),
            1 => self.controls.hear(&Signal::Focus(false), 0.0),
            2 => {
                self.controls.set_mode(Mode::Menu);
                self.controls.set_mode(Mode::Flying);
            }
            _ => {
                // A Mac says nothing of the other keys while this one is down.
                let code = "MetaLeft".into();
                let released = Signal::Key { code, down: false, repeat: false };
                self.controls.hear(&released, 0.0);
                return self.holding.retain(|name, _| name.contains(' '));
            }
        }
        self.holding.clear();
    }
}

#[test]
fn a_wing_is_held_as_long_as_anything_holds_it() {
    let mut dice = Dice(1);
    let mut controls = Controls::new(Device::Touch);
    controls.set_wing_pads(WINGS);
    controls.set_mode(Mode::Flying);
    let (pushed, holding) = ([false; 2], BTreeMap::new());
    let mut hands = Hands { controls, pushed, holding };
    for count in 1..=200_000 {
        match dice.roll(20) {
            0..=6 => hands.touch(&mut dice),
            7..=13 => hands.press_a_key(&mut dice),
            14..=18 => hands.push_the_d_pad(&mut dice),
            _ => hands.let_go(&mut dice),
        }
        let held = [Side::Left, Side::Right]
            .map(|side| hands.controls.wing_held(side));
        let meant =
            [0, 1].map(|side| hands.holding.values().any(|wings| wings[side]));
        assert_eq!(held, meant, "after {count}: {:?}", hands.holding);
    }
}

#[test]
fn a_long_random_stream_of_signals_never_panics_and_never_leaves_a_wing_stuck_down()
 {
    for seed in 1..=8 {
        storm(seed, 50_000);
    }
}
