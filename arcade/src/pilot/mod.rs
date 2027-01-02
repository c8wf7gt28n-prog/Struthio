//! A bird that flies itself: the attract mode and the long test flights.
//!
//! Once a tick the pilot is shown the game, and answers with the stick and the
//! wings. It climbs for the rings, comes down on rivals below it (with a dart,
//! when they lie right for one), gives way to rivals above it (or, once it has
//! learned to, meets them rising straight up, which beats any one of them),
//! fetches eggs, and lands to get its breath back. It flies like a person: it
//! takes in the screen only every so often, its wing beats are a little late,
//! it misjudges heights, and now and then its mind wanders. How much of each
//! is its [`Skill`].
//!
//! Each time it looks, its mind (`mind.rs`) sets a course, and its hands
//! (`hands.rs`) keep to it every tick. What it sees of the tower is in
//! `sight.rs`, and how it meets a rival in `jousts.rs`.
//!
//! A pilot carries its own seeded chance, so the same pilot shown the same
//! states always flies the same flight:
//!
//! ```
//! use struthio::pilot::{Pilot, Skill};
//! use struthio::sim::{State, step};
//!
//! let mut state = State::new(7);
//! let mut pilot = Pilot::new(Skill::Keen, 7);
//! for _ in 0..600 {
//!     let input = pilot.fly(&state);
//!     step(&mut state, &input);
//! }
//! assert!(state.climb.go, "ten seconds in, it has long since taken off");
//! ```
mod hands;
mod jousts;
mod mind;
mod sight;
mod skill;

pub use skill::Skill;

use crate::sim::state::{Flap, Lava, Shell, Side};
use crate::sim::{Input, State, rng};
use sight::Spot;
use skill::Habits;

/// A bird that flies itself. Make one for a run, and ask it once a tick.
#[derive(Clone, Debug)]
pub struct Pilot {
    habits: Habits,
    /// Its own dice.
    chance: u32,
    /// Ticks until it looks at the screen again.
    looks_in: i64,
    course: Course,
    progress: Progress,
    /// It grew tired, and is not yet rested.
    resting: bool,
    detour: Option<Detour>,
    /// The side the stick is held to, and how many ticks it must stay there.
    stick: Option<Side>,
    grip: i64,
    /// Ticks until its wings are ready to beat again.
    beats_in: i64,
}

/// What it decided to do at its last look.
#[derive(Clone, Debug, Default)]
struct Course {
    purpose: Purpose,
    aim: Spot,
    /// The side to fly to first, with an island in the way.
    way: Option<Side>,
    /// Dart now, down that side.
    dart: Option<Side>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Purpose {
    /// To reach the aim: a ring, an egg, or a place above a rival.
    #[default]
    Reach,
    /// To get out from under a rival.
    GiveWay,
    /// To land, and stand until its wings are fresh.
    Rest,
    /// To rise straight up into a rival overhead.
    Uppercut,
}

/// How the flight for a ring is going. By default it is for no ring there is,
/// and the next look begins it.
#[derive(Clone, Debug, Default)]
struct Progress {
    ring: Spot,
    nearest_px: i64,
    /// Ticks since it last came any nearer.
    stalled_ticks: i64,
}

/// Holding the stick one way for a while, whatever the aim.
#[derive(Clone, Copy, Debug)]
struct Detour {
    side: Side,
    ticks: i64,
}

impl Pilot {
    /// A pilot of that skill. The seed is all its chance: its small delays and
    /// its mistakes.
    pub fn new(skill: Skill, seed: u32) -> Pilot {
        Pilot {
            habits: skill.habits(),
            chance: rng::seed(seed),
            looks_in: 0,
            course: Course::default(),
            progress: Progress::default(),
            resting: false,
            detour: None,
            stick: None,
            grip: 0,
            beats_in: 0,
        }
    }

    /// The pilot's input for the tick about to be played from `state`.
    pub fn fly(&mut self, state: &State) -> Input {
        let player = &state.player;
        let playing = state.shell == Shell::Play && state.climb.hold == 0;
        if !playing || !player.active() {
            return Input::default();
        }
        // Lava underfoot is felt, not thought about.
        if player.lava == Lava::Sink {
            return Input { flap: Some(Flap::Straight), ..Input::default() };
        }
        self.looks_in -= 1;
        self.progress.stalled_ticks += 1;
        if self.looks_in <= 0 {
            self.look(state);
        }
        self.keep_course(player)
    }

    /// A number from 0 up to (not including) `below`.
    fn draw(&mut self, below: i64) -> i64 {
        i64::from(rng::next(&mut self.chance)) % below
    }
}

impl Course {
    fn to(purpose: Purpose, aim: Spot) -> Course {
        Course { purpose, aim, ..Course::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::state::{Actor, Body, Class, Kind, Life, Manner};
    use crate::sim::step;

    /// Open sky in the void between the islands, in subpixels.
    const OPEN_SKY: [i64; 2] = [150 * 256, -700 * 256];

    /// The player in open sky with one rival that far to the right and below
    /// (pixels), moving that fast (subpixels a tick).
    fn facing_a_rival(offset: [i64; 2], speed: [i64; 2]) -> State {
        let mut state = State::new(5);
        state.climb.go = true;
        state.player.body =
            Body { x: OPEN_SKY[0], y: OPEN_SKY[1], vx: 0, vy: 0 };
        state.actors.push(Actor {
            id: 1,
            kind: Kind::Rival,
            class: Class::Hunter,
            manner: Manner::Chaser,
            tier: 1,
            life: Life::Mounted,
            body: Body {
                x: OPEN_SKY[0] + offset[0] * 256,
                y: OPEN_SKY[1] + offset[1] * 256,
                vx: speed[0],
                vy: speed[1],
            },
            facing: 1,
            plan: crate::sim::rivals::Plan::default(),
            timer: 0,
            rng_draws: 0,
            awarded: Some(false),
        });
        state
    }

    /// What the pilot does over the next second if the world stands still.
    fn watched(skill: Skill, seed: u32, state: &State) -> Vec<Input> {
        let mut pilot = Pilot::new(skill, seed);
        (0..60).map(|_| pilot.fly(state)).collect()
    }

    fn flown(skill: Skill, seed: u32, ticks: i64) -> (State, Vec<Input>) {
        let (mut state, mut pilot) =
            (State::new(seed), Pilot::new(skill, seed));
        let mut fly = || {
            let input = pilot.fly(&state);
            step(&mut state, &input);
            input
        };
        let inputs = (0..ticks).map(|_| fly()).collect();
        (state, inputs)
    }

    #[test]
    fn the_same_pilot_shown_the_same_states_flies_the_same_flight() {
        for skill in Skill::ALL {
            let (first, second) =
                (flown(skill, 9, 3000), flown(skill, 9, 3000));
            assert_eq!(first, second);
            assert_ne!(
                first.1,
                flown(skill, 10, 3000).1,
                "another seed is another flight"
            );
        }
    }

    #[test]
    fn it_keeps_still_while_there_is_nothing_to_fly() {
        let mut pilot = Pilot::new(Skill::Expert, 1);
        let mut state = State::new(1);
        state.player.invulnerable = 200;
        assert_eq!(
            pilot.fly(&state),
            Input::default(),
            "out of sight after a death"
        );
        state.player.invulnerable = 0;
        state.shell = Shell::GameOver;
        assert_eq!(pilot.fly(&state), Input::default(), "the game is over");
    }

    #[test]
    fn every_skill_has_a_ring_within_half_a_minute() {
        for skill in Skill::ALL {
            let (state, _) = flown(skill, 4, 1800);
            assert!(
                state.climb.ring_mask != 0 || state.climb.round > 1,
                "the {skill:?} pilot has no ring"
            );
        }
    }

    #[test]
    fn sinking_in_lava_it_beats_its_wings_at_once() {
        let mut state = State::new(1);
        state.player.lava = Lava::Sink;
        for skill in Skill::ALL {
            assert_eq!(
                Pilot::new(skill, 1).fly(&state).flap,
                Some(Flap::Straight)
            );
        }
    }

    #[test]
    fn a_clumsy_pilot_gives_way_to_a_rival_coming_down_on_it() {
        let state = facing_a_rival([10, -30], [0, 500]);
        for seed in 1..20 {
            let inputs = watched(Skill::Clumsy, seed, &state);
            assert!(
                inputs
                    .iter()
                    .any(|input| input.left && input.flap == Some(Flap::Left)),
                "seed {seed} stayed"
            );
            assert!(
                !inputs.iter().any(|input| input.right),
                "seed {seed} flew under the rival"
            );
        }
    }

    #[test]
    fn a_better_pilot_meets_it_by_rising_straight_up() {
        let mut state = facing_a_rival([10, -30], [0, 500]);
        state.player.body.vx = 300;
        for seed in 1..20 {
            let skill = Skill::ALL[1 + seed as usize % 3];
            let inputs = watched(skill, seed, &state);
            let first = inputs
                .iter()
                .find(|input| *input != &Input::default())
                .expect("it does something");
            assert_eq!(
                *first,
                Input { flap: Some(Flap::Straight), ..Input::default() },
                "seed {seed}"
            );
        }
    }

    #[test]
    fn with_height_in_hand_it_comes_across_at_a_rival() {
        let state = facing_a_rival([45, 18], [0, 0]);
        for skill in Skill::ALL {
            let inputs = watched(skill, 3, &state);
            assert!(
                inputs.iter().any(|input| input.right),
                "the {skill:?} pilot did not close in"
            );
            assert!(
                !inputs.iter().any(|input| input.left),
                "the {skill:?} pilot turned away"
            );
        }
    }

    #[test]
    fn without_it_the_pilot_rises_where_it_is_first() {
        let state = facing_a_rival([45, -2], [0, 0]);
        let inputs = watched(Skill::Expert, 3, &state);
        assert!(inputs.iter().any(|input| input.flap == Some(Flap::Straight)));
        assert!(!inputs.iter().any(|input| input.left || input.right));
    }

    #[test]
    fn a_rival_in_the_cone_below_gets_a_dart() {
        let state = facing_a_rival([20, 30], [0, 0]);
        let inputs = watched(Skill::Expert, 3, &state);
        assert_eq!(
            inputs.iter().find_map(|input| input.dart),
            Some(Side::Right)
        );
    }

    #[test]
    fn it_goes_for_an_egg_nearby() {
        let mut state = facing_a_rival([-40, 30], [0, 0]);
        (state.actors[0].kind, state.actors[0].life) = (Kind::Egg, Life::Egg);
        let inputs = watched(Skill::Keen, 3, &state);
        assert!(
            inputs.iter().any(|input| input.left)
                && !inputs.iter().any(|input| input.right)
        );
        assert!(
            inputs.iter().all(|input| input.flap.is_none()),
            "the egg is below: no climbing"
        );
    }

    #[test]
    fn more_skill_scores_more() {
        let total = |skill: Skill| -> i64 {
            let run = |seed: u32| {
                let (mut state, mut pilot) =
                    (State::new(seed), Pilot::new(skill, seed));
                while state.shell == Shell::Play && state.tick < 60_000 {
                    let input = pilot.fly(&state);
                    step(&mut state, &input);
                }
                state.score
            };
            [3, 11, 77, 202].into_iter().map(run).sum()
        };
        let scores = Skill::ALL.map(total);
        assert!(scores.is_sorted(), "from clumsy to expert: {scores:?}");
    }
}
