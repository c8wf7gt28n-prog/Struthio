//! Meeting a boss: the trial's clock, the boss's entrance, the duel's clock,
//! and what a tick's falls and victories lead to.
use super::{
    arena,
    event::{Event, Reason},
    film,
    flight::GROUND,
    rings::TRIAL,
    state::{Body, Class, Kind, Life, Motion, Pilot, Rival, Shell, Showdown},
    Turn,
};

impl Turn<'_> {
    /// Move the showdown's clock on, and with it the boss's entrance.
    pub(super) fn showdown(&mut self) {
        let Some(lair) = self.arena.as_lair() else {
            return;
        };
        // The tick that flies the last Spark of a trial is not counted twice.
        if self.entrance_begun {
            return;
        }
        let phase = self.state.boss.phase;
        let runs = match phase {
            Showdown::Rings => self.can_collect(),
            Showdown::Transition => true,
            // A duel waits while its boss reels.
            Showdown::Duel => self.state.boss.hurt == 0,
            Showdown::None | Showdown::Clear => false,
        };
        if !runs {
            return;
        }
        let t = self.state.world.clock() + 1;
        self.state.world.set_clock(t);
        if phase == Showdown::Rings && t >= TRIAL {
            // Out of time: the trial begins again, at no cost but the time.
            self.state.boss.rings_mask = 0;
            self.state.player.wing = self.game.flight.wing_max;
            arena::activate(self.game, self.state, self.events);
            let milestone = self.state.boss.milestone;
            self.events.push(Event::BossTrialTimeout { milestone });
            self.events.push(Event::Checkpoint(Reason::BossTrialRetry));
        }
        if phase != Showdown::Transition {
            return;
        }
        let (plan, duel) = (&lair.entrance, &lair.duel);
        let state = &mut *self.state;
        if t == plan.remove_platforms_at {
            for perch in state
                .world
                .platforms
                .iter_mut()
                .filter(|perch| perch.id != GROUND)
            {
                perch.collidable = false;
                perch.phase = Motion::Removed;
            }
            self.events
                .push(Event::BossPlatformsRemoved { phase_tick: t });
        }
        if t == plan.restore_ground_at {
            if let Some(ground) = state
                .world
                .platforms
                .iter_mut()
                .find(|perch| perch.id == GROUND)
            {
                ground.collidable = true;
                ground.phase = Motion::DuelGround;
            }
            self.events
                .push(Event::BossGroundRestored { phase_tick: t });
        }
        if t == plan.place_actors_at {
            state.player = Pilot {
                wing: state.player.wing,
                ..Pilot::at(duel.player_spawn)
            };
            let id = state.sim.next_actor_id;
            state.sim.next_actor_id += 1;
            state.actors = vec![Rival {
                id,
                kind: Kind::Rival,
                class: Class::Boss,
                ghost: duel.ghost,
                tier: duel.tier,
                lifecycle: Life::Mounted,
                body: Body::at(duel.boss_spawn),
                facing: -1,
                phase: 0,
                timer: 0,
                rng_draws: 0,
                joust_awarded: None,
            }];
            state.objectives.authorized_actor_ids = vec![id];
            state.objectives.spawn_cursor = 1;
            state.boss.hits = 0;
            state.boss.hurt = 0;
            self.events.push(Event::BossActorsPlaced {
                phase_tick: t,
                actor: id,
            });
        }
        if t >= lair.duel_starts {
            state.boss.phase = Showdown::Duel;
            if !state.boss.refill_consumed {
                state.boss.refill_consumed = true;
                state.player.wing = duel.wing_refill;
                self.events.push(Event::WingRefill {
                    wing: duel.wing_refill,
                });
            }
            self.events.push(Event::BossDuelUnlock { phase_tick: t });
            self.events.push(Event::Checkpoint(Reason::BossDuel));
        }
    }

    /// Where the tick's falls and victories lead.
    pub(super) fn transitions(&mut self) {
        if self.out_of_lives {
            self.state.sim.shell = Shell::Gameover;
            self.events.push(Event::Gameover);
            self.events.push(Event::Checkpoint(Reason::Gameover));
            return;
        }
        if self.fell {
            self.events.push(Event::RespawnScheduled);
            self.events.push(Event::Checkpoint(Reason::Death));
        }
        if self.boss_beaten {
            let milestone = self.state.boss.milestone;
            self.state.boss.phase = Showdown::Clear;
            if !self.state.boss.cleared.contains(&milestone) {
                self.state.boss.cleared.push(milestone);
            }
            // A boss pays its bounty once, however often it is beaten.
            if !self.state.one_time.boss_rewards.contains(&milestone) {
                self.state.one_time.boss_rewards.push(milestone);
                self.score(self.game.flight.course_bonus_base);
            }
            self.events.push(Event::BossClear { milestone });
            film::enter(self.state, milestone, self.events);
            self.events.push(Event::Checkpoint(Reason::BossClear));
            return;
        }
        if let Some(reason) = self.arrival {
            arena::activate(self.game, self.state, self.events);
            self.events.push(Event::Checkpoint(reason));
        }
    }
}
