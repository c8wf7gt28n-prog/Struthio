//! Wing beats waiting for the bird. Presses arrive whenever a finger, key or
//! button moves; the rules take one beat a tick, and only when the bird can
//! flap. In between, the beats wait here: two wings pressed close together
//! become one straight flap, and a beat the bird cannot take soon is dropped.
use std::collections::VecDeque;

use crate::sim::state::{Flap, Side};

/// No more beats (or darts) than this wait at once; further presses are lost.
pub const QUEUE_MAX: usize = 4;
/// Two wings pressed within this many milliseconds are one straight-up chord.
pub const CHORD_WINDOW_MS: f64 = 100.0;
/// Beats the bird has not been able to take for this many ticks are dropped,
/// so that a press never flaps long after it was made.
pub const FLAP_BUFFER_TICKS: u32 = 8;

/// One wing beat on its way to the rules.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Beat {
    pub kind: Flap,
    /// Both wings made it.
    pub chord: bool,
}

/// A dive waiting for the rules.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dart {
    Towards(Side),
    /// The way the bird faces when the dart is flown.
    Ahead,
}

/// The beats and darts that have been asked for and not yet flown.
#[derive(Default)]
pub struct Beats {
    flaps: VecDeque<Beat>,
    /// Ticks the front beat has waited for a bird that could not flap.
    waited_ticks: u32,
    darts: VecDeque<Dart>,
    /// The last one-wing press that could still become half of a chord.
    lone_wing: Option<LoneWing>,
}

struct LoneWing {
    side: Side,
    at_ms: f64,
}

impl Beats {
    /// One wing was pressed at `now_ms`. If the other wing was pressed inside
    /// the chord window, its beat (when it is still waiting) is straightened
    /// rather than followed by a second one.
    pub fn wing(&mut self, side: Side, now_ms: f64) {
        match self.lone_wing.take() {
            Some(first) if first.side != side && now_ms - first.at_ms <= CHORD_WINDOW_MS => {
                let lone = Beat { kind: flap_towards(first.side), chord: false };
                match self.flaps.back_mut() {
                    Some(pending) if *pending == lone => *pending = Beat { kind: Flap::Straight, chord: true },
                    _ => self.both_wings(),
                }
            }
            _ => {
                self.lone_wing = Some(LoneWing { side, at_ms: now_ms });
                self.flap(Beat { kind: flap_towards(side), chord: false });
            }
        }
    }

    /// Both wings were pressed as one: a key or button that means a hard flap.
    pub fn both_wings(&mut self) {
        self.flap(Beat { kind: Flap::Straight, chord: true });
    }

    /// Asks for a dart; `false` if too many are waiting already.
    pub fn dart(&mut self, dart: Dart) -> bool {
        let room = self.darts.len() < QUEUE_MAX;
        if room {
            self.darts.push_back(dart);
        }
        room
    }

    /// Forgets everything that waits.
    pub fn clear(&mut self) {
        *self = Beats::default();
    }

    /// The beat for this tick, if the bird can take one. A tick the bird
    /// cannot flap in counts against the beats that wait.
    pub fn next_flap(&mut self, can_flap: bool) -> Option<Beat> {
        if can_flap {
            let beat = self.flaps.pop_front();
            if beat.is_some() {
                self.waited_ticks = 0;
            }
            return beat;
        }
        if self.flaps.is_empty() {
            self.waited_ticks = 0;
        } else {
            self.waited_ticks += 1;
            if self.waited_ticks >= FLAP_BUFFER_TICKS {
                self.flaps.clear();
                self.waited_ticks = 0;
            }
        }
        None
    }

    /// The dart for this tick, towards its side.
    pub fn next_dart(&mut self, facing: Side) -> Option<Side> {
        self.darts.pop_front().map(|dart| match dart {
            Dart::Towards(side) => side,
            Dart::Ahead => facing,
        })
    }

    fn flap(&mut self, beat: Beat) {
        if self.flaps.len() < QUEUE_MAX {
            self.flaps.push_back(beat);
            self.waited_ticks = 0;
        }
    }
}

fn flap_towards(side: Side) -> Flap {
    match side {
        Side::Left => Flap::Left,
        Side::Right => Flap::Right,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flown(beats: &mut Beats) -> Vec<(Flap, bool)> {
        std::iter::from_fn(|| beats.next_flap(true)).map(|beat| (beat.kind, beat.chord)).collect()
    }

    #[test]
    fn a_chord_inside_the_window_is_one_straight_flap() {
        let mut beats = Beats::default();
        beats.wing(Side::Left, 1000.0);
        beats.wing(Side::Right, 1100.0);
        assert_eq!(flown(&mut beats), [(Flap::Straight, true)]);
    }

    #[test]
    fn two_wings_outside_the_window_are_two_flaps() {
        let mut beats = Beats::default();
        beats.wing(Side::Left, 1000.0);
        beats.wing(Side::Right, 1100.5);
        assert_eq!(flown(&mut beats), [(Flap::Left, false), (Flap::Right, false)]);
    }

    #[test]
    fn a_second_wing_after_the_first_has_flown_adds_a_chord_flap() {
        let mut beats = Beats::default();
        beats.wing(Side::Right, 0.0);
        assert_eq!(flown(&mut beats), [(Flap::Right, false)]);
        beats.wing(Side::Left, 50.0);
        assert_eq!(flown(&mut beats), [(Flap::Straight, true)]);
    }

    #[test]
    fn a_chord_spends_both_presses_so_a_third_wing_starts_afresh() {
        let mut beats = Beats::default();
        beats.wing(Side::Left, 0.0);
        beats.wing(Side::Right, 10.0);
        beats.wing(Side::Left, 20.0);
        assert_eq!(flown(&mut beats), [(Flap::Straight, true), (Flap::Left, false)]);
    }

    #[test]
    fn the_same_wing_twice_is_two_flaps_that_way() {
        let mut beats = Beats::default();
        beats.wing(Side::Left, 0.0);
        beats.wing(Side::Left, 10.0);
        assert_eq!(flown(&mut beats), [(Flap::Left, false), (Flap::Left, false)]);
    }

    #[test]
    fn no_more_than_four_beats_wait() {
        let mut beats = Beats::default();
        for press in 0..9 {
            beats.wing(Side::Left, f64::from(press) * 500.0);
        }
        assert_eq!(flown(&mut beats).len(), QUEUE_MAX);
    }

    #[test]
    fn beats_the_bird_cannot_take_are_dropped_on_the_eighth_tick() {
        let mut beats = Beats::default();
        beats.both_wings();
        beats.both_wings();
        for _ in 0..7 {
            assert_eq!(beats.next_flap(false), None);
        }
        assert_eq!(
            beats.next_flap(true),
            Some(Beat { kind: Flap::Straight, chord: true }),
            "seven ticks is not too long"
        );
        for _ in 0..8 {
            assert_eq!(beats.next_flap(false), None);
        }
        assert_eq!(beats.next_flap(true), None, "the second beat waited eight ticks and is gone");
    }

    #[test]
    fn a_new_press_starts_the_wait_again() {
        let mut beats = Beats::default();
        beats.both_wings();
        for _ in 0..7 {
            beats.next_flap(false);
        }
        beats.both_wings();
        for _ in 0..7 {
            beats.next_flap(false);
        }
        assert_eq!(flown(&mut beats).len(), 2);
    }

    #[test]
    fn a_dart_ahead_takes_the_side_the_bird_faces_when_it_is_flown() {
        let mut beats = Beats::default();
        assert!(beats.dart(Dart::Ahead));
        assert!(beats.dart(Dart::Towards(Side::Left)));
        assert_eq!(beats.next_dart(Side::Right), Some(Side::Right));
        assert_eq!(beats.next_dart(Side::Right), Some(Side::Left));
        assert_eq!(beats.next_dart(Side::Right), None);
    }

    #[test]
    fn no_more_than_four_darts_wait() {
        let mut beats = Beats::default();
        let taken = (0..6).filter(|_| beats.dart(Dart::Ahead)).count();
        assert_eq!(taken, QUEUE_MAX);
    }
}
