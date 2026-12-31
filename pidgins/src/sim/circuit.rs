//! The climb. A room is done when its last Spark is flown, which also
//! sends its rivals home. Beating every rival first moves only half of the
//! climb on, and the room's Sparks are still to fly.
use super::{
    arena::selection,
    data::{MILESTONES, ROUTE},
    event::{Event, Reason},
    state::{Circuit, Showdown},
    Turn,
};

impl Turn<'_> {
    /// Whether a boss still bars the way at this level.
    fn boss_waits(&self, level: i64) -> bool {
        MILESTONES.contains(&level) && !self.state.boss.cleared.contains(&level)
    }

    /// The rivals of the room are beaten, by lances or by its last Spark.
    pub(super) fn climb(&mut self, last_ring: bool) {
        let Circuit {
            level_cursor: mut level,
            wave_cursor: mut wave,
            level_ready: mut rings_owed,
            wave_ready: mut rivals_owed,
            sync_serial: mut meetings,
        } = self.state.circuit;
        if last_ring {
            // On to the level before the next one of the climb, from where
            // the step below reaches it.
            let next = ROUTE.into_iter().find(|&next| next > level.min(wave));
            level = next.unwrap_or(29) - 1;
            wave = level;
            rings_owed = false;
            rivals_owed = false;
        }
        if wave > level && self.boss_waits(wave) {
            // The rivals are a level ahead, at a boss's door, and stay there.
            self.events.push(Event::WaveScoreOnly);
            return;
        }
        debug_assert!(
            (level - wave).abs() <= 1,
            "the halves of the climb are a level apart at most"
        );
        debug_assert!(
            self.state.boss.phase == Showdown::None,
            "no room is cleared while a boss is met"
        );

        let (was_level, was_wave) = (level, wave);
        let mut steps = Vec::new();
        if last_ring {
            level += 1;
            steps.push(Event::LevelCommit);
        }
        if was_wave <= was_level {
            wave += 1;
            steps.push(Event::WaveCommit);
        } else {
            rivals_owed = true;
            steps.push(Event::WaveReady);
        }
        let boss = level == wave && self.boss_waits(level);
        if boss {
            // Nothing is owed at a boss's door. A save may say otherwise.
            rings_owed = false;
            rivals_owed = false;
            let showdown = &mut self.state.boss;
            showdown.milestone = level;
            showdown.phase = Showdown::Rings;
            showdown.rings_mask = 0;
            showdown.refill_consumed = false;
            showdown.hits = 0;
            showdown.hurt = 0;
            steps.push(Event::BossEnter);
        } else if level == wave && (was_level != was_wave || last_ring) {
            // The two halves meet: a little score and a little wind.
            self.score(500);
            let wing = &mut self.state.player.wing;
            *wing = (*wing + 4).min(64);
            meetings += 1;
            steps.push(Event::CircuitSync);
            // A save may hold Sparks flown a level ahead and still owed.
            if rings_owed {
                rings_owed = false;
                level += 1;
                steps.push(Event::LevelReadyCommit);
            }
        }
        self.state.circuit = Circuit {
            level_cursor: level,
            wave_cursor: wave,
            level_ready: rings_owed,
            wave_ready: rivals_owed,
            sync_serial: meetings,
        };
        self.events.extend(steps);
        let room = level.min(wave);
        if boss {
            self.arrival = Some(Reason::BossEnter);
        } else if self.state.world.content_id != format!("L{room:02}") {
            self.arrival = Some(Reason::ArenaActivate);
        } else {
            let goals = &mut self.state.objectives;
            (goals.route_id, goals.wave_id) = selection(room, level <= wave, wave <= level);
        }
        self.events
            .push(Event::Checkpoint(Reason::CircuitTransaction));
    }
}
