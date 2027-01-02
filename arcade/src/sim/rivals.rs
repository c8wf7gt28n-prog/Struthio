//! How rivals fly: every class has its nerve, and every manner its own idea of
//! where to go.
use super::physics::{WRAP, short_way};
use super::rng;
use super::rules::*;
use super::state::*;

/// What a rival does this tick.
#[derive(Clone, Copy, Default)]
pub struct Intent {
    pub dir: i64,
    pub flap: bool,
}

/// What a rival has made up its mind to do, and for how long.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Plan {
    /// Ticks it still stands after this one.
    pub window: i64,
    /// Ticks until its wings are ready to beat again.
    pub flap_cooldown: i64,
    pub wants_flap: bool,
    /// Where it steers: -1 to the left, 1 to the right, 0 neither.
    pub dir: i64,
}

/// One tick of a rival: it thinks again when its plan has run out, and beats
/// its wings when it wants to and they are ready.
pub fn fly(state: &mut State, index: usize) -> Intent {
    let mut plan = state.actors[index].plan;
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
    actor.plan = plan;
    Intent { dir: plan.dir, flap }
}

/// A rival this close to the column it makes for does not steer.
const NEAR_ENOUGH: i64 = 2 * PIXEL;
/// A hunting rival thinks again after this many ticks.
const HUNTING_WINDOW: i64 = 4;
/// Any other waits longer, by this much for every tier below the highest.
const WINDOW_PER_TIER: i64 = 3;
/// A rival whose feet are this little above the lava beats its wings, whatever
/// it wanted.
const LAVA_MARGIN_PX: i64 = 24;
/// A mirror is the image of the player about a point this far above it.
const MIRROR_ABOVE_PX: i64 = 40;

fn decide(state: &mut State, index: usize) -> Plan {
    let (player, active) = (state.player.body, state.player.active());
    let mirror_y = player.y - MIRROR_ABOVE_PX * PIXEL;
    let draw = rng::next(&mut state.rng);
    let actor = &mut state.actors[index];
    actor.rng_draws += 1;

    // Where it would like to be, and which way that is.
    let hunting = actor.timer >= STALL_HUNT;
    let manner = if hunting { Manner::Chaser } else { actor.manner };
    let (target_x, target_y) = target(manner, &actor.body, &player, mirror_y);
    let (patience, climb_margin) = match actor.class {
        Class::Bounder => (24, -10),
        Class::Hunter => (12, -2),
        Class::Shadow => (8, 4),
    };
    let dx = short_way(actor.body.x, target_x);
    let mut dir = if dx.abs() > NEAR_ENOUGH { dx.signum() } else { 0 };
    let mut wants_flap = target_y - actor.body.y < climb_margin * PIXEL;

    // Its mood: now and then it turns away, or beats its wings for no reason,
    // and the lower its tier the more often it forgets to steer.
    let mood = draw & 15;
    let turns_away = match actor.class {
        Class::Bounder => mood == 0,
        Class::Hunter => false,
        Class::Shadow => mood & 3 == 0,
    };
    if turns_away {
        dir = -dir;
    }
    wants_flap |= mood == 15;
    if i64::from((draw >> 4) % 6) > actor.tier && !hunting {
        dir = 0;
    }

    // With nobody there it waits, a little above where the player fell.
    if !active {
        dir = 0;
        wants_flap = actor.body.y > mirror_y;
    }
    // And never into the lava.
    let feet = actor.body.y + BIRD.bottom * PIXEL;
    wants_flap |= feet > (LAVA_Y_PX - LAVA_MARGIN_PX) * PIXEL;

    let slower = (HIGHEST_TIER - actor.tier) * WINDOW_PER_TIER;
    let window = if hunting { HUNTING_WINDOW } else { patience + slower };
    Plan { window, flap_cooldown: 0, wants_flap, dir }
}

/// An ambusher and a mirror look this many ticks ahead of the player.
const LOOK_AHEAD: i64 = 4;
/// A shy one, this near the player, makes for a corner this far above it.
const SHY_PX: i64 = 72;
const CORNERS_X_PX: [i64; 2] = [24, 232];
const CORNER_ABOVE_PX: i64 = 70;

/// Where a rival would like to be.
fn target(
    manner: Manner,
    me: &Body,
    player: &Body,
    mirror_y: i64,
) -> (i64, i64) {
    const CENTRE_X: i64 = WRAP / 2;
    let there = (player.x, player.y);
    let ahead =
        (player.x + LOOK_AHEAD * player.vx, player.y + LOOK_AHEAD * player.vy);
    let near = short_way(me.x, player.x).abs() <= SHY_PX * PIXEL
        && (player.y - me.y).abs() <= SHY_PX * PIXEL;
    match manner {
        Manner::Chaser => there,
        Manner::Ambusher => ahead,
        Manner::Mirror => (2 * CENTRE_X - ahead.0, 2 * mirror_y - ahead.1),
        Manner::Shy if near => {
            let corner = CORNERS_X_PX[usize::from(me.x >= CENTRE_X)];
            (
                corner * PIXEL,
                (player.y.div_euclid(PIXEL) - CORNER_ABOVE_PX) * PIXEL,
            )
        }
        Manner::Shy => there,
    }
}
