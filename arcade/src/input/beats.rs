//! Wing beats and darts waiting for the bird. Presses arrive whenever a finger,
//! key or button moves; the rules take one beat a tick, and only when the bird
//! can flap. In between, the beats wait here, and a beat the bird cannot take
//! soon is dropped.
use std::collections::VecDeque;

use super::wings::Wings;
use crate::sim::state::Side;

/// No more beats (or darts) than this wait at once; further presses are lost.
const QUEUE_MAX: usize = 4;
/// When the bird has not been able to take a beat for this many ticks in a
/// row, all that wait are dropped. After a beat its wings rest for seven; one
/// that cannot flap for longer is out of breath or out of sight, and is not to
/// flap for a long forgotten press when it comes back.
const FLAP_BUFFER_TICKS: u32 = 8;

/// A wing beat for the rules.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Beat {
    pub wings: Wings,
    /// Its first wing has flown: this one straightens that beat in the air.
    pub late: bool,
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
    flaps: VecDeque<Wings>,
    /// Ticks in a row in which the bird could not flap and nothing new was
    /// pressed.
    waited_ticks: u32,
    /// A second wing has come for a beat that has flown.
    late_wing: bool,
    darts: VecDeque<Dart>,
}

impl Beats {
    /// Asks for a beat of these wings.
    pub fn flap(&mut self, wings: Wings) {
        if self.flaps.len() < QUEUE_MAX {
            self.flaps.push_back(wings);
            self.waited_ticks = 0;
        }
    }

    /// The other wing has joined the beat that the `first` one asked for. If
    /// that beat still waits, it becomes a beat of both. If it has flown, and
    /// `in_the_air` allows it, it is straightened there. Otherwise a beat of
    /// both follows it.
    pub fn straighten(&mut self, first: Side, in_the_air: bool) {
        match self.flaps.back_mut() {
            Some(last) if *last == Wings::One(first) => *last = Wings::Both,
            None if in_the_air => self.late_wing = true,
            _ => self.flap(Wings::Both),
        }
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
    /// cannot flap in counts against the beats that wait. A late wing is for
    /// this tick whatever the bird can do.
    pub fn next_flap(&mut self, can_flap: bool) -> Option<Beat> {
        if std::mem::take(&mut self.late_wing) {
            return Some(Beat { wings: Wings::Both, late: true });
        }
        if can_flap {
            self.waited_ticks = 0;
            let wings = self.flaps.pop_front()?;
            return Some(Beat { wings, late: false });
        }
        self.waited_ticks += 1;
        if self.waited_ticks >= FLAP_BUFFER_TICKS {
            self.flaps.clear();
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
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: Wings = Wings::One(Side::Left);
    const RIGHT: Wings = Wings::One(Side::Right);

    fn flown(beats: &mut Beats) -> Vec<Wings> {
        std::iter::from_fn(|| beats.next_flap(true))
            .map(|beat| beat.wings)
            .collect()
    }

    #[test]
    fn a_second_wing_straightens_a_beat_that_waits() {
        let mut beats = Beats::default();
        beats.flap(LEFT);
        beats.straighten(Side::Left, true);
        assert_eq!(flown(&mut beats), [Wings::Both]);
    }

    #[test]
    fn beats_that_do_not_join_follow_one_another() {
        let mut beats = Beats::default();
        beats.flap(LEFT);
        beats.flap(RIGHT);
        beats.flap(RIGHT);
        assert_eq!(flown(&mut beats), [LEFT, RIGHT, RIGHT]);
    }

    #[test]
    fn a_second_wing_after_the_first_has_flown_does_not_wait() {
        let mut beats = Beats::default();
        beats.flap(RIGHT);
        assert_eq!(flown(&mut beats), [RIGHT]);
        beats.straighten(Side::Right, true);
        assert_eq!(
            beats.next_flap(false),
            Some(Beat { wings: Wings::Both, late: true }),
            "though the wings are still coming down"
        );
        assert_eq!(beats.next_flap(false), None);
    }

    #[test]
    fn without_grace_it_waits_until_the_bird_can_flap() {
        let mut beats = Beats::default();
        beats.flap(RIGHT);
        assert_eq!(flown(&mut beats), [RIGHT]);
        beats.straighten(Side::Right, false);
        assert_eq!(beats.next_flap(false), None);
        assert_eq!(flown(&mut beats), [Wings::Both]);
    }

    #[test]
    fn no_more_than_four_beats_wait() {
        let mut beats = Beats::default();
        for _ in 0..9 {
            beats.flap(LEFT);
        }
        assert_eq!(flown(&mut beats).len(), QUEUE_MAX);
    }

    #[test]
    fn beats_the_bird_cannot_take_are_dropped_on_the_eighth_tick() {
        let mut beats = Beats::default();
        beats.flap(Wings::Both);
        beats.flap(Wings::Both);
        for _ in 0..7 {
            assert_eq!(beats.next_flap(false), None);
        }
        assert_eq!(
            beats.next_flap(true),
            Some(Beat { wings: Wings::Both, late: false }),
            "seven ticks is not too long"
        );
        for _ in 0..8 {
            assert_eq!(beats.next_flap(false), None);
        }
        assert_eq!(
            beats.next_flap(true),
            None,
            "the second beat waited eight ticks and is gone"
        );
    }

    #[test]
    fn a_new_press_starts_the_wait_again() {
        let mut beats = Beats::default();
        beats.flap(Wings::Both);
        for _ in 0..7 {
            beats.next_flap(false);
        }
        beats.flap(Wings::Both);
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
