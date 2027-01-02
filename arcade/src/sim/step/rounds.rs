//! Rings, rounds, and the end of a tick.
use super::jousts::joust_value;
use super::*;

impl Tick<'_> {
    pub(super) fn open_round(&mut self, input: &Input) {
        let climb = &mut self.state.climb;
        if climb.hold > 0 {
            self.locked = true;
            climb.hold -= 1;
            if climb.hold == 0 {
                self.next_round();
            }
            return;
        }
        // Nobody comes until the player has moved.
        if !climb.go && self.state.player.active() && input.acts() {
            climb.go = true;
            climb.cooldown = FIRST_ARRIVAL;
            self.events.push(Event::Go { round: climb.round });
        }
    }

    fn next_round(&mut self) {
        let s = &mut *self.state;
        s.climb = Climb::round(s.climb.round + 1, s.climb.kills);
        s.player = Player::at(spawn_point(GROUND));
        s.player.invulnerable = RESPAWN_HIDDEN + ROUND_SWEEP + SHIMMER;
        s.actors.clear();
        s.clean = true;
        s.egg_chain = 0;
        self.events.push(Event::RoundStart { round: s.climb.round });
        self.events.push(Event::Checkpoint(Checkpoint::RoundStart));
    }

    /// Six rings in any order open the gold ring at the moon.
    pub(super) fn rings(&mut self) {
        if !self.playing() {
            return;
        }
        let me = self.state.player.area();
        let reach = RING_RADIUS + RING_SLACK_PX;
        for (i, centre) in self.rules.rings.iter().enumerate() {
            let taken = self.state.climb.ring_mask & (1 << i) != 0;
            if !taken && me.centred_within(*centre, reach) {
                self.take_ring(i);
            }
        }
        // With all six, whether or not a save says the gold ring was taken
        // already.
        let open = self.state.climb.rings_taken() == 6;
        if open && me.centred_within(GOLD_RING, reach) {
            self.take_gold_ring();
        }
    }

    fn take_ring(&mut self, i: usize) {
        let climb = &mut self.state.climb;
        climb.ring_mask |= 1 << i;
        climb.mercy = 0;
        let (order, count) = (i as i64 + 1, climb.rings_taken());
        self.award(Award::Ring { order }, RING_SCORE);
        self.events.push(Event::Ring { order, count });
        if count == 6 {
            let round = self.state.climb.round;
            self.events.push(Event::GoldRingOpen { round });
        }
    }

    /// Every rival is destroyed and the round is won.
    fn take_gold_ring(&mut self) {
        let mut blasted = 0;
        for a in std::mem::take(&mut self.state.actors) {
            let Actor {
                id: actor, class, tier, body: Body { x, y, .. }, ..
            } = a;
            let armed = a.armed();
            let amount = if armed { joust_value(class, tier) } else { 0 };
            if armed {
                blasted += 1;
                self.award(Award::Blast { class }, amount);
            }
            self.events.push(Event::Blast {
                actor,
                class,
                x,
                y,
                armed,
                amount,
            });
        }
        let climb = &mut self.state.climb;
        climb.kills += blasted;
        climb.ring_mask |= GOLD_TAKEN;
        climb.hold = ROUND_CLEAR_HOLD;
        self.events.push(Event::GoldRing);
        let (round, clean) = (climb.round, self.state.clean);
        if clean {
            self.award(Award::CleanRound, CLEAN_ROUND_BONUS);
        }
        self.award(Award::RoundClear { round }, self.rules.clear_bonus);
        self.events.push(Event::RoundClear { round, blasted, clean });
        self.events.push(Event::Checkpoint(Checkpoint::RoundClear));
    }

    /// What the tick adds up to: the kills, the island to come back to, and
    /// whether that was the last life.
    pub(super) fn close(&mut self) {
        let won = |event: &&Event| matches!(event, Event::JoustWin { .. });
        let wins = self.events.iter().filter(won).count() as i64;
        let climb = &mut self.state.climb;
        climb.kills += wins;
        if wins > 0 {
            climb.cooldown = climb.cooldown.max(self.rules.replace_delay);
        }
        self.remember_island();
        if self.died {
            let (end, moment) = if self.state.lives == 0 {
                self.state.shell = Shell::GameOver;
                (Event::GameOver, Checkpoint::GameOver)
            } else {
                (Event::RespawnScheduled, Checkpoint::Death)
            };
            self.events.push(end);
            self.events.push(Event::Checkpoint(moment));
        }
    }

    /// The last still island the player stood on is where it comes back to
    /// after a death.
    fn remember_island(&mut self) {
        let Some(island) = self.state.player.grounded else { return };
        let climb = &mut self.state.climb;
        if ISLANDS[island].swing.is_none() && island != climb.check {
            climb.check = island;
            self.events.push(Event::Check { island });
        }
    }
}
