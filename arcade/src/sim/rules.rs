//! The rulebook. Lengths are subpixels (256 to the pixel), times are ticks
//! (60 to the second), unless a name says otherwise.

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
/// Rising with less sideways drift than this is "straight up", and always wins.
pub const VERTICAL_VX: i64 = 24;

// The lava under the grid floor.
pub const LAVA_Y_PX: i64 = 352;
pub const LAVA_RESCUE_VY: i64 = -563;
pub const LAVA_RESCUE_WINDOW: i64 = 18;
pub const LAVA_SHIELD: i64 = 54;

// Respawns: out of sight, then shimmering and safe.
pub const RESPAWN_HIDDEN: i64 = 84;
pub const SHIMMER: i64 = 150;

// Rivals and their eggs.
/// A rival left alone this long comes hunting.
pub const STALL_HUNT: i64 = 1200;
pub const DISMOUNT_MINIMUM: i64 = 30;
pub const HATCHING: i64 = 60;
pub const REMOUNTING: i64 = 90;

// Small helps in the player's favour.
/// Clipping an island's underside by this little slides round its edge.
pub const CORNER_CORRECT_PX: i64 = 4;
/// Rings are caught this far beyond their drawn radius.
pub const RING_SLACK_PX: i64 = 2;

// Scores.
pub const RING_SCORE: i64 = 500;
pub const EGG_CHAIN: [i64; 4] = [250, 500, 750, 1000];
pub const JOUST_TIER_STEP: i64 = 250;
pub const CLEAN_ROUND_BONUS: i64 = 3000;
pub const FIRST_EXTRA_LIFE: i64 = 30_000;
pub const EXTRA_LIFE_EVERY: i64 = 100_000;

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
