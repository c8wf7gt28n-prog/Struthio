//! The game state. It is all there is to a run: the same state and inputs
//! always give the same next state, so it is also the save and the replay.
use super::physics;
use super::rules::*;
use super::tower::*;

pub const VERSION: i64 = 1;

/// Enums that saves and digests know by name.
macro_rules! named {
    ($($(#[$doc:meta])* $name:ident { $($variant:ident = $text:literal),+ $(,)? })+) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum $name { $($variant),+ }
        impl $name {
            pub fn name(self) -> &'static str {
                match self { $($name::$variant => $text),+ }
            }

            pub fn from_name(name: &str) -> Option<$name> {
                match name { $($text => Some($name::$variant),)+ _ => None }
            }
        }
    )+};
}
named! {
    Shell { Attract = "ATTRACT", Play = "PLAY", Pause = "PAUSE", GameOver = "GAMEOVER" }
    Lava { Safe = "SAFE", Sink = "SINK", Rescued = "RESCUED" }
    Kind { Rival = "RIVAL", Rider = "RIDER", Egg = "EGG" }
    Class { Bounder = "BOUNDER", Hunter = "HUNTER", Shadow = "SHADOW" }
    /// How a rival chooses where to fly, after four famous ghosts.
    Ghost { Blinky = "BLINKY", Pinky = "PINKY", Inky = "INKY", Clyde = "CLYDE" }
    Life {
        Spawning = "SPAWNING",
        Mounted = "MOUNTED",
        Dismounted = "DISMOUNTED",
        Egg = "EGG",
        Hatching = "HATCHING",
        Remounting = "REMOUNTING",
    }
    Side { Left = "LEFT", Right = "RIGHT" }
    Flap { Plain = "LEGACY", Left = "LEFT", Right = "RIGHT", Straight = "STRAIGHT" }
}

impl Class {
    pub const ALL: [Class; 3] = [Class::Bounder, Class::Hunter, Class::Shadow];

    /// Ticks between a rival's wing beats.
    pub fn flap_period(self) -> i64 {
        match self {
            Class::Bounder => 10,
            Class::Hunter | Class::Shadow => 8,
        }
    }
}

impl Ghost {
    pub const ALL: [Ghost; 4] =
        [Ghost::Blinky, Ghost::Pinky, Ghost::Inky, Ghost::Clyde];
}

impl Side {
    pub fn sign(self) -> i64 {
        match self {
            Side::Left => -1,
            Side::Right => 1,
        }
    }

    pub fn of(sign: i64) -> Side {
        if sign < 0 { Side::Left } else { Side::Right }
    }

    pub fn other(self) -> Side {
        match self {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
    }
}

/// One tick of input.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub flap: Option<Flap>,
    /// The flap came from both wings together.
    pub chord: bool,
    pub dart: Option<Side>,
}

impl Input {
    const FLAPS: [Flap; 4] =
        [Flap::Plain, Flap::Left, Flap::Right, Flap::Straight];

    /// One tick in one byte, which is how flights are recorded: bit 0 left,
    /// bit 1 right, bit 2 a wing beat and bits 3 to 4 its kind, bit 5 both
    /// wings together, bit 6 a dart and bit 7 its side (set: right).
    pub fn to_byte(self) -> u8 {
        let flap = self.flap.map_or(0, |kind| 1 << 2 | (kind as u8) << 3);
        let dart = self
            .dart
            .map_or(0, |side| 1 << 6 | u8::from(side == Side::Right) << 7);
        u8::from(self.left)
            | u8::from(self.right) << 1
            | flap
            | u8::from(self.chord) << 5
            | dart
    }

    /// The tick a recorded byte holds.
    pub fn from_byte(byte: u8) -> Input {
        let bit = |n: u8| byte >> n & 1 == 1;
        Input {
            left: bit(0),
            right: bit(1),
            flap: bit(2).then_some(Input::FLAPS[usize::from(byte >> 3 & 3)]),
            chord: bit(5),
            dart: bit(6).then_some(if bit(7) {
                Side::Right
            } else {
                Side::Left
            }),
        }
    }
}

/// Anything the physics moves.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Body {
    pub x: i64,
    pub y: i64,
    pub vx: i64,
    pub vy: i64,
}

impl Body {
    /// Rising with next to no drift. Whoever meets the player's bird while it
    /// does is beaten.
    pub fn rises_straight_up(&self) -> bool {
        self.vy < 0 && self.vx.abs() <= VERTICAL_VX
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Player {
    pub body: Body,
    /// The island it stands on.
    pub grounded: Option<usize>,
    pub facing: i64,
    pub wing: i64,
    pub flap_cooldown: i64,
    pub footing_ticks: i64,
    pub lava: Lava,
    pub lava_ticks: i64,
    pub invulnerable: i64,
}

impl Player {
    pub fn at([x, y]: [i64; 2]) -> Player {
        Player {
            body: Body { x: x * 256, y: y * 256, vx: 0, vy: 0 },
            grounded: None,
            facing: 1,
            wing: WING_MAX,
            flap_cooldown: 0,
            footing_ticks: 0,
            lava: Lava::Safe,
            lava_ticks: 0,
            invulnerable: 0,
        }
    }

    /// In sight and steerable (after a death it is neither for a moment).
    pub fn active(&self) -> bool {
        self.invulnerable <= SHIMMER
    }
}

/// A rival, its fallen rider, or its egg.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Actor {
    pub id: i64,
    pub kind: Kind,
    pub class: Class,
    pub ghost: Ghost,
    pub tier: i64,
    pub life: Life,
    pub body: Body,
    pub facing: i64,
    /// Its flight plan (see `rivals::Plan`).
    pub phase: i64,
    pub timer: i64,
    pub rng_draws: i64,
    /// It was already scored once. `None`: saved before this was kept.
    pub awarded: Option<bool>,
}

impl Actor {
    /// A rival, or about to be one again: not a fallen rider or a resting egg.
    pub fn armed(&self) -> bool {
        matches!(
            self.life,
            Life::Spawning | Life::Mounted | Life::Remounting | Life::Hatching
        )
    }

    pub fn bounds(&self) -> &'static Bounds {
        match self.kind {
            Kind::Rival => &BIRD,
            Kind::Rider => &RIDER,
            Kind::Egg => &EGG,
        }
    }
}

/// An island where it is now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Platform {
    pub tick: i64,
    pub rect: [i64; 4],
}

/// Progress up the tower.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Climb {
    pub round: i64,
    /// Rings taken: bits 0 to 5, and bit 6 for the gold ring.
    pub ring_mask: i64,
    pub kills: i64,
    /// The island to respawn on.
    pub check: usize,
    /// The player has moved, so rivals may come.
    pub go: bool,
    /// Ticks left to savour a cleared round.
    pub hold: i64,
    /// Ticks until the next rival.
    pub cooldown: i64,
    /// Deaths since the last ring; from three, one rival fewer flies.
    pub mercy: i64,
}

impl Climb {
    pub fn round(round: i64, kills: i64) -> Climb {
        Climb {
            round,
            ring_mask: 0,
            kills,
            check: GROUND,
            go: false,
            hold: 0,
            cooldown: 0,
            mercy: 0,
        }
    }

    pub fn rings_taken(&self) -> i64 {
        i64::from((self.ring_mask & ALL_RINGS).count_ones())
    }

    pub fn gold_open(&self) -> bool {
        self.ring_mask & (ALL_RINGS | GOLD_TAKEN) == ALL_RINGS
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct State {
    pub tick: i64,
    pub shell: Shell,
    pub next_actor_id: i64,
    pub event_serial: i64,
    pub score: i64,
    pub lives: i64,
    pub rng: u32,
    pub player: Player,
    pub climb: Climb,
    pub egg_chain: i64,
    pub clean: bool,
    pub deaths: i64,
    pub life_bands: i64,
    pub platforms: [Platform; ISLAND_COUNT],
    pub actors: Vec<Actor>,
}

impl State {
    /// A new run, on the ground, ready for its first tick.
    pub fn new(seed: u32) -> State {
        State {
            tick: 0,
            shell: Shell::Play,
            next_actor_id: 1,
            event_serial: 0,
            score: 0,
            lives: START_LIVES,
            rng: super::rng::seed(seed),
            player: Player::at(spawn_point(GROUND)),
            climb: Climb::round(1, 0),
            egg_chain: 0,
            clean: true,
            deaths: 0,
            life_bands: 0,
            platforms: std::array::from_fn(|i| {
                physics::platform_at(&ISLANDS[i], ISLANDS[i].motion.offset())
            }),
            actors: Vec::new(),
        }
    }

    pub fn rules(&self) -> RoundRules {
        round_rules(self.climb.round)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_input_survives_its_byte() {
        let flaps = [
            None,
            Some(Flap::Plain),
            Some(Flap::Left),
            Some(Flap::Right),
            Some(Flap::Straight),
        ];
        let darts = [None, Some(Side::Left), Some(Side::Right)];
        for bits in 0..8u8 {
            let [left, right, chord] = [0, 1, 2].map(|n| bits >> n & 1 == 1);
            for flap in flaps {
                for dart in darts {
                    let input = Input { left, right, flap, chord, dart };
                    assert_eq!(Input::from_byte(input.to_byte()), input);
                }
            }
        }
    }
}
