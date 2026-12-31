//! A rival's lives: it shimmers in, flies, is unseated, falls as an egg,
//! hatches and mounts again, until its egg is caught.
use super::{
    event::Event,
    state::{Body, Kind, Life, Rival},
    Fate, Turn,
};

/// How long a rival shimmers before it flies.
const SHIMMER: i64 = 90;
/// None arrives while a pilot who fell is still on the way back.
const RESPAWN: i64 = 84;

impl Turn<'_> {
    pub(super) fn lives(&mut self) {
        let timers = &self.game.timers;
        let room = self.arena.as_room().is_some();
        let fates = std::mem::take(&mut self.fates);
        let rivals = &mut self.state.actors;
        for rival in rivals.iter_mut() {
            let unseated = matches!(
                rival.lifecycle,
                Life::Dismounted | Life::Egg | Life::Hatching | Life::Remounting
            );
            // A save from before falls were marked must not pay for one twice.
            if room && unseated && rival.joust_awarded.is_none() {
                rival.joust_awarded = Some(true);
            }
            if rival.timer != 0 {
                continue;
            }
            let actor = rival.id;
            match rival.lifecycle {
                Life::Spawning => {
                    rival.lifecycle = Life::Mounted;
                    rival.phase = 0;
                    self.events.push(Event::Mount { actor });
                }
                Life::Remounting => {
                    rival.kind = Kind::Rival;
                    rival.body.vx = 0;
                    rival.body.vy = 0;
                    rival.lifecycle = Life::Mounted;
                    rival.phase = 0;
                    self.events.push(Event::Remount { actor });
                }
                // A catch on the very tick an egg would hatch is a catch.
                Life::Egg if !fates.contains(&(actor, Fate::Gone)) => {
                    rival.lifecycle = Life::Hatching;
                    rival.timer = timers.hatching;
                    self.events.push(Event::Hatch { actor });
                }
                Life::Hatching => {
                    rival.lifecycle = Life::Remounting;
                    rival.timer = timers.remounting;
                }
                _ => {}
            }
        }
        for (id, fate) in fates {
            let Some(rival) = rivals.iter_mut().find(|rival| rival.id == id) else {
                continue;
            };
            if rival.lifecycle == Life::Removed {
                continue;
            }
            match fate {
                Fate::Unseated => {
                    rival.lifecycle = Life::Dismounted;
                    rival.kind = Kind::Rider;
                    rival.timer = timers.dismount_minimum;
                }
                Fate::Egg => {
                    rival.lifecycle = Life::Egg;
                    rival.kind = Kind::Egg;
                    rival.timer = timers.egg;
                    rival.body.vx = 0;
                }
                Fate::Gone => rival.lifecycle = Life::Removed,
            }
        }
        rivals.retain(|rival| rival.lifecycle != Life::Removed);
        self.state.objectives.authorized_actor_ids = rivals.iter().map(|rival| rival.id).collect();
        self.spawn();
    }

    fn spawn(&mut self) {
        let Some(room) = self.arena.as_room() else {
            return;
        };
        let k = &self.game.flight;
        let goals = &self.state.objectives;
        let index = goals.spawn_cursor as usize;
        if index >= self.arena.arrivals(goals)
            || self.state.player.invulnerable_ticks > RESPAWN + SHIMMER - 45
        {
            return;
        }
        let rivals = &self.state.actors;
        let about = |rival: &&Rival| {
            matches!(
                rival.lifecycle,
                Life::Spawning | Life::Mounted | Life::Remounting | Life::Hatching
            )
        };
        if rivals.iter().filter(about).count() >= room.max_mounted as usize {
            return;
        }
        // The opening rivals come in together, a little apart. The rest
        // keep the room's beat, each waiting for the one before.
        let opening = index < room.opening as usize;
        let gap = if opening {
            k.wave_intro_ticks - k.opening_stagger_ticks
        } else {
            SHIMMER - room.cadence
        };
        let crowded = |rival: &Rival| rival.lifecycle == Life::Spawning && rival.timer > gap;
        if rivals.last().is_some_and(crowded) || !opening && self.state.sim.tick % room.cadence != 0
        {
            return;
        }
        let recruit = self.arena.roster[index];
        let place = self.arena.anchor(goals, index);
        let first = rivals.is_empty() && index == 0;
        let id = self.state.sim.next_actor_id;
        self.state.sim.next_actor_id += 1;
        self.state.actors.push(Rival {
            id,
            kind: Kind::Rival,
            class: recruit.class,
            ghost: recruit.habit,
            tier: recruit.tier,
            lifecycle: Life::Spawning,
            body: Body::at(place),
            facing: if place[0] < 128 { 1 } else { -1 },
            phase: 0,
            timer: if first || opening {
                k.wave_intro_ticks
            } else {
                SHIMMER
            },
            rng_draws: 0,
            joust_awarded: None,
        });
        self.state.objectives.spawn_cursor += 1;
        self.state.objectives.authorized_actor_ids.push(id);
        self.events.push(Event::Spawn {
            actor: id,
            class: recruit.class,
            habit: recruit.habit,
        });
    }
}
