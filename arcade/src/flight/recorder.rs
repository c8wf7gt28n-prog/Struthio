//! The recorder of the run being flown. It keeps every tick's input, which is
//! the whole flight, and a few recent snapshots of the state, so that the last
//! seconds can be flown again without flying the run from its start.
use super::{Flight, LONGEST_FLIGHT_TICKS, Summary};
use crate::sim::{Event, Input, State, step};
use std::collections::VecDeque;

/// Records a run as it is flown.
///
/// Fly every tick of the run through `step`, and change nothing in the state
/// between ticks that the rules would not: the record is exact only if every
/// tick on it was flown by the rules alone. A paused run is not stepped at
/// all, here or anywhere.
#[derive(Clone, Debug)]
pub struct Recorder {
    /// The seed the run began from. `None`: it was joined in the middle.
    seed: Option<u32>,
    /// One `Input::to_byte` for each tick recorded.
    inputs: Vec<u8>,
    /// Oldest first.
    snapshots: VecDeque<Snapshot>,
    /// The recent ticks in which something big happened.
    big_moments: Vec<usize>,
    summary: Summary,
}

/// The state a run was in before one of its ticks.
#[derive(Clone, Debug)]
struct Snapshot {
    /// How many ticks had been recorded.
    tick: usize,
    state: State,
}

impl Recorder {
    /// The recorder of a new run, whose state is `State::new(seed)`.
    pub fn new(seed: u32) -> Recorder {
        Recorder {
            seed: Some(seed),
            inputs: Vec::new(),
            snapshots: VecDeque::new(),
            big_moments: Vec::new(),
            summary: Summary { score: 0, round: 1, ranked: true },
        }
    }

    /// The recorder of a run picked up in the middle, as one restored from a
    /// save is. Its last seconds can be replayed, but it is no `Flight`: what
    /// was flown before now is not on record.
    pub fn joining() -> Recorder {
        Recorder { seed: None, ..Recorder::new(0) }
    }

    /// Flies one tick of the run, as `sim::step` does, and records it.
    pub fn step(&mut self, state: &mut State, input: &Input) -> Vec<Event> {
        self.snapshot_when_due(state);
        let events = step(state, input);
        if events.iter().any(is_big) {
            self.big_moments.push(self.ticks());
        }
        self.inputs.push(input.to_byte());
        self.summary = Summary::of(state, self.ranked());
        events
    }

    /// How many ticks are on record.
    pub fn ticks(&self) -> usize {
        self.inputs.len()
    }

    /// A run flown from its start by its player alone: not a second chance.
    pub fn ranked(&self) -> bool {
        self.summary.ranked
    }

    /// The run so far as a flight. `None` if it was joined in the middle, or
    /// is longer than `LONGEST_FLIGHT_TICKS`.
    pub fn flight(&self) -> Option<Flight> {
        if self.ticks() > LONGEST_FLIGHT_TICKS {
            return None;
        }
        let seed = self.seed?;
        Some(Flight {
            seed,
            inputs: self.inputs.clone(),
            summary: self.summary,
        })
    }
}

/// The moments a replay slows down for: a rival unseated, a death, the gold
/// ring.
fn is_big(event: &Event) -> bool {
    matches!(
        event,
        Event::JoustWin { .. } | Event::PlayerDeath { .. } | Event::GoldRing
    )
}

/// A snapshot of the state is kept every ten seconds of flight.
pub(super) const SNAPSHOT_TICKS: usize = 600;
/// The snapshots kept: the last thirty to forty seconds can be flown again.
const SNAPSHOTS_KEPT: usize = 4;
/// The longest replay there is: the thirty seconds a recorder can always reach
/// back.
pub const LONGEST_REPLAY_TICKS: usize = (SNAPSHOTS_KEPT - 1) * SNAPSHOT_TICKS;

impl Recorder {
    /// Keeps the state before the first tick on record, and then one every ten
    /// seconds. What is long past is let go.
    fn snapshot_when_due(&mut self, state: &State) {
        let tick = self.ticks();
        if !tick.is_multiple_of(SNAPSHOT_TICKS) {
            return;
        }
        self.snapshots.push_back(Snapshot { tick, state: state.clone() });
        if self.snapshots.len() > SNAPSHOTS_KEPT {
            self.snapshots.pop_front();
            let earliest = self.snapshots[0].tick;
            self.big_moments.retain(|moment| *moment >= earliest);
        }
    }

    /// The earliest tick that can still be reached. `None`: nothing is
    /// recorded.
    pub(super) fn earliest_tick(&self) -> Option<usize> {
        self.snapshots.front().map(|snapshot| snapshot.tick)
    }

    /// The state the run was in before `tick`, flown again from the nearest
    /// snapshot.
    pub(super) fn state_before(&self, tick: usize) -> Option<State> {
        let snapshot = self.snapshots.iter().rev().find(|s| s.tick <= tick)?;
        let mut state = snapshot.state.clone();
        for byte in self.inputs.get(snapshot.tick..tick)? {
            step(&mut state, &Input::from_byte(*byte));
        }
        Some(state)
    }

    pub(super) fn input(&self, tick: usize) -> Option<Input> {
        self.inputs.get(tick).map(|byte| Input::from_byte(*byte))
    }

    pub(super) fn big_moments(&self) -> &[usize] {
        &self.big_moments
    }

    /// Winds the record back to `tick`, where the run was in `state`, for a
    /// player who takes over a replay there: `tick` is the next one to be
    /// flown. What they fly from here is practice.
    pub(super) fn wind_back(&mut self, tick: usize, state: &State) {
        self.inputs.truncate(tick);
        self.snapshots.retain(|snapshot| snapshot.tick < tick);
        self.big_moments.retain(|moment| *moment < tick);
        self.summary = Summary::of(state, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::tests::wander;

    #[test]
    fn a_new_recorder_has_nothing_on_record_and_is_ranked() {
        let recorder = Recorder::new(3);
        assert_eq!(recorder.ticks(), 0);
        assert!(recorder.ranked());
        let flight =
            recorder.flight().expect("a run of no ticks is still a flight");
        assert_eq!(
            (flight.seed(), flight.inputs().len(), flight.summary().round),
            (3, 0, 1)
        );
    }

    #[test]
    fn stepping_through_the_recorder_flies_the_same_run_as_the_rules_alone() {
        let (mut recorded, mut plain) = (State::new(21), State::new(21));
        let mut recorder = Recorder::new(21);
        for input in wander(21).take(3000) {
            assert_eq!(
                recorder.step(&mut recorded, &input),
                step(&mut plain, &input)
            );
        }
        assert_eq!(recorded, plain);
    }

    #[test]
    fn a_flight_holds_the_seed_every_input_and_where_the_run_got_to() {
        let mut state = State::new(21);
        let mut recorder = Recorder::new(21);
        let inputs: Vec<Input> = wander(21).take(4000).collect();
        for input in &inputs {
            recorder.step(&mut state, input);
        }
        let flight = recorder.flight().expect("recorded from its first tick");
        assert_eq!(flight.seed(), 21);
        assert!(flight.inputs().eq(inputs.iter().copied()));
        let summary = flight.summary();
        assert_eq!(
            (summary.score, summary.round, summary.ranked),
            (state.score, state.climb.round, true)
        );
    }

    #[test]
    fn any_recent_moment_is_reached_from_a_snapshot() {
        let mut state = State::new(8);
        let mut recorder = Recorder::new(8);
        let mut passed = Vec::new();
        for input in wander(8).take(5 * SNAPSHOT_TICKS + 137) {
            passed.push(state.clone());
            recorder.step(&mut state, &input);
        }
        let earliest = recorder.earliest_tick().expect("ticks are on record");
        assert!(recorder.ticks() - earliest >= LONGEST_REPLAY_TICKS);
        for tick in (earliest..recorder.ticks()).step_by(97) {
            assert_eq!(
                recorder.state_before(tick).as_ref(),
                Some(&passed[tick])
            );
        }
        assert_eq!(recorder.state_before(recorder.ticks()), Some(state));
        assert_eq!(
            recorder.state_before(earliest - 1),
            None,
            "older moments are let go"
        );
    }

    #[test]
    fn a_record_wound_back_and_flown_again_is_the_record_it_was() {
        let (mut state, mut recorder) = (State::new(8), Recorder::new(8));
        let inputs: Vec<Input> =
            wander(8).take(4 * SNAPSHOT_TICKS + 1).collect();
        for input in &inputs {
            recorder.step(&mut state, input);
        }
        let held = |recorder: &Recorder| {
            let snapshots = recorder.snapshots.iter().map(|s| s.tick);
            (snapshots.collect::<Vec<_>>(), recorder.big_moments.clone())
        };
        let (snapshots, big_moments) = held(&recorder);
        // To the very tick of each snapshot, and of each big moment.
        for tick in snapshots.iter().chain(&big_moments).copied() {
            let mut state = recorder.state_before(tick).expect("in reach");
            let mut again = recorder.clone();
            again.wind_back(tick, &state);
            for input in &inputs[tick..] {
                again.step(&mut state, input);
            }
            assert_eq!(held(&again), held(&recorder), "wound back to {tick}");
        }
    }

    #[test]
    fn a_run_joined_in_the_middle_is_no_flight() {
        let mut state = State::new(8);
        for input in wander(8).take(500) {
            step(&mut state, &input);
        }
        let mut recorder = Recorder::joining();
        for input in wander(9).take(700) {
            recorder.step(&mut state, &input);
        }
        assert_eq!(recorder.flight(), None);
        assert_eq!(recorder.state_before(700), Some(state));
    }
}
