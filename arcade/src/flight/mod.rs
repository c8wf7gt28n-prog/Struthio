//! Flights on record: the replay of the last one and the ghost of the best.
//!
//! The rules always fly the same flight from the same seed and the same wing
//! beats, so a whole run is its seed and one small input for every tick. Two
//! things stand on that:
//!
//! * LAST FLIGHT. When a run ends, a `Replay` flies its last seconds again,
//!   slowing into the big moments, and the player may take the wings at any
//!   tick of it and fly on: a second chance, which is not ranked.
//! * THE GHOST. The best flight on record flies the tower again beside the
//!   player, tick for tick, in a `State` of its own. It is only a picture.
//!
//! A run is flown through its `Recorder`. A `Flight` is a run on record; as
//! text it is one line of letters, digits and dots that can be kept anywhere,
//! and text read back must fly to the score it claims before it is a `Flight`
//! again.
//!
//! ```
//! use struthio::flight::{self, Ghost, Recorder, Replay, Verdict};
//! use struthio::sim::{Input, State};
//!
//! // The run: every tick is flown through its recorder.
//! let (mut state, mut recorder) = (State::new(7), Recorder::new(7));
//! for _ in 0..900 {
//!     recorder.step(&mut state, &Input::default());
//! }
//!
//! // LAST FLIGHT: the last five seconds again, one step for each tick of the clock.
//! let mut replay = Replay::last(&recorder, 300).expect("the run has ticks on record");
//! while !replay.finished() {
//!     let _sounds_and_effects = replay.step();
//!     let _picture_of = replay.state();
//! }
//! assert_eq!(replay.state(), &state);
//!
//! // The flight as text, for storage, and back: flown again before it is trusted.
//! let text = recorder.flight().expect("recorded from its first tick").to_text();
//! let mut proof = flight::read(&text).expect("the text is undamaged");
//! let best = loop {
//!     match proof.fly(500) {
//!         Verdict::Pending(more) => proof = more,
//!         Verdict::Trusted(flight) => break flight,
//!         Verdict::Refused => unreachable!("it was recorded a moment ago"),
//!     }
//! };
//!
//! // THE GHOST: one step for each tick of the next run.
//! let mut ghost = Ghost::of(&best);
//! ghost.step();
//! assert!(ghost.bird().is_some());
//!
//! // And when that run ends: is it the new best?
//! let is_new_best = recorder.flight().is_some_and(|flight| flight.summary().beats(Some(best.summary())));
//! assert!(!is_new_best, "nothing was scored");
//! ```
mod ghost;
mod profile;
mod recorder;
mod replay;
mod text;
mod verification;

pub use ghost::Ghost;
pub use profile::{Mark, Profile};
pub use recorder::{LONGEST_REPLAY_TICKS, Recorder};
pub use replay::{Replay, SecondChance, TAKE_OVER_GUARD_STEPS};
pub use text::{Damage, read};
pub use verification::{Verdict, Verification};

use crate::sim::{Input, State};

/// The longest flight kept on record: four hours of ticks. A longer run still
/// replays its last seconds, but it is not kept as a flight.
pub const LONGEST_FLIGHT_TICKS: usize = 4 * 60 * 60 * 60;

/// A run on record, from its first tick: the seed it began from, the input of
/// every tick, and where it got to. Only a `Recorder` or a `Verification`
/// makes one, so a `Flight` always flies to the score it carries.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Flight {
    seed: u32,
    /// One `Input::to_byte` for each tick.
    inputs: Vec<u8>,
    score: i64,
    round: i64,
    ranked: bool,
}

impl Flight {
    /// The seed of the run: it began as `State::new(seed)`.
    pub fn seed(&self) -> u32 {
        self.seed
    }

    /// The input of every tick, first to last.
    pub fn inputs(&self) -> impl ExactSizeIterator<Item = Input> + '_ {
        self.inputs.iter().map(|byte| Input::from_byte(*byte))
    }

    pub fn summary(&self) -> Summary {
        Summary {
            score: self.score,
            round: self.round,
            ticks: self.inputs.len(),
            ranked: self.ranked,
        }
    }

    /// The flight as text, for storage: see `flight::read` for the way back.
    pub fn to_text(&self) -> String {
        text::write(self)
    }

    /// The flight has reached `state`: does that match what it carries?
    fn lands_at(&self, state: &State) -> bool {
        (state.score, state.climb.round) == (self.score, self.round)
    }
}

/// What a flight came to. It travels with the flight's text, so it can be
/// shown before the flight is flown again.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Summary {
    pub score: i64,
    /// The round the run ended in, from 1.
    pub round: i64,
    /// How long the run was, sixty ticks to the second.
    pub ticks: usize,
    /// A run flown from its start by its player alone. A second chance, taken
    /// over from a replay, is practice: it is not ranked.
    pub ranked: bool,
}

impl Summary {
    /// Whether this flight takes the place of `best`: it must be ranked, have
    /// scored, and have scored more. A tie leaves the old flight its place.
    pub fn beats(&self, best: Option<Summary>) -> bool {
        self.ranked && self.score > best.map_or(0, |best| best.score)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::state::{Flap, Side};

    /// The old game's test dice: small, quick and the same every time.
    pub struct Dice(u32);

    impl Dice {
        pub fn new(seed: u32) -> Dice {
            Dice(seed)
        }

        /// A whole number from 0 up to, but not, `limit`.
        pub fn below(&mut self, limit: u32) -> u32 {
            self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            ((u64::from(self.0) * u64::from(limit)) >> 32) as u32
        }
    }

    /// A careless flier: random wings, darts and rests, as the old game's
    /// flight tests flew.
    pub fn wander(seed: u32) -> impl Iterator<Item = Input> {
        let mut dice = Dice::new(seed);
        let mut heading = 0;
        std::iter::from_fn(move || {
            if dice.below(100) < 4 {
                heading = dice.below(3) as i32 - 1;
            }
            let kind = [Flap::Left, Flap::Straight, Flap::Right]
                [(heading + 1) as usize];
            let flap = (dice.below(100) < 9).then_some(kind);
            let dart = (dice.below(1000) < 12).then(|| {
                if dice.below(2) == 0 { Side::Left } else { Side::Right }
            });
            Some(Input {
                left: heading < 0,
                right: heading > 0,
                flap,
                chord: false,
                dart,
            })
        })
    }

    /// A careless run of `ticks` ticks, flown through its recorder.
    pub fn flown(seed: u32, ticks: usize) -> (State, Recorder) {
        let (mut state, mut recorder) = (State::new(seed), Recorder::new(seed));
        for input in wander(seed).take(ticks) {
            recorder.step(&mut state, &input);
        }
        (state, recorder)
    }

    fn summary(score: i64, ranked: bool) -> Summary {
        Summary { score, round: 1, ticks: 600, ranked }
    }

    #[test]
    fn the_higher_score_is_the_best_flight() {
        assert!(summary(500, true).beats(Some(summary(400, true))));
        assert!(!summary(400, true).beats(Some(summary(500, true))));
        assert!(
            !summary(500, true).beats(Some(summary(500, true))),
            "a tie leaves the record where it was"
        );
    }

    #[test]
    fn the_first_flight_to_score_is_the_best() {
        assert!(summary(250, true).beats(None));
        assert!(
            !summary(0, true).beats(None),
            "a run that scored nothing is no record"
        );
    }

    #[test]
    fn a_practice_run_is_never_the_best() {
        assert!(!summary(900_000, false).beats(Some(summary(100, true))));
        assert!(!summary(900_000, false).beats(None));
    }
}
