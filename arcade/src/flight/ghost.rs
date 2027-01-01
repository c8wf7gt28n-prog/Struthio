//! The ghost: the best flight on record, flown again beside the player. It
//! flies in a state of its own and never touches the live run: it is only a
//! picture of where the best run was at this tick.
use super::Flight;
use crate::sim::{Input, State, step};

/// A recorded flight flying again, one tick for each tick of the live run.
///
/// Step it wherever the live run is stepped, and not while that is paused.
/// When the recording ends the ghost is gone: it has nothing more to show,
/// however long the live run goes on.
#[derive(Clone, Debug)]
pub struct Ghost {
    state: State,
    /// One `Input::to_byte` for each tick of the flight.
    inputs: Vec<u8>,
    flown: usize,
}

impl Ghost {
    /// The ghost of `flight`, on the ground where every run begins.
    pub fn of(flight: &Flight) -> Ghost {
        Ghost {
            state: State::new(flight.seed),
            inputs: flight.inputs.clone(),
            flown: 0,
        }
    }

    /// Flies the ghost's next tick. Once the flight is over this does nothing.
    pub fn step(&mut self) {
        if let Some(byte) = self.inputs.get(self.flown) {
            step(&mut self.state, &Input::from_byte(*byte));
            self.flown += 1;
        }
    }

    /// The flight has been flown to its end.
    pub fn finished(&self) -> bool {
        self.flown == self.inputs.len()
    }

    /// The ghost's own world while it flies. `None` once the flight is over.
    pub fn state(&self) -> Option<&State> {
        (!self.finished()).then_some(&self.state)
    }

    /// Its world while its bird is there to be seen: not in the moment after
    /// one of its deaths, and not once the flight is over.
    pub fn in_sight(&self) -> Option<&State> {
        self.state().filter(|state| state.player.active())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::tests::{flown, wander};
    use crate::sim::state::Shell;

    /// A careless run flown until its game is over: every state it passed
    /// through (the one before tick `n` at `n`), and its flight.
    fn a_whole_run(seed: u32) -> (Vec<State>, Flight) {
        let mut state = State::new(seed);
        let mut passed = vec![state.clone()];
        let mut inputs = wander(seed);
        while state.shell != Shell::GameOver {
            step(&mut state, &inputs.next().expect("the flier never stops"));
            passed.push(state.clone());
        }
        let flight = flown(seed, passed.len() - 1)
            .1
            .flight()
            .expect("recorded from its first tick");
        (passed, flight)
    }

    #[test]
    fn the_ghost_is_where_the_recorded_run_was_at_every_tick() {
        let (passed, best) = a_whole_run(12);
        let mut ghost = Ghost::of(&best);
        for state in &passed[..passed.len() - 1] {
            assert_eq!(ghost.state(), Some(state));
            ghost.step();
        }
        assert!(ghost.finished());
    }

    #[test]
    fn the_ghost_ends_when_the_recording_does_and_stays_gone() {
        let (passed, best) = a_whole_run(5);
        let ticks = best.inputs().len();
        let mut ghost = Ghost::of(&best);
        (0..ticks - 1).for_each(|_| ghost.step());
        assert!(!ghost.finished() && ghost.state().is_some());
        // The live run outlives it by a long way.
        (0..5000).for_each(|_| ghost.step());
        assert!(ghost.finished());
        assert_eq!(
            (ghost.state(), ghost.in_sight(), ghost.flown),
            (None, None, ticks)
        );
        assert_eq!(
            Some(&ghost.state),
            passed.last(),
            "it stopped where the recorded run stopped"
        );
    }

    #[test]
    fn the_ghost_waits_while_the_live_run_is_paused() {
        let (passed, best) = a_whole_run(12);
        let mut ghost = Ghost::of(&best);
        for clock in 0..600 {
            // The live run is paused for a while: nothing is stepped.
            if !(200..350).contains(&clock) {
                ghost.step();
            }
        }
        assert_eq!(ghost.flown, 450);
        assert_eq!(ghost.state(), Some(&passed[450]));
    }

    #[test]
    fn the_ghost_and_the_live_run_never_touch() {
        let (passed, best) = a_whole_run(5);
        let (alone, _) = a_whole_run(77);
        let mut ghost = Ghost::of(&best);
        let mut live = State::new(77);
        // The live run dies its deaths and ends; the ghost flies on to its own
        // end.
        for (tick, input) in
            wander(77).take(passed.len().max(alone.len())).enumerate()
        {
            assert_eq!(ghost.state(), passed[..passed.len() - 1].get(tick));
            if live.shell != Shell::GameOver {
                assert_eq!(live, alone[tick]);
                step(&mut live, &input);
            }
            ghost.step();
        }
        assert!(ghost.finished() && live.shell == Shell::GameOver);
        assert!(live.deaths > 0);
    }

    #[test]
    fn the_ghost_has_no_bird_in_the_moment_after_a_death() {
        let (passed, best) = a_whole_run(5);
        let mut ghost = Ghost::of(&best);
        let mut seen = 0;
        for state in &passed[..passed.len() - 1] {
            assert_eq!(ghost.in_sight().is_some(), state.player.active());
            seen += usize::from(ghost.in_sight().is_some());
            ghost.step();
        }
        assert!(
            seen > 0 && seen < best.inputs().len(),
            "the run had deaths, and a bird between them"
        );
    }
}
