//! The rulebook. Lengths are in subpixels and times in ticks, unless a name
//! says otherwise.
use std::ops::RangeInclusive;

// The measures.
/// Subpixels to a pixel.
pub const PIXEL: i64 = 256;
/// Pixels round the world: the right edge of the tower meets the left.
pub const WORLD_WIDTH: i64 = 256;
pub const TICKS_PER_SECOND: i64 = 60;

pub const START_LIVES: i64 = 11;
pub const MAX_LIVES: i64 = 11;

// Flight.
pub const GRAVITY: i64 = 21;
pub const FLAP_IMPULSE: i64 = 333;
pub const FLAP_COOLDOWN: i64 = 7;
/// Flapping never lifts faster than this.
pub const MAX_RISE: i64 = 640;
pub const MAX_FALL: i64 = 896;
pub const MAX_AIR_SPEED: i64 = 444;
pub const MAX_GROUND_SPEED: i64 = 393;
pub const AIR_ACCEL: i64 = 15;
pub const AIR_DRAG: i64 = 2;
pub const GROUND_ACCEL: i64 = 18;
pub const GROUND_FRICTION: i64 = 14;
pub const SKID_DECEL: i64 = 31;
pub const HEAD_BUMP_VY: i64 = 196;
/// Hitting a wall keeps this many hundredths of the speed, reversed.
pub const WALL_BOUNCE_PERCENT: i64 = -45;

// One wing at a time.
/// One wing lifts this many hundredths of what both lift...
pub const ONE_WING_PERCENT: i64 = 82;
/// ...and throws the bird this much to its side.
pub const ONE_WING_PUSH: i64 = 210;
/// The second wing belongs to the beat of the first until this many ticks have
/// gone by. (The controls let it come 160 ms late: ten ticks at the most.)
pub const LATE_WING_WINDOW: i64 = 11;
/// It adds this much lift, and takes the push away.
pub const LATE_WING_LIFT: i64 = 96;

// The dart: a dive at the nearest rival below and ahead.
pub const DART_REACH: i64 = 72 * PIXEL;
pub const DART_DEPTH: RangeInclusive<i64> = 4 * PIXEL..=104 * PIXEL;
pub const DART_FALL: i64 = 704;
/// A dart crosses to its target's column in this many ticks, if its speed
/// allows.
pub const DART_TICKS: i64 = 12;
/// With no target it only leans this much to its side.
pub const DART_LEAN: i64 = 96;

// Stamina.
pub const WING_MAX: i64 = 64;
pub const WING_RECHARGE_DELAY: i64 = 12;
pub const WING_RECHARGE_EVERY: i64 = 3;

// Jousts.
/// Lances this close in height only clash.
pub const LANCE_TIE_BAND: i64 = 512;
/// The player is let off when the rival is up to this much higher still.
pub const PLAYER_GRACE: i64 = 640;
pub const LANCE_BOUNCE_VX: i64 = 265;
pub const LANCE_BOUNCE_VY: i64 = -111;
/// Rising with no more sideways drift than this is "straight up", and wins at
/// any height.
pub const VERTICAL_VX: i64 = 24;

// The lava under the grid floor.
pub const LAVA_Y_PX: i64 = 352;
pub const LAVA_RESCUE_VY: i64 = -563;
pub const LAVA_RESCUE_WINDOW: i64 = 18;
pub const LAVA_SHIELD: i64 = 54;
pub const SINKING: i64 = 64;

// Respawns: out of sight, then shimmering and safe.
pub const RESPAWN_HIDDEN: i64 = 84;
pub const SHIMMER: i64 = 150;

// Rivals and their eggs.
/// A rival this long in the saddle comes hunting.
pub const STALL_HUNT: i64 = 1200;
pub const DISMOUNT_MINIMUM: i64 = 30;
pub const HATCHING: i64 = 60;
pub const REMOUNTING: i64 = 90;

// Mercy: after this many deaths without a ring one rival fewer flies, but never
// under two.
pub const MERCY_AFTER: i64 = 3;
pub const MOST_MERCY: i64 = 9;
pub const FEWEST_RIVALS: i64 = 2;
pub const HIGHEST_TIER: i64 = 5;

// Small helps in the player's favour.
/// Clipping an island's underside by this little slides round its edge.
pub const CORNER_CORRECT_PX: i64 = 4;
/// Added to `RING_RADIUS`: a ring is caught when the middle of the bird comes
/// within both together.
pub const RING_SLACK_PX: i64 = 2;

// Scores.
pub const RING_SCORE: i64 = 500;
pub const EGG_CHAIN: [i64; 4] = [250, 500, 750, 1000];
pub const JOUST_TIER_STEP: i64 = 250;
pub const CLEAN_ROUND_BONUS: i64 = 3000;
pub const FIRST_EXTRA_LIFE: i64 = 30_000;
pub const EXTRA_LIFE_EVERY: i64 = 100_000;

/// The score that earns the next extra life, when so many have been earned.
pub fn next_life_at(earned: i64) -> i64 {
    if earned == 0 { FIRST_EXTRA_LIFE } else { EXTRA_LIFE_EVERY * earned }
}

/// A collision box, in pixels from a bird's top-left corner.
pub struct Bounds {
    pub left: i64,
    pub right: i64,
    pub top: i64,
    pub bottom: i64,
}

pub const BIRD: Bounds = Bounds { left: 8, right: 21, top: 14, bottom: 25 };
pub const RIDER: Bounds = Bounds { left: 11, right: 17, top: 15, bottom: 25 };
pub const EGG: Bounds = Bounds { left: 11, right: 18, top: 17, bottom: 25 };

/// How far below that corner the middle of a bird is, in whole pixels.
pub const BIRD_MIDDLE_Y: i64 = (BIRD.top + BIRD.bottom) / 2;
