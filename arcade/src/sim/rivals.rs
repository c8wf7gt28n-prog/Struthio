//! How rivals fly: every class has its nerve, every ghost its idea of where to
//! go.
use super::physics::short_way;
use super::rng;
use super::rules::*;
use super::state::*;

/// What a rival does this tick.
#[derive(Clone, Copy, Default)]
pub struct Intent {
    pub dir: i64,
    pub flap: bool,
}

/// A decision and how long it stands, packed into `Actor::phase`.
#[derive(Clone, Copy)]
pub struct Plan {
    /// Ticks until it thinks again.
    window: i64,
    pub flap_cooldown: i64,
    wants_flap: bool,
    dir: i64,
}

impl Plan {
    pub fn unpack(phase: i64) -> Plan {
        Plan {
            window: phase >> 7,
            flap_cooldown: (phase >> 3) & 15,
            wants_flap: phase & 4 != 0,
            dir: [0, -1, 1, 0][(phase & 3) as usize],
        }
    }

    fn pack(self) -> i64 {
        let dir = match self.dir {
            -1 => 1,
            1 => 2,
            _ => 0,
        };
        (self.window << 7)
            | (self.flap_cooldown << 3)
            | (i64::from(self.wants_flap) << 2)
            | dir
    }
}

pub fn fly(state: &mut State, index: usize) -> Intent {
    let mut plan = Plan::unpack(state.actors[index].phase);
    if plan.window == 0 {
        plan = decide(state, index);
    } else {
        plan.window -= 1;
    }
    let actor = &mut state.actors[index];
    let flap = plan.wants_flap && plan.flap_cooldown == 0;
    if flap {
        plan.flap_cooldown = actor.class.flap_period();
    } else {
        plan.flap_cooldown = (plan.flap_cooldown - 1).max(0);
    }
    actor.phase = plan.pack();
    Intent { dir: plan.dir, flap }
}

fn decide(state: &mut State, index: usize) -> Plan {
    let (player, active) = (state.player.body, state.player.active());
    // A little above the player: where a lance wants to be.
    let centre_y = player.y - 40 * 256;
    let actor = &mut state.actors[index];
    let hunting = actor.timer >= STALL_HUNT;
    let draw = rng::next(&mut state.rng);
    actor.rng_draws += 1;

    let (patience, climb_margin) = match actor.class {
        Class::Bounder => (24, -10),
        Class::Hunter => (12, -2),
        Class::Shadow => (8, 4),
    };
    let ghost = if hunting { Ghost::Blinky } else { actor.ghost };
    let (target_x, target_y) = target(ghost, &actor.body, &player, centre_y);
    let dx = short_way(actor.body.x, target_x);
    let mut dir = if dx.abs() > 512 { dx.signum() } else { 0 };
    let mut wants_flap = target_y - actor.body.y < climb_margin * 256;

    let mood = draw & 15;
    let second_thoughts = match actor.class {
        Class::Bounder => mood == 0,
        Class::Hunter => false,
        Class::Shadow => mood & 3 == 0,
    };
    if second_thoughts {
        dir = -dir;
    }
    wants_flap |= mood == 15;
    if i64::from((draw >> 4) % 6) > actor.tier && !hunting {
        dir = 0;
    }
    if !active {
        dir = 0;
        wants_flap = actor.body.y > centre_y;
    }
    // Never into the lava.
    wants_flap |= actor.body.y + 25 * 256 > (LAVA_Y_PX - 24) * 256;
    let window =
        if hunting { 4 } else { (patience + (5 - actor.tier) * 3).max(4) };
    Plan { window, flap_cooldown: 0, wants_flap, dir }
}

fn target(ghost: Ghost, me: &Body, player: &Body, centre_y: i64) -> (i64, i64) {
    const CENTRE_X: i64 = 128 * 256;
    const SHY_RADIUS: i64 = 72 * 256;
    let ahead = (player.x + 4 * player.vx, player.y + 4 * player.vy);
    match ghost {
        Ghost::Blinky => (player.x, player.y),
        Ghost::Pinky => ahead,
        Ghost::Inky => (2 * CENTRE_X - ahead.0, 2 * centre_y - ahead.1),
        Ghost::Clyde => {
            let near = short_way(me.x, player.x).abs() <= SHY_RADIUS
                && (player.y - me.y).abs() <= SHY_RADIUS;
            if !near {
                return (player.x, player.y);
            }
            let corner = if me.x < CENTRE_X { 24 } else { 232 };
            (corner * 256, (player.y.div_euclid(256) - 70) * 256)
        }
    }
}
