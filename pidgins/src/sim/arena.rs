//! The room in play: what the data says of a level, shaped for this moment
//! of the climb. It changes only when the climb moves on.
use super::{
    data::{Campaign, Duel, Entrance, Guide, Part, PerchPlan, Ring, Still, Sway, MILESTONES},
    event::Event,
    state::{Class, Habit, Motion, Objectives, Perch, Pilot, Shell, Showdown, State, World, UNIT},
};

#[derive(Clone)]
pub struct Arena {
    /// The name a save knows it by.
    pub id: String,
    pub act: i64,
    pub guide: Guide,
    /// The mood of its music.
    pub audio: String,
    pub perches: Vec<PerchPlan>,
    /// Still perches count their ticks round this.
    period: i64,
    lava: Option<i64>,
    pub pilot_spawn: [i64; 2],
    pub rival_spawns: Vec<[i64; 2]>,
    /// The Sparks, each lifted clear of every perch that can pass under it.
    pub rings: Vec<Ring>,
    /// The rivals, in the order they arrive.
    pub roster: Vec<Recruit>,
    pub scene: Scene,
}

#[derive(Clone)]
pub enum Scene {
    Room(Room),
    Lair(Lair),
}

/// A room of the climb. Its Sparks and its rivals each move the climb on
/// once. Whichever was finished before only scores.
#[derive(Clone)]
pub struct Room {
    pub level: i64,
    pub max_mounted: i64,
    /// How many rivals are there from the start.
    pub opening: i64,
    /// The beat on which the others arrive.
    pub cadence: i64,
    pub rings_count: bool,
    pub rivals_count: bool,
}

/// Where a boss is met: a trial of three Sparks against the clock, the
/// boss's entrance, and the duel.
#[derive(Clone)]
pub struct Lair {
    pub milestone: i64,
    pub duel: Duel,
    pub entrance: Entrance,
    /// The tick of the showdown's clock on which the duel begins.
    pub duel_starts: i64,
}

#[derive(Clone, Copy)]
pub struct Recruit {
    pub class: Class,
    pub tier: i64,
    pub habit: Habit,
}

impl Arena {
    /// Whether the flight is in a room of the climb or with a boss, and not
    /// in between, where only a save gone wrong can put it.
    pub(super) fn exists(state: &State) -> bool {
        let won = state.sim.shell == Shell::Winner && state.boss.cleared.contains(&29);
        let with_a_boss = state.boss.phase != Showdown::None;
        let at = if with_a_boss {
            state.boss.milestone
        } else {
            state.level()
        };
        won || with_a_boss == MILESTONES.contains(&at)
    }
    pub fn of(game: &Campaign, state: &State) -> Self {
        let won = state.sim.shell == Shell::Winner && state.boss.cleared.contains(&29);
        if won {
            Self::lair(game, 29, true)
        } else if state.boss.phase != Showdown::None {
            let boss_is_in = matches!(state.boss.phase, Showdown::Duel | Showdown::Clear);
            Self::lair(game, state.boss.milestone, boss_is_in)
        } else {
            Self::room(game, state.circuit.level_cursor, state.circuit.wave_cursor)
        }
    }
    fn room(game: &Campaign, by_rings: i64, by_rivals: i64) -> Self {
        let number = by_rings.min(by_rivals);
        let level = game.level(number);
        let Part::Normal(plan) = &level.part else {
            panic!("level {number} is a boss's")
        };
        let squads = plan.roster.iter().flat_map(|squad| {
            let recruit = Recruit {
                class: squad.class,
                tier: squad.tier,
                habit: squad.ghost,
            };
            std::iter::repeat_n(recruit, squad.count as usize)
        });
        let due = match by_rings.cmp(&by_rivals) {
            std::cmp::Ordering::Greater => "_COMBAT_DUE",
            std::cmp::Ordering::Less => "_FLIGHT_DUE",
            std::cmp::Ordering::Equal => "",
        };
        Self {
            id: format!("L{number:02}"),
            act: level.act,
            guide: level.guide.clone(),
            audio: format!("ACT_{}{due}", level.act),
            perches: plan.platforms.clone(),
            period: level.hazard.period,
            lava: level.hazard.lava_y,
            pilot_spawn: plan.player_spawn,
            rival_spawns: plan.enemy_spawns.clone(),
            rings: lifted(&level.rings, &plan.platforms),
            roster: squads.collect(),
            scene: Scene::Room(Room {
                level: number,
                max_mounted: plan.max_mounted,
                opening: plan.opening_population,
                cadence: plan.spawn_cadence_ticks,
                rings_count: by_rings <= by_rivals,
                rivals_count: by_rivals <= by_rings,
            }),
        }
    }
    fn lair(game: &Campaign, milestone: i64, boss_is_in: bool) -> Self {
        let level = game.level(milestone);
        let Part::Boss(plan) = &level.part else {
            panic!("no boss waits at level {milestone}")
        };
        let duel = plan.duel.clone();
        let boss = Recruit {
            class: Class::Boss,
            tier: duel.tier,
            habit: duel.ghost,
        };
        let line_ends = game.boss(milestone).line_window_ticks[1];
        Self {
            id: format!("BOSS_{milestone:02}"),
            act: level.act,
            guide: level.guide.clone(),
            audio: level.audio_state.clone(),
            perches: plan.platforms_ring_trial.clone(),
            period: level.hazard.period,
            lava: level.hazard.lava_y,
            pilot_spawn: duel.player_spawn,
            rival_spawns: vec![duel.boss_spawn],
            rings: lifted(&level.rings, &plan.platforms_ring_trial),
            roster: if boss_is_in { vec![boss] } else { vec![] },
            scene: Scene::Lair(Lair {
                milestone,
                duel_starts: plan.transition.unlock_at.max(line_ends + 1),
                entrance: plan.transition.clone(),
                duel,
            }),
        }
    }
    /// The level the data knows it by.
    pub fn level(&self) -> i64 {
        match &self.scene {
            Scene::Room(room) => room.level,
            Scene::Lair(lair) => lair.milestone,
        }
    }
    pub fn as_room(&self) -> Option<&Room> {
        match &self.scene {
            Scene::Room(room) => Some(room),
            Scene::Lair(_) => None,
        }
    }
    pub fn as_lair(&self) -> Option<&Lair> {
        match &self.scene {
            Scene::Lair(lair) => Some(lair),
            Scene::Room(_) => None,
        }
    }

    /// The perches as the flight first finds them.
    fn perches(&self) -> Vec<Perch> {
        let trial = self.as_lair().is_some();
        let fresh = self.perches.iter().map(|plan| {
            let mut perch = Perch {
                id: plan.id.clone(),
                phase: Motion::RingTrial,
                tick: 0,
                rect: plan.rect,
                collidable: true,
            };
            if !trial {
                plan.place(&mut perch, plan.phase_offset, self.period);
            }
            perch
        });
        fresh.collect()
    }
    /// Move a room's perches on by a tick. Those of a lair keep still and
    /// keep the showdown's time instead.
    pub(super) fn sway(&self, world: &mut World) {
        if self.as_lair().is_some() {
            return;
        }
        for perch in &mut world.platforms {
            if let Some(plan) = self.perches.iter().find(|plan| plan.id == perch.id) {
                plan.place(perch, perch.tick + 1, self.period);
            }
        }
    }

    /// The Sparks that count toward the climb: those flown, or all six in a
    /// room whose Sparks only score.
    pub(super) fn rings_flown(&self, objectives: &Objectives) -> usize {
        match self.as_room() {
            Some(room) if room.rings_count => {
                (objectives.ring_mask as u32).count_ones().min(6) as usize
            }
            _ => 6,
        }
    }
    /// How far up the room the pilot has come: the Sparks flown, held to
    /// two ahead of the sixths of its rivals dealt with.
    pub fn headway(&self, objectives: &Objectives) -> usize {
        let all = self.roster.len();
        let sixths = match self.as_room() {
            Some(room) if room.rivals_count && all > 0 => {
                objectives.rivals_met().min(all) * 6 / all
            }
            _ => 6,
        };
        self.rings_flown(objectives).min(sixths + 2)
    }
    /// How many of the rivals may have arrived by now. The first Spark of
    /// a room is flown in peace, and each of the next four lets in a quarter.
    pub(super) fn arrivals(&self, objectives: &Objectives) -> usize {
        match self.as_room() {
            Some(_) => {
                self.roster.len() * self.rings_flown(objectives).min(5).saturating_sub(1) / 4
            }
            None => self.roster.len(),
        }
    }
    /// Where a rival comes in, and where a shy one goes home to: one of the
    /// places level with the Spark the pilot is after.
    pub(super) fn anchor(&self, objectives: &Objectives, index: usize) -> [i64; 2] {
        let anchors = &self.rival_spawns;
        let Some(room) = self.as_room() else {
            return anchors[index % anchors.len()];
        };
        let height = self.rings[self.rings_flown(objectives).min(5)].center[1] - 25;
        let mut nearest: Vec<_> = anchors
            .iter()
            .map(|at| ((at[1] - height).abs(), *at))
            .collect();
        // A stable sort, so places equally far keep their authored order.
        nearest.sort_by_key(|&(far, _)| far);
        let opening = room.opening as usize;
        let least = if index < opening {
            opening.min(anchors.len())
        } else {
            1
        };
        let level = nearest
            .iter()
            .take_while(|&&(far, _)| far <= nearest[0].0 + 20);
        nearest[index % level.count().max(least)].1
    }
}

impl PerchPlan {
    /// Put a perch where it is at a tick of its own clock.
    fn place(&self, perch: &mut Perch, tick: i64, still_period: i64) {
        perch.rect = self.rect;
        perch.collidable = true;
        match self.motion {
            Sway::Still(Still::Static) => {
                perch.phase = Motion::Static;
                perch.tick = tick % still_period.max(1);
            }
            Sway::Sways {
                profile,
                amplitude,
                period,
                dwell,
            } => {
                let period = period.max(2);
                let tick = tick % period;
                let dwell = dwell.min(period / 4 - 1).max(0);
                let half = (period - 2 * dwell) / 2;
                let ease = |age: i64| {
                    let q = (age * 256 / half).clamp(0, 256);
                    q * q * (768 - 2 * q) / 65536
                };
                let q = if tick < half + dwell {
                    ease(tick - dwell)
                } else {
                    256 - ease(tick - half - 2 * dwell)
                };
                let axis = usize::from(profile == Motion::Bob);
                perch.rect[axis] += amplitude * 2 * q / 256 - amplitude;
                perch.phase = profile;
                perch.tick = tick;
            }
        }
    }
    /// How far it strays from its place, across and up and down.
    fn reach(&self) -> (i64, i64) {
        match self.motion {
            Sway::Sways {
                profile: Motion::Bob,
                amplitude,
                ..
            } => (0, amplitude),
            Sway::Sways {
                profile: Motion::Drift | Motion::Shift,
                amplitude,
                ..
            } => (amplitude, 0),
            _ => (0, 0),
        }
    }
}

/// Lift each Spark clear of the whole sweep of every perch, so that none
/// has to move when a perch passes under it.
fn lifted(rings: &[Ring], perches: &[PerchPlan]) -> Vec<Ring> {
    let lift = |ring: &Ring| {
        let (x, radius) = (ring.center[0], ring.radius);
        let mut y = ring.center[1];
        for _ in 0..=perches.len() {
            let before = y;
            for perch in perches {
                let (dx, dy) = perch.reach();
                let [left, top, width, height] = perch.rect;
                if x + radius >= left - dx
                    && x - radius <= left + width + dx
                    && y + radius + 2 > top - dy
                    && y - radius - 2 < top + height + dy
                {
                    y = top - dy - radius - 2;
                }
            }
            if before == y {
                break;
            }
        }
        Ring {
            center: [x, y],
            ..ring.clone()
        }
    };
    rings.iter().map(lift).collect()
}

/// The names a save gives a room's Sparks and rivals: whether each still
/// moves the climb on.
pub(super) fn selection(level: i64, rings_count: bool, rivals_count: bool) -> (String, String) {
    let role = |counts| if counts { "PROGRESSION" } else { "SCORE_ONLY" };
    (
        format!("L{level:02}_{}", role(rings_count)),
        format!("W{level:02}_{}", role(rivals_count)),
    )
}

/// Bring the flight into the room it now belongs in: perches at rest, no
/// rivals, the pilot at the door.
pub(super) fn activate(game: &Campaign, state: &mut State, events: &mut Vec<Event>) {
    let arena = Arena::of(game, state);
    // Every room has safe ground from wall to wall, and nothing lies above it.
    let mut lava = arena.lava.unwrap_or(game.flight.lava_y);
    if arena.as_room().is_some() {
        let [_, top, _, height] = arena.perches[0].rect;
        lava = lava.max(top + height);
    }
    state.world = World {
        content_id: arena.id.clone(),
        platforms: arena.perches(),
        lava_y: lava * UNIT,
    };
    state.actors.clear();
    let trial = arena.as_lair().is_some() && state.boss.phase == Showdown::Rings;
    state.player = Pilot {
        wing: if trial {
            game.flight.wing_max
        } else {
            state.player.wing
        },
        ..Pilot::at(arena.pilot_spawn)
    };
    let goals = &mut state.objectives;
    (goals.route_id, goals.wave_id) = match &arena.scene {
        Scene::Room(room) => selection(room.level, room.rings_count, room.rivals_count),
        Scene::Lair(_) => ("BOSS_RING_MASK".into(), "NONE".into()),
    };
    goals.ring_mask = 0;
    goals.spawn_cursor = 0;
    goals.authorized_actor_ids.clear();
    goals.hostile_clear = false;
    events.push(Event::ArenaActivate {
        content_id: arena.id,
        audio_state: arena.audio,
    });
}
