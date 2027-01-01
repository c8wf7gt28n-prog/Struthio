//! What each rival means to do this tick. A rival makes up its mind once in
//! a while, on one roll of the dice, and that roll is spent even when a
//! boss's charge or stagger overrules it.
use super::{
    arena::{Arena, Lair},
    data::Flight,
    event::{Event, Lunge},
    state::{
        across, Boss, Class, Dice, Habit, Life, Objectives, Pilot, Rival, Showdown, State, World,
        UNIT, WIDTH,
    },
    Turn,
};

#[derive(Clone, Copy, Default)]
pub(super) struct Wish {
    /// Left, right, or neither.
    pub dir: i64,
    pub flap: bool,
    pub brake: bool,
}

impl Dice {
    /// The next roll. The dice are saved with the flight, so that a flight
    /// resumed goes on as it would have.
    fn roll(&mut self) -> u32 {
        let mut x = self.gameplay_state;
        if x == 0 {
            x = 0x6d2b_79f5;
        }
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.gameplay_state = x;
        x
    }
}

/// The round a boss fights by, over and over, in ticks.
#[derive(Clone, Copy)]
pub struct Round {
    /// It scouts, winds up where it stands, charges the way it faced, and
    /// gets its breath back.
    pub parts: [i64; 4],
    /// The ticks between its wing beats in a charge.
    wing_rest: i64,
}
impl Round {
    /// Each act of the climb quickens the round.
    pub fn of_act(act: i64) -> Self {
        const ROUNDS: [([i64; 4], i64); 5] = [
            ([60, 24, 36, 54], 10),
            ([42, 22, 40, 48], 9),
            ([32, 26, 34, 50], 10),
            ([32, 22, 42, 44], 8),
            ([24, 20, 46, 40], 8),
        ];
        let (parts, wing_rest) = ROUNDS[(act - 1).clamp(0, 4) as usize];
        Self { parts, wing_rest }
    }
}

/// What a rival can see of the flight.
struct Sight<'a> {
    flight: &'a Flight,
    arena: &'a Arena,
    pilot: &'a Pilot,
    world: &'a World,
    goals: &'a Objectives,
    boss: &'a Boss,
}

impl Sight<'_> {
    fn decide(&self, dice: &mut Dice, rival: &mut Rival) -> Wish {
        // A boss flies as the breed it was before it rose.
        let breed = match (rival.class, self.arena.as_lair()) {
            (Class::Boss, Some(lair)) => lair.duel.boss_class,
            (class, _) => class,
        };
        // How long a decision stands, how soon it may beat again, and how
        // far below its mark it lets itself sink.
        let (patience, rest, sink) = match breed {
            Class::Dawdler => (24, 10, -10),
            Class::Cruiser => (12, 8, -2),
            Class::Swooper | Class::Boss => (8, 8, 4),
        };
        let mut window = rival.phase >> 7;
        let mut cooldown = (rival.phase >> 3) & 15;
        let mut climbing = rival.phase & 4 != 0;
        let mut dir = [0, -1, 1, 0][(rival.phase & 3) as usize];
        if window == 0 {
            let roll = i64::from(dice.roll());
            let (px, py) = (self.pilot.body.x, self.pilot.body.y);
            let (x, y) = (rival.body.x, rival.body.y);
            let tier = rival.tier.max(0);
            // A rival left flying too long drops its habit and hunts.
            let hunting = rival.timer >= self.flight.stall_hunt_ticks;
            window = if hunting {
                4
            } else {
                (patience + (5 - tier) * 3).max(4)
            };
            let ahead = (px + 4 * self.pilot.body.vx, py + 4 * self.pilot.body.vy);
            let near = across(x, px).abs() <= 72 * UNIT && (py - y).abs() <= 72 * UNIT;
            let (tx, ty) = match if hunting { Habit::Chase } else { rival.habit } {
                Habit::Ambush => ahead,
                Habit::Mirror => (WIDTH - ahead.0, 384 * UNIT - ahead.1),
                Habit::Shy if near => {
                    let [cx, cy] = self
                        .arena
                        .anchor(self.goals, (rival.id as usize).saturating_sub(1));
                    (cx * UNIT, cy * UNIT)
                }
                Habit::Chase | Habit::Shy => (px, py),
            };
            let dx = across(x, tx);
            dir = if dx.abs() > 2 * UNIT { dx.signum() } else { 0 };
            climbing = ty - y < sink * UNIT || roll & 15 == 15;
            let flinches = match breed {
                Class::Dawdler => roll & 15 == 0,
                Class::Swooper => roll & 3 == 0,
                _ => false,
            };
            if flinches {
                dir = -dir;
            }
            // The lower its tier, the oftener it only drifts.
            if (roll >> 4) % 6 > tier && !hunting {
                dir = 0;
            }
            if !self.pilot.flies() {
                dir = 0;
                climbing = y > 192 * UNIT;
            }
            climbing |= y + 49 * UNIT > self.world.lava_y;
            cooldown = 0;
            rival.rng_draws += 1;
        } else {
            window -= 1;
        }
        let flap = climbing && cooldown == 0;
        cooldown = if flap { rest } else { (cooldown - 1).max(0) };
        let lean = match dir {
            -1 => 1,
            1 => 2,
            _ => 0,
        };
        rival.phase = (window << 7) | (cooldown << 3) | (i64::from(climbing) << 2) | lean;
        Wish {
            dir,
            flap,
            brake: false,
        }
    }

    /// A boss scouts, winds up where it stands, charges the way it faced,
    /// and rests. Each act of the climb quickens the round. A boss that has
    /// just been struck only backs away.
    fn charge(&self, lair: &Lair, boss: &mut Rival, wish: &mut Wish, events: &mut Vec<Event>) {
        let (x, y) = (boss.body.x, boss.body.y);
        let toward = if across(x, self.pilot.body.x) >= 0 {
            1
        } else {
            -1
        };
        let hurt = self.boss.hurt;
        if hurt > 0 {
            wish.dir = -toward;
            wish.flap = hurt % 8 == 0 && y > 140 * UNIT;
            return;
        }
        if self.boss.phase != Showdown::Duel || !self.pilot.flies() {
            return;
        }
        let round = Round::of_act(self.arena.act);
        let [scout, windup, commit, _] = round.parts;
        let rest = round.wing_rest;
        let elapsed = (self.world.clock() - lair.duel_starts).max(0);
        let beat = elapsed % round.parts.iter().sum::<i64>() - scout;
        if beat < 0 {
            return;
        }
        let lunge = |boss: &Rival| Lunge {
            actor: boss.id,
            milestone: self.boss.milestone,
            x: x / UNIT + 14,
            y: y / UNIT + 14,
            direction: boss.facing,
        };
        if beat < windup {
            if beat == 0 {
                boss.facing = toward;
                events.push(Event::BossWindup(lunge(boss)));
            }
            wish.dir = 0;
            wish.brake = true;
            wish.flap = y > 260 * UNIT && beat % 12 == 0;
        } else if beat < windup + commit {
            if beat == windup {
                events.push(Event::BossCommit(lunge(boss)));
            }
            wish.dir = boss.facing;
            let height = (self.pilot.body.y - 12 * UNIT).clamp(72 * UNIT, 280 * UNIT);
            wish.flap = y > height && (beat - windup) % rest == 0;
        } else {
            wish.dir = 0;
            wish.flap = false;
        }
    }
}

impl Turn<'_> {
    /// One wish for each rival, in their order. Only those in flight have any.
    pub(super) fn wishes(&mut self) -> Vec<Wish> {
        let State {
            actors,
            rng,
            player,
            world,
            objectives,
            boss,
            ..
        } = &mut *self.state;
        let sight = Sight {
            flight: &self.game.flight,
            arena: self.arena,
            pilot: player,
            world,
            goals: objectives,
            boss,
        };
        let mut wishes = Vec::with_capacity(actors.len());
        for rival in actors {
            let mut wish = Wish::default();
            if rival.lifecycle == Life::Mounted {
                wish = sight.decide(rng, rival);
                if let (Class::Boss, Some(lair)) = (rival.class, self.arena.as_lair()) {
                    sight.charge(lair, rival, &mut wish, self.events);
                }
            }
            wishes.push(wish);
        }
        wishes
    }
}
