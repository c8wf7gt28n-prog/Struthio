//! The gait: which pose each rider shows at each moment.
//!
//! The rules know where a bird is and how fast it moves, not what it looks
//! like doing it. The gait watches each rider from one picture to the next
//! and remembers the little it needs (when it left the ground, when its wing
//! last beat, how far it has run) to tell a takeoff from a fall and a
//! landing from a stroll.
//!
//! It keeps no time of its own: what it shows depends only on the states it
//! was shown and the ticks they carry, so a replay moves exactly as the
//! flight did. A rider that is out of sight is forgotten at once.
use super::pose::{Move, Pose, UPRIGHT};
use crate::sim::State;
use crate::sim::physics::{self, WRAP, short_way};
use crate::sim::rivals::Plan;
use crate::sim::rules::{BIRD, FLAP_COOLDOWN};
use crate::sim::state::{Actor, Body, Lava, Life, Platform};
use crate::view::camera::ACROSS;
use std::collections::BTreeMap;

/// A rider not seen for longer than this starts again from rest.
const LONGEST_ABSENCE_TICKS: i64 = 120;

/// A clash of lances shows for this long.
const HIT_TICKS: i64 = 12;
/// Touching down shows for this long; a footing no older counts as a landing
/// when a rider is first seen.
const LANDING_TICKS: i64 = 10;
/// Turning round on the ground.
const TURN_TICKS: i64 = 6;
/// Leaving the ground under its own power.
const TAKEOFF_TICKS: i64 = 10;
/// Stepping off an edge.
const DROP_TICKS: i64 = 8;
/// Leaning into a turn in the air.
const BANK_TICKS: i64 = 10;

/// A wing beat, by its age in ticks: each move lasts until the age beside it.
const WING_BEAT: [(Move, i64); 3] =
    [(Move::Impulse, 4), (Move::Flap, 12), (Move::AirTransition, 18)];

/// Faster than this on the ground, in subpixels a tick, is running.
const RUN_SPEED: i64 = 20;
/// One round of the running poses covers this much ground, in subpixels, and in
/// pixels of the frame.
const RUN_CYCLE: f64 = 256.0 * 80.0;
pub(super) const RUN_GROUND: f32 = RUN_CYCLE as f32 / 256.0 * ACROSS as f32;
/// Standing still plays the neutral poses over this many ticks.
const IDLE_TICKS: i64 = 96;
/// Rivals standing about do not shuffle in step: each starts this many ticks
/// further in for every one of its id.
const IDLE_STAGGER_TICKS: i64 = 17;

/// To rise straight up a bird rears by so many steps a tick, of `UPRIGHT`,
/// and sinks back by so many when that is over: by more if it is torn out of
/// it by a beat to one side, for as long as that beat drives down.
const REARING_STEPS: i64 = 3;
const LEVELLING_STEPS: i64 = 1;
const TORN_OUT_STEPS: i64 = 2;

/// The feet reach for an island this many pixels before they touch it.
const LANDING_REACH_PX: i64 = 30;
/// The landing is judged where the bird will be this many ticks on, at most.
const LANDING_LEAD_TICKS: f64 = 12.0;
/// The slowest fall, in pixels a tick, the lead is worked out for.
const SLOWEST_FALL_PX: f64 = 0.25;

/// Falling this fast is a dart.
const DART_FALL: i64 = 650;
const DART_TICKS: i64 = 10;
/// A lance is levelled at an enemy this close ahead, in subpixels...
const LANCE_REACH: i64 = 40 * 256;
/// ...and no further below than this.
const LANCE_DROP: i64 = 30 * 256;
/// How far through the dart a levelled lance is held: at speed, and slower.
const LANCE_CHARGING_PHASE: f64 = 0.8;
const LANCE_LEVEL_PHASE: f64 = 0.25;
const LANCE_CHARGE_SPEED: i64 = 180;

/// A change of speed this sharp in a tick, with no wing beat behind it, is a
/// bank.
const BANK_JOLT: i64 = 10;
/// Slower than this there is nothing to lean into.
const BANK_SPEED: i64 = 60;

/// Rising faster than `CLIMB_FROM` is a climb, steepest at `CLIMB_RANGE` more.
const CLIMB_FROM: i64 = 90;
const CLIMB_RANGE: i64 = 600;
/// Falling faster than `DESCENT_FROM` is a descent, steepest at `DESCENT_RANGE`
/// more.
const DESCENT_FROM: i64 = 150;
const DESCENT_RANGE: i64 = 550;
const GLIDE_TICKS: i64 = 40;
const TUMBLE_TICKS: i64 = 24;

/// The poses of every rider in sight, from one picture to the next.
///
/// ```
/// use struthio::art::riders::{Gait, Move};
/// use struthio::sim::{Input, State, step};
///
/// let mut state = State::new(7);
/// let mut gait = Gait::new();
/// step(&mut state, &Input::default());
/// gait.watch(&state, false);
/// assert_eq!(gait.player().map(Move::of), Some(Move::Touchdown), "a run begins by touching down");
/// assert_eq!(gait.rival(1), None, "no rival has arrived yet");
/// ```
#[derive(Clone, Debug, Default)]
pub struct Gait {
    player: Option<Stride>,
    rivals: BTreeMap<i64, Stride>,
}

impl Gait {
    pub fn new() -> Gait {
        Gait::default()
    }

    /// Looks at the game as it is now. Call it once for each picture drawn,
    /// however many ticks went by since the last, then ask for the poses.
    ///
    /// `hurt` is the one thing the state does not say: the player's lance has
    /// just clashed with a rival's (`Event::JoustClash` with the player, 0,
    /// on either side) and the jolt, eight ticks in the old game, has not yet
    /// passed. The player reels from the moment it turns true, so it must
    /// turn false between two clashes for the second to show.
    ///
    /// Riders that are not in sight (the player between lives, a rival that
    /// is unseated, an egg, or gone) are forgotten.
    pub fn watch(&mut self, state: &State, hurt: bool) {
        let player = &state.player;
        self.player = player
            .active()
            .then(|| follow(self.player.take(), &Doing::player(state, hurt)));
        let mut before = std::mem::take(&mut self.rivals);
        let mounted =
            state.actors.iter().filter(|actor| actor.life == Life::Mounted);
        self.rivals = mounted
            .map(|rival| {
                (
                    rival.id,
                    follow(
                        before.remove(&rival.id),
                        &Doing::rival(rival, state),
                    ),
                )
            })
            .collect();
    }

    /// The player's pose, unless it is out of sight between lives.
    pub fn player(&self) -> Option<Pose> {
        self.player.map(|stride| stride.pose)
    }

    /// The pose of the rival with this id, if it is mounted.
    pub fn rival(&self, id: i64) -> Option<Pose> {
        self.rivals.get(&id).map(|stride| stride.pose)
    }
}

/// What a rider is doing at one moment: all the gait is told.
struct Doing {
    tick: i64,
    body: Body,
    facing: i64,
    grounded: bool,
    /// Ticks since its wing beat, while the beat lasts.
    stroke: Option<i64>,
    /// Pixels from its feet to the island it is coming down on.
    landing_gap: Option<f64>,
    /// Ticks it has stood where it stands.
    footing: i64,
    hurt: bool,
    /// Sinking in the lava.
    tumbling: bool,
    /// Its lance is levelled at an enemy.
    jousting: bool,
    idle_stagger: i64,
}

impl Doing {
    fn player(state: &State, hurt: bool) -> Doing {
        let player = &state.player;
        let mut rivals =
            state.actors.iter().filter(|actor| actor.life == Life::Mounted);
        Doing {
            tick: state.tick,
            body: player.body,
            facing: player.facing,
            grounded: player.grounded.is_some(),
            stroke: (player.flap_cooldown > 0)
                .then(|| FLAP_COOLDOWN - player.flap_cooldown),
            landing_gap: landing_gap(&player.body, &state.platforms),
            footing: player.footing_ticks,
            hurt,
            tumbling: player.lava == Lava::Sink,
            jousting: rivals.any(|rival| {
                lance_levelled(&player.body, player.facing, &rival.body)
            }),
            idle_stagger: 0,
        }
    }

    fn rival(rival: &Actor, state: &State) -> Doing {
        let cooldown = Plan::unpack(rival.phase).flap_cooldown;
        Doing {
            tick: state.tick,
            body: rival.body,
            facing: rival.facing,
            grounded: physics::standing(&rival.body, &BIRD, &state.platforms)
                .is_some(),
            stroke: (cooldown > 0)
                .then(|| rival.class.flap_period() - cooldown),
            landing_gap: landing_gap(&rival.body, &state.platforms),
            footing: 0,
            hurt: false,
            tumbling: false,
            jousting: lance_levelled(
                &rival.body,
                rival.facing,
                &state.player.body,
            ),
            idle_stagger: rival.id * IDLE_STAGGER_TICKS,
        }
    }
}

/// What the gait remembers of one rider: how it was when last seen, and the
/// tick of each thing that still shows in how it holds itself.
#[derive(Clone, Copy, Debug)]
struct Stride {
    tick: i64,
    x: i64,
    vx: i64,
    facing: i64,
    grounded: bool,
    hurt: bool,
    /// Ground covered on foot, in subpixels.
    run: i64,
    launched: Option<i64>,
    dropped: Option<i64>,
    landed: Option<i64>,
    turned: Option<i64>,
    banked: Option<i64>,
    struck: Option<i64>,
    /// When its wing last began a beat.
    beat: Option<i64>,
    /// How many steps it has reared out of level flight, of `UPRIGHT`.
    reared: i64,
    pose: Pose,
}

impl Stride {
    /// A rider seen for the first time, or again after a long while.
    fn starting(now: &Doing) -> Stride {
        let just_landed =
            now.grounded && (1..=LANDING_TICKS).contains(&now.footing);
        Stride {
            tick: now.tick,
            x: now.body.x,
            vx: now.body.vx,
            facing: now.facing,
            grounded: now.grounded,
            hurt: false,
            run: 0,
            launched: None,
            dropped: None,
            landed: just_landed.then(|| now.tick - now.footing + 1),
            turned: None,
            banked: None,
            struck: None,
            beat: None,
            reared: if now.body.rises_straight_up() { UPRIGHT } else { 0 },
            pose: Pose::IDLE,
        }
    }

    /// Takes note of what changed in the `elapsed` ticks since it was last
    /// seen.
    fn notice(&mut self, now: &Doing, elapsed: i64, new_beat: bool) {
        let turned = now.facing != self.facing;
        match (self.grounded, now.grounded) {
            (true, false) if now.body.vy < 0 || new_beat => {
                self.launched = Some(now.tick)
            }
            (true, false) => self.dropped = Some(now.tick),
            (false, true) => self.landed = Some(now.tick),
            (true, true) => self.run += wrapped(now.body.x - self.x).abs(),
            (false, false) => {}
        }
        if turned {
            self.turned = Some(now.tick);
        }
        let jolted = (now.body.vx - self.vx).abs() >= BANK_JOLT * elapsed;
        if !now.grounded && !new_beat && (jolted || turned) {
            self.banked = Some(now.tick);
        }
        self.reared =
            (self.reared + self.rearing(now) * elapsed).clamp(0, UPRIGHT);
    }

    /// The steps it rears by in a tick, or sinks back by. It begins to rear
    /// when it rises with no drift at all, so that a bird that only turns round
    /// in the air does not, and it stays up for as long as the rules call that
    /// straight up.
    fn rearing(&self, now: &Doing) -> i64 {
        if now.grounded || now.body.vy >= DART_FALL {
            -UPRIGHT
        } else if now.body.rises_straight_up()
            && (self.reared > 0 || now.body.vx == 0)
        {
            REARING_STEPS
        } else if self.beat.is_some_and(|beat| now.tick - beat < WING_BEAT[0].1)
        {
            -TORN_OUT_STEPS
        } else {
            -LEVELLING_STEPS
        }
    }

    /// The pose to show now.
    fn posing(&self, now: &Doing) -> Pose {
        let age =
            |since: Option<i64>| since.map_or(i64::MAX, |tick| now.tick - tick);
        let (showing, phase) = if now.tumbling {
            (Move::Death, cycle(now.tick, TUMBLE_TICKS))
        } else if age(self.struck) < HIT_TICKS {
            (Move::Hit, share(age(self.struck), HIT_TICKS))
        } else if now.grounded {
            self.on_the_ground(now, age)
        } else if self.reared > 0 {
            return Pose::rising(self.reared, age(self.beat));
        } else {
            self.in_the_air(now, age)
        };
        showing.at(phase)
    }

    /// The move to show of a bird on its feet, and how far through it.
    fn on_the_ground(
        &self,
        now: &Doing,
        age: impl Fn(Option<i64>) -> i64,
    ) -> (Move, f64) {
        if age(self.landed) < LANDING_TICKS {
            (Move::Touchdown, share(age(self.landed), LANDING_TICKS))
        } else if age(self.turned) < TURN_TICKS {
            (Move::Turn, share(age(self.turned), TURN_TICKS))
        } else if now.body.vx.abs() > RUN_SPEED {
            (Move::Run, self.run as f64 / RUN_CYCLE % 1.0)
        } else {
            (Move::Neutral, cycle(now.tick + now.idle_stagger, IDLE_TICKS))
        }
    }

    /// The same in level flight, or nearly.
    fn in_the_air(
        &self,
        now: &Doing,
        age: impl Fn(Option<i64>) -> i64,
    ) -> (Move, f64) {
        let Body { vx, vy, .. } = now.body;
        let beat_age = age(self.beat);
        if age(self.launched) < TAKEOFF_TICKS && self.beat <= self.launched {
            (Move::Takeoff, share(age(self.launched), TAKEOFF_TICKS))
        } else if age(self.dropped) < DROP_TICKS && self.beat < self.dropped {
            (Move::StepOff, share(age(self.dropped), DROP_TICKS))
        } else if let Some(beating) = wing_beat(beat_age) {
            beating
        } else if let Some(gap) = now.landing_gap {
            (Move::Landing, 1.0 - gap / LANDING_REACH_PX as f64)
        } else if vy >= DART_FALL {
            (
                Move::Dart,
                cycle(now.tick - self.beat.unwrap_or(0).max(0), DART_TICKS),
            )
        } else if now.jousting {
            (
                Move::Charge,
                if vx.abs() > LANCE_CHARGE_SPEED {
                    LANCE_CHARGING_PHASE
                } else {
                    LANCE_LEVEL_PHASE
                },
            )
        } else if age(self.banked) < BANK_TICKS && vx.abs() > BANK_SPEED {
            (
                if vx < 0 { Move::BankLeft } else { Move::BankRight },
                share(age(self.banked), BANK_TICKS),
            )
        } else if vy < -CLIMB_FROM {
            (Move::Climb, share(-vy - CLIMB_FROM, CLIMB_RANGE))
        } else if vy > DESCENT_FROM {
            (Move::Descent, share(vy - DESCENT_FROM, DESCENT_RANGE))
        } else {
            (Move::Glide, cycle(now.tick, GLIDE_TICKS))
        }
    }
}

/// The rider's stride now, given how it was when last seen.
fn follow(before: Option<Stride>, now: &Doing) -> Stride {
    let mut stride = match before {
        // The same moment, drawn again: a paused game must not move a feather.
        Some(stride) if stride.tick == now.tick => return stride,
        Some(stride)
            if (1..=LONGEST_ABSENCE_TICKS)
                .contains(&(now.tick - stride.tick)) =>
        {
            stride
        }
        _ => Stride::starting(now),
    };
    let beat = now.stroke.map(|age| now.tick - age);
    let new_beat = beat > stride.beat;
    if new_beat {
        stride.beat = beat;
    }
    let elapsed = now.tick - stride.tick;
    if elapsed > 0 {
        stride.notice(now, elapsed, new_beat);
    }
    if now.hurt && !stride.hurt {
        stride.struck = Some(now.tick);
    }
    Stride {
        tick: now.tick,
        x: now.body.x,
        vx: now.body.vx,
        facing: now.facing,
        grounded: now.grounded,
        hurt: now.hurt,
        pose: stride.posing(now),
        ..stride
    }
}

/// The part of a wing beat that shows at this age, if the beat is not over.
pub(super) fn wing_beat(age: i64) -> Option<(Move, f64)> {
    let mut from = 0;
    for (part, until) in WING_BEAT {
        if age < until {
            return Some((part, share(age - from, until - from)));
        }
        from = until;
    }
    None
}

/// How far through a move `ticks` is, of `whole`.
fn share(ticks: i64, whole: i64) -> f64 {
    ticks as f64 / whole as f64
}

/// How far through a move that repeats every `period` ticks the tick is.
fn cycle(tick: i64, period: i64) -> f64 {
    share(tick.rem_euclid(period), period)
}

/// A distance along the world, the short way round.
fn wrapped(dx: i64) -> i64 {
    if dx > WRAP / 2 {
        dx - WRAP
    } else if dx < -WRAP / 2 {
        dx + WRAP
    } else {
        dx
    }
}

/// The rider faces the target, close ahead and level with it or just above.
fn lance_levelled(rider: &Body, facing: i64, target: &Body) -> bool {
    let ahead = short_way(rider.x, target.x);
    ahead.abs() < LANCE_REACH
        && ahead * facing > 0
        && (0..LANCE_DROP).contains(&(target.y - rider.y))
}

/// Pixels from a falling bird's feet to the nearest island it will come down
/// on, if one is within reach. The island must be under where the bird will
/// be when it gets there, not where it is now.
fn landing_gap(body: &Body, world: &[Platform]) -> Option<f64> {
    if body.vy <= 0 {
        return None;
    }
    let feet = body.y + BIRD.bottom * 256;
    let reachable = world.iter().filter_map(|island| {
        let [left, top, width, _] = island.rect;
        let gap = top * 256 - feet;
        if !(0..LANDING_REACH_PX * 256).contains(&gap) {
            return None;
        }
        let gap_px = gap as f64 / 256.0;
        let lead = LANDING_LEAD_TICKS
            .min(gap_px / SLOWEST_FALL_PX.max(body.vy as f64 / 256.0));
        let x = body.x as f64 + body.vx as f64 * lead;
        let (bird_left, bird_right) =
            (x + (BIRD.left * 256) as f64, x + (BIRD.right * 256) as f64);
        let (island_left, island_right) =
            ((left * 256) as f64, ((left + width) * 256) as f64);
        let under = [0, -WRAP, WRAP].iter().any(|&turn| {
            let turn = turn as f64;
            bird_left + turn < island_right && bird_right + turn > island_left
        });
        under.then_some(gap_px)
    });
    reachable.min_by(f64::total_cmp)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::rules::{RESPAWN_HIDDEN, SHIMMER, VERTICAL_VX};
    use crate::sim::state::{Class, Flap};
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
        let mut gait = Gait::new();
        gait.watch(state, false);
        let mut fly = |tick: i64| {
            let flap =
                beats.iter().find(|(at, _)| *at == tick).map(|(_, flap)| *flap);
            // Only the player flies, so that no rival comes to spoil the
            // flight.
            fly_player(state, &Input { flap, ..Input::default() });
            state.tick += 1;
            gait.watch(state, false);
            (gait.player().expect("the player is in sight"), state.player.body)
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
            ghost: crate::sim::state::Ghost::Blinky,
            tier: 0,
            life: Life::Mounted,
            body: state.player.body,
            facing: 1,
            phase: 0,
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
        let mut gait = Gait::new();
        let mut seen = Vec::new();
        for _ in 0..IDLE_TICKS {
            state.tick += 1;
            gait.watch(&state, false);
            seen.push(gait.player().expect("the player is in sight"));
        }
        assert!(seen.iter().all(|&pose| Move::of(pose) == Move::Neutral));
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), 8, "all eight neutral poses, once round");
    }

    #[test]
    fn a_wing_beat_from_the_ground_is_a_takeoff_and_touching_down_a_landing() {
        for (flap, off_the_ground) in [
            (Flap::Right, Move::Takeoff),
            (Flap::Straight, Move::VerticalAscent),
        ] {
            let flight = flown(&mut standing_start(), &[(0, flap)], 200);
            let mut moves: Vec<Move> =
                flight.iter().map(|(pose, _)| Move::of(*pose)).collect();
            moves.dedup();
            assert_eq!(moves.first(), Some(&off_the_ground));
            assert!(
                moves.contains(&Move::Landing),
                "it came down again: {moves:?}"
            );
            assert_eq!(moves.last(), Some(&Move::Neutral));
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
            Move::of(flight[12].0),
            Move::Flap,
            "and the beat goes on in level flight"
        );
    }

    #[test]
    fn a_bird_that_only_turns_round_in_the_air_does_not_rear() {
        let mut state = standing_start();
        flown(&mut state, &[(0, Flap::Right), (8, Flap::Plain)], 9);
        let mut gait = Gait::new();
        gait.watch(&state, false);
        let turning = (0..60).map(|_| {
            fly_player(&mut state, &Input { left: true, ..Input::default() });
            state.tick += 1;
            gait.watch(&state, false);
            (gait.player().expect("the player is in sight"), state.player.body)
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
        let mut gait = Gait::new();
        let mut upright = 0;
        for byte in include_bytes!("../../../tests/golden/wild_mortal.frames") {
            step(&mut state, &Input::from_byte(*byte));
            gait.watch(&state, false);
            if gait.player().is_some_and(|pose| pose.risen().0 == UPRIGHT) {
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
        let mut gait = Gait::new();
        gait.watch(&state, false);
        assert_eq!(gait.player().map(|pose| pose.risen().0), Some(UPRIGHT));
    }

    #[test]
    fn the_same_moment_drawn_twice_is_the_same_pose() {
        let mut state = standing_start();
        let mut gait = Gait::new();
        gait.watch(&state, false);
        let first = gait.player();
        state.player.body.vx = 300;
        gait.watch(&state, true);
        assert_eq!(
            gait.player(),
            first,
            "the tick has not moved, so neither has the bird"
        );
    }

    #[test]
    fn a_clash_knocks_the_player_back_for_a_moment() {
        let mut state = standing_start();
        let mut gait = Gait::new();
        gait.watch(&state, false);
        for age in 0..HIT_TICKS {
            state.tick += 1;
            gait.watch(&state, age < 3);
            assert_eq!(
                gait.player().map(Move::of),
                Some(Move::Hit),
                "{age} ticks after the clash"
            );
        }
        state.tick += 1;
        gait.watch(&state, false);
        assert_eq!(gait.player().map(Move::of), Some(Move::Neutral));
    }

    #[test]
    fn the_player_out_of_sight_between_lives_is_forgotten() {
        let mut state = standing_start();
        let mut gait = Gait::new();
        gait.watch(&state, false);
        state.tick += 1;
        state.player.invulnerable = SHIMMER + RESPAWN_HIDDEN;
        gait.watch(&state, false);
        assert_eq!(gait.player(), None);
        assert!(
            gait.player.is_none(),
            "nothing of the last life is kept for the next"
        );
    }

    #[test]
    fn a_rival_that_is_gone_is_forgotten() {
        let mut state = standing_start();
        with_a_rival(&mut state, 5);
        with_a_rival(&mut state, 6);
        let mut gait = Gait::new();
        gait.watch(&state, false);
        assert!(gait.rival(5).is_some() && gait.rival(6).is_some());

        state.tick += 1;
        state.actors[0].life = Life::Dismounted;
        gait.watch(&state, false);
        assert_eq!(
            gait.rival(5),
            None,
            "an unseated rider is on foot: it has no pose"
        );
        assert!(gait.rival(6).is_some());

        state.tick += 1;
        state.actors.clear();
        gait.watch(&state, false);
        assert_eq!(gait.rival(6), None);
        assert!(
            gait.rivals.is_empty(),
            "nothing is kept of riders that are gone"
        );
    }

    #[test]
    fn two_gaits_shown_the_same_flight_show_the_same_poses() {
        let frames = include_bytes!("../../../tests/golden/mortal.frames");
        let (mut state, mut one, mut other) =
            (State::new(77), Gait::new(), Gait::new());
        for byte in &frames[..3000] {
            step(&mut state, &Input::from_byte(*byte));
            one.watch(&state, false);
            other.watch(&state, false);
            assert_eq!(one.player(), other.player());
            for rival in &state.actors {
                assert_eq!(one.rival(rival.id), other.rival(rival.id));
            }
        }
    }
}
