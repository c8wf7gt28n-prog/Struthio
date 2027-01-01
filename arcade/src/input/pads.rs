//! Controllers. A pad arrives as bare numbers with no name, and pads disagree
//! about what the numbers mean: a stick that rests off-centre, a d-pad that is
//! four buttons on one pad and a "hat" on a single axis on another. Each pad is
//! watched for a while, and what is learnt about its axes is kept until it is
//! unplugged.
use std::collections::BTreeMap;

/// Any of these buttons flaps: the four face buttons, the bumpers and the
/// triggers.
const FLAP_BUTTONS: u32 = 0x00ff;
/// Select and Start on a pad with the standard layout.
const START_BUTTONS_STANDARD: u32 = 0x0300;
/// On other pads Start may be any of four.
const START_BUTTONS_RAW: u32 = 0x0f00;
const DPAD_UP: u32 = 1 << 12;
const DPAD_DOWN: u32 = 1 << 13;
const DPAD_LEFT: u32 = 1 << 14;
const DPAD_RIGHT: u32 = 1 << 15;

/// A stick past this far from its centre points that way.
const AXIS_ON: f64 = 0.5;
/// A stick this close to zero has been seen at rest.
const AXIS_CENTRED: f64 = 0.25;
/// An axis that has never been seen at rest is believed for this many
/// readings, then ignored: it is a trigger or a broken stick, not a direction.
const AXIS_STUCK_POLLS: u32 = 45;
/// A hat rests outside the range of a stick; an axis seen out here is a hat.
const HAT_IDLE: f64 = 1.05;
/// A hat reading this far past the end of the range still counts as a
/// direction.
const HAT_RANGE: f64 = 1.001;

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
}

/// What has been learnt about one axis of one pad.
#[derive(Clone, Copy, Default)]
struct Axis {
    centred: bool,
    hat: bool,
    /// Readings away from the centre before it was ever seen centred.
    off_polls: u32,
}

impl Axis {
    fn watch(&mut self, value: f64) {
        if value.abs() > HAT_IDLE {
            self.hat = true;
        } else if value.abs() < AXIS_CENTRED {
            self.centred = true;
        } else if !self.centred {
            self.off_polls = self.off_polls.saturating_add(1);
        }
    }

    fn is_stick(&self) -> bool {
        !self.hat && (self.centred || self.off_polls <= AXIS_STUCK_POLLS)
    }
}

#[derive(Default)]
struct Pad {
    axes: Vec<Axis>,
    reading: Reading,
}

impl Pad {
    fn read(&mut self, standard: bool, buttons: u32, axes: &[f32]) {
        if self.axes.len() < axes.len() {
            self.axes.resize(axes.len(), Axis::default());
        }
        for (axis, &value) in self.axes.iter_mut().zip(axes) {
            axis.watch(f64::from(value));
        }
        let stick = |index: usize| match (self.axes.get(index), axes.get(index))
        {
            (Some(axis), Some(&value)) if axis.is_stick() => f64::from(value),
            _ => 0.0,
        };
        let (x, y) = (stick(0), stick(1));
        let pressed = |mask: u32| buttons & mask != 0;
        let mut reading = Reading {
            left: x < -AXIS_ON || pressed(DPAD_LEFT),
            right: x > AXIS_ON || pressed(DPAD_RIGHT),
            up: y < -AXIS_ON || pressed(DPAD_UP),
            down: y > AXIS_ON || pressed(DPAD_DOWN),
            flap: pressed(FLAP_BUTTONS),
            start: pressed(if standard {
                START_BUTTONS_STANDARD
            } else {
                START_BUTTONS_RAW
            }),
        };
        for (axis, &value) in self.axes.iter().zip(axes) {
            if axis.hat {
                reading = reading.or(hat_directions(f64::from(value)));
            }
        }
        self.reading = reading;
    }
}

/// Where a hat points. A hat is one axis with eight positions from -1 (up)
/// clockwise to 1 (up and left); at rest it reads something out of range.
fn hat_directions(value: f64) -> Reading {
    if value.is_nan() || value.abs() > HAT_RANGE {
        return Reading::default();
    }
    let step = ((value + 1.0) * 3.5 + 0.5).floor().clamp(0.0, 7.0) as u8;
    Reading {
        up: step == 7 || step <= 1,
        right: (1..=3).contains(&step),
        down: (3..=5).contains(&step),
        left: step >= 5,
        ..Reading::default()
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

#[cfg(test)]
mod tests {
    use super::*;

    const RESTING: [f32; 2] = [0.0, 0.0];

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
    fn an_axis_that_never_centred_is_ignored_after_45_polls() {
        let mut pads = Pads::default();
        for poll in 1..=45 {
            assert!(
                pads.read(0, true, 0, &[1.0, 0.0]).right,
                "poll {poll} is still believed"
            );
        }
        assert!(!pads.read(0, true, 0, &[1.0, 0.0]).right, "poll 46 is not");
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

    #[test]
    fn numbers_that_are_not_numbers_point_nowhere() {
        let mut pads = Pads::default();
        let wild = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::NAN];
        for _ in 0..100 {
            assert_eq!(pads.read(0, false, 0, &wild), Reading::default());
        }
    }
}
