//! Integer physics on a world that wraps every 256 px.
use super::rules::*;
use super::state::{Body, Platform};
use super::tower::*;

pub const WRAP: i64 = WORLD_WIDTH * PIXEL;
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
            left: x + b.left * PIXEL,
            right: x + b.right * PIXEL,
            top: y + b.top * PIXEL,
            bottom: y + b.bottom * PIXEL,
        }
    }

    pub fn rect([x, y, w, h]: [i64; 4]) -> Area {
        Area {
            left: x * PIXEL,
            right: (x + w) * PIXEL,
            top: y * PIXEL,
            bottom: (y + h) * PIXEL,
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
        let dx = short_way(centre[0] * PIXEL, (self.left + self.right) / 2);
        let dy = (self.top + self.bottom) / 2 - centre[1] * PIXEL;
        dx * dx + dy * dy <= (radius * PIXEL).pow(2)
    }
}

/// The same column, counted from the seam of the world.
pub fn wrapped(x: i64) -> i64 {
    x.rem_euclid(WRAP)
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
    if me.bottom % PIXEL != 0 {
        return None;
    }
    world.iter().position(|p| {
        p.rect[1] == me.bottom / PIXEL && me.shares_column(&Area::rect(p.rect))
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
        p.rect[1] * PIXEL <= bottom && (p.rect[1] + p.rect[3]) * PIXEL >= top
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
    (body.x, body.y) = (wrapped(from.x + from.vx), from.y + from.vy);

    let landed = kept_underfoot(body, mover, world)
        .or_else(|| first_top_crossed(&from, bounds, world));
    if let Some(on) = landed {
        (body.y, body.vy) = ((world[on].rect[1] - bounds.bottom) * PIXEL, 0);
    } else if body.vy < 0 {
        bump_head(body, &from, mover, world);
    }
    let ceiling = (CEILING_Y - bounds.top) * PIXEL;
    if body.y < ceiling {
        body.y = ceiling;
        if body.vy < 0 {
            body.vy = HEAD_BUMP_VY;
        }
    }
    rebound(body, landed, bounds, world);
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
    let feet = from.y + bounds.bottom * PIXEL;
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
            mover.corner_px * PIXEL,
        );
        if nudge == 0 {
            (body.y, body.vy) =
                (island.bottom - bounds.top * PIXEL, HEAD_BUMP_VY);
            return;
        }
        body.x = wrapped(body.x + nudge);
        now = Area::of(body.x, body.y, bounds);
    }
}

/// Sideways: a body bounces off whatever is still in its way, but for the
/// island it `landed` on.
fn rebound(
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
            body.x = wrapped(island.left - bounds.right * PIXEL - shift);
        } else if body.vx < 0 {
            body.x = wrapped(island.right - bounds.left * PIXEL - shift);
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
    body.y + bounds.bottom * PIXEL >= LAVA_Y_PX * PIXEL
}
