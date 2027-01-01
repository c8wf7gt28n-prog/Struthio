//! Everything a flight remembers from one tick to the next.
//!
//! The names on the wire are those of the 4.0 checkpoint, so a flight saved
//! by any version resumes. A field that an old save lacks reads as nothing.
//! Positions and speeds are in 1/256 of a pixel, and times in ticks.
use serde::{Deserialize, Serialize};

/// One pixel, in the units of positions and speeds.
pub const UNIT: i64 = 256;
/// The room is this wide and wraps at both edges.
pub const WIDTH: i64 = 256 * UNIT;

/// The shortest way across the room from one place to another.
pub fn across(from: i64, to: i64) -> i64 {
    let way = to - from;
    if way > WIDTH / 2 {
        way - WIDTH
    } else if way < -WIDTH / 2 {
        way + WIDTH
    } else {
        way
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct State {
    pub sim: Sim,
    pub rng: Dice,
    pub player: Pilot,
    pub actors: Vec<Rival>,
    pub world: World,
    pub objectives: Objectives,
    pub circuit: Circuit,
    pub boss: Boss,
    pub story: Story,
    pub cinema: Cinema,
    pub one_time: Ledger,
}
impl State {
    /// How far up the climb the flight is, by the level it plays in.
    pub fn level(&self) -> i64 {
        self.circuit.level_cursor.min(self.circuit.wave_cursor)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Sim {
    pub tick: i64,
    pub mode: Mode,
    pub shell: Shell,
    pub next_actor_id: i64,
    pub event_serial: i64,
    pub score: i64,
    pub lives: i64,
}

/// The game has one mode. Saves name it, so it stays on the wire.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Mode {
    #[default]
    Campaign,
}

/// What the flight is doing as a whole.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Shell {
    #[default]
    Attract,
    Play,
    CinemaSky,
    FilmEnd,
    Gameover,
    Winner,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Dice {
    pub gameplay_state: u32,
}

/// Where something is and how fast it moves, by the corner of its picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Body {
    pub x: i64,
    pub y: i64,
    pub vx: i64,
    pub vy: i64,
}
impl Body {
    /// At rest, with its corner at this pixel.
    pub fn at([x, y]: [i64; 2]) -> Self {
        Self {
            x: x * UNIT,
            y: y * UNIT,
            vx: 0,
            vy: 0,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Pilot {
    #[serde(flatten)]
    pub body: Body,
    /// The perch underfoot, by its name.
    pub grounded_platform_id: Option<String>,
    pub facing: i64,
    pub wing: i64,
    pub flap_cooldown: i64,
    pub footing_ticks: i64,
    pub lava_phase: Lava,
    pub lava_ticks: i64,
    pub invulnerable_ticks: i64,
}
impl Pilot {
    /// A full reserve of wing beats.
    pub const FULL_WING: i64 = 64;
    /// A rested pilot standing still.
    pub fn at(place: [i64; 2]) -> Self {
        Self {
            body: Body::at(place),
            facing: 1,
            wing: Self::FULL_WING,
            ..Self::default()
        }
    }
    /// A pilot who has only just come back can neither touch nor be touched.
    pub fn flies(&self) -> bool {
        self.invulnerable_ticks <= 90
    }
}

/// No room has open lava any more. A save from when some did may say so.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Lava {
    Sink,
    Rescued,
    #[default]
    #[serde(other)]
    Safe,
}

/// A rival through all its lives: bird and rider, rider alone, egg.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rival {
    pub id: i64,
    pub kind: Kind,
    pub class: Class,
    #[serde(alias = "ghost")]
    pub habit: Habit,
    #[serde(default)]
    pub tier: i64,
    pub lifecycle: Life,
    #[serde(flatten)]
    pub body: Body,
    #[serde(default)]
    pub facing: i64,
    /// Its standing decision, packed: how long it holds, when it may next
    /// beat, whether it wants to climb, and which way it leans.
    #[serde(default)]
    pub phase: i64,
    /// Counts up while it flies and down through every other life.
    #[serde(default)]
    pub timer: i64,
    #[serde(default)]
    pub rng_draws: i64,
    /// Set when its fall has paid, so a rival that hatches pays only once.
    #[serde(
        default,
        alias = "joustAwarded",
        skip_serializing_if = "Option::is_none"
    )]
    pub bonk_paid: Option<bool>,
}
impl Rival {
    /// A rival in the saddle and at rest, with its corner at this pixel.
    pub fn new(id: i64, class: Class, habit: Habit, tier: i64, place: [i64; 2]) -> Self {
        Self {
            id,
            kind: Kind::Rival,
            class,
            habit,
            tier,
            lifecycle: Life::Mounted,
            body: Body::at(place),
            facing: 1,
            phase: 0,
            timer: 0,
            rng_draws: 0,
            bonk_paid: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Kind {
    Rival,
    Rider,
    Egg,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Class {
    /// Slow to make up its mind, slow on the wing, and content to fly low.
    #[serde(alias = "BOUNDER")]
    Dawdler,
    /// Keeps level with its mark and never turns away.
    #[serde(alias = "HUNTER")]
    Cruiser,
    /// Quick, holds the height above its mark, and feints one time in four.
    #[serde(alias = "SHADOW")]
    Swooper,
    Boss,
}

/// How a rival picks the place it flies to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Habit {
    /// Straight at the pilot.
    #[serde(alias = "BLINKY")]
    Chase,
    /// To where the pilot will be.
    #[serde(alias = "PINKY")]
    Ambush,
    /// To the far side of the room from there.
    #[serde(alias = "INKY")]
    Mirror,
    /// At the pilot from afar, and back to its corner when near.
    #[serde(alias = "CLYDE")]
    Shy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Life {
    Spawning,
    Mounted,
    Dismounted,
    Egg,
    Hatching,
    Remounting,
    Removed,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct World {
    pub content_id: String,
    pub lava_y: i64,
    pub platforms: Vec<Perch>,
}
impl World {
    /// Trials and duels keep their time on the perches, all alike, so a
    /// flight saved in the middle of one resumes with the time it had left.
    pub fn clock(&self) -> i64 {
        self.platforms.first().map_or(0, |perch| perch.tick)
    }
    pub fn set_clock(&mut self, tick: i64) {
        for perch in &mut self.platforms {
            perch.tick = tick;
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Perch {
    pub id: String,
    pub phase: Motion,
    #[serde(default)]
    pub tick: i64,
    /// Left, top, width and height, in pixels.
    pub rect: [i64; 4],
    pub collidable: bool,
}

/// What a perch is doing: how it moves in a room, or its part in a showdown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Motion {
    #[serde(rename = "BOB_Y_SOFT")]
    Bob,
    #[serde(rename = "DRIFT_X_SOFT")]
    Drift,
    #[serde(rename = "HOLD_SHIFT_X")]
    Shift,
    RingTrial,
    Transition,
    Removed,
    DuelGround,
    #[serde(other)]
    Static,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Objectives {
    pub route_id: String,
    pub ring_mask: i64,
    pub wave_id: String,
    pub spawn_cursor: i64,
    pub authorized_actor_ids: Vec<i64>,
    pub hostile_clear: bool,
}

impl Objectives {
    /// The rivals that have come and gone again.
    pub fn rivals_met(&self) -> usize {
        (self.spawn_cursor as usize).saturating_sub(self.authorized_actor_ids.len())
    }
}

/// How far the climb has come, by its Sparks and by its rivals. The two
/// agree but for a while in a room whose rivals are beaten before its
/// Sparks are flown.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Circuit {
    pub level_cursor: i64,
    pub wave_cursor: i64,
    pub level_ready: bool,
    pub wave_ready: bool,
    pub sync_serial: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Boss {
    pub milestone: i64,
    pub phase: Showdown,
    pub rings_mask: i64,
    pub refill_consumed: bool,
    pub cleared: Vec<i64>,
    pub hits: i64,
    pub hurt: i64,
}

/// The parts of meeting a boss, in order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Showdown {
    #[default]
    None,
    Rings,
    Transition,
    Duel,
    Clear,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Story {
    pub version: i64,
    pub seen_mask: i64,
    pub signal_known: bool,
    pub old_circuit_known: bool,
    pub fracture_known: bool,
    pub warning_known: bool,
    pub circuit_released: bool,
    pub complete: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Cinema {
    /// The milestone whose film is showing, or none for one from the theater.
    pub pending: i64,
    pub film_id: String,
    pub shot_index: i64,
    pub shot_tick: i64,
    pub skip_ticks: i64,
    /// A press counts only after the wings have been let go.
    pub release_latched: bool,
    pub layout_version: i64,
}

/// What has been paid once and is never paid again.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Ledger {
    pub extra_life_bands: i64,
    pub course_awards: Vec<String>,
    pub boss_rewards: Vec<i64>,
}
