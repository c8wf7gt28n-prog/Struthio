//! Glimpses: what is seen of a rider at one moment, and all that the gait is
//! told.
//!
//! Most of it stands in the state. Two things are seen by looking ahead: the
//! island a falling bird is about to come down on, and the enemy in front of a
//! lance.
use crate::sim::State;
use crate::sim::physics::{Area, WRAP, short_way, standing};
use crate::sim::rules::{BIRD, FLAP_COOLDOWN, PIXEL};
use crate::sim::state::{Actor, Body, Lava, Life, PLAYER, Platform};

/// What is seen of one rider.
#[derive(Clone, Copy)]
pub struct Glimpse {
    /// Its number among the riders.
    pub id: i64,
    pub tick: i64,
    pub body: Body,
    pub facing: i64,
    pub grounded: bool,
    /// When its wings began to beat, until they are ready to beat again.
    pub beat: Option<i64>,
    /// When it landed where it stands: the rules keep count for the player
    /// alone.
    pub landed: Option<i64>,
    /// How far its feet are above the island it is coming down on, in
    /// subpixels.
    pub landing_gap: Option<i64>,
    /// Its lance is levelled at an enemy.
    pub jousting: bool,
    /// Its lance has clashed with another since the last glimpse of it: told of
    /// the player alone.
    pub hurt: bool,
    /// It sinks in the lava: nobody but the player does.
    pub sinking: bool,
}

/// A glimpse of everybody in sight: the player, unless it is between lives, and
/// every rival that is mounted.
pub fn glimpses(state: &State, hurt: bool) -> impl Iterator<Item = Glimpse> {
    let player = state.player.active().then(|| of_the_player(state, hurt));
    let rivals = mounted(state).map(|rival| of_a_rival(rival, state));
    player.into_iter().chain(rivals)
}

fn mounted(state: &State) -> impl Iterator<Item = &Actor> {
    state.actors.iter().filter(|actor| actor.life == Life::Mounted)
}

fn of_the_player(state: &State, hurt: bool) -> Glimpse {
    let player = &state.player;
    let (tick, body, facing) = (state.tick, player.body, player.facing);
    let stood = player.footing_ticks;
    Glimpse {
        id: PLAYER,
        tick,
        body,
        facing,
        grounded: player.grounded.is_some(),
        beat: (player.since_beat < FLAP_COOLDOWN)
            .then(|| tick - player.since_beat),
        landed: (stood > 0).then(|| tick - stood + 1),
        landing_gap: landing_gap(&body, &state.platforms),
        jousting: mounted(state)
            .any(|rival| is_levelled(&body, facing, &rival.body)),
        hurt,
        sinking: player.lava == Lava::Sink,
    }
}

fn of_a_rival(rival: &Actor, state: &State) -> Glimpse {
    let (tick, body, facing) = (state.tick, rival.body, rival.facing);
    let (cooldown, period) =
        (rival.plan.flap_cooldown, rival.class.flap_period());
    Glimpse {
        id: rival.id,
        tick,
        body,
        facing,
        grounded: standing(&body, &BIRD, &state.platforms).is_some(),
        beat: begun(tick, cooldown, period),
        landed: None,
        landing_gap: landing_gap(&body, &state.platforms),
        jousting: is_levelled(&body, facing, &state.player.body),
        hurt: false,
        sinking: false,
    }
}

/// When a wing beat began whose wings will be ready again in `cooldown` ticks,
/// of the `period` that takes.
fn begun(tick: i64, cooldown: i64, period: i64) -> Option<i64> {
    (cooldown > 0).then(|| tick - (period - cooldown))
}

/// A lance is levelled at an enemy this close ahead...
const LANCE_REACH: i64 = 40 * PIXEL;
/// ...and no further below than this.
const LANCE_DROP: i64 = 30 * PIXEL;

/// Whether a rider that faces this way has its enemy before its lance: close
/// ahead, and level with it or a little below.
fn is_levelled(rider: &Body, facing: i64, enemy: &Body) -> bool {
    let ahead = short_way(rider.x, enemy.x) * facing;
    (1..LANCE_REACH).contains(&ahead)
        && (0..LANCE_DROP).contains(&(enemy.y - rider.y))
}

/// The feet reach for an island from this far above it.
pub const LANDING_REACH: i64 = 30 * PIXEL;
/// A landing is foreseen by so many ticks at most...
const LANDING_LEAD_TICKS: f64 = 12.0;
/// ...and by as many as it takes at this speed, in subpixels a tick, if a bird
/// falls more slowly.
const SLOWEST_FALL: i64 = 64;

/// How far above an island the feet of a falling bird are, if it will come down
/// on one and is within reach of it.
fn landing_gap(body: &Body, islands: &[Platform]) -> Option<i64> {
    if body.vy <= 0 {
        return None;
    }
    let feet = body.y + BIRD.bottom * PIXEL;
    let gaps = islands.iter().filter_map(|island| {
        let island = Area::rect(island.rect);
        let gap = island.top - feet;
        ((0..LANDING_REACH).contains(&gap) && comes_down_on(body, &island, gap))
            .then_some(gap)
    });
    gaps.min()
}

/// Whether an island will be under a bird when it has fallen so far: where it
/// is now does not matter.
fn comes_down_on(body: &Body, island: &Area, gap: i64) -> bool {
    let fall = body.vy.max(SLOWEST_FALL);
    let ticks = (gap as f64 / fall as f64).min(LANDING_LEAD_TICKS);
    let x = body.x as f64 + body.vx as f64 * ticks;
    let [left, right] =
        [BIRD.left, BIRD.right].map(|edge| x + (edge * PIXEL) as f64);
    [0, -WRAP, WRAP].map(|turn| turn as f64).iter().any(|turn| {
        left + turn < island.right as f64 && right + turn > island.left as f64
    })
}
