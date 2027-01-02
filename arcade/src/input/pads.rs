//! Controllers. A pad arrives as bare numbers with no name, and pads disagree
//! about what the numbers mean: a stick that rests off-centre, a d-pad that is
//! four buttons on one pad and a "hat" on a single axis on another. Each pad is
//! watched for a while, and what is learnt about its axes is kept until it is
//! unplugged.
use std::collections::BTreeMap;

use super::wings::{Holder, Wings};
use super::{Controls, Device, Mode, Move};
use crate::sim::state::Side;

/// What the controllers say, one pad or all of them together.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Reading {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub flap: bool,
    pub start: bool,
}

impl Reading {
    fn or(self, other: Reading) -> Reading {
        Reading {
            left: self.left || other.left,
            right: self.right || other.right,
            up: self.up || other.up,
            down: self.down || other.down,
            flap: self.flap || other.flap,
            start: self.start || other.start,
        }
    }

    /// What it says that the one before did not.
    fn since(self, before: Reading) -> Reading {
        Reading {
            left: self.left && !before.left,
            right: self.right && !before.right,
            up: self.up && !before.up,
            down: self.down && !before.down,
            flap: self.flap && !before.flap,
            start: self.start && !before.start,
        }
    }
}

/// Every controller plugged in, by the index its host gave it.
#[derive(Default)]
pub struct Pads {
    plugged: BTreeMap<u8, Pad>,
}

impl Pads {
    /// Takes one pad's numbers as they read now, and returns what all the
    /// pads say together.
    pub fn read(
        &mut self,
        index: u8,
        standard: bool,
        buttons: u32,
        axes: &[f32],
    ) -> Reading {
        self.plugged.entry(index).or_default().read(standard, buttons, axes);
        self.together()
    }

    /// A pad was unplugged: what was learnt about it goes with it. Returns
    /// what the pads that remain say.
    pub fn unplug(&mut self, index: u8) -> Reading {
        self.plugged.remove(&index);
        self.together()
    }

    fn together(&self) -> Reading {
        self.plugged
            .values()
            .fold(Reading::default(), |all, pad| all.or(pad.reading))
    }
}

/// One controller: its axes, as far as they are known by now, and what it says.
#[derive(Default)]
struct Pad {
    axes: Vec<PadAxis>,
    reading: Reading,
}

// The sixteen buttons, the first one on the right.

/// Any of these flaps: the four face buttons, the bumpers and the triggers.
const FLAP_BUTTONS: u32 = 0b0000_0000_1111_1111;
/// Select and Start on a pad with the standard layout.
const START_BUTTONS_STANDARD: u32 = 0b0000_0011_0000_0000;
/// On other pads Start may be any of four.
const START_BUTTONS_OTHER: u32 = 0b0000_1111_0000_0000;
const DPAD_UP: u32 = 0b0001_0000_0000_0000;
const DPAD_DOWN: u32 = 0b0010_0000_0000_0000;
const DPAD_LEFT: u32 = 0b0100_0000_0000_0000;
const DPAD_RIGHT: u32 = 0b1000_0000_0000_0000;

/// A stick points some way once it is past this far from its centre...
const AXIS_ON: f64 = 0.5;
/// ...and until it is back within this far. So a thumb that trembles on the
/// line is one press and not many.
const AXIS_OFF: f64 = 0.4;

impl Pad {
    fn read(&mut self, standard: bool, buttons: u32, axes: &[f32]) {
        self.axes.resize(axes.len(), PadAxis::default());
        for (axis, value) in self.axes.iter_mut().zip(axes) {
            axis.watch(f64::from(*value));
        }
        let stick = |index| self.axes.get(index).map_or(0.0, PadAxis::stick);
        let (x, y) = (stick(0), stick(1));
        let before = self.reading;
        let line = |pointed| if pointed { AXIS_OFF } else { AXIS_ON };
        let pressed = |mask: u32| buttons & mask != 0;
        let start_buttons =
            if standard { START_BUTTONS_STANDARD } else { START_BUTTONS_OTHER };
        let sticks_and_buttons = Reading {
            left: x < -line(before.left) || pressed(DPAD_LEFT),
            right: x > line(before.right) || pressed(DPAD_RIGHT),
            up: y < -line(before.up) || pressed(DPAD_UP),
            down: y > line(before.down) || pressed(DPAD_DOWN),
            flap: pressed(FLAP_BUTTONS),
            start: pressed(start_buttons),
        };
        let hats = self.axes.iter().map(PadAxis::hat);
        self.reading = hats.fold(sticks_and_buttons, Reading::or);
    }
}

/// One axis of one pad: what it reads, and what has been learnt about it.
#[derive(Clone, Copy, Default)]
struct PadAxis {
    value: f64,
    is_hat: bool,
    centred: bool,
    /// Readings away from the centre before it was ever seen centred.
    off_readings: u32,
}

/// A stick this close to zero has been seen at rest.
const AXIS_CENTRED: f64 = 0.25;
/// An axis that has never been seen at rest is believed for this many
/// readings, then ignored: it is a trigger or a broken stick, not a direction.
const AXIS_STUCK_READINGS: u32 = 45;
/// A hat rests outside the range of a stick; an axis seen out here is a hat.
const HAT_IDLE: f64 = 1.05;
/// A hat reading this far past the end of the range still counts as a
/// direction.
const HAT_RANGE: f64 = 1.001;
/// A hat's eight positions are seven steps, all the way from -1 to 1.
const HAT_STEPS_TO_A_UNIT: f64 = 7.0 / 2.0;

impl PadAxis {
    fn watch(&mut self, value: f64) {
        self.value = value;
        if value.abs() > HAT_IDLE {
            self.is_hat = true;
        } else if value.abs() < AXIS_CENTRED {
            self.centred = true;
        } else if !self.centred {
            self.off_readings = self.off_readings.saturating_add(1);
        }
    }

    /// How far a stick is pushed this way; 0 from anything that is not one.
    fn stick(&self) -> f64 {
        let believed = self.centred || self.off_readings <= AXIS_STUCK_READINGS;
        if believed && !self.is_hat { self.value } else { 0.0 }
    }

    /// Where a hat points. A hat is one axis with eight positions from -1 (up)
    /// clockwise to 1 (up and left); at rest it reads something out of range.
    fn hat(&self) -> Reading {
        let points = self.is_hat && self.value.abs() <= HAT_RANGE;
        if !points {
            return Reading::default();
        }
        let position = ((self.value + 1.0) * HAT_STEPS_TO_A_UNIT).round() as u8;
        Reading {
            up: matches!(position, 7 | 0 | 1),
            right: matches!(position, 1..=3),
            down: matches!(position, 3..=5),
            left: matches!(position, 5..=7),
            ..Reading::default()
        }
    }
}

impl Controls {
    /// Acts on what all the controllers say together, against what they said
    /// before.
    pub(super) fn pads_say(&mut self, now: Reading) {
        let before = std::mem::replace(&mut self.pads_said, now);
        let pressed = now.since(before);
        if pressed != Reading::default() {
            self.device = Device::Pad;
        }
        // Both first: a d-pad that is rocked over within one reading has let go
        // of one side before it holds the other.
        if !now.left {
            self.release(&Holder::Stick(Side::Left));
        }
        if !now.right {
            self.release(&Holder::Stick(Side::Right));
        }
        match self.mode {
            Mode::Flying => self.pads_fly(pressed),
            Mode::Menu => self.pads_choose(pressed),
        }
    }

    /// What is pressed beats and holds its wings. What is down since before
    /// the controls last let go does neither until it is pressed again.
    fn pads_fly(&mut self, pressed: Reading) {
        if pressed.left {
            self.hold(Holder::Stick(Side::Left), Wings::One(Side::Left));
        }
        if pressed.right {
            self.hold(Holder::Stick(Side::Right), Wings::One(Side::Right));
        }
        if pressed.up || pressed.flap {
            self.press(Wings::Both);
        }
        if pressed.down {
            self.dart();
        }
        if pressed.start {
            self.say(Move::Pause);
        }
    }

    fn pads_choose(&mut self, pressed: Reading) {
        for (made, a_move) in [
            (pressed.left, Move::Left),
            (pressed.right, Move::Right),
            (pressed.up, Move::Up),
            (pressed.down, Move::Down),
            (pressed.start, Move::Accept),
            (pressed.flap, Move::Accept),
        ] {
            if made {
                self.say(a_move);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Bird;
    use crate::sim::state::Flap;

    const RESTING: [f32; 2] = [0.0, 0.0];

    fn resting() -> Reading {
        Reading::default()
    }

    #[test]
    fn a_stick_points_once_it_is_past_half_way() {
        let mut pads = Pads::default();
        assert_eq!(pads.read(0, true, 0, &[0.5, -0.5]), Reading::default());
        assert_eq!(
            pads.read(0, true, 0, &[0.51, -0.51]),
            Reading { right: true, up: true, ..Reading::default() }
        );
        assert_eq!(
            pads.read(0, true, 0, &[-0.9, 0.9]),
            Reading { left: true, down: true, ..Reading::default() }
        );
    }

    #[test]
    fn a_stick_that_trembles_half_way_out_points_all_the_while() {
        for [x, y] in [[-1.0, 0.0], [1.0, 0.0], [0.0, -1.0], [0.0, 1.0]] {
            let mut pads = Pads::default();
            let mut at = |out: f32| pads.read(0, true, 0, &[x * out, y * out]);
            let resting = at(0.0);
            let pointing = at(0.55);
            assert_ne!(pointing, resting);
            for out in [0.45, 0.55].repeat(30) {
                assert_eq!(at(out), pointing, "{out} of the way to {x}, {y}");
            }
            assert_eq!(at(0.35), resting);
            assert_eq!(at(0.45), resting, "until it is half way out again");
        }
    }

    #[test]
    fn the_four_d_pad_buttons_point() {
        let mut pads = Pads::default();
        let reading = pads.read(0, false, DPAD_UP | DPAD_RIGHT, &RESTING);
        assert_eq!(
            reading,
            Reading { up: true, right: true, ..Reading::default() }
        );
    }

    #[test]
    fn face_buttons_bumpers_and_triggers_flap() {
        for button in 0..8 {
            let mut pads = Pads::default();
            assert!(
                pads.read(0, true, 1 << button, &RESTING).flap,
                "button {button}"
            );
        }
        assert!(!Pads::default().read(0, true, !FLAP_BUTTONS, &RESTING).flap);
    }

    #[test]
    fn start_is_two_buttons_on_a_standard_pad_and_four_on_any_other() {
        let starts = |standard: bool| -> Vec<u32> {
            (0..32)
                .filter(|&button| {
                    Pads::default()
                        .read(0, standard, 1 << button, &RESTING)
                        .start
                })
                .collect()
        };
        assert_eq!(starts(true), [8, 9]);
        assert_eq!(starts(false), [8, 9, 10, 11]);
    }

    #[test]
    fn an_axis_that_never_centred_is_ignored_after_45_readings() {
        let mut pads = Pads::default();
        for reading in 1..=45 {
            assert!(
                pads.read(0, true, 0, &[1.0, 0.0]).right,
                "reading {reading} is still believed"
            );
        }
        assert!(!pads.read(0, true, 0, &[1.0, 0.0]).right, "reading 46 is not");
        assert!(
            !pads.read(0, true, 0, &[-1.0, 0.0]).left,
            "and nor is anything it says later"
        );
        pads.read(0, true, 0, &[0.1, 0.0]);
        assert!(
            pads.read(0, true, 0, &[-1.0, 0.0]).left,
            "until it is seen at rest"
        );
    }

    #[test]
    fn a_stick_that_has_centred_may_be_held_for_as_long_as_you_like() {
        let mut pads = Pads::default();
        pads.read(0, true, 0, &RESTING);
        for _ in 0..500 {
            assert!(pads.read(0, true, 0, &[-1.0, 0.0]).left);
        }
    }

    #[test]
    fn an_axis_seen_out_of_range_is_a_hat_from_then_on() {
        let mut pads = Pads::default();
        let idle = [0.0, 0.0, 0.0, 9.0 / 7.0];
        assert_eq!(pads.read(0, false, 0, &idle), Reading::default());
        let ways = [
            (-1.0, [true, false, false, false]),
            (-5.0 / 7.0, [true, true, false, false]),
            (-3.0 / 7.0, [false, true, false, false]),
            (-1.0 / 7.0, [false, true, true, false]),
            (1.0 / 7.0, [false, false, true, false]),
            (3.0 / 7.0, [false, false, true, true]),
            (5.0 / 7.0, [false, false, false, true]),
            (1.0, [true, false, false, true]),
        ];
        for (value, [up, right, down, left]) in ways {
            let reading = pads.read(0, false, 0, &[0.0, 0.0, 0.0, value]);
            assert_eq!(
                reading,
                Reading { up, right, down, left, ..Reading::default() },
                "hat at {value}"
            );
        }
        assert_eq!(pads.read(0, false, 0, &idle), Reading::default());
    }

    #[test]
    fn a_hat_on_the_first_axis_is_not_read_as_a_stick() {
        let mut pads = Pads::default();
        pads.read(0, false, 0, &[3.0, 0.0]);
        assert_eq!(
            pads.read(0, false, 0, &[-1.0, 0.0]),
            Reading { up: true, ..Reading::default() }
        );
    }

    #[test]
    fn two_pads_speak_together_and_an_unplugged_one_falls_silent() {
        let mut pads = Pads::default();
        pads.read(0, true, 1, &RESTING);
        let both = pads.read(3, true, DPAD_LEFT, &RESTING);
        assert_eq!(
            both,
            Reading { flap: true, left: true, ..Reading::default() }
        );
        assert_eq!(
            pads.unplug(0),
            Reading { left: true, ..Reading::default() }
        );
        assert_eq!(pads.unplug(3), Reading::default());
    }

    #[test]
    fn what_was_learnt_about_a_pad_goes_when_it_is_unplugged() {
        let mut pads = Pads::default();
        for _ in 0..60 {
            pads.read(0, true, 0, &[1.0, 0.0]);
        }
        pads.unplug(0);
        assert!(pads.read(0, true, 0, &[1.0, 0.0]).right);
    }

    const BIRD: Bird = Bird { can_flap: true, facing: Side::Right };

    fn flying() -> Controls {
        let mut controls = Controls::new(Device::Pad);
        controls.set_mode(Mode::Flying);
        controls
    }

    #[test]
    fn down_is_a_dart_to_the_side_that_is_held_or_else_ahead() {
        for (left, right, dart) in [
            (false, false, BIRD.facing),
            (true, false, Side::Left),
            (false, true, Side::Right),
            (true, true, BIRD.facing),
        ] {
            let mut controls = flying();
            let down = Reading { left, right, down: true, ..resting() };
            controls.pads_say(down);
            assert_eq!(controls.tick(BIRD).dart, Some(dart), "{down:?}");
            controls.pads_say(down);
            assert_eq!(controls.tick(BIRD).dart, None, "once for each press");
        }
    }

    #[test]
    fn up_beats_both_wings_as_a_flap_button_does_and_holds_neither() {
        let held = Reading { left: true, ..resting() };
        for pressed in [
            Reading { up: true, ..held },
            Reading { flap: true, ..held },
            Reading { up: true, flap: true, ..held },
        ] {
            let mut controls = flying();
            controls.pads_say(held);
            assert_eq!(controls.tick(BIRD).flap, Some(Flap::Left));
            controls.pads_say(pressed);
            let input = controls.tick(BIRD);
            assert_eq!(input.flap, Some(Flap::Straight), "{pressed:?}");
            assert!(input.left, "the stick goes on steering");
            assert_eq!(controls.tick(BIRD).flap, None, "it is one beat");
        }
    }

    /// Left, right and down in every order, three readings long, and so far
    /// apart that two presses are one beat always, only while the first is
    /// held, or never.
    #[test]
    fn a_d_pad_flies_as_the_arrow_keys_do() {
        let way = |bits: u32| {
            let [left, right, down] = [1, 2, 4].map(|bit| bits & bit != 0);
            Reading { left, right, down, ..resting() }
        };
        for ways in 0..8 * 8 * 8 {
            for apart_ms in [90.0, 130.0, 170.0] {
                let (mut pad, mut keys) = (flying(), flying());
                let mut before = resting();
                for reading in 0..3 {
                    let now = way(ways >> (3 * reading) & 7);
                    let now_ms = f64::from(reading) * apart_ms;
                    (pad.now_ms, keys.now_ms) = (now_ms, now_ms);
                    pad.pads_say(now);
                    let arrows = [
                        ("ArrowLeft", before.left, now.left),
                        ("ArrowRight", before.right, now.right),
                        ("ArrowDown", before.down, now.down),
                    ];
                    for (code, ..) in arrows.iter().filter(|(.., now)| !now) {
                        keys.key_up(code);
                    }
                    for (code, before, now) in arrows {
                        if now && !before {
                            keys.key_down(code);
                        }
                    }
                    before = now;
                    assert_eq!(
                        pad.tick(BIRD),
                        keys.tick(BIRD),
                        "{now:?}, reading {reading} of {ways:o}, {apart_ms} ms"
                    );
                }
            }
        }
    }

    #[test]
    fn numbers_that_are_not_numbers_point_nowhere() {
        let mut pads = Pads::default();
        let wild = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::NAN];
        for _ in 0..100 {
            assert_eq!(pads.read(0, false, 0, &wild), Reading::default());
        }
    }
}
