//! The profile of a flight: how high the bird was from moment to moment, and what befell it on the way.
use std::ops::Range;

use crate::sim::event::Event;
use crate::sim::rules::BIRD;
use crate::sim::{State, tower};

/// Ticks from one height on record to the next: ten a second is finer than any picture of it.
const STEP_TICKS: usize = 6;
/// Subpixels to a pixel of the world.
const PIXEL: i64 = 256;

/// Something that happened to the bird.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    /// It took one of the six rings of a round.
    Ring,
    /// It took the gold ring, which ended a round.
    Gold,
    Fall,
}

/// A profile grows a tick at a time. Its moments are shares of the flight so far, from 0 to 1.
#[derive(Clone, Debug, Default)]
pub struct Profile {
    ticks: usize,
    /// 0 at the floor of the tower, 1 at the moon.
    heights: Vec<f32>,
    /// By the tick they were made in.
    marks: Vec<(usize, Mark)>,
}

impl Profile {
    /// Takes down a tick in which `events` happened and which left `state`.
    pub fn note(&mut self, state: &State, events: &[Event]) {
        self.marks.extend(events.iter().filter_map(Mark::of).map(|mark| (self.ticks, mark)));
        if self.ticks.is_multiple_of(STEP_TICKS) {
            // A bird that has fallen is nowhere: the line runs on from where it was last seen.
            let last = self.heights.last().copied().filter(|_| !state.player.active());
            self.heights.push(last.unwrap_or_else(|| height(state)));
        }
        self.ticks += 1;
    }

    pub fn ticks(&self) -> usize {
        self.ticks
    }

    /// The lowest and the highest that the bird was between two moments.
    pub fn reach(&self, moments: Range<f32>) -> (f32, f32) {
        let last = self.heights.len().saturating_sub(1);
        let [from, to] = [moments.start, moments.end].map(|moment| ((moment * last as f32) as usize).min(last));
        let heights = self.heights.get(from..=to).unwrap_or(&[]);
        let (lowest, highest) = heights
            .iter()
            .fold((1.0_f32, 0.0_f32), |(lowest, highest), height| (lowest.min(*height), highest.max(*height)));
        (lowest.min(highest), highest)
    }

    /// Every mark: its moment, how high the bird was, and what it is.
    pub fn marks(&self) -> impl Iterator<Item = (f32, f32, Mark)> {
        let ticks = self.ticks.max(1) as f32;
        self.marks.iter().map(move |(tick, mark)| {
            let height = self.heights.get(tick / STEP_TICKS).or(self.heights.last()).copied().unwrap_or_default();
            (*tick as f32 / ticks, height, *mark)
        })
    }

    pub fn count(&self, wanted: Mark) -> usize {
        self.marks.iter().filter(|(_, mark)| *mark == wanted).count()
    }
}

impl Mark {
    fn of(event: &Event) -> Option<Mark> {
        match event {
            Event::Ring { .. } => Some(Mark::Ring),
            Event::RoundClear { .. } => Some(Mark::Gold),
            Event::PlayerDeath(_) => Some(Mark::Fall),
            _ => None,
        }
    }
}

/// How high the player's feet are.
fn height(state: &State) -> f32 {
    tower::altitude(state.player.body.y.div_euclid(PIXEL) + BIRD.bottom) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pilot::{Pilot, Skill};
    use crate::sim::step;

    /// The profile of the first round an expert flies, and of the run up to the start of the next.
    fn a_round() -> (State, Profile) {
        let (mut state, mut pilot, mut profile) = (State::new(11), Pilot::new(Skill::Expert, 11), Profile::default());
        while state.climb.round == 1 {
            let input = pilot.fly(&state);
            let events = step(&mut state, &input);
            profile.note(&state, &events);
        }
        (state, profile)
    }

    #[test]
    fn a_round_climbs_from_the_floor_to_the_moon_past_six_rings() {
        let (state, profile) = a_round();
        assert_eq!(profile.ticks() as i64, state.tick);
        assert!(profile.reach(0.0..0.01).0 < 0.02, "it starts on the floor");
        assert!(profile.reach(0.0..1.0).1 > 0.9, "the gold ring is at the moon");
        assert_eq!((profile.count(Mark::Ring), profile.count(Mark::Gold)), (6, 1));
        assert_eq!(profile.count(Mark::Fall) as i64, State::new(11).lives - state.lives);
        let moments: Vec<f32> = profile.marks().map(|(moment, ..)| moment).collect();
        assert!(moments.is_sorted() && moments.iter().all(|moment| (0.0..=1.0).contains(moment)));
        let (_, height, last) = profile.marks().last().expect("six rings and a gold one");
        assert!(last == Mark::Gold && height > 0.9);
    }

    #[test]
    fn the_reach_of_a_part_is_within_the_reach_of_the_whole() {
        let (_, profile) = a_round();
        let (lowest, highest) = profile.reach(0.0..1.0);
        for part in 0..100 {
            let (low, high) = profile.reach(part as f32 / 100.0..(part + 1) as f32 / 100.0);
            assert!(lowest <= low && low <= high && high <= highest);
        }
    }

    #[test]
    fn a_flight_that_never_was_has_a_flat_profile() {
        assert_eq!(Profile::default().reach(0.0..1.0), (0.0, 0.0));
        assert_eq!(Profile::default().marks().count(), 0);
    }
}
