//! LAST FLIGHT: the last seconds of a run flown again, slowing into its big
//! moments. It is the real game stepping, not a film of it, so the player can
//! take the wings at any tick and fly on from there.
use super::{LONGEST_REPLAY_TICKS, Recorder};
use crate::sim::{Event, State, step};

/// The last seconds of a recorded run, flying again.
///
/// Call `step` once for each tick of the clock (wherever the session would
/// have flown a tick of the live run), then draw `state`: or, for motion that
/// stays smooth as it slows, the moment `share` of the way to it.
#[derive(Clone, Debug)]
pub struct Replay {
    /// The run's own record: taking over winds it back to the tick shown.
    recorder: Recorder,
    state: State,
    /// The first tick replayed, and the next one to fly.
    first: usize,
    next: usize,
    /// Where the picture is between the last two states: 0 is the one before,
    /// and 1 is `state`, where it begins.
    share: f64,
    /// Ticks of the clock since it began, whether one was flown in them or not.
    steps: usize,
}

impl Replay {
    /// The replay of the last `ticks` ticks on record: no more than
    /// `LONGEST_REPLAY_TICKS`, and no further back than the recorder reaches.
    /// `None`: nothing is on record.
    pub fn last(recorder: &Recorder, ticks: usize) -> Option<Replay> {
        let span = ticks.min(LONGEST_REPLAY_TICKS);
        let earliest = recorder.earliest_tick()?;
        let first = recorder.ticks().saturating_sub(span).max(earliest);
        let state = recorder.state_before(first)?;
        Some(Replay {
            recorder: recorder.clone(),
            state,
            first,
            next: first,
            share: 1.0,
            steps: 0,
        })
    }

    /// Lets one tick of the clock pass. At full speed that flies one tick of
    /// the run, and what happened in it is returned, for sounds and effects;
    /// in slow motion most steps fly none.
    pub fn step(&mut self) -> Option<Vec<Event>> {
        let input = self.recorder.input(self.next)?;
        self.steps += 1;
        self.share += self.speed();
        // Until the picture has passed `state` there is no need of another.
        if self.share <= 1.0 {
            return None;
        }
        self.share -= 1.0;
        self.next += 1;
        Some(step(&mut self.state, &input))
    }

    /// The run as it was at the tick the replay has reached: draw this.
    pub fn state(&self) -> &State {
        &self.state
    }

    /// Where the picture is between the last two states: 0 is the one before,
    /// and 1 is `state`.
    pub fn share(&self) -> f64 {
        self.share
    }

    /// How far along the replay is, from 0 to 1.
    pub fn progress(&self) -> f32 {
        let ticks = self.recorder.ticks() - self.first;
        (self.next - self.first) as f32 / ticks as f32
    }

    /// The replay has shown the run's last tick.
    pub fn finished(&self) -> bool {
        self.next == self.recorder.ticks()
    }

    /// How fast the replay is flying now: 1 is full speed, and near a big
    /// moment it eases down to about a third. Effects and sounds can keep time
    /// with it.
    pub fn speed(&self) -> f64 {
        speed_near(self.recorder.big_moments(), self.next)
    }
}

/// The replay starts to slow this many ticks before a big moment...
const TICKS_BEFORE: f64 = 20.0;
/// ...and is back to full speed this many ticks after it.
const TICKS_AFTER: f64 = 16.0;
/// The slowest a replay flies: about a third of full speed.
const SLOWEST: f64 = 0.34;
/// How sharply it slows: the slowest speed is held for the middle of the slow
/// stretch.
const EASE_STEEPNESS: f64 = 2.2;

/// The replay's speed at `tick`: it eases down to `SLOWEST` as a big moment
/// comes, and back up after it. With several near, the slowest speed counts.
fn speed_near(big_moments: &[usize], tick: usize) -> f64 {
    let speed_near_one = |moment: &usize| {
        let until = *moment as f64 - tick as f64;
        let stretch = if until > 0.0 { TICKS_BEFORE } else { TICKS_AFTER };
        // 1 at the moment itself, and 0 where the slow stretch begins or ends.
        let nearness = (1.0 - until.abs() / stretch).max(0.0);
        1.0 - (1.0 - SLOWEST) * (nearness * EASE_STEEPNESS).min(1.0)
    };
    big_moments.iter().map(speed_near_one).fold(1.0, f64::min)
}

/// What a player gets who takes over a replay: the run as it was at that
/// tick, and its record wound back to there. What they fly from here is
/// practice (`Recorder::ranked` is false): it is never the best flight, and so
/// never a ghost.
#[derive(Clone, Debug)]
pub struct SecondChance {
    pub state: State,
    pub recorder: Recorder,
}

/// For this many steps (half a second) the wings should not take a replay
/// over: they may still be held from choosing it.
const TAKE_OVER_GUARD_STEPS: usize = 30;

impl Replay {
    /// Whether a wing beat should take the replay over now: not in its first
    /// half second, and not once it has finished.
    pub fn open_to_take_over(&self) -> bool {
        self.steps >= TAKE_OVER_GUARD_STEPS && !self.finished()
    }

    /// The player takes the wings: the run continues from the tick shown.
    pub fn take_over(self) -> SecondChance {
        let Replay { mut recorder, state, next, .. } = self;
        recorder.wind_back(next, &state);
        SecondChance { state, recorder }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::recorder::SNAPSHOT_TICKS;
    use crate::flight::tests::{flown, wander};
    use crate::sim::state::Shell;

    /// A careless run to its game over: every state it passed through (the
    /// one before tick `n` at `n`), and its recorder.
    fn a_whole_run(seed: u32) -> (Vec<State>, Recorder) {
        let (mut state, mut recorder) = (State::new(seed), Recorder::new(seed));
        let mut passed = vec![state.clone()];
        for input in wander(seed) {
            recorder.step(&mut state, &input);
            passed.push(state.clone());
            if state.shell == Shell::GameOver {
                return (passed, recorder);
            }
        }
        unreachable!("the flier never stops")
    }

    #[test]
    fn the_speed_curve_is_the_old_game_s() {
        let old_game: [(&[usize], usize, f64); 22] = [
            (&[100], 50, 1.0),
            (&[100], 79, 1.0),
            (&[100], 80, 1.0),
            (&[100], 85, 0.637),
            (&[100], 90, 0.3400000000000001),
            (&[100], 95, 0.3400000000000001),
            (&[100], 99, 0.3400000000000001),
            (&[100], 100, 0.3400000000000001),
            (&[100], 101, 0.3400000000000001),
            (&[100], 105, 0.3400000000000001),
            (&[100], 110, 0.4555),
            (&[100], 116, 1.0),
            (&[100], 117, 1.0),
            (&[100], 130, 1.0),
            (&[90, 100, 110], 69, 1.0),
            (&[90, 100, 110], 75, 0.637),
            (&[90, 100, 110], 88, 0.3400000000000001),
            (&[90, 100, 110], 95, 0.3400000000000001),
            (&[90, 100, 110], 104, 0.3400000000000001),
            (&[90, 100, 110], 111, 0.3400000000000001),
            (&[90, 100, 110], 125, 0.90925),
            (&[90, 100, 110], 127, 1.0),
        ];
        for (big_moments, tick, speed) in old_game {
            assert_eq!(
                speed_near(big_moments, tick),
                speed,
                "{big_moments:?} at {tick}"
            );
        }
    }

    #[test]
    fn overlapping_moments_never_stop_the_replay() {
        let slowest = (0..300)
            .map(|tick| speed_near(&[90, 100, 110], tick))
            .fold(1.0, f64::min);
        assert!(slowest > 0.3);
    }

    #[test]
    fn a_replay_shows_exactly_the_states_the_run_passed_through() {
        for seed in [5, 77, 2024] {
            let (passed, recorder) = a_whole_run(seed);
            let mut replay = Replay::last(&recorder, LONGEST_REPLAY_TICKS)
                .expect("ticks are on record");
            let first = recorder.ticks().saturating_sub(LONGEST_REPLAY_TICKS);
            let mut tick = first;
            assert_eq!(replay.state(), &passed[tick]);
            while !replay.finished() {
                let before = replay.state().clone();
                let events = replay.step();
                assert_eq!(events.is_some(), replay.state() != &before);
                tick += usize::from(events.is_some());
                assert_eq!(
                    replay.state(),
                    &passed[tick],
                    "seed {seed}, tick {tick}"
                );
            }
            assert_eq!(tick, recorder.ticks());
            assert_eq!(replay.state().shell, Shell::GameOver);
            assert_eq!(replay.progress(), 1.0);
        }
    }

    #[test]
    fn a_replay_gives_the_events_of_the_ticks_it_flies() {
        let (mut state, mut recorder) = (State::new(5), Recorder::new(5));
        let mut happened = Vec::new();
        for input in wander(5).take(LONGEST_REPLAY_TICKS) {
            happened.extend(recorder.step(&mut state, &input));
        }
        let mut replay =
            Replay::last(&recorder, usize::MAX).expect("ticks are on record");
        let mut replayed = Vec::new();
        while !replay.finished() {
            replayed.extend(replay.step().into_iter().flatten());
        }
        assert!(!happened.is_empty());
        assert_eq!(replayed, happened);
    }

    #[test]
    fn a_replay_slows_into_the_fatal_moment_and_never_stalls() {
        let (_, recorder) = a_whole_run(77);
        let mut replay =
            Replay::last(&recorder, 600).expect("ticks are on record");
        let (mut steps, mut last_progress) = (0, 0.0);
        while !replay.finished() {
            replay.step();
            steps += 1;
            assert!(
                replay.progress() >= last_progress && steps < 3 * 600,
                "it always moves on"
            );
            last_progress = replay.progress();
            if !replay.finished() {
                assert!((0.3..=1.0).contains(&replay.speed()));
            }
        }
        assert!(
            steps > 600 + 30,
            "the last ticks, at a third of the speed, took {steps} steps for 600 ticks"
        );
    }

    #[test]
    fn a_short_run_is_replayed_from_its_first_tick() {
        let (state, recorder) = flown(3, 250);
        let mut replay = Replay::last(&recorder, LONGEST_REPLAY_TICKS)
            .expect("ticks are on record");
        assert_eq!(replay.state(), &State::new(3));
        assert_eq!(replay.progress(), 0.0);
        (0..2000).for_each(|_| drop(replay.step()));
        assert!(replay.finished());
        assert_eq!(replay.state(), &state);
    }

    #[test]
    fn no_replay_is_longer_than_the_longest() {
        let (_, recorder) = flown(3, 5 * SNAPSHOT_TICKS - 1);
        let replay =
            Replay::last(&recorder, usize::MAX).expect("ticks are on record");
        assert_eq!(
            replay.state().tick as usize,
            recorder.ticks() - LONGEST_REPLAY_TICKS
        );
    }

    #[test]
    fn nothing_on_record_is_nothing_to_replay() {
        assert!(Replay::last(&Recorder::new(3), 600).is_none());
    }

    #[test]
    fn a_replay_is_open_to_a_take_over_after_half_a_second_and_until_it_ends() {
        let (_, recorder) = flown(3, 250);
        let mut replay =
            Replay::last(&recorder, 100).expect("ticks are on record");
        for _ in 0..TAKE_OVER_GUARD_STEPS {
            assert!(!replay.open_to_take_over());
            replay.step();
        }
        assert!(replay.open_to_take_over());
        while !replay.finished() {
            replay.step();
        }
        assert!(!replay.open_to_take_over());
    }

    #[test]
    fn a_take_over_at_any_tick_hands_back_the_run_as_it_was_then() {
        let (passed, recorder) = a_whole_run(2024);
        let first = recorder.ticks().saturating_sub(LONGEST_REPLAY_TICKS);
        for tick in (first..=recorder.ticks()).step_by(41).chain([
            first + 1,
            recorder.ticks() - 1,
            recorder.ticks(),
        ]) {
            let mut replay = Replay::last(&recorder, LONGEST_REPLAY_TICKS)
                .expect("ticks are on record");
            while replay.state().tick < passed[tick].tick {
                replay.step();
            }
            let chance = replay.take_over();
            assert_eq!(chance.state, passed[tick], "taken over at {tick}");
            assert_eq!(chance.recorder.ticks(), tick);
            assert!(!chance.recorder.ranked());
        }
    }

    #[test]
    fn a_second_chance_flown_the_same_way_is_the_same_run_and_replays_again() {
        let (passed, recorder) = a_whole_run(77);
        let inputs: Vec<_> =
            recorder.flight().expect("whole").inputs().collect();
        let end = passed.last().expect("the run has states");
        let ticks = recorder.ticks();
        for back in
            [1, 31, SNAPSHOT_TICKS, SNAPSHOT_TICKS + 250, LONGEST_REPLAY_TICKS]
        {
            let taken_at = ticks.saturating_sub(back);
            let mut replay = Replay::last(&recorder, LONGEST_REPLAY_TICKS)
                .expect("ticks are on record");
            while replay.state().tick < passed[taken_at].tick {
                replay.step();
            }
            let SecondChance { mut state, mut recorder } = replay.take_over();
            for input in &inputs[taken_at..] {
                recorder.step(&mut state, input);
            }
            assert_eq!(&state, end, "taken over {back} ticks from the end");

            let practice =
                recorder.flight().expect("still recorded from the seed");
            assert!(!practice.summary().ranked);
            assert!(practice.inputs().eq(inputs.iter().copied()));

            let mut again = Replay::last(&recorder, LONGEST_REPLAY_TICKS)
                .expect("ticks are on record");
            while !again.finished() {
                again.step();
            }
            assert_eq!(again.state(), end);
        }
    }

    #[test]
    fn replaying_changes_nothing_in_the_recording() {
        let (_, recorder) = a_whole_run(5);
        let before = recorder.flight();
        let mut replay =
            Replay::last(&recorder, 900).expect("ticks are on record");
        (0..500).for_each(|_| drop(replay.step()));
        drop(replay.take_over());
        assert_eq!(recorder.flight(), before);
        assert!(recorder.ranked());
    }
}
