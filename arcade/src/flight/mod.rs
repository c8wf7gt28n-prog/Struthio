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
//! again. A `Profile` is a run seen from afar: the line of its climb, and the
//! rings and the falls along it.
//!
//! ```
//! use struthio::flight::{self, Ghost, Proof, Recorder, Replay};
//! use struthio::sim::{Input, State};
//!
//! // The run: every tick is flown through its recorder.
//! let (mut state, mut recorder) = (State::new(7), Recorder::new(7));
//! for _ in 0..900 {
//!     recorder.step(&mut state, &Input::default());
//! }
//!
//! // LAST FLIGHT: its last five seconds again.
//! let mut replay = Replay::last(&recorder, 300).expect("it has flown");
//! while !replay.finished() {
//!     let _sounds_and_effects = replay.step();
//!     let _picture_of = replay.state();
//! }
//! assert_eq!(replay.state(), &state);
//!
//! // The flight as text, for storage, and back: flown before it is trusted.
//! let flight = recorder.flight().expect("recorded from its first tick");
//! let mut claim = flight::read(&flight.to_text()).expect("undamaged");
//! let best = loop {
//!     match claim.fly(500) {
//!         Proof::Pending(rest) => claim = rest,
//!         Proof::Trusted(flight) => break flight,
//!         Proof::Refused => unreachable!("it was recorded a moment ago"),
//!     }
//! };
//! assert_eq!(best, flight);
//!
//! // THE GHOST: one step for each tick of the next run.
//! let mut ghost = Ghost::of(&best);
//! ghost.step();
//! assert!(ghost.in_sight().is_some());
//!
//! // And when that run ends: is it the new best?
//! assert!(!flight.beats(Some(&best)), "nothing was scored");
//! ```
mod ghost;
mod profile;
mod recorder;
mod replay;
mod text;
mod verification;

pub use ghost::Ghost;
pub use profile::{Mark, Marked, Profile};
pub use recorder::{LONGEST_REPLAY_TICKS, Recorder};
pub use replay::{Replay, SecondChance};
pub use text::{Damage, read};
pub use verification::{Proof, Verification};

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
    summary: Summary,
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
        self.summary
    }

    /// Whether this flight takes the place of `best`: it must be ranked, have
    /// scored, and have scored more. A tie leaves the old flight its place.
    pub fn beats(&self, best: Option<&Flight>) -> bool {
        let to_beat = best.map_or(0, |best| best.summary.score);
        self.summary.ranked && self.summary.score > to_beat
    }

    /// The flight as text, for storage: see `flight::read` for the way back.
    pub fn to_text(&self) -> String {
        text::write(self)
    }
}

/// What a flight came to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Summary {
    pub score: i64,
    /// The round the run ended in, from 1.
    pub round: i64,
    /// A run flown from its start by its player alone. A second chance, taken
    /// over from a replay, is practice: it is not ranked.
    pub ranked: bool,
}

impl Summary {
    /// What a run that has got as far as `state` has come to.
    fn of(state: &State, ranked: bool) -> Summary {
        Summary { score: state.score, round: state.climb.round, ranked }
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

    fn flight(score: i64, ranked: bool) -> Flight {
        let summary = Summary { score, round: 1, ranked };
        Flight { seed: 1, inputs: vec![0; 600], summary }
    }

    #[test]
    fn the_higher_score_is_the_best_flight() {
        assert!(flight(500, true).beats(Some(&flight(400, true))));
        assert!(!flight(400, true).beats(Some(&flight(500, true))));
        assert!(
            !flight(500, true).beats(Some(&flight(500, true))),
            "a tie leaves the record where it was"
        );
    }

    #[test]
    fn the_first_flight_to_score_is_the_best() {
        assert!(flight(250, true).beats(None));
        assert!(
            !flight(0, true).beats(None),
            "a run that scored nothing is no record"
        );
    }

    #[test]
    fn a_practice_run_is_never_the_best() {
        assert!(!flight(900_000, false).beats(Some(&flight(100, true))));
        assert!(!flight(900_000, false).beats(None));
    }
}
