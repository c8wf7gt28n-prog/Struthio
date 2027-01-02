//! The tower: one hand-placed map, eight screens tall, from the grid floor to
//! the moon; ten ring placements; and how each round gets harder.
//!
//! The world is 256 px wide and wraps. `y` grows downwards: the ground is at
//! 336 and the moon far below zero.
use super::rules::WORLD_WIDTH;
use super::state::{Class, Platform};

pub const GROUND_Y: i64 = 336;
pub const TOP_Y: i64 = 360 - 8 * 192;
/// The sky's ceiling.
pub const CEILING_Y: i64 = TOP_Y + 20;

/// Rivals further than this from the player are quietly retired.
pub const DESPAWN_DISTANCE: i64 = 300;
/// New rivals start this far away, always off screen, and fly in.
pub const ARRIVAL_NEAR: i64 = 220;
pub const ARRIVAL_FAR: i64 = 252;
pub const FIRST_ARRIVAL: i64 = 45;
pub const ROUND_CLEAR_HOLD: i64 = 75;
/// No round lets in more rivals than this at once.
pub const MOST_RIVALS: i64 = 8;
/// Extra time out of sight while the camera sweeps back down to the ground.
pub const ROUND_SWEEP: i64 = 60;

/// One of the islands, as it is made: what never changes while the game runs.
pub struct Island {
    pub id: &'static str,
    /// x, y, width, height at rest
    pub rect: [i64; 4],
    /// Which piece of island art it wears, 1 to 9 (0: the ground).
    pub look: usize,
    pub mirror: bool,
    /// How it moves, if it does.
    pub swing: Option<Swing>,
}

/// A slow swing to and fro.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Swing {
    pub axis: Axis,
    /// How far it goes to either side of where the island rests, in pixels.
    pub reach: i64,
    /// Ticks out and back again.
    pub period: i64,
    /// Ticks of it that are over when a run begins.
    pub offset: i64,
}

/// The two ways to go, in the order in which a `rect` has them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Axis {
    Across,
    Down,
}

impl Island {
    /// Where it is, `tick` ticks into its swing.
    pub fn at(&self, tick: i64) -> Platform {
        let Some(Swing { axis, reach, period, .. }) = self.swing else {
            return Platform { tick: 0, rect: self.rect };
        };
        let (tick, half) = (tick.rem_euclid(period), period / 2);
        // Half the swing goes out and half comes back.
        let out = if tick < half {
            ease(tick, half)
        } else {
            FULL - ease(tick - half, half)
        };
        let mut rect = self.rect;
        rect[axis as usize] += reach * 2 * out / FULL - reach;
        Platform { tick, rect }
    }

    /// Ticks of its swing that are over when a run begins.
    pub fn offset(&self) -> i64 {
        self.swing.map_or(0, |swing| swing.offset)
    }

    /// What a save calls the way it moves.
    pub fn motion(&self) -> &'static str {
        match self.swing.map(|swing| swing.axis) {
            None => "STATIC",
            Some(Axis::Across) => "DRIFT_X_SOFT",
            Some(Axis::Down) => "BOB_Y_SOFT",
        }
    }
}

/// A whole way, in the parts it is counted in.
const FULL: i64 = 256;

/// The part of its way gone after `age` of `whole` ticks: it sets off gently
/// and arrives gently.
fn ease(age: i64, whole: i64) -> i64 {
    let way = age * FULL / whole;
    way * way * (3 * FULL - 2 * way) / (FULL * FULL)
}

/// A row of the table below: its name; x, y and width; the art it wears, and
/// whether mirrored; how it swings. Every island is 8 pixels thick.
const fn island(
    id: &'static str,
    [x, y, w]: [i64; 3],
    look: usize,
    mirror: bool,
    swing: Option<Swing>,
) -> Island {
    Island { id, rect: [x, y, w, 8], look, mirror, swing }
}

const PLAIN: bool = false;
const MIRRORED: bool = true;
const STILL: Option<Swing> = None;

/// From side to side: how far to either side, ticks there and back, and ticks
/// of that which are over when a run begins.
const fn drift(reach: i64, period: i64, offset: i64) -> Option<Swing> {
    Some(Swing { axis: Axis::Across, reach, period, offset })
}

/// The same, up and down.
const fn bob(reach: i64, period: i64, offset: i64) -> Option<Swing> {
    Some(Swing { axis: Axis::Down, reach, period, offset })
}

pub const GROUND: usize = 0;
pub const ISLAND_COUNT: usize = 43;

#[rustfmt::skip]
pub static ISLANDS: [Island; ISLAND_COUNT] = [
    Island { id: "GROUND", rect: [0, GROUND_Y, WORLD_WIDTH, 16], look: 0,
             mirror: false, swing: STILL },
    // 1 Launch pad: low perches either side of the grid floor.
    island("T01", [ 14,   284, 56], 5, PLAIN,    STILL),
    island("T02", [182,   280, 54], 4, MIRRORED, STILL),
    island("T03", [ 98,   236, 54], 7, PLAIN,    STILL),
    island("T04", [222,   196, 50], 2, MIRRORED, bob( 5, 300,  40)),
    island("T05", [ 34,   188, 52], 1, PLAIN,    STILL),
    // 2 Staircase: a rest island, then steps climbing left to right.
    island("T06", [ 98,   148, 88], 9, PLAIN,    STILL),
    island("T07", [ 16,   106, 50], 3, MIRRORED, drift(10, 360,   0)),
    island("T08", [200,    98, 50], 7, MIRRORED, STILL),
    island("T09", [ 68,    62, 46], 6, PLAIN,    bob( 6, 320, 120)),
    island("T10", [128,    20, 52], 2, PLAIN,    STILL),
    island("T11", [188,   -24, 54], 4, MIRRORED, bob( 5, 400, 200)),
    // 3 Twin columns: two ladders around an open central shaft.
    island("T12", [ 18,   -50, 52], 1, PLAIN,    STILL),
    island("T13", [196,   -80, 50], 3, MIRRORED, bob( 6, 340,  60)),
    island("T14", [ 32,  -106, 48], 6, PLAIN,    STILL),
    island("T15", [186,  -136, 54], 7, MIRRORED, drift( 8, 380, 150)),
    island("T16", [ 14,  -162, 52], 2, MIRRORED, STILL),
    island("T17", [200,  -192, 48], 6, MIRRORED, bob( 6, 300, 220)),
    island("T18", [ 30,  -218, 50], 3, PLAIN,    STILL),
    // 4 Rest and drift: a wide landing, then islands that move.
    island("T19", [ 96,  -256, 96], 9, MIRRORED, STILL),
    island("T20", [214,  -306, 50], 2, PLAIN,    drift(12, 420,   0)),
    island("T21", [ 30,  -314, 54], 5, MIRRORED, STILL),
    island("T22", [124,  -360, 54], 4, PLAIN,    bob( 6, 460,   0)),
    island("T23", [ 30,  -404, 50], 1, MIRRORED, STILL),
    // 5 Staircase back: right to left, across the wrap seam.
    island("T24", [200,  -414, 52], 7, PLAIN,    STILL),
    island("T25", [138,  -458, 50], 3, MIRRORED, drift(10, 360,  90)),
    island("T26", [ 76,  -502, 52], 1, PLAIN,    STILL),
    island("T27", [214,  -506, 76], 8, MIRRORED, STILL),
    island("T28", [ 14,  -546, 54], 4, PLAIN,    bob( 6, 330,  30)),
    island("T29", [208,  -590, 48], 6, MIRRORED, drift( 8, 340, 170)),
    // 6 The void: open sky, one rest island and two stones.
    island("T30", [ 92,  -640, 92], 9, PLAIN,    STILL),
    island("T31", [196,  -722, 46], 6, PLAIN,    drift(14, 380,   0)),
    island("T32", [ 24,  -736, 50], 2, MIRRORED, bob( 6, 360, 110)),
    // 7 Crown: an arc of islands with a drifting keystone above.
    island("T33", [  6,  -812, 52], 5, PLAIN,    STILL),
    island("T34", [200,  -816, 52], 4, MIRRORED, STILL),
    island("T35", [ 60,  -862, 50], 7, PLAIN,    drift( 8, 380,   0)),
    island("T36", [146,  -866, 50], 1, MIRRORED, bob( 6, 320, 160)),
    island("T37", [ 92,  -912, 76], 8, PLAIN,    STILL),
    island("T38", [210,  -948, 46], 3, MIRRORED, drift(12, 340,   0)),
    // 8 Summit: side perches and the pedestal under the moon.
    island("T39", [ 20,  -990, 52], 2, PLAIN,    drift( 8, 360, 250)),
    island("T40", [104, -1034, 46], 6, MIRRORED, bob( 8, 400,   0)),
    island("T41", [  8, -1086, 50], 3, PLAIN,    STILL),
    island("T42", [150, -1066, 92], 9, MIRRORED, STILL),
];

/// Six ring centres for each round; after ten rounds they repeat.
#[rustfmt::skip]
pub static RING_SETS: [[[i64; 2]; 6]; 10] = [
    [[126, 204], [160, 70], [110, -150], [100, -316], [176, -560], [130, -760]],
    [[240, 240], [40, 30], [230, -240], [170, -520], [60, -690], [240, -880]],
    [[60, 150], [150, -60], [20, -270], [170, -410], [120, -700], [30, -950]],
    [[128, 300], [2, 60], [110, -200], [238, -272], [100, -560], [170, -1000]],
    [[200, 150], [90, -20], [150, -300], [20, -450], [236, -760], [128, -960]],
    [[246, 306], [150, 56], [250, -108], [60, -470], [150, -790], [60, -1130]],
    [[40, 236], [210, 40], [130, -220], [250, -470], [20, -780], [236, -1020]],
    [[170, 190], [4, -20], [128, -300], [176, -600], [120, -830], [90, -1100]],
    [[96, 300], [100, 100], [216, -160], [60, -600], [240, -770], [110, -1130]],
    [[180, 236], [40, -80], [170, -330], [10, -620], [60, -1040], [250, -1000]],
];

pub const RING_RADIUS: i64 = 11;
/// Every ring of a round except the gold one, as a bit mask.
pub const ALL_RINGS: i64 = 0b011_1111;
pub const GOLD_TAKEN: i64 = 0b100_0000;
/// The gold ring hangs in front of the moon.
pub const GOLD_RING: [i64; 2] = [203, TOP_Y + 43];

/// How one round plays.
pub struct RoundRules {
    /// Rivals (and eggs) alive at once.
    pub cap: i64,
    pub fill_gap: i64,
    pub replace_delay: i64,
    /// Shifts the mix of rival classes towards the harder ones.
    pub class_shift: f64,
    pub tier: i64,
    pub egg_ticks: i64,
    pub rings: &'static [[i64; 2]; 6],
    pub clear_bonus: i64,
}

pub fn round_rules(round: i64) -> RoundRules {
    let k = round.max(1) - 1;
    RoundRules {
        cap: (3 + k).min(MOST_RIVALS),
        fill_gap: (90 - 8 * k).max(40),
        replace_delay: (240 - 36 * k).max(60),
        class_shift: (0.12 * k as f64).min(0.5),
        tier: (1 + k / 2).min(4),
        egg_ticks: (360 - 30 * k).max(150),
        rings: &RING_SETS[k as usize % RING_SETS.len()],
        clear_bonus: (5000 + 1000 * k).min(15_000),
    }
}

impl RoundRules {
    /// Where the ring hangs that an event calls number `order`: the first of a
    /// round is 1.
    pub fn ring(&self, order: i64) -> Option<[i64; 2]> {
        let before = usize::try_from(order - 1).ok()?;
        self.rings.get(before).copied()
    }
}

/// 0 at the ground, 1 at the moon.
pub fn altitude(y: i64) -> f64 {
    ((GROUND_Y - y) as f64 / (GROUND_Y - TOP_Y) as f64).clamp(0.0, 1.0)
}

/// The class of a rival arriving at height `y`: higher is harder.
pub fn class_for(y: i64, rules: &RoundRules, draw: u32) -> Class {
    let height = altitude(y) + rules.class_shift;
    let (bounders, hunters) = if height < 1.0 / 3.0 {
        (80, 20)
    } else if height < 2.0 / 3.0 {
        (30, 55)
    } else if height < 1.0 {
        (10, 45)
    } else {
        (0, 40)
    };
    match draw % 100 {
        pick if pick < bounders => Class::Bounder,
        pick if pick < bounders + hunters => Class::Hunter,
        _ => Class::Shadow,
    }
}

/// Where the player appears after a death: standing on this island.
pub fn spawn_point(island: usize) -> [i64; 2] {
    const FEET: i64 = super::rules::BIRD.bottom;
    match ISLANDS.get(island) {
        Some(Island { rect: [x, y, w, _], .. }) if island != GROUND => {
            [(x + w / 2 - 14).rem_euclid(WORLD_WIDTH), y - FEET]
        }
        _ => [32, GROUND_Y - FEET],
    }
}
