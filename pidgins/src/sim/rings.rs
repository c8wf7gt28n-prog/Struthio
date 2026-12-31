//! Sparks, which the data and the saves call rings. Those of a room are
//! flown in order, each opened by the rivals beaten so far, and the last
//! clears the room. Those of a trial are flown in any order, against the
//! clock.
use super::{
    arena::Room,
    data::Ring,
    event::Event,
    state::{across, Body, Motion, Showdown, UNIT},
    Turn,
};

/// A trial lasts nineteen seconds.
pub(super) const TRIAL: i64 = 19 * 60;

/// From a Spark's middle to the middle of the pilot's footbox, which lies
/// at (14.5, 19.5) in its picture.
fn offset(pilot: &Body, ring: &Ring) -> (i64, i64) {
    (
        across(UNIT * ring.center[0], pilot.x + 29 * UNIT / 2),
        pilot.y + 39 * UNIT / 2 - UNIT * ring.center[1],
    )
}
fn flown(pilot: &Body, ring: &Ring) -> bool {
    let (dx, dy) = offset(pilot, ring);
    let radius = UNIT * ring.radius;
    dx * dx + dy * dy <= radius * radius
}
/// A trial also takes a Spark that the chest passes through, at the moment
/// the pilot is nearest to it, or at any moment on the last tick.
fn brushed(pilot: &Body, ring: &Ring, last_tick: bool) -> bool {
    let (dx, dy) = offset(pilot, ring);
    let chest = dy - 12 * UNIT;
    let reach = (UNIT * ring.radius).min(10 * UNIT);
    dx * dx + chest * chest <= reach * reach && (dx * pilot.vx + dy * pilot.vy >= 0 || last_tick)
}

impl Turn<'_> {
    pub(super) fn objectives(&mut self) {
        let can_fly = self.can_collect()
            && !matches!(
                self.state.boss.phase,
                Showdown::Transition | Showdown::Duel | Showdown::Clear
            );
        let Some(room) = self.arena.as_room() else {
            if can_fly {
                self.trial_rings();
            }
            return;
        };
        let last_ring = can_fly && self.route_rings(room);
        let goals = &mut self.state.objectives;
        let all = self.arena.roster.len();
        let beaten = !goals.hostile_clear
            && all > 0
            && goals.spawn_cursor as usize == all
            && goals.authorized_actor_ids.is_empty();
        if beaten {
            goals.hostile_clear = true;
            self.events.push(Event::HostileClear {
                progression: room.rivals_count,
            });
        }
        if last_ring || beaten {
            self.climb(last_ring);
        }
    }

    /// The next Spark of the room, if it is open and the pilot is in it.
    /// Says whether it was the last.
    fn route_rings(&mut self, room: &Room) -> bool {
        let arena = self.arena;
        let mask = self.state.objectives.ring_mask;
        let unflown = |ring: &&Ring| mask & (1 << (ring.order - 1)) == 0;
        let Some(next) = arena.rings.iter().find(unflown) else {
            return false;
        };
        // The Spark after the pilot's headway is open, and no other.
        let open = (arena.headway(&self.state.objectives) + 1).min(6);
        if next.order as usize > open || !flown(&self.state.player.body, next) {
            return false;
        }
        self.state.objectives.ring_mask = mask | (1 << (next.order - 1));
        self.score(self.game.flight.ring_score_base * next.order);
        self.events.push(Event::Ring {
            ring_id: next.id.clone(),
            order: next.order,
            progression: room.rings_count,
        });
        if next.order as usize != arena.rings.len() {
            return false;
        }

        // The last Spark sends every rival home, those yet to arrive too.
        let all = arena.roster.len();
        let goals = &mut self.state.objectives;
        let remaining =
            goals.authorized_actor_ids.len() + all.saturating_sub(goals.spawn_cursor as usize);
        goals.ring_mask = 0;
        goals.authorized_actor_ids.clear();
        goals.spawn_cursor = all as i64;
        goals.hostile_clear = true;
        self.state.actors.clear();
        self.fates.clear();
        self.events.push(Event::SparkClear {
            remaining: remaining as i64,
        });
        self.events.push(Event::HostileClear {
            progression: room.rivals_count,
        });
        true
    }

    fn trial_rings(&mut self) {
        let arena = self.arena;
        let milestone = self.state.boss.milestone;
        let last_tick = self.state.world.clock() >= TRIAL;
        for (i, ring) in arena.rings.iter().enumerate() {
            let bit = 1 << i;
            let paid = self.state.boss.rings_mask & bit != 0;
            let pilot = &self.state.player.body;
            if !paid && !flown(pilot, ring) && !brushed(pilot, ring, last_tick) {
                continue;
            }
            // A save may hold a trial half flown and no record of its pay.
            let award = format!("BOSS_SPARK_{milestone}_{i}");
            let ledger = &mut self.state.one_time.course_awards;
            if !ledger.contains(&award) {
                ledger.push(award);
                if !paid {
                    self.score(self.game.flight.ring_score_base);
                }
            }
            if !paid {
                self.state.boss.rings_mask |= bit;
                self.events.push(Event::TrialRing {
                    ring_id: ring.id.clone(),
                    mask: self.state.boss.rings_mask,
                });
            }
        }
        if self.state.boss.rings_mask == self.game.trial_complete {
            self.state.boss.phase = Showdown::Transition;
            for perch in &mut self.state.world.platforms {
                perch.phase = Motion::Transition;
                perch.tick = 0;
            }
            self.entrance_begun = true;
            self.events.push(Event::BossRingsComplete { milestone });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Rules, State};

    /// A Spark of a trial is taken by a chest that comes down through it,
    /// and on the last tick by one going either way. A trial flown again
    /// pays for none of them twice.
    #[test]
    fn a_trial_spark_brushed_on_the_last_tick_is_taken_and_pays_once() {
        let rules = Rules::authored();
        let mut sparks = 0;
        for boss in 0..5 {
            let mut state = rules.challenge(boss);
            let arena = rules.arena(&state);
            let fly = |state: &mut State, vy: i64, clock: i64| {
                state.player.body.vy = vy;
                state.world.set_clock(clock);
                let mut events = Vec::new();
                Turn::new(rules.game(), &arena, state, &mut events).trial_rings();
                events
            };
            for (i, ring) in arena.rings.iter().enumerate() {
                let taken = [Event::TrialRing {
                    ring_id: ring.id.clone(),
                    mask: 1 << i,
                }];
                // The chest is twelve pixels above the middle of the footbox.
                state.player.body.x = ring.center[0] * UNIT - 29 * UNIT / 2;
                state.player.body.y = ring.center[1] * UNIT - 15 * UNIT / 2;
                assert!(fly(&mut state, -300, 0).is_empty());
                assert_eq!(fly(&mut state, 100, 0), taken);
                state.boss.rings_mask = 0;
                assert_eq!(fly(&mut state, -300, TRIAL), taken);
                assert_eq!(state.sim.score, 500 * (i as i64 + 1));
                state.boss.rings_mask = 0;
                sparks += 1;
            }
        }
        assert_eq!(sparks, 15);
    }
}
