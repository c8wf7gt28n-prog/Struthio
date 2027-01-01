//! Whatever a host sends, in whatever order, the controls neither panic nor
//! get stuck: once every finger has lifted, every key is up and every pad is
//! unplugged, no wing is down.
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
            _ => Signal::Viewport { width: 0.0, height: f32::NAN },
        },
    }
}

/// Lifts every finger, releases every key and unplugs every pad.
fn release_everything(controls: &mut Controls, now_ms: f64) {
    for id in 0..FINGERS {
        controls.signal(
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
        controls.signal(
            &Signal::Key { code: code.into(), down: false, repeat: false },
            now_ms,
        );
    }
    for index in 0..PADS {
        controls.signal(&Signal::PadGone { index }, now_ms);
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
                let mut place = || std::array::from_fn(|_| dice.pick(&PLACES));
                let pads = WingPads {
                    both: place(),
                    ..WingPads::of(place(), place())
                };
                controls.set_wing_pads(WingPads {
                    dart_travel: dice.pick(&[None, Some(22.0), Some(f32::NAN)]),
                    ..pads
                });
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
            _ => controls.signal(&any_signal(&mut dice), now_ms),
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
            let input =
                controls.tick(Bird { can_flap: false, facing: Side::Left });
            assert!(
                !input.left && !input.right,
                "steering after {count} signals of storm {seed}"
            );
        }
    }
}

#[test]
fn a_long_random_stream_of_signals_never_panics_and_never_leaves_a_wing_stuck_down()
 {
    for seed in 1..=8 {
        storm(seed, 50_000);
    }
}
