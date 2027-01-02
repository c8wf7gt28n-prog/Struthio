//! The gait: which pose each rider shows at each moment.
//!
//! The rules know where a bird is and how fast it moves, not what it looks
//! like doing it. The gait watches each rider from one picture to the next
//! and remembers the little it needs (when it left the ground, when its wings
//! last beat, how far it has run) to tell a leap from a fall and a landing
//! from a stroll.
//!
//! It keeps no time of its own: what it shows depends only on the states it
//! was shown and the ticks they carry, so a replay moves exactly as the
//! flight did. A rider that is out of sight is forgotten at once.
use super::glimpse::{Glimpse, LANDING_REACH, glimpses};
use super::pose::{Action, Pose, RUN_PIXELS, UPRIGHT};
use crate::sim::State;
use crate::sim::physics::short_way;
use crate::sim::rules::PIXEL;
use crate::sim::state::Body;
use std::collections::BTreeMap;

/// The poses of every rider in sight, from one picture to the next.
///
/// ```
/// use struthio::art::riders::{Action, Gait};
/// use struthio::sim::state::PLAYER;
/// use struthio::sim::{Input, State, step};
///
/// let mut state = State::new(7);
/// let mut gait = Gait::default();
/// step(&mut state, &Input::default());
/// gait.watch(&state, false);
/// let action = |id| gait.pose(id).map(|pose| pose.action);
/// assert_eq!(action(PLAYER), Some(Action::Land), "a run begins by touching down");
/// assert_eq!(action(1), None, "no rival has arrived yet");
/// ```
#[derive(Default)]
pub struct Gait {
    /// By their number among the riders.
    riders: BTreeMap<i64, Watched>,
}

impl Gait {
    /// Looks at the game as it is now. Call it once for each picture drawn,
    /// however many ticks went by since the last, then ask for the poses.
    ///
    /// `hurt` is the one thing the state does not say: the player's lance has
    /// just clashed with a rival's. The player reels from the moment it turns
    /// true, so it must turn false between two clashes for the second to show.
    pub fn watch(&mut self, state: &State, hurt: bool) {
        let seen = glimpses(state, hurt).map(|now| {
            let known = self.riders.get(&now.id).copied();
            let mut rider = known.unwrap_or_else(|| Watched::starting(now));
            rider.see(now);
            (now.id, rider)
        });
        self.riders = seen.collect();
    }

    /// The pose of the rider with this number, if it is in sight.
    pub fn pose(&self, id: i64) -> Option<Pose> {
        self.riders.get(&id).map(Watched::pose)
    }
}

/// What the gait remembers of one rider: how it was when last seen, and the
/// tick of each thing that may still show in how it holds itself.
#[derive(Clone, Copy)]
struct Watched {
    last: Glimpse,
    /// The ground it has covered on foot, in subpixels.
    run: i64,
    /// How many steps it has reared out of level flight, of `UPRIGHT`.
    reared: i64,
    /// When its wings last began to beat.
    beat: Option<i64>,
    /// When it left the ground by its own power, and when over an edge.
    launched: Option<i64>,
    dropped: Option<i64>,
    landed: Option<i64>,
    turned: Option<i64>,
    banked: Option<i64>,
    struck: Option<i64>,
}

/// A rider not seen for longer than this starts again from rest: a ghost, say,
/// that was switched off for a while.
const LONGEST_ABSENCE_TICKS: i64 = 120;
/// A change of speed this sharp in a tick, with no wing beat behind it, is a
/// bank.
const BANK_JOLT: i64 = 10;
/// Falling this fast is a dive.
const DIVE_FROM: i64 = 650;
/// To rise straight up a bird rears by so many steps a tick, of `UPRIGHT`,
/// and sinks back by so many when that is over: by more if it is torn out of
/// it by a beat to one side, for as long as that beat drives down.
const REARING_STEPS: i64 = 3;
const LEVELLING_STEPS: i64 = 1;
const TORN_OUT_STEPS: i64 = 2;

impl Watched {
    /// A rider seen for the first time, or again after a long while.
    fn starting(now: Glimpse) -> Watched {
        Watched {
            last: now,
            run: 0,
            reared: if now.body.rises_straight_up() { UPRIGHT } else { 0 },
            beat: now.beat,
            launched: None,
            dropped: None,
            landed: now.landed,
            turned: None,
            banked: None,
            struck: now.hurt.then_some(now.tick),
        }
    }

    /// Looks at it again.
    fn see(&mut self, now: Glimpse) {
        match now.tick - self.last.tick {
            // The same moment, drawn again: a paused game must not move a
            // feather.
            0 => {}
            elapsed @ 1..=LONGEST_ABSENCE_TICKS => self.notice(now, elapsed),
            _ => *self = Watched::starting(now),
        }
    }

    /// Takes note of what changed in the ticks since it was last seen.
    fn notice(&mut self, now: Glimpse, elapsed: i64) {
        let (before, tick) = (self.last, now.tick);
        self.last = now;
        // No beat at all is less than any.
        let new_beat = now.beat > self.beat;
        if new_beat {
            self.beat = now.beat;
        }
        match (before.grounded, now.grounded) {
            (true, true) => {
                self.run += short_way(before.body.x, now.body.x).abs();
            }
            (true, false) if now.body.vy < 0 || new_beat => {
                self.launched = Some(tick);
            }
            (true, false) => self.dropped = Some(tick),
            (false, true) => self.landed = Some(tick),
            (false, false) => {}
        }
        let turned = now.facing != before.facing;
        if turned {
            self.turned = Some(tick);
        }
        let change = (now.body.vx - before.body.vx).abs();
        let jolted = change >= BANK_JOLT * elapsed;
        if !now.grounded && !new_beat && (jolted || turned) {
            self.banked = Some(tick);
        }
        if now.hurt && !before.hurt {
            self.struck = Some(tick);
        }
        self.reared =
            (self.reared + self.rearing() * elapsed).clamp(0, UPRIGHT);
    }

    /// The steps it rears by in a tick, or sinks back by. It begins to rear
    /// when it rises with no drift at all, so that a bird that only turns round
    /// in the air does not, and it stays up for as long as the rules call that
    /// straight up.
    fn rearing(&self) -> i64 {
        let Glimpse { body, grounded, .. } = self.last;
        let stage = Pose::beating(self.age(self.beat)).map(|pose| pose.action);
        if grounded || body.vy >= DIVE_FROM {
            -UPRIGHT
        } else if body.rises_straight_up() && (self.reared > 0 || body.vx == 0)
        {
            REARING_STEPS
        } else if stage == Some(Action::Downstroke) {
            -TORN_OUT_STEPS
        } else {
            -LEVELLING_STEPS
        }
    }

    /// The ticks since something happened: more than any number if it never
    /// did.
    fn age(&self, since: Option<i64>) -> i64 {
        since.map_or(i64::MAX, |tick| self.last.tick - tick)
    }
}

/// A clash of lances, a landing, a turn on the ground, a leap, a step over an
/// edge and a bank in the air each show for so many ticks.
const REELING_TICKS: i64 = 12;
const LANDING_TICKS: i64 = 10;
const TURNING_TICKS: i64 = 6;
const LEAPING_TICKS: i64 = 10;
const STEPPING_TICKS: i64 = 8;
const BANKING_TICKS: i64 = 10;
/// And these come round to their beginning in so many: standing, gliding,
/// diving, and tumbling in the lava.
const RESTING_TICKS: i64 = 96;
const GLIDING_TICKS: i64 = 40;
const DIVING_TICKS: i64 = 10;
const SINKING_TICKS: i64 = 24;
/// Rivals standing about do not shift their weight in step: each is this many
/// ticks further on than the one before it.
const STAGGER_TICKS: i64 = 17;

/// Faster than this on the ground, in subpixels a tick, is running.
const RUN_SPEED: i64 = 20;
/// Slower than this in the air there is nothing to lean into.
const BANK_SPEED: i64 = 60;
/// A charge faster than this has its cape and its ribbons caught at another
/// moment of their swing.
const CHARGE_SPEED: i64 = 180;
/// Rising faster than this is a climb, steepest at so much more.
const CLIMB_FROM: i64 = 90;
const CLIMB_RANGE: i64 = 600;
/// Falling faster than this is a fall, steepest at so much more.
const FALL_FROM: i64 = 150;
const FALL_RANGE: i64 = 550;

impl Watched {
    /// The pose it shows.
    fn pose(&self) -> Pose {
        let now = &self.last;
        if now.sinking {
            Action::Sink.at(cycle(now.tick, SINKING_TICKS))
        } else if let Some(share) = self.under_way(self.struck, REELING_TICKS) {
            Action::Reel.at(share)
        } else if now.grounded {
            self.on_the_ground()
        } else if self.reared > 0 {
            Pose::rising(self.reared, self.age(self.beat))
        } else {
            self.in_level_flight()
        }
    }

    fn on_the_ground(&self) -> Pose {
        let now = &self.last;
        if let Some(share) = self.under_way(self.landed, LANDING_TICKS) {
            Action::Land.at(share)
        } else if let Some(share) = self.under_way(self.turned, TURNING_TICKS) {
            Action::Turn.at(share)
        } else if now.body.vx.abs() > RUN_SPEED {
            Action::Run.at(share(self.run, RUN_PIXELS * PIXEL) % 1.0)
        } else {
            let tick = now.tick + now.id * STAGGER_TICKS;
            Action::Rest.at(cycle(tick, RESTING_TICKS))
        }
    }

    fn in_level_flight(&self) -> Pose {
        let now = &self.last;
        let Body { vx, vy, .. } = now.body;
        // A wing beat puts an end to a leap and to a step over an edge.
        if let Some(share) = self.under_way(self.launched, LEAPING_TICKS)
            && self.beat <= self.launched
        {
            Action::Leap.at(share)
        } else if let Some(share) = self.under_way(self.dropped, STEPPING_TICKS)
            && self.beat <= self.dropped
        {
            Action::StepOff.at(share)
        } else if let Some(pose) = Pose::beating(self.age(self.beat)) {
            pose
        } else if let Some(gap) = now.landing_gap {
            Action::Flare.at(1.0 - share(gap, LANDING_REACH))
        } else if vy >= DIVE_FROM {
            let since = self.beat.unwrap_or(0);
            Action::Dive.at(cycle(now.tick - since, DIVING_TICKS))
        } else if now.jousting {
            Action::Charge.at(if vx.abs() > CHARGE_SPEED { 0.8 } else { 0.25 })
        } else if let Some(share) = self.under_way(self.banked, BANKING_TICKS)
            && vx.abs() > BANK_SPEED
        {
            let side =
                if vx < 0 { Action::BankLeft } else { Action::BankRight };
            side.at(share)
        } else if vy < -CLIMB_FROM {
            Action::Climb.at(share(-vy - CLIMB_FROM, CLIMB_RANGE))
        } else if vy > FALL_FROM {
            Action::Fall.at(share(vy - FALL_FROM, FALL_RANGE))
        } else {
            Action::Glide.at(cycle(now.tick, GLIDING_TICKS))
        }
    }

    /// How far through it is what began in some tick and shows for so many, if
    /// it is not over.
    fn under_way(&self, since: Option<i64>, ticks: i64) -> Option<f64> {
        let age = self.age(since);
        (age < ticks).then(|| share(age, ticks))
    }
}

fn share(part: i64, whole: i64) -> f64 {
    part as f64 / whole as f64
}

/// How far through a round of so many ticks a tick is.
fn cycle(tick: i64, period: i64) -> f64 {
    share(tick.rem_euclid(period), period)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::rules::{RESPAWN_HIDDEN, SHIMMER, VERTICAL_VX};
    use crate::sim::state::{Actor, Class, Flap, Life, PLAYER};
    use crate::sim::{Input, fly_player, step};

    /// A run a few ticks old, the player standing on the grid floor.
    fn standing_start() -> State {
        let mut state = State::new(3);
        for _ in 0..40 {
            step(&mut state, &Input::default());
        }
        assert!(state.player.grounded.is_some());
        state
    }

    /// The player's bird alone, beating its wings at these ticks, as it is
    /// shown for so many ticks: its pose, and how it moved.
    fn flown(
        state: &mut State,
        beats: &[(i64, Flap)],
        ticks: i64,
    ) -> Vec<(Pose, Body)> {
        let mut gait = Gait::default();
        gait.watch(state, false);
        let mut fly = |tick: i64| {
            let flap =
                beats.iter().find(|(at, _)| *at == tick).map(|(_, flap)| *flap);
            // Only the player flies, so that no rival comes to spoil the
            // flight.
            fly_player(state, &Input { flap, ..Input::default() });
            state.tick += 1;
            gait.watch(state, false);
            (
                gait.pose(PLAYER).expect("the player is in sight"),
                state.player.body,
            )
        };
        (0..ticks).map(&mut fly).collect()
    }

    /// How many steps the bird has reared in each of the poses.
    fn reared(flight: &[(Pose, Body)]) -> Vec<i64> {
        flight.iter().map(|(pose, _)| pose.risen().0).collect()
    }

    /// A mounted rival placed in the open air beside the player.
    fn with_a_rival(state: &mut State, id: i64) {
        let mut rival = Actor {
            id,
            kind: crate::sim::state::Kind::Rival,
            class: Class::Hunter,
            manner: crate::sim::state::Manner::Chaser,
            tier: 0,
            life: Life::Mounted,
            body: state.player.body,
            facing: 1,
            plan: crate::sim::rivals::Plan::default(),
            timer: 0,
            rng_draws: 0,
            awarded: None,
        };
        rival.body.y -= 60 * 256;
        state.actors.push(rival);
    }

    #[test]
    fn a_bird_at_rest_shifts_its_weight_through_the_neutral_poses() {
        let mut state = standing_start();
        let mut gait = Gait::default();
        let mut seen = Vec::new();
        for _ in 0..RESTING_TICKS {
            state.tick += 1;
            gait.watch(&state, false);
            seen.push(gait.pose(PLAYER).expect("the player is in sight"));
        }
        assert!(seen.iter().all(|&pose| pose.action == Action::Rest));
        seen.sort_by_key(|pose| pose.step);
        seen.dedup();
        assert_eq!(seen.len(), 8, "all eight neutral poses, once round");
    }

    #[test]
    fn a_wing_beat_from_the_ground_is_a_takeoff_and_touching_down_a_landing() {
        for (flap, off_the_ground) in
            [(Flap::Right, Action::Leap), (Flap::Straight, Action::Rise)]
        {
            let flight = flown(&mut standing_start(), &[(0, flap)], 200);
            let mut actions: Vec<Action> =
                flight.iter().map(|(pose, _)| pose.action).collect();
            actions.dedup();
            assert_eq!(actions.first(), Some(&off_the_ground));
            assert!(
                actions.contains(&Action::Flare),
                "it came down again: {actions:?}"
            );
            assert_eq!(actions.last(), Some(&Action::Rest));
        }
    }

    #[test]
    fn both_wings_lift_a_bird_upright_until_it_rises_no_more() {
        let flight = flown(
            &mut standing_start(),
            &[(0, Flap::Straight), (9, Flap::Straight)],
            60,
        );
        let risen = flight
            .iter()
            .take_while(|(_, body)| body.rises_straight_up())
            .count();
        assert!(risen > 20, "it rises for {risen} ticks");
        let reared = reared(&flight);
        assert_eq!(reared[..3], [3, 6, UPRIGHT], "it is up in three ticks");
        assert!(
            reared[3..risen].iter().all(|steps| *steps == UPRIGHT),
            "and stays up while it rises"
        );
        assert_eq!(
            reared[risen..risen + 8],
            [7, 6, 5, 4, 3, 2, 1, 0],
            "then it sinks back"
        );
        assert!(reared[risen + 8..].iter().all(|steps| *steps == 0));
        assert_eq!(
            flight[9].0,
            Pose::rising(UPRIGHT, 0),
            "its wings beat again without its leaving the pose"
        );
    }

    #[test]
    fn a_beat_to_one_side_tears_a_bird_out_of_its_rise() {
        let flight = flown(
            &mut standing_start(),
            &[(0, Flap::Straight), (8, Flap::Left)],
            20,
        );
        assert_eq!(reared(&flight)[7..13], [UPRIGHT, 6, 4, 2, 0, 0]);
        assert_eq!(
            flight[12].0.action,
            Action::Upstroke,
            "and the beat goes on in level flight"
        );
    }

    #[test]
    fn a_bird_that_only_turns_round_in_the_air_does_not_rear() {
        let mut state = standing_start();
        // It climbs to the right, and is steered to the left.
        let Body { x, y, .. } = state.player.body;
        state.player.body = Body { x, y, vx: 200, vy: -500 };
        state.player.grounded = None;
        let mut gait = Gait::default();
        gait.watch(&state, false);
        let turning = (0..60).map(|_| {
            fly_player(&mut state, &Input { left: true, ..Input::default() });
            state.tick += 1;
            gait.watch(&state, false);
            (
                gait.pose(PLAYER).expect("the player is in sight"),
                state.player.body,
            )
        });
        let turning: Vec<_> = turning.collect();
        assert!(
            turning.iter().any(|(_, body)| body.rises_straight_up()),
            "for a moment it has no speed to either side"
        );
        assert_eq!(reared(&turning), [0; 60]);
    }

    #[test]
    fn a_bird_upright_wins_whomever_it_meets() {
        let mut state = State::new(77);
        let mut gait = Gait::default();
        let mut upright = 0;
        for byte in include_bytes!("../../../tests/golden/wild_mortal.frames") {
            step(&mut state, &Input::from_byte(*byte));
            gait.watch(&state, false);
            if gait.pose(PLAYER).is_some_and(|pose| pose.risen().0 == UPRIGHT) {
                let Body { vx, vy, .. } = state.player.body;
                assert!(
                    vy < 0 && vx.abs() <= VERTICAL_VX,
                    "tick {}: {vx} across and {vy} down",
                    state.tick
                );
                upright += 1;
            }
        }
        assert!(upright > 100, "it stood upright for {upright} ticks");
    }

    #[test]
    fn whoever_is_first_seen_in_the_middle_of_a_rise_is_upright() {
        let mut state = standing_start();
        flown(&mut state, &[(0, Flap::Straight)], 4);
        let mut gait = Gait::default();
        gait.watch(&state, false);
        assert_eq!(gait.pose(PLAYER).map(|pose| pose.risen().0), Some(UPRIGHT));
    }

    #[test]
    fn the_same_moment_drawn_twice_is_the_same_pose() {
        let mut state = standing_start();
        let mut gait = Gait::default();
        gait.watch(&state, false);
        let first = gait.pose(PLAYER);
        state.player.body.vx = 300;
        gait.watch(&state, true);
        assert_eq!(
            gait.pose(PLAYER),
            first,
            "the tick has not moved, so neither has the bird"
        );
    }

    #[test]
    fn a_clash_knocks_the_player_back_for_a_moment() {
        let mut state = standing_start();
        let mut gait = Gait::default();
        gait.watch(&state, false);
        for age in 0..REELING_TICKS {
            state.tick += 1;
            gait.watch(&state, age < 3);
            assert_eq!(
                gait.pose(PLAYER).map(|pose| pose.action),
                Some(Action::Reel),
                "{age} ticks after the clash"
            );
        }
        state.tick += 1;
        gait.watch(&state, false);
        assert_eq!(
            gait.pose(PLAYER).map(|pose| pose.action),
            Some(Action::Rest)
        );
    }

    #[test]
    fn the_player_out_of_sight_between_lives_is_forgotten() {
        let mut state = standing_start();
        let mut gait = Gait::default();
        gait.watch(&state, false);
        state.tick += 1;
        state.player.invulnerable = SHIMMER + RESPAWN_HIDDEN;
        gait.watch(&state, false);
        assert_eq!(gait.pose(PLAYER), None);
        assert!(
            !gait.riders.contains_key(&PLAYER),
            "nothing of the last life is kept for the next"
        );
    }

    #[test]
    fn a_rival_that_is_gone_is_forgotten() {
        let mut state = standing_start();
        with_a_rival(&mut state, 5);
        with_a_rival(&mut state, 6);
        let mut gait = Gait::default();
        gait.watch(&state, false);
        assert!(gait.pose(5).is_some() && gait.pose(6).is_some());

        state.tick += 1;
        state.actors[0].life = Life::Dismounted;
        gait.watch(&state, false);
        assert_eq!(
            gait.pose(5),
            None,
            "an unseated rider is on foot: it has no pose"
        );
        assert!(gait.pose(6).is_some());

        state.tick += 1;
        state.actors.clear();
        gait.watch(&state, false);
        assert_eq!(gait.pose(6), None);
        assert!(
            gait.riders.keys().eq([&PLAYER]),
            "nothing is kept of riders that are gone"
        );
    }

    #[test]
    fn two_gaits_shown_the_same_flight_show_the_same_poses() {
        let frames = include_bytes!("../../../tests/golden/mortal.frames");
        let (mut state, mut one, mut other) =
            (State::new(77), Gait::default(), Gait::default());
        for byte in &frames[..3000] {
            step(&mut state, &Input::from_byte(*byte));
            one.watch(&state, false);
            other.watch(&state, false);
            assert_eq!(one.pose(PLAYER), other.pose(PLAYER));
            for rival in &state.actors {
                assert_eq!(one.pose(rival.id), other.pose(rival.id));
            }
        }
    }
}
