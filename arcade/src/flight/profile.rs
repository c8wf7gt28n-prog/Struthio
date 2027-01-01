//! The profile of a flight: where the bird was from moment to moment, and what
//! befell it on the way.
use std::ops::Range;

use crate::sim::event::Event;
use crate::sim::rules::BIRD;
use crate::sim::{State, tower};

/// Subpixels to a pixel of the world.
const PIXEL: f32 = 256.0;

/// Something that happened to the bird.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    /// It took one of the six rings of a round.
    Ring,
    /// It took the gold ring, which ended a round.
    Gold,
    Fall,
}

/// A profile grows a tick at a time. Its moments are shares of the flight so
/// far, from 0 to 1.
#[derive(Clone, Debug, Default)]
pub struct Profile {
    /// The middle of the bird at the end of each tick, across and down, in
    /// pixels of the world.
    path: Vec<[f32; 2]>,
    /// By the tick they were made in.
    marks: Vec<(usize, Mark)>,
}

impl Profile {
    /// Takes down a tick in which `events` happened and which left `state`.
    pub fn note(&mut self, state: &State, events: &[Event]) {
        self.marks.extend(
            events
                .iter()
                .filter_map(Mark::of)
                .map(|mark| (self.path.len(), mark)),
        );
        // A bird that has fallen is nowhere: the path runs on from where it was
        // last seen.
        let last = self.path.last().copied().filter(|_| !state.player.active());
        self.path.push(last.unwrap_or_else(|| middle(state)));
    }

    pub fn ticks(&self) -> usize {
        self.path.len()
    }

    /// The middle of the bird at the end of each tick, across and down, in
    /// pixels of the world.
    pub fn path(&self) -> &[[f32; 2]] {
        &self.path
    }

    /// The lowest and the highest that the bird was between two moments.
    pub fn reach(&self, moments: Range<f32>) -> (f32, f32) {
        let last = self.path.len().saturating_sub(1);
        let [from, to] = [moments.start, moments.end]
            .map(|moment| ((moment * last as f32) as usize).min(last));
        let path = self.path.get(from..=to).unwrap_or(&[]);
        let (lowest, highest) = path.iter().map(height).fold(
            (1.0_f32, 0.0_f32),
            |(lowest, highest), height| {
                (lowest.min(height), highest.max(height))
            },
        );
        (lowest.min(highest), highest)
    }

    /// Every mark: its moment, how high the bird was, and what it is.
    pub fn marks(&self) -> impl Iterator<Item = (f32, f32, Mark)> {
        let ticks = self.ticks().max(1) as f32;
        self.marks.iter().map(move |(tick, mark)| {
            (*tick as f32 / ticks, height(&self.path[*tick]), *mark)
        })
    }

    /// The marks made in a stretch of ticks, each with where the bird was.
    pub fn marks_in(
        &self,
        ticks: Range<usize>,
    ) -> impl Iterator<Item = ([f32; 2], Mark)> {
        self.marks
            .iter()
            .filter(move |(tick, _)| ticks.contains(tick))
            .map(|(tick, mark)| (self.path[*tick], *mark))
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

/// The middle of the player's bird.
fn middle(state: &State) -> [f32; 2] {
    let body = &state.player.body;
    let [across, down] = [
        (BIRD.left + BIRD.right) as f32 / 2.0,
        (BIRD.top + BIRD.bottom) as f32 / 2.0,
    ];
    [body.x as f32 / PIXEL + across, body.y as f32 / PIXEL + down]
}

/// How high the feet of a bird are whose middle is at a place on the path: 0 on
/// the floor of the tower, 1 at the moon.
fn height([_, y]: &[f32; 2]) -> f32 {
    let feet = y + (BIRD.bottom - BIRD.top) as f32 / 2.0;
    tower::altitude(feet.floor() as i64) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pilot::{Pilot, Skill};
    use crate::sim::step;

    /// The profile of the first round an expert flies, and of the run up to the
    /// start of the next.
    fn a_round() -> (State, Profile) {
        let (mut state, mut pilot, mut profile) =
            (State::new(11), Pilot::new(Skill::Expert, 11), Profile::default());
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
        assert!(
            profile.reach(0.0..1.0).1 > 0.9,
            "the gold ring is at the moon"
        );
        assert_eq!(
            (profile.count(Mark::Ring), profile.count(Mark::Gold)),
            (6, 1)
        );
        assert_eq!(
            profile.count(Mark::Fall) as i64,
            State::new(11).lives - state.lives
        );
        let moments: Vec<f32> =
            profile.marks().map(|(moment, ..)| moment).collect();
        assert!(
            moments.is_sorted()
                && moments.iter().all(|moment| (0.0..=1.0).contains(moment))
        );
        let (_, height, last) =
            profile.marks().last().expect("six rings and a gold one");
        assert!(last == Mark::Gold && height > 0.9);
    }

    #[test]
    fn the_path_is_where_the_bird_was_and_every_mark_is_on_it() {
        let (_, profile) = a_round();
        let steps = profile.path().windows(2).map(|pair| {
            (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1])
        });
        assert!(
            steps.filter(|step| *step < 9.0).count()
                > profile.ticks() * 99 / 100,
            "it flies, it does not leap"
        );
        let whole: Vec<_> = profile.marks_in(0..profile.ticks()).collect();
        let middle = profile.ticks() / 2;
        let parts: Vec<_> = profile
            .marks_in(0..middle)
            .chain(profile.marks_in(middle..profile.ticks()))
            .collect();
        assert_eq!(whole, parts);
        assert_eq!(whole.len(), profile.marks().count());
        assert!(whole.iter().all(|(place, _)| profile.path().contains(place)));
    }

    #[test]
    fn the_reach_of_a_part_is_within_the_reach_of_the_whole() {
        let (_, profile) = a_round();
        let (lowest, highest) = profile.reach(0.0..1.0);
        for part in 0..100 {
            let (low, high) =
                profile.reach(part as f32 / 100.0..(part + 1) as f32 / 100.0);
            assert!(lowest <= low && low <= high && high <= highest);
        }
    }

    #[test]
    fn a_flight_that_never_was_has_a_flat_profile() {
        assert_eq!(Profile::default().reach(0.0..1.0), (0.0, 0.0));
        assert_eq!(Profile::default().marks().count(), 0);
    }
}
