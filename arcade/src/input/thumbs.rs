//! Two thumbs that mean one beat.
//!
//! Both wings pressed as one are a hard flap, straight up. But two thumbs
//! seldom land in the same tick, or lift in the same one. Nobody is kept
//! waiting for the second: the first wing beats at once, and what was wrong
//! with that is put right.
//!
//! - A second wing that comes soon after the first joins its beat
//!   ([`Thumbs::join`]). If that beat has flown by then, it is straightened in
//!   the air.
//! - The first wing has turned the bird its own way by then. The bird turns
//!   back ([`Thumbs::steer`]).
//! - When both are let go, the wing that is lifted last does not steer at once.
//!
//! A thumb is whatever presses a wing here: a finger, a key, a stick.
use super::wings::Wings;
use crate::sim::state::Side;

/// A second wing joins one that is still down if it comes within this many
/// milliseconds of it.
const TOGETHER_MS: f64 = 160.0;
/// Two taps, the first thumb up again before the second is down, are one beat
/// if they come within this many.
const TAPS_MS: f64 = 100.0;
/// For this many ticks a wing that is left down of two does not steer.
const LIFT_TICKS: u32 = 6;

/// What must be remembered of the thumbs to tell one beat from two.
#[derive(Default)]
pub struct Thumbs {
    /// The last press of one wing, as long as the other can still join it.
    lone: Option<Press>,
    /// Two presses were one beat, and the bird is to look this way again.
    turn_back: Option<Side>,
    /// Ticks for which a single wing does not steer yet.
    quiet_ticks: u32,
}

struct Press {
    side: Side,
    at_ms: f64,
    /// The way the bird faced before this press turned it. It is noted in the
    /// first tick after the press.
    faced: Option<Side>,
}

impl Thumbs {
    /// One wing was pressed. True if it joins the press before it, which was
    /// the other wing's: then the two are one beat. `other_held` says that the
    /// other wing is still down.
    pub fn join(&mut self, side: Side, now_ms: f64, other_held: bool) -> bool {
        let window = if other_held { TOGETHER_MS } else { TAPS_MS };
        let first = self.lone.take().filter(|first| {
            first.side != side && now_ms - first.at_ms <= window
        });
        if let Some(first) = &first {
            self.turn_back = first.faced;
            self.quiet_ticks = LIFT_TICKS;
        } else {
            self.lone = Some(Press { side, at_ms: now_ms, faced: None });
            self.quiet_ticks = 0;
        }
        first.is_some()
    }

    /// The side to steer to in this tick, with these wings held and the bird
    /// facing this way.
    pub fn steer(&mut self, held: Option<Wings>, facing: Side) -> Option<Side> {
        if let Some(press) = &mut self.lone {
            press.faced.get_or_insert(facing);
        }
        if let Some(faced) = self.turn_back.take()
            && faced != facing
        {
            return Some(faced);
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
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: Side = Side::Left;
    const RIGHT: Side = Side::Right;

    #[test]
    fn two_taps_are_one_beat_within_a_tenth_of_a_second() {
        let tapped = |apart| {
            let mut thumbs = Thumbs::default();
            assert!(!thumbs.join(LEFT, 1000.0, false));
            thumbs.join(RIGHT, 1000.0 + apart, false)
        };
        assert!(tapped(0.0) && tapped(100.0) && !tapped(100.5));
    }

    #[test]
    fn thumbs_that_are_down_together_have_longer() {
        let pressed = |apart, held| {
            let mut thumbs = Thumbs::default();
            thumbs.join(LEFT, 1000.0, false);
            thumbs.join(RIGHT, 1000.0 + apart, held)
        };
        assert!(pressed(160.0, true) && !pressed(160.5, true));
        assert!(!pressed(160.0, false), "but not a tap after a tap");
    }

    #[test]
    fn a_beat_of_two_spends_both_presses_so_a_third_wing_starts_afresh() {
        for third in [LEFT, RIGHT] {
            let mut thumbs = Thumbs::default();
            assert!(!thumbs.join(LEFT, 0.0, false));
            assert!(thumbs.join(RIGHT, 10.0, false));
            assert!(!thumbs.join(third, 20.0, false));
        }
    }

    #[test]
    fn the_same_wing_twice_is_two_beats() {
        let mut thumbs = Thumbs::default();
        assert!(!thumbs.join(LEFT, 0.0, false));
        assert!(!thumbs.join(LEFT, 10.0, false));
    }

    #[test]
    fn the_wing_that_is_lifted_last_steers_after_six_ticks() {
        let mut thumbs = Thumbs::default();
        thumbs.join(LEFT, 0.0, false);
        thumbs.join(RIGHT, 10.0, true);
        let mut steer = |held| thumbs.steer(Some(held), LEFT);
        assert_eq!(steer(Wings::Both), None);
        for tick in 1..=6 {
            assert_eq!(steer(Wings::One(RIGHT)), None, "tick {tick}");
        }
        assert_eq!(steer(Wings::One(RIGHT)), Some(RIGHT));
    }

    #[test]
    fn a_second_wing_turns_the_bird_back_to_where_it_faced() {
        for first_is_up_again in [false, true] {
            let mut thumbs = Thumbs::default();
            thumbs.join(LEFT, 0.0, false);
            let held = Some(Wings::One(LEFT));
            assert_eq!(thumbs.steer(held, RIGHT), Some(LEFT));
            let (held, both) = if first_is_up_again {
                (None, Some(Wings::One(RIGHT)))
            } else {
                (held, Some(Wings::Both))
            };
            thumbs.steer(held, LEFT);
            assert!(thumbs.join(RIGHT, 50.0, held.is_some()));
            assert_eq!(thumbs.steer(both, LEFT), Some(RIGHT));
            assert_eq!(thumbs.steer(both, RIGHT), None, "once is enough");
        }
    }

    #[test]
    fn a_second_wing_does_not_turn_a_bird_that_faces_that_way_already() {
        let mut thumbs = Thumbs::default();
        thumbs.join(RIGHT, 0.0, false);
        thumbs.steer(Some(Wings::One(RIGHT)), RIGHT);
        assert!(thumbs.join(LEFT, 50.0, true));
        assert_eq!(thumbs.steer(Some(Wings::Both), RIGHT), None);
    }
}
