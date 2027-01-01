//! The tower: one hand-placed map, eight screens tall, from the grid floor to
//! the moon; ten ring placements; and how each round gets harder.
//!
//! The world is 256 px wide and wraps. `y` runs from the ground up to the moon.
use super::state::Class;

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
/// Extra time out of sight while the camera sweeps back down to the ground.
pub const ROUND_SWEEP: i64 = 60;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motion {
    Still,
    /// Side to side.
    Drift {
        amplitude: i64,
        period: i64,
        offset: i64,
    },
    /// Up and down.
    Bob {
        amplitude: i64,
        period: i64,
        offset: i64,
    },
}

pub struct Island {
    pub id: &'static str,
    /// x, y, width, height at rest
    pub rect: [i64; 4],
    /// Which piece of island art it wears, 1 to 9 (0: the ground).
    pub look: usize,
    pub mirror: bool,
    pub motion: Motion,
}

const fn island(
    id: &'static str,
    [x, y, w]: [i64; 3],
    look: usize,
    mirror: bool,
    motion: Motion,
) -> Island {
    Island { id, rect: [x, y, w, 8], look, mirror, motion }
}

pub const GROUND: usize = 0;
pub const ISLAND_COUNT: usize = 43;

pub static ISLANDS: [Island; ISLAND_COUNT] = [
    Island {
        id: "GROUND",
        rect: [0, GROUND_Y, 256, 16],
        look: 0,
        mirror: false,
        motion: Motion::Still,
    },
    // 1 Launch pad: low perches either side of the grid floor.
    island("T01", [14, 284, 56], 5, false, Motion::Still),
    island("T02", [182, 280, 54], 4, true, Motion::Still),
    island("T03", [98, 236, 54], 7, false, Motion::Still),
    island(
        "T04",
        [222, 196, 50],
        2,
        true,
        Motion::Bob { amplitude: 5, period: 300, offset: 40 },
    ),
    island("T05", [34, 188, 52], 1, false, Motion::Still),
    // 2 Staircase: a rest island, then steps climbing left to right.
    island("T06", [98, 148, 88], 9, false, Motion::Still),
    island(
        "T07",
        [16, 106, 50],
        3,
        true,
        Motion::Drift { amplitude: 10, period: 360, offset: 0 },
    ),
    island("T08", [200, 98, 50], 7, true, Motion::Still),
    island(
        "T09",
        [68, 62, 46],
        6,
        false,
        Motion::Bob { amplitude: 6, period: 320, offset: 120 },
    ),
    island("T10", [128, 20, 52], 2, false, Motion::Still),
    island(
        "T11",
        [188, -24, 54],
        4,
        true,
        Motion::Bob { amplitude: 5, period: 400, offset: 200 },
    ),
    // 3 Twin columns: two ladders around an open central shaft.
    island("T12", [18, -50, 52], 1, false, Motion::Still),
    island(
        "T13",
        [196, -80, 50],
        3,
        true,
        Motion::Bob { amplitude: 6, period: 340, offset: 60 },
    ),
    island("T14", [32, -106, 48], 6, false, Motion::Still),
    island(
        "T15",
        [186, -136, 54],
        7,
        true,
        Motion::Drift { amplitude: 8, period: 380, offset: 150 },
    ),
    island("T16", [14, -162, 52], 2, true, Motion::Still),
    island(
        "T17",
        [200, -192, 48],
        6,
        true,
        Motion::Bob { amplitude: 6, period: 300, offset: 220 },
    ),
    island("T18", [30, -218, 50], 3, false, Motion::Still),
    // 4 Rest and drift: a wide landing, then islands that move.
    island("T19", [96, -256, 96], 9, true, Motion::Still),
    island(
        "T20",
        [214, -306, 50],
        2,
        false,
        Motion::Drift { amplitude: 12, period: 420, offset: 0 },
    ),
    island("T21", [30, -314, 54], 5, true, Motion::Still),
    island(
        "T22",
        [124, -360, 54],
        4,
        false,
        Motion::Bob { amplitude: 6, period: 460, offset: 0 },
    ),
    island("T23", [30, -404, 50], 1, true, Motion::Still),
    // 5 Staircase back: right to left, across the wrap seam.
    island("T24", [200, -414, 52], 7, false, Motion::Still),
    island(
        "T25",
        [138, -458, 50],
        3,
        true,
        Motion::Drift { amplitude: 10, period: 360, offset: 90 },
    ),
    island("T26", [76, -502, 52], 1, false, Motion::Still),
    island("T27", [214, -506, 76], 8, true, Motion::Still),
    island(
        "T28",
        [14, -546, 54],
        4,
        false,
        Motion::Bob { amplitude: 6, period: 330, offset: 30 },
    ),
    island(
        "T29",
        [208, -590, 48],
        6,
        true,
        Motion::Drift { amplitude: 8, period: 340, offset: 170 },
    ),
    // 6 The void: open sky, one rest island and two stones.
    island("T30", [92, -640, 92], 9, false, Motion::Still),
    island(
        "T31",
        [196, -722, 46],
        6,
        false,
        Motion::Drift { amplitude: 14, period: 380, offset: 0 },
    ),
    island(
        "T32",
        [24, -736, 50],
        2,
        true,
        Motion::Bob { amplitude: 6, period: 360, offset: 110 },
    ),
    // 7 Crown: an arc of islands with a drifting keystone above.
    island("T33", [6, -812, 52], 5, false, Motion::Still),
    island("T34", [200, -816, 52], 4, true, Motion::Still),
    island(
        "T35",
        [60, -862, 50],
        7,
        false,
        Motion::Drift { amplitude: 8, period: 380, offset: 0 },
    ),
    island(
        "T36",
        [146, -866, 50],
        1,
        true,
        Motion::Bob { amplitude: 6, period: 320, offset: 160 },
    ),
    island("T37", [92, -912, 76], 8, false, Motion::Still),
    island(
        "T38",
        [210, -948, 46],
        3,
        true,
        Motion::Drift { amplitude: 12, period: 340, offset: 0 },
    ),
    // 8 Summit: side perches and the pedestal under the moon.
    island(
        "T39",
        [20, -990, 52],
        2,
        false,
        Motion::Drift { amplitude: 8, period: 360, offset: 250 },
    ),
    island(
        "T40",
        [104, -1034, 46],
        6,
        true,
        Motion::Bob { amplitude: 8, period: 400, offset: 0 },
    ),
    island("T41", [8, -1086, 50], 3, false, Motion::Still),
    island("T42", [150, -1066, 92], 9, true, Motion::Still),
];

/// Six ring centres for each round; after ten rounds they repeat.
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
        cap: (3 + k).min(8),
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
            [(x + w / 2 - 14).rem_euclid(256), y - FEET]
        }
        _ => [32, GROUND_Y - FEET],
    }
}
