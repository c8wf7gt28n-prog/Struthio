//! A bird that flies itself: the attract mode and the long test flights.
//!
//! Once a tick the pilot looks at the game as a player looks at the screen and
//! answers with the wings and the stick. It climbs for the rings, comes down on
//! rivals it is above (with a dart, when one is placed for it), gives way to
//! rivals above it (or, once it has learned to, meets them rising straight up,
//! which always wins), fetches eggs, and lands to get its breath back. It flies
//! like a person: it takes in the screen only every so often, its wing beats
//! are a little late, it misjudges heights, and now and then its mind wanders.
//! How much of each is its [`Skill`].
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
mod sight;
mod skill;

pub use skill::Skill;

use crate::sim::rules::{BIRD, FLAP_COOLDOWN, MAX_AIR_SPEED, VERTICAL_VX};
use crate::sim::state::{Actor, Body, Flap, Lava, Life, Player, Shell, Side};
use crate::sim::{Input, State, rng};
use sight::{Quest, Spot};
use skill::Habits;

/// When its mind wanders, it misses this many looks at the screen.
const LAPSE_LOOKS: i64 = 2;
/// The stick is left alone this close to the aim, in pixels.
const NEAR_ENOUGH_PX: i64 = 3;
/// It beats its wings to climb until it rises this fast (subpixels a tick):
/// briskly on a long climb, where speed makes each beat go further, and gently
/// when the aim is near...
const CLIMB_SPEED: i64 = 260;
const LONG_CLIMB_SPEED: i64 = 440;
const LONG_CLIMB_PX: i64 = 40;
/// ...and to break a fall faster than this when the aim is just below.
const FAST_FALL: i64 = 520;
const JUST_BELOW_PX: i64 = 20;
/// Going round something, it lets itself sink no faster than this.
const DETOUR_FALL: i64 = 300;

/// With less wing than this it looks for somewhere to land, and rests there...
const TIRED: i64 = 20;
/// ...until it has this much again.
const RESTED: i64 = 48;
/// With less wing than this it keeps what is left: no fighting.
const WINDED: i64 = 6;
/// A tired bird counts on climbing no more than this for each beat it has left.
const CLIMB_PX_A_BEAT: i64 = 8;

/// A joust is only surely won from this many pixels above the rival: a rival
/// can gain most of that with one beat of its wings.
const SURE_HEIGHT_PX: i64 = 6;
/// It sees a joust coming this many ticks ahead, if nobody beats a wing.
const FORESIGHT_TICKS: i64 = 24;
/// Two birds touch when their middles are this close across and in height;
/// across, a near miss counts, because rivals steer.
const NEAR_MISS_PX: i64 = 6;
const TOUCH_ACROSS_PX: i64 = BIRD.right - BIRD.left + 1 + NEAR_MISS_PX;
const TOUCH_HEIGHT_PX: i64 = BIRD.bottom - BIRD.top + 1;
/// Giving way, it flies this far to the side.
const GIVE_WAY_PX: i64 = 48;
/// Giving way, it keeps its wings beating until it rises this fast: every
/// sideways beat is a shove out of the rival's path.
const SIDESTEP_SPEED: i64 = 100;
/// A rival coming down can be met by rising straight up, with this much sky
/// above clear of islands.
const UPPERCUT_HEADROOM_PX: i64 = 16;
/// The shimmer after a respawn keeps it safe; with more of it left than this
/// it does not give way to anyone.
const SAFE_SHIMMER_TICKS: i64 = 30;

/// Rivals no further across than this, from a little above to this far below,
/// are worth a strike.
const STRIKE_ACROSS_PX: i64 = 60;
const STRIKE_ABOVE_PX: i64 = 16;
const STRIKE_BELOW_PX: i64 = 50;
/// A strike comes in this far above the rival's lance...
const STRIKE_HEIGHT_PX: i64 = 8;
/// ...and only when the joust is sure. Until then the pilot rises where it
/// is, straight up, to this far above the rival.
const RISE_ABOVE_PX: i64 = 12;
/// It aims where the rival will be this many ticks on.
const LEAD_TICKS: i64 = 8;
/// A dart dives well on a rival this far below (and no further across).
const DIVE_BELOW_PX: std::ops::RangeInclusive<i64> = 20..=44;
/// Eggs this near are fetched.
const EGG_ACROSS_PX: i64 = 80;
const EGG_HEIGHT_PX: i64 = 70;
/// With the ring this close nothing else matters.
const RING_IN_HAND_PX: i64 = 30;

/// So long without getting nearer the ring (ticks) and it stops chasing
/// rivals and eggs...
const PATIENCE_TICKS: i64 = 240;
/// ...and this long, and it tries flying off to one side for a while.
const STUCK_TICKS: i64 = 360;
const UNSTUCK_TICKS: i64 = 200;
const WANDER_TICKS: std::ops::Range<u32> = 50..110;
/// Getting nearer by less than this many pixels is not progress.
const PROGRESS_PX: i64 = 2;
/// Standing over an aim that is below: this long (ticks) walking off the
/// island.
const STEP_OFF_TICKS: i64 = 40;
const STEP_OFF_BELOW_PX: i64 = 8;
const STEP_OFF_ACROSS_PX: i64 = 30;

/// What the pilot is doing about what it last saw.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Purpose {
    /// Flying for a ring or an egg.
    #[default]
    Fetch,
    /// Coming down on a rival from above.
    Strike,
    /// Getting out from under a rival.
    GiveWay,
    /// Landing, and standing until its wings are fresh.
    Rest,
    /// Rising straight up into a rival overhead.
    Uppercut,
}

/// What it decided at its last look.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct Plan {
    purpose: Purpose,
    aim: Spot,
    /// The side to fly to first, with an island in the way.
    round: Option<Side>,
    /// Dart now, down that side.
    dive: Option<Side>,
}

/// A joust that is coming if neither bird beats a wing.
struct Meeting {
    in_ticks: i64,
    /// How much higher the rival will be when they touch (negative: lower).
    rival_higher_px: i64,
    /// How far to the right of the pilot the rival will be then.
    rival_across_px: i64,
}

impl Meeting {
    fn foreseen(
        me: Spot,
        player: &Body,
        seen: Spot,
        rival: &Body,
    ) -> Option<Meeting> {
        let (across, below) = (me.across(seen), me.below(seen));
        let closing = [rival.vx - player.vx, rival.vy - player.vy];
        (0..=FORESIGHT_TICKS).find_map(|in_ticks| {
            let [across, below] = [
                across + closing[0] * in_ticks / 256,
                below + closing[1] * in_ticks / 256,
            ];
            let touching = across.abs() <= TOUCH_ACROSS_PX
                && below.abs() <= TOUCH_HEIGHT_PX;
            touching.then_some(Meeting {
                in_ticks,
                rival_higher_px: -below,
                rival_across_px: across,
            })
        })
    }
}

/// Holding the stick one way for a while, whatever the aim.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Detour {
    side: Side,
    ticks: i64,
}

/// How the flight for the current ring is going.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct Progress {
    quest: Quest,
    nearest_px: i64,
    stalled_ticks: i64,
}

/// A bird that flies itself. Make one for a run, and ask it once a tick.
#[derive(Clone, Debug)]
pub struct Pilot {
    habits: &'static Habits,
    chance: u32,
    plan: Plan,
    progress: Progress,
    detour: Option<Detour>,
    /// Ticks until it looks at the screen again, and since it last did.
    looks_in: i64,
    looked_ago: i64,
    /// Ticks until its wings are ready to beat again.
    beats_in: i64,
    /// Where the stick is (-1 left, 1 right), and for how long it must stay.
    stick: i64,
    grip: i64,
    resting: bool,
}

impl Pilot {
    /// A pilot of that skill. The seed is all its chance: its small delays and
    /// its mistakes.
    pub fn new(skill: Skill, seed: u32) -> Pilot {
        Pilot {
            habits: skill.habits(),
            chance: rng::seed(seed),
            plan: Plan::default(),
            progress: Progress::default(),
            detour: None,
            looks_in: 0,
            looked_ago: 0,
            beats_in: 0,
            stick: 0,
            grip: 0,
            resting: false,
        }
    }

    /// The pilot's input for the tick about to be played from `state`.
    pub fn fly(&mut self, state: &State) -> Input {
        let player = &state.player;
        if state.shell != Shell::Play
            || !player.active()
            || state.climb.hold > 0
        {
            return Input::default();
        }
        // Lava underfoot is felt, not thought about.
        if player.lava == Lava::Sink {
            return Input { flap: Some(Flap::Straight), ..Input::default() };
        }
        self.looks_in -= 1;
        self.looked_ago += 1;
        if self.looks_in <= 0 {
            self.look(state);
        }
        self.hands(state)
    }

    /// A number from 0 up to (not including) `below`.
    fn draw(&mut self, below: u32) -> i64 {
        i64::from(rng::next(&mut self.chance) % below.max(1))
    }

    // ---- the eyes
    // -------------------------------------------------------------------

    fn look(&mut self, state: &State) {
        let reaction = self.habits.reaction_ticks;
        let wandering = self.draw(100) < i64::from(self.habits.lapses_percent);
        self.looks_in = reaction
            + self.draw(reaction as u32 / 2)
            + if wandering { LAPSE_LOOKS * reaction } else { 0 };
        let me = Spot::of(&state.player.body);
        let quest = sight::quest(state, me);
        self.follow_progress(quest, me);
        let wing = state.player.wing;
        if wing >= RESTED {
            self.resting = false;
        } else if wing < TIRED && !self.resting {
            self.resting = true;
            // The rest costs height: the climb back is progress again.
            self.progress.nearest_px = i64::MAX;
        }
        let mut plan = self.choose(state, me, quest);
        plan.round = sight::way_round(state, me, plan.aim);
        self.plan = plan;
    }

    fn follow_progress(&mut self, quest: Quest, me: Spot) {
        let distance = me.distance(quest.spot);
        let progress = &mut self.progress;
        let elapsed = std::mem::take(&mut self.looked_ago);
        if progress.quest != quest {
            *progress =
                Progress { quest, nearest_px: distance, stalled_ticks: 0 };
        } else if distance < progress.nearest_px - PROGRESS_PX {
            (progress.nearest_px, progress.stalled_ticks) = (distance, 0);
        } else {
            progress.stalled_ticks += elapsed;
        }
        if self.progress.stalled_ticks > STUCK_TICKS && self.detour.is_none() {
            let side = if self.draw(2) == 0 { Side::Left } else { Side::Right };
            let ticks = i64::from(WANDER_TICKS.start)
                + self.draw(WANDER_TICKS.end - WANDER_TICKS.start);
            self.detour = Some(Detour { side, ticks });
            self.progress = Progress {
                quest,
                nearest_px: distance,
                stalled_ticks: UNSTUCK_TICKS,
            };
        }
    }

    fn choose(&mut self, state: &State, me: Spot, quest: Quest) -> Plan {
        let rivals: Vec<(Spot, &Actor)> = state
            .actors
            .iter()
            .filter(|actor| actor.life == Life::Mounted)
            .map(|actor| (self.judge(actor), actor))
            .collect();
        let exposed = state.player.invulnerable <= SAFE_SHIMMER_TICKS
            && state.player.wing >= WINDED;
        if exposed && let Some(plan) = self.beware(state, me, &rivals) {
            return plan;
        }
        if self.resting {
            let climb = (state.player.wing - WINDED).max(0) * CLIMB_PX_A_BEAT;
            return Plan {
                purpose: Purpose::Rest,
                aim: sight::perch(state, me, quest.spot, climb),
                ..Plan::default()
            };
        }
        let ring = Plan { aim: quest.spot, ..Plan::default() };
        if self.progress.stalled_ticks > PATIENCE_TICKS
            || me.distance(quest.spot) < RING_IN_HAND_PX
        {
            return ring;
        }
        let diving =
            state.player.grounded.is_none() && state.player.body.vy < FAST_FALL;
        let strikes = rivals
            .iter()
            .filter_map(|(seen, rival)| strike(me, *seen, rival, diving));
        let eggs = state.actors.iter().filter_map(|actor| fetch(me, actor));
        strikes
            .chain(eggs)
            .min_by_key(|plan| me.distance(plan.aim))
            .unwrap_or(ring)
    }

    /// Where a rival seems to be: its height is easy to get wrong.
    fn judge(&mut self, rival: &Actor) -> Spot {
        let wrong = self.habits.misjudgement_px;
        Spot::of(&rival.body)
            .moved(0, self.draw(2 * wrong + 1) - i64::from(wrong))
    }

    /// What to do about the first joust coming that is not surely won.
    fn beware(
        &self,
        state: &State,
        me: Spot,
        rivals: &[(Spot, &Actor)],
    ) -> Option<Plan> {
        let player = &state.player.body;
        let meetings = rivals.iter().filter_map(|(seen, rival)| {
            Meeting::foreseen(me, player, *seen, &rival.body)
        });
        let unsure =
            |meeting: &Meeting| meeting.rival_higher_px > -SURE_HEIGHT_PX;
        let danger =
            meetings.filter(unsure).min_by_key(|meeting| meeting.in_ticks)?;
        Some(
            if self.habits.uppercuts
                && !sight::roofed(state, me, UPPERCUT_HEADROOM_PX)
            {
                Plan { purpose: Purpose::Uppercut, aim: me, ..Plan::default() }
            } else {
                let away = if danger.rival_across_px > 0 {
                    -GIVE_WAY_PX
                } else {
                    GIVE_WAY_PX
                };
                Plan {
                    purpose: Purpose::GiveWay,
                    aim: me.moved(away, 0),
                    ..Plan::default()
                }
            },
        )
    }

    // ---- the hands
    // ------------------------------------------------------------------

    fn hands(&mut self, state: &State) -> Input {
        let player = &state.player;
        let me = Spot::of(&player.body);
        let (across, below) =
            (me.across(self.plan.aim), me.below(self.plan.aim));
        let stick = self.stick_for(player, across, below);
        let beat = self.beat_for(player, below);
        let kind = match stick {
            0 => Flap::Straight,
            ..0 => Flap::Left,
            _ => Flap::Right,
        };
        Input {
            left: stick < 0,
            right: stick > 0,
            flap: beat.then_some(kind),
            chord: false,
            dart: self.plan.dive.take(),
        }
    }

    /// Where the stick goes this tick, with the aim that far across and below.
    fn stick_for(&mut self, player: &Player, across: i64, below: i64) -> i64 {
        let grounded = player.grounded.is_some();
        let over_the_aim = grounded
            && below > STEP_OFF_BELOW_PX
            && across.abs() < STEP_OFF_ACROSS_PX;
        if self.plan.purpose == Purpose::Rest {
            self.detour = None;
        } else if over_the_aim && self.detour.is_none() {
            self.detour =
                Some(Detour { side: Side::of(across), ticks: STEP_OFF_TICKS });
        }
        let wanted = match (self.plan.purpose, self.detour, self.plan.round) {
            (Purpose::Uppercut, ..) => return self.let_go(),
            (Purpose::Rest, ..) if grounded => 0,
            (Purpose::GiveWay, ..) => across.signum(),
            (_, Some(detour), _) => detour.side.sign(),
            (_, None, Some(side)) => side.sign(),
            (_, None, None) if across.abs() > NEAR_ENOUGH_PX => across.signum(),
            _ => 0,
        };
        self.steer(wanted)
    }

    /// Whether the wings beat this tick, with the aim that far below.
    fn beat_for(&mut self, player: &Player, below: i64) -> bool {
        let (grounded, falling) = (player.grounded.is_some(), player.body.vy);
        let detouring = self.detour.is_some_and(|detour| detour.ticks > 0);
        self.detour = self
            .detour
            .map(|detour| Detour { ticks: detour.ticks - 1, ..detour })
            .filter(|detour| detour.ticks > 0);
        self.beats_in -= 1;
        let wants_beat = match self.plan.purpose {
            Purpose::Uppercut => {
                // No rhythm to keep: the wings beat the moment they can, and
                // only a straight beat stops the drift that would spoil it.
                self.beats_in = player.flap_cooldown - 1;
                falling > -CLIMB_SPEED || player.body.vx.abs() > VERTICAL_VX
            }
            Purpose::GiveWay => falling > -SIDESTEP_SPEED,
            Purpose::Rest if grounded => false,
            _ => {
                let climb_speed = if below < -LONG_CLIMB_PX {
                    LONG_CLIMB_SPEED
                } else {
                    CLIMB_SPEED
                };
                (below < -NEAR_ENOUGH_PX && falling > -climb_speed)
                    || ((1..JUST_BELOW_PX).contains(&below)
                        && falling > FAST_FALL)
                    || (detouring && !grounded && falling > DETOUR_FALL)
            }
        };
        let beat = wants_beat && self.beats_in <= 0;
        if beat {
            self.beats_in =
                FLAP_COOLDOWN + self.draw(self.habits.late_ticks + 1);
        }
        beat
    }

    /// Centres the stick at once: the next wing beat stops the bird dead.
    fn let_go(&mut self) -> i64 {
        (self.stick, self.grip) = (0, 0);
        self.stick
    }

    /// Moves the stick to where it is wanted, unless it was moved only just
    /// now.
    fn steer(&mut self, wanted: i64) -> i64 {
        self.grip -= 1;
        if wanted != self.stick && self.grip <= 0 {
            self.stick = wanted;
            self.grip = self.habits.grip_ticks;
        }
        self.stick
    }
}

/// The plan to come down on a rival from above, if it is placed for one: with
/// a dart, if the pilot is free to dive and the rival is in the dart's cone.
fn strike(me: Spot, seen: Spot, rival: &Actor, diving: bool) -> Option<Plan> {
    let (across, below) = (me.across(seen), me.below(seen));
    if across.abs() > STRIKE_ACROSS_PX
        || !(-STRIKE_ABOVE_PX..=STRIKE_BELOW_PX).contains(&below)
    {
        return None;
    }
    if below < SURE_HEIGHT_PX {
        return Some(Plan {
            purpose: Purpose::Strike,
            aim: Spot { x: me.x, y: seen.y - RISE_ABOVE_PX },
            ..Plan::default()
        });
    }
    let lead = (rival.body.vx.clamp(-MAX_AIR_SPEED, MAX_AIR_SPEED)
        * LEAD_TICKS)
        .div_euclid(256);
    // The rules' own dart: it finds a rival in the cone below, on one side.
    let in_cone = diving
        && DIVE_BELOW_PX.contains(&below)
        && across != 0
        && across.abs() <= below;
    Some(Plan {
        purpose: Purpose::Strike,
        aim: seen.moved(lead, -STRIKE_HEIGHT_PX),
        round: None,
        dive: in_cone.then_some(Side::of(across)),
    })
}

/// The plan to fetch an egg, or to be there when a falling rider becomes one.
fn fetch(me: Spot, actor: &Actor) -> Option<Plan> {
    let egg = Spot::of(&actor.body);
    let near = me.across(egg).abs() <= EGG_ACROSS_PX
        && me.below(egg).abs() <= EGG_HEIGHT_PX;
    (matches!(actor.life, Life::Egg | Life::Dismounted) && near)
        .then_some(Plan { aim: egg, ..Plan::default() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::state::{Class, Ghost, Kind};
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
            ghost: Ghost::Blinky,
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
                "the {} pilot has no ring",
                skill.name()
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
                "the {} pilot did not close in",
                skill.name()
            );
            assert!(
                !inputs.iter().any(|input| input.left),
                "the {} pilot turned away",
                skill.name()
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
    fn tired_it_stands_until_its_wings_are_fresh() {
        let (mut state, mut pilot) =
            (State::new(2), Pilot::new(Skill::Steady, 2));
        state.player.wing = TIRED - 1;
        let mut rested_at = None;
        for tick in 0..400 {
            let input = pilot.fly(&state);
            if input != Input::default() {
                rested_at = Some((tick, state.player.wing));
                break;
            }
            step(&mut state, &input);
        }
        let (_, wing) = rested_at.expect("it takes off again in the end");
        assert!(wing >= RESTED, "it took off with only {wing} wing");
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
