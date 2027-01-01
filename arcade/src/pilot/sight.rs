//! What the pilot sees: the tower read as a player reads the screen, in whole
//! pixels, on a world that wraps every 256.
use crate::sim::State;
use crate::sim::physics::WRAP;
use crate::sim::rules::BIRD;
use crate::sim::state::{Body, Platform, Side};
use crate::sim::tower::{CEILING_Y, GOLD_RING, GROUND};

/// A place in the tower. Birds, riders and eggs are all placed by the middle
/// of the bird that would stand where they are, so two on one spot touch.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) struct Spot {
    pub x: i64,
    pub y: i64,
}

const WORLD_WIDTH_PX: i64 = WRAP / 256;
/// The middle of a bird, from the corner its body is placed by; and from there,
/// how far it is up to its head and down to its feet.
const MIDDLE_X: i64 = (BIRD.left + BIRD.right) / 2;
const MIDDLE_Y: i64 = (BIRD.top + BIRD.bottom) / 2;
const HEAD_PX: i64 = MIDDLE_Y - BIRD.top;
const FEET_PX: i64 = BIRD.bottom - MIDDLE_Y;
/// What a pixel of flying costs: across is cheap, height is not.
const ACROSS_COST: i64 = 2;
const HEIGHT_COST: i64 = 3;

impl Spot {
    pub fn of(body: &Body) -> Spot {
        Spot {
            x: body.x.div_euclid(256) + MIDDLE_X,
            y: body.y.div_euclid(256) + MIDDLE_Y,
        }
    }

    /// Pixels to the right from here to there by the shorter way round
    /// (negative: to the left).
    pub fn across(self, to: Spot) -> i64 {
        const HALF: i64 = WORLD_WIDTH_PX / 2;
        (to.x - self.x + HALF).rem_euclid(WORLD_WIDTH_PX) - HALF
    }

    /// Pixels down from here to there (negative: it is above).
    pub fn below(self, to: Spot) -> i64 {
        to.y - self.y
    }

    pub fn distance(self, to: Spot) -> i64 {
        self.across(to).abs() + self.below(to).abs()
    }

    /// How much flying it is from here to there.
    fn effort(self, to: Spot) -> i64 {
        ACROSS_COST * self.across(to).abs() + HEIGHT_COST * self.below(to).abs()
    }

    /// The spot this far to the right and this far down.
    pub fn moved(self, across: i64, down: i64) -> Spot {
        let x = (self.x + across).rem_euclid(WORLD_WIDTH_PX);
        Spot { x, y: self.y + down }
    }
}

/// The gold ring once it is open; until then, of the rings not yet taken, the
/// one that takes the least flying.
pub(super) fn next_ring(state: &State, me: Spot) -> Spot {
    let spot = |[x, y]: [i64; 2]| Spot { x, y };
    let taken = |ring: usize| state.climb.ring_mask & (1 << ring) != 0;
    let rings = state.rules().rings.iter().enumerate();
    rings
        .filter(|(ring, _)| !taken(*ring))
        .map(|(_, centre)| spot(*centre))
        .min_by_key(|ring| me.effort(*ring))
        .unwrap_or(spot(GOLD_RING))
}

/// An island as it lies from the pilot: so many pixels to the right of it, and
/// so many below it (negative: to the left, and above).
struct Ledge {
    left: i64,
    right: i64,
    top: i64,
    underside: i64,
}

/// For this far beyond its ends an island is still in the way of a wing tip.
const WING_ROOM_PX: i64 = 10;

impl Ledge {
    fn seen_from(me: Spot, island: &Platform) -> Ledge {
        let [x, y, width, height] = island.rect;
        let middle = Spot { x: x + width / 2, y };
        let (across, top) = (me.across(middle), me.below(middle));
        Ledge {
            left: across - width / 2,
            right: across + width / 2,
            top,
            underside: top + height,
        }
    }

    /// In the way of a bird that flies straight up or down.
    fn in_column(&self) -> bool {
        self.left < WING_ROOM_PX && self.right > -WING_ROOM_PX
    }
}

/// The islands, without the ground. Of two in one column the lower comes first.
fn islands(state: &State, me: Spot) -> impl Iterator<Item = Ledge> {
    let islands = state.platforms[GROUND + 1..].iter();
    islands.map(move |island| Ledge::seen_from(me, island))
}

/// An aim this much higher is clearly above.
const CLEARLY_ABOVE_PX: i64 = 6;
/// An island whose top is no more than this above an aim is still under it.
const LEVEL_PX: i64 = 4;

/// With an island between the pilot and an aim above it: the side of its
/// nearer end, which is the way round.
pub(super) fn way_round(state: &State, me: Spot, aim: Spot) -> Option<Side> {
    let below = me.below(aim);
    if below >= -CLEARLY_ABOVE_PX {
        return None;
    }
    let between = |island: &Ledge| {
        island.underside <= -HEAD_PX && island.top >= below - LEVEL_PX
    };
    let island = islands(state, me).find(|i| between(i) && i.in_column())?;
    Some(if -island.left < island.right { Side::Left } else { Side::Right })
}

/// It lands at least this far in from an island's edge.
const FOOTHOLD_PX: i64 = 8;
/// It counts on gliding this far across for each pixel down, and this far
/// besides. That is hopeful.
const GLIDE_ACROSS: i64 = 2;
const GLIDE_START_PX: i64 = 16;
/// A tired bird does not cross more sky than this to a perch above it.
const FLUTTER_ACROSS_PX: i64 = 90;
/// The way to a perch is flown tired: it counts this many times.
const TIRED_COST: i64 = 2;

/// Where to land for a rest on the way to `goal`: a place to stand, on an
/// island or the grid floor, that a glide down can reach or that is no more
/// than `climb` pixels up, and that takes the pilot least out of its way.
pub(super) fn perch(state: &State, me: Spot, goal: Spot, climb: i64) -> Spot {
    let foothold = |island: &Platform| {
        let Ledge { left, right, top, .. } = Ledge::seen_from(me, island);
        // Straight up or down, or as near to that as there is ground.
        let across = 0i64.clamp(left + FOOTHOLD_PX, right - FOOTHOLD_PX);
        me.moved(across, top - FEET_PX)
    };
    let in_reach = |perch: &Spot| {
        let (across, below) = (me.across(*perch).abs(), me.below(*perch));
        if below >= 0 {
            across <= GLIDE_START_PX + GLIDE_ACROSS * below
        } else {
            -below <= climb && across <= FLUTTER_ACROSS_PX
        }
    };
    let cost =
        |perch: &Spot| TIRED_COST * me.effort(*perch) + perch.effort(goal);
    let perches = state.platforms.iter().map(foothold).filter(in_reach);
    perches.min_by_key(cost).unwrap_or(me)
}

/// There is an island, or the sky's ceiling, within `headroom` pixels above.
pub(super) fn roofed(state: &State, me: Spot, headroom: i64) -> bool {
    let overhead = |island: Ledge| {
        island.in_column() && (-headroom..=0).contains(&island.underside)
    };
    me.y - headroom <= CEILING_Y || islands(state, me).any(overhead)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::tower::RING_SETS;
    use crate::sim::{Input, step};

    #[test]
    fn the_shorter_way_round_crosses_the_seam() {
        let (west, east) = (Spot { x: 10, y: 0 }, Spot { x: 250, y: 0 });
        assert_eq!(west.across(east), -16);
        assert_eq!(east.across(west), 16);
        assert_eq!(west.moved(-16, 5), Spot { x: 250, y: 5 });
    }

    #[test]
    fn the_next_ring_is_the_nearest_one_left_and_then_the_gold_one() {
        let mut state = State::new(1);
        let me = Spot::of(&state.player.body);
        let spot = |[x, y]: [i64; 2]| Spot { x, y };
        assert_eq!(next_ring(&state, me), spot(RING_SETS[0][0]));
        state.climb.ring_mask = 0b00_0001;
        assert_eq!(next_ring(&state, me), spot(RING_SETS[0][1]));
        state.climb.ring_mask = 0b11_1111;
        assert_eq!(next_ring(&state, me), spot(GOLD_RING));
    }

    #[test]
    fn of_two_islands_in_one_column_the_lower_is_listed_first() {
        let mut state = State::new(1);
        for _ in 0..1000 {
            step(&mut state, &Input::default());
            for x in 0..WORLD_WIDTH_PX {
                let column = islands(&state, Spot { x, y: 0 })
                    .filter(Ledge::in_column)
                    .map(|island| island.top);
                assert!(column.is_sorted_by(|lower, higher| lower > higher));
            }
        }
    }

    #[test]
    fn an_island_overhead_is_gone_round_by_its_nearer_end() {
        let state = State::new(1);
        // T03 spans 98 to 152 at height 236.
        let aim = Spot { x: 125, y: 200 };
        assert_eq!(
            way_round(&state, Spot { x: 110, y: 300 }, aim),
            Some(Side::Left)
        );
        assert_eq!(
            way_round(&state, Spot { x: 140, y: 300 }, aim),
            Some(Side::Right)
        );
        assert_eq!(
            way_round(&state, Spot { x: 85, y: 300 }, aim),
            None,
            "clear sky between T01 and T03"
        );
        let moon = Spot { x: GOLD_RING[0], y: GOLD_RING[1] };
        assert_eq!(
            perch(&state, Spot { x: 140, y: 200 }, moon, 0),
            Spot { x: 140, y: 230 },
            "T03, straight below"
        );
        assert_eq!(
            perch(&state, Spot { x: 160, y: 200 }, moon, 0),
            Spot { x: 144, y: 230 },
            "T03, a foothold in"
        );
        assert_eq!(
            perch(&state, Spot { x: 140, y: 200 }, moon, 80),
            Spot { x: 140, y: 142 },
            "T06, on the way up"
        );
        assert_eq!(
            perch(&state, Spot { x: 85, y: 320 }, moon, 0),
            Spot { x: 85, y: 330 },
            "the grid floor"
        );
        assert!(roofed(&state, Spot { x: 125, y: 270 }, 40));
        assert!(!roofed(&state, Spot { x: 60, y: 270 }, 40));
    }
}
