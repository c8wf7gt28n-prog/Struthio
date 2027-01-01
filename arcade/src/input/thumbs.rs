//! Two thumbs that mean one beat.
//!
//! Both wings pressed as one are a hard flap, straight up. But two thumbs
//! seldom land in the same tick, or lift in the same one. Nobody is kept
//! waiting for the second: the first wing beats at once, and what was wrong
//! with that is put right.
//!
//! - A second wing that comes soon after the first joins its beat
//!   ([`Thumbs::join`]).
//! - If that beat has flown by then, it is straightened in the air. It has
//!   turned the bird the way of its first wing; if that wing is still down, the
//!   bird turns back.
//! - When both are let go, the wing that is lifted last does not steer at once
//!   ([`Thumbs::steer`]).
//!
//! A thumb is whatever presses a wing here: a finger, a key, a stick.
use super::wings::Wings;
use crate::sim::state::Side;

/// Two taps, the first thumb up again before the second is down, are one beat
/// if they come within this many milliseconds.
const TAPS_MS: f64 = 100.0;

/// How much is overlooked.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Grace {
    /// A second wing joins one that is still down if it comes within this many
    /// milliseconds of it.
    pub chord_ms: f64,
    /// A beat that has flown by then is straightened in the air, at once. (Once
    /// the bird's wings have rested, which takes seven ticks, the rules make
    /// that a straight beat of its own.) Without this, the second wing waits
    /// until the bird can flap again.
    pub in_the_air: bool,
    /// Ticks in which a wing that is left down of two does not steer.
    pub lift_ticks: u32,
}

impl Grace {
    /// As this game has it.
    pub const GIVEN: Grace =
        Grace { chord_ms: 160.0, in_the_air: true, lift_ticks: 6 };

    /// As the old game had it, whose recordings are flown with it.
    pub const NONE: Grace =
        Grace { chord_ms: TAPS_MS, in_the_air: false, lift_ticks: 0 };
}

/// What must be remembered of the thumbs to tell one beat from two.
pub struct Thumbs {
    pub grace: Grace,
    /// The last press of one wing, as long as the other can still join it.
    lone: Option<Press>,
    /// Ticks for which a single wing does not steer yet.
    quiet_ticks: u32,
    /// The way the bird faced when a wing last came down with none held.
    faced: Option<Side>,
}

struct Press {
    side: Side,
    at_ms: f64,
}

impl Thumbs {
    pub fn new(grace: Grace) -> Thumbs {
        Thumbs { grace, lone: None, quiet_ticks: 0, faced: None }
    }

    /// One wing was pressed. True if it joins the press before it, which was
    /// the other wing's: then the two are one beat. `other_held` says that the
    /// other wing is still down.
    pub fn join(&mut self, side: Side, now_ms: f64, other_held: bool) -> bool {
        let window = if other_held { self.grace.chord_ms } else { TAPS_MS };
        let joined = self.lone.take().is_some_and(|first| {
            first.side != side && now_ms - first.at_ms <= window
        });
        if joined {
            self.quiet_ticks = self.grace.lift_ticks;
        } else {
            self.lone = Some(Press { side, at_ms: now_ms });
            self.quiet_ticks = 0;
        }
        joined
    }

    /// The side to steer to in this tick, with these wings held and the bird
    /// facing this way. `late_wing` says that the tick also brings the second
    /// wing of a beat that has flown.
    pub fn steer(
        &mut self,
        held: Option<Wings>,
        facing: Side,
        late_wing: bool,
    ) -> Option<Side> {
        self.faced = match held {
            Some(_) => self.faced.or(Some(facing)),
            None => None,
        };
        if late_wing {
            // The first wing has turned the bird its own way. It turns back:
            // the two were meant as one.
            return self.faced.filter(|faced| *faced != facing);
        }
        match held {
            // The quiet is kept whole for when one of them lifts.
            Some(Wings::Both) => None,
            _ if self.quiet_ticks > 0 => {
                self.quiet_ticks -= 1;
                None
            }
            Some(Wings::One(side)) => Some(side),
            None => None,
        }
    }

    /// The wings are let go: the next press has nothing to join, and the next
    /// bird does not turn back to where the last one faced.
    pub fn let_go(&mut self) {
        self.lone = None;
        self.faced = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: Side = Side::Left;
    const RIGHT: Side = Side::Right;

    fn thumbs() -> Thumbs {
        Thumbs::new(Grace::GIVEN)
    }

    #[test]
    fn two_taps_are_one_beat_within_a_tenth_of_a_second() {
        let tapped = |apart| {
            let mut thumbs = thumbs();
            assert!(!thumbs.join(LEFT, 1000.0, false));
            thumbs.join(RIGHT, 1000.0 + apart, false)
        };
        assert!(tapped(0.0) && tapped(100.0) && !tapped(100.5));
    }

    #[test]
    fn thumbs_that_are_down_together_have_longer() {
        let pressed = |apart, held| {
            let mut thumbs = thumbs();
            thumbs.join(LEFT, 1000.0, false);
            thumbs.join(RIGHT, 1000.0 + apart, held)
        };
        assert!(pressed(160.0, true) && !pressed(160.5, true));
        assert!(!pressed(160.0, false), "but not a tap after a tap");
    }

    #[test]
    fn a_beat_of_two_spends_both_presses_so_a_third_wing_starts_afresh() {
        for third in [LEFT, RIGHT] {
            let mut thumbs = thumbs();
            assert!(!thumbs.join(LEFT, 0.0, false));
            assert!(thumbs.join(RIGHT, 10.0, false));
            assert!(!thumbs.join(third, 20.0, false));
        }
    }

    #[test]
    fn the_same_wing_twice_is_two_beats() {
        let mut thumbs = thumbs();
        assert!(!thumbs.join(LEFT, 0.0, false));
        assert!(!thumbs.join(LEFT, 10.0, false));
    }

    #[test]
    fn the_wing_that_is_lifted_last_steers_after_six_ticks() {
        let mut thumbs = thumbs();
        thumbs.join(LEFT, 0.0, false);
        thumbs.join(RIGHT, 10.0, true);
        let mut steer = |held| thumbs.steer(Some(held), LEFT, false);
        assert_eq!(steer(Wings::Both), None);
        for tick in 1..=6 {
            assert_eq!(steer(Wings::One(RIGHT)), None, "tick {tick}");
        }
        assert_eq!(steer(Wings::One(RIGHT)), Some(RIGHT));
    }

    #[test]
    fn a_late_wing_turns_the_bird_back_to_where_it_faced() {
        let mut thumbs = thumbs();
        assert_eq!(
            thumbs.steer(Some(Wings::One(LEFT)), RIGHT, false),
            Some(LEFT)
        );
        assert_eq!(thumbs.steer(Some(Wings::Both), LEFT, true), Some(RIGHT));
        assert_eq!(
            thumbs.steer(Some(Wings::Both), RIGHT, true),
            None,
            "a bird that faces that way already"
        );
    }
}
