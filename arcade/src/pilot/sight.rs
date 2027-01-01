//! What the pilot sees: the tower read as a player reads the screen, in whole
//! pixels, on a world that wraps every 256.
use crate::sim::State;
use crate::sim::rules::BIRD;
use crate::sim::state::{Body, Side};
use crate::sim::tower::{CEILING_Y, GOLD_RING, GROUND};

const WORLD_WIDTH_PX: i64 = 256;
/// Sideways counts less than height when choosing where to fly: flying across
/// is cheap, climbing is not. A pixel of height weighs as much as this many
/// halves of a pixel across.
const HEIGHT_WEIGHT_HALVES: i64 = 3;
/// An island this far beyond either end is still in the way of a wing tip.
const WING_ROOM_PX: i64 = 10;

/// A place in the tower. Birds, riders and eggs are all placed by the middle
/// of the bird that would stand where they are, so two on one spot touch.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) struct Spot {
    pub x: i64,
    pub y: i64,
}

impl Spot {
    pub fn of(body: &Body) -> Spot {
        let middle =
            [(BIRD.left + BIRD.right) / 2, (BIRD.top + BIRD.bottom) / 2];
        Spot {
            x: body.x.div_euclid(256) + middle[0],
            y: body.y.div_euclid(256) + middle[1],
        }
    }

    /// Pixels to the right from here to there by the shorter way round
    /// (negative: to the left).
    pub fn across(self, to: Spot) -> i64 {
        (to.x - self.x + WORLD_WIDTH_PX / 2).rem_euclid(WORLD_WIDTH_PX)
            - WORLD_WIDTH_PX / 2
    }

    /// Pixels down from here to there (negative: it is above).
    pub fn below(self, to: Spot) -> i64 {
        to.y - self.y
    }

    pub fn distance(self, to: Spot) -> i64 {
        self.across(to).abs() + self.below(to).abs()
    }

    /// How much flying it is from here to there: height costs more than width.
    fn effort(self, to: Spot) -> i64 {
        2 * self.across(to).abs() + HEIGHT_WEIGHT_HALVES * self.below(to).abs()
    }

    /// The spot this far to the right and this far down.
    pub fn moved(self, across: i64, down: i64) -> Spot {
        Spot {
            x: (self.x + across).rem_euclid(WORLD_WIDTH_PX),
            y: self.y + down,
        }
    }
}

/// The ring the pilot is flying for.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) struct Quest {
    pub round: i64,
    /// 0 to 5, or 6 for the gold ring.
    pub ring: usize,
    pub spot: Spot,
}

/// The gold ring once it is open; until then the nearest ring not yet taken.
pub(super) fn quest(state: &State, me: Spot) -> Quest {
    const GOLD: usize = 6;
    let spot = |[x, y]: [i64; 2]| Spot { x, y };
    let rings =
        state.rules().rings.iter().map(|centre| spot(*centre)).enumerate();
    let (ring, spot) = rings
        .filter(|(ring, _)| state.climb.ring_mask & (1 << ring) == 0)
        .min_by_key(|(_, ring)| me.effort(*ring))
        .unwrap_or((GOLD, spot(GOLD_RING)));
    Quest { round: state.climb.round, ring, spot }
}

/// The islands as boxes: left edge, top, width, height.
fn islands(state: &State) -> impl Iterator<Item = [i64; 4]> + '_ {
    state
        .platforms
        .iter()
        .enumerate()
        .filter(|(island, _)| *island != GROUND)
        .map(|(_, platform)| platform.rect)
}

/// How far the two ends of an island are to the right of `me`, by the turn
/// round the world that brings the island nearest.
fn ends([x, _, width, _]: [i64; 4], me: Spot, room: i64) -> (i64, i64) {
    let (left, right) = (x - room - me.x, x + width + room - me.x);
    let turns = ((left + right) / 2 + WORLD_WIDTH_PX / 2)
        .div_euclid(WORLD_WIDTH_PX)
        * WORLD_WIDTH_PX;
    (left - turns, right - turns)
}

/// With an island between the pilot and an aim above it: the side of its
/// nearer end, which is the way round.
pub(super) fn way_round(state: &State, me: Spot, aim: Spot) -> Option<Side> {
    const CLEARLY_ABOVE_PX: i64 = 6;
    if me.below(aim) >= -CLEARLY_ABOVE_PX {
        return None;
    }
    islands(state)
        .filter(|[_, top, _, height]| {
            top + height <= me.y - 5 && *top >= aim.y - 4
        })
        .find_map(|island| {
            let (left, right) = ends(island, me, WING_ROOM_PX);
            (left < 0 && right > 0)
                .then(|| if -left < right { Side::Left } else { Side::Right })
        })
}

/// Where to land for a rest on the way to `goal`: a place to stand, on an
/// island or the grid floor, that a glide down can reach or that is no more
/// than `climb` pixels up, and that takes the pilot least out of its way.
pub(super) fn perch(state: &State, me: Spot, goal: Spot, climb: i64) -> Spot {
    /// It lands this far in from an island's edge.
    const FOOTHOLD_PX: i64 = 8;
    /// A glide covers two pixels across for each one down, and a little more.
    const GLIDE_START_PX: i64 = 16;
    /// A tired bird does not cross more sky than this to a perch above it.
    const FLUTTER_ACROSS_PX: i64 = 90;
    let feet_below_middle = BIRD.bottom - (BIRD.top + BIRD.bottom) / 2;
    let standing = |rect: [i64; 4]| {
        let (left, right) = ends(rect, me, -FOOTHOLD_PX.min(rect[2] / 4));
        me.moved(
            0i64.clamp(left, right.max(left)),
            rect[1] - feet_below_middle - me.y,
        )
    };
    let in_reach = |perch: &Spot| {
        let (across, below) = (me.across(*perch).abs(), me.below(*perch));
        if below >= 0 {
            across <= 2 * below + GLIDE_START_PX
        } else {
            -below <= climb && across <= FLUTTER_ACROSS_PX
        }
    };
    let out_of_the_way =
        |perch: &Spot| 2 * me.effort(*perch) + perch.effort(goal);
    let places = state.platforms.iter().map(|platform| standing(platform.rect));
    places.filter(in_reach).min_by_key(out_of_the_way).unwrap_or(me)
}

/// There is an island, or the sky's ceiling, within `headroom` pixels above.
pub(super) fn roofed(state: &State, me: Spot, headroom: i64) -> bool {
    let overhead = |island: [i64; 4]| {
        let (left, right) = ends(island, me, WING_ROOM_PX);
        let underside = island[1] + island[3];
        left < 0
            && right > 0
            && underside <= me.y
            && underside >= me.y - headroom
    };
    me.y - headroom <= CEILING_Y || islands(state).any(overhead)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::tower::RING_SETS;

    #[test]
    fn the_shorter_way_round_crosses_the_seam() {
        let (west, east) = (Spot { x: 10, y: 0 }, Spot { x: 250, y: 0 });
        assert_eq!(west.across(east), -16);
        assert_eq!(east.across(west), 16);
        assert_eq!(west.moved(-16, 5), Spot { x: 250, y: 5 });
    }

    #[test]
    fn the_quest_is_the_nearest_ring_left_and_then_the_gold_one() {
        let mut state = State::new(1);
        let me = Spot::of(&state.player.body);
        let [x, y] = RING_SETS[0][0];
        assert_eq!(
            quest(&state, me),
            Quest { round: 1, ring: 0, spot: Spot { x, y } }
        );
        state.climb.ring_mask = 0b00_0001;
        assert_eq!(quest(&state, me).ring, 1);
        state.climb.ring_mask = 0b11_1111;
        assert_eq!(
            quest(&state, me).spot,
            Spot { x: GOLD_RING[0], y: GOLD_RING[1] }
        );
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
