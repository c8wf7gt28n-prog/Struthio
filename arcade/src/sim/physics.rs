//! Integer physics on a world that wraps every 256 px.
use super::rules::*;
use super::state::{Body, Platform};
use super::tower::*;

pub const WRAP: i64 = 256 * 256;
const SHIFTS: [i64; 3] = [0, -WRAP, WRAP];

/// A box in the world, in subpixels.
#[derive(Clone, Copy)]
pub struct Area {
    pub left: i64,
    pub right: i64,
    pub top: i64,
    pub bottom: i64,
}

impl Area {
    pub fn of(x: i64, y: i64, b: &Bounds) -> Area {
        Area {
            left: x + b.left * 256,
            right: x + b.right * 256,
            top: y + b.top * 256,
            bottom: y + b.bottom * 256,
        }
    }

    pub fn rect([x, y, w, h]: [i64; 4]) -> Area {
        Area {
            left: x * 256,
            right: (x + w) * 256,
            top: y * 256,
            bottom: (y + h) * 256,
        }
    }

    /// The turn round the world, if any, that brings the two into the same
    /// column.
    fn shift_over(&self, other: &Area) -> Option<i64> {
        SHIFTS.into_iter().find(|s| {
            self.left + s < other.right && self.right + s > other.left
        })
    }

    fn shares_column(&self, other: &Area) -> bool {
        self.shift_over(other).is_some()
    }

    pub fn overlaps(&self, other: &Area) -> bool {
        self.bottom > other.top
            && self.top < other.bottom
            && self.shares_column(other)
    }

    /// Its middle is within `radius` px of `centre`.
    pub fn centred_within(&self, centre: [i64; 2], radius: i64) -> bool {
        let dx = short_way(centre[0] * 256, (self.left + self.right) / 2);
        let dy = (self.top + self.bottom) / 2 - centre[1] * 256;
        dx * dx + dy * dy <= (radius * 256).pow(2)
    }
}

/// From one x to another by the shorter way round.
pub fn short_way(from: i64, to: i64) -> i64 {
    let dx = to - from;
    SHIFTS.into_iter().map(|s| dx + s).min_by_key(|d| d.abs()).unwrap_or(dx)
}

/// The island this box stands exactly on.
pub fn standing(
    body: &Body,
    bounds: &Bounds,
    world: &[Platform],
) -> Option<usize> {
    let me = Area::of(body.x, body.y, bounds);
    // Islands are at whole pixels, and a body in the air hardly ever is.
    if me.bottom % 256 != 0 {
        return None;
    }
    world.iter().position(|p| {
        p.rect[1] == me.bottom / 256 && me.shares_column(&Area::rect(p.rect))
    })
}

/// The islands that share a row with the stretch from `top` to `bottom` or
/// touch it, each with its number in the world.
fn islands_beside(
    world: &[Platform],
    top: i64,
    bottom: i64,
) -> impl Iterator<Item = (usize, Area)> {
    let beside = move |p: &Platform| {
        p.rect[1] * 256 <= bottom && (p.rect[1] + p.rect[3]) * 256 >= top
    };
    world
        .iter()
        .enumerate()
        .filter(move |(_, p)| beside(p))
        .map(|(i, p)| (i, Area::rect(p.rect)))
}

/// What a body is made of, for `integrate`.
pub struct Mover<'a> {
    pub bounds: &'a Bounds,
    pub accel: i64,
    pub grounded: Option<usize>,
    pub corner_px: i64,
}

/// Moves a body one tick through the islands. Returns the one it stands on.
pub fn integrate(
    body: &mut Body,
    mover: &Mover,
    world: &[Platform],
) -> Option<usize> {
    let bounds = mover.bounds;
    let max_vx =
        if mover.grounded.is_some() { MAX_GROUND_SPEED } else { MAX_AIR_SPEED };
    body.vx = (body.vx + mover.accel).clamp(-max_vx, max_vx);
    body.vy = if mover.grounded.is_none() || body.vy < 0 {
        (body.vy + GRAVITY).min(MAX_FALL)
    } else {
        0
    };
    let from = *body;
    (body.x, body.y) = ((from.x + from.vx).rem_euclid(WRAP), from.y + from.vy);

    let landed = kept_underfoot(body, mover, world)
        .or_else(|| first_top_crossed(&from, bounds, world));
    if let Some(on) = landed {
        (body.y, body.vy) = ((world[on].rect[1] - bounds.bottom) * 256, 0);
    } else if body.vy < 0 {
        bump_head(body, &from, mover, world);
    }
    let ceiling = (CEILING_Y - bounds.top) * 256;
    if body.y < ceiling {
        body.y = ceiling;
        if body.vy < 0 {
            body.vy = HEAD_BUMP_VY;
        }
    }
    bounce(body, landed, bounds, world);
    landed
}

/// Walking: the island a body stood on, while any of it is still underfoot.
fn kept_underfoot(
    body: &Body,
    mover: &Mover,
    world: &[Platform],
) -> Option<usize> {
    let me = Area::of(body.x, body.y, mover.bounds);
    mover.grounded.filter(|&on| {
        body.vy >= 0 && me.shares_column(&Area::rect(world[on].rect))
    })
}

/// Falling: the island whose top a body moving on from `from` crosses first.
fn first_top_crossed(
    from: &Body,
    bounds: &Bounds,
    world: &[Platform],
) -> Option<usize> {
    if from.vy <= 0 {
        return None;
    }
    let feet = from.y + bounds.bottom * 256;
    let crossed = islands_beside(world, feet, feet + from.vy).filter_map(
        |(i, island)| {
            let fall = island.top - feet;
            let crossing =
                Area::of(from.x + from.vx * fall / from.vy, 0, bounds);
            ((0..=from.vy).contains(&fall) && crossing.shares_column(&island))
                .then_some((fall, i))
        },
    );
    crossed.min().map(|(_, i)| i)
}

/// Rising: a body that came from `from` bumps into the first underside, or
/// slides round its corner.
fn bump_head(body: &mut Body, from: &Body, mover: &Mover, world: &[Platform]) {
    let bounds = mover.bounds;
    let before = Area::of(from.x, from.y, bounds);
    let mut now = Area::of(body.x, body.y, bounds);
    for (_, island) in islands_beside(world, now.top, before.top) {
        if before.top < island.bottom || now.top >= island.bottom {
            continue;
        }
        let Some(shift) = now.shift_over(&island) else { continue };
        let nudge = corner_nudge(
            now.right + shift - island.left,
            island.right - now.left - shift,
            mover.corner_px * 256,
        );
        if nudge == 0 {
            (body.y, body.vy) =
                (island.bottom - bounds.top * 256, HEAD_BUMP_VY);
            return;
        }
        body.x = (body.x + nudge).rem_euclid(WRAP);
        now = Area::of(body.x, body.y, bounds);
    }
}

/// Sideways: a body bounces off whatever is still in its way, but for the
/// island it `landed` on.
fn bounce(
    body: &mut Body,
    landed: Option<usize>,
    bounds: &Bounds,
    world: &[Platform],
) {
    let mut now = Area::of(body.x, body.y, bounds);
    for (i, island) in islands_beside(world, now.top, now.bottom) {
        if landed == Some(i)
            || now.bottom <= island.top
            || now.top >= island.bottom
        {
            continue;
        }
        let Some(shift) = now.shift_over(&island) else { continue };
        if body.vx > 0 {
            body.x =
                (island.left - bounds.right * 256 - shift).rem_euclid(WRAP);
        } else if body.vx < 0 {
            body.x =
                (island.right - bounds.left * 256 - shift).rem_euclid(WRAP);
        }
        body.vx = body.vx * WALL_BOUNCE_PERCENT / 100;
        now = Area::of(body.x, body.y, bounds);
    }
}

/// How far to slide sideways to clear a corner, when it is close enough.
fn corner_nudge(into_left: i64, into_right: i64, reach: i64) -> i64 {
    if into_left <= reach && into_left <= into_right {
        -into_left
    } else if into_right <= reach {
        into_right
    } else {
        0
    }
}

pub fn in_lava(body: &Body, bounds: &Bounds) -> bool {
    body.y + bounds.bottom * 256 >= LAVA_Y_PX * 256
}

impl Motion {
    pub fn offset(self) -> i64 {
        match self {
            Motion::Still => 0,
            Motion::Drift { offset, .. } | Motion::Bob { offset, .. } => offset,
        }
    }
}

/// An island `tick` ticks into its cycle.
pub fn platform_at(island: &Island, tick: i64) -> Platform {
    let (axis, amplitude, period) = match island.motion {
        Motion::Still => return Platform { tick: 0, rect: island.rect },
        Motion::Drift { amplitude, period, .. } => (0, amplitude, period),
        Motion::Bob { amplitude, period, .. } => (1, amplitude, period),
    };
    let (tick, half) = (tick.rem_euclid(period), period / 2);
    let ease = |age: i64| {
        let q = (age * 256 / half).clamp(0, 256);
        q * q * (768 - 2 * q) / 65536
    };
    let q = if tick < half { ease(tick) } else { 256 - ease(tick - half) };
    let mut rect = island.rect;
    rect[axis] += amplitude * 2 * q / 256 - amplitude;
    Platform { tick, rect }
}
