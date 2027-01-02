//! The game state. It is all there is to a run: the same state and inputs
//! always give the same next state, so it is also the save and the replay.
use super::physics::Area;
use super::rivals::Plan;
use super::rules::*;
use super::tower::*;

/// Of the state as it is saved. A run saved by other rules is not taken up.
pub const VERSION: i64 = 2;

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
            platforms: ISLANDS.each_ref().map(|i| i.at(i.offset())),
            actors: Vec::new(),
        }
    }

    pub fn rules(&self) -> RoundRules {
        round_rules(self.climb.round)
    }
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

/// An island where it is now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Platform {
    pub tick: i64,
    pub rect: [i64; 4],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Player {
    pub body: Body,
    /// The island it stands on.
    pub grounded: Option<usize>,
    pub facing: i64,
    pub wing: i64,
    /// Ticks since its last beat, counted as far as `LATE_WING_WINDOW`.
    pub since_beat: i64,
    pub footing_ticks: i64,
    pub lava: Lava,
    pub lava_ticks: i64,
    /// Above `SHIMMER` it is out of sight; from there down it is seen, steered
    /// and safe; at 0 it is mortal.
    pub invulnerable: i64,
}

impl Player {
    pub fn at([x, y]: [i64; 2]) -> Player {
        Player {
            body: Body { x: x * PIXEL, y: y * PIXEL, vx: 0, vy: 0 },
            grounded: None,
            facing: 1,
            wing: WING_MAX,
            since_beat: LATE_WING_WINDOW,
            footing_ticks: 0,
            lava: Lava::Safe,
            lava_ticks: 0,
            invulnerable: 0,
        }
    }

    pub fn area(&self) -> Area {
        Area::of(self.body.x, self.body.y, &BIRD)
    }

    /// In sight and steerable (after a death it is neither for a moment).
    pub fn active(&self) -> bool {
        self.invulnerable <= SHIMMER
    }

    /// Its wings have rested from the last beat, and it has breath for another.
    pub fn can_beat(&self) -> bool {
        self.since_beat >= FLAP_COOLDOWN && self.wing > 0
    }
}

/// The player's number among the riders. The rivals' begin at 1, so the player
/// is always the first of two that clash.
pub const PLAYER: i64 = 0;

/// A rival, its fallen rider, or its egg.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Actor {
    pub id: i64,
    pub kind: Kind,
    pub class: Class,
    pub manner: Manner,
    pub tier: i64,
    pub life: Life,
    pub body: Body,
    pub facing: i64,
    /// What it has made up its mind to do.
    pub plan: Plan,
    /// Mounted, the ticks it has been in the saddle, as far as the stall.
    /// Otherwise the ticks left of this life.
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

    pub fn area(&self) -> Area {
        Area::of(self.body.x, self.body.y, self.bounds())
    }

    pub fn bounds(&self) -> &'static Bounds {
        match self.kind {
            Kind::Rival => &BIRD,
            Kind::Rider => &RIDER,
            Kind::Egg => &EGG,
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

/// One tick of input.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub flap: Option<Flap>,
    pub dart: Option<Side>,
}

impl Input {
    const FLAPS: [Flap; 4] =
        [Flap::Left, Flap::Right, Flap::Straight, Flap::Late];

    /// Whether the player does anything at all.
    pub fn acts(&self) -> bool {
        self.left || self.right || self.flap.is_some() || self.dart.is_some()
    }

    /// One tick in one byte, which is how flights are recorded: bit 0 left,
    /// bit 1 right, bit 2 a wing beat and bits 3 to 4 its kind, bit 5 a dart
    /// and bit 6 its side (set: right).
    pub fn to_byte(self) -> u8 {
        let held = u8::from(self.left) | u8::from(self.right) << 1;
        let flap = self.flap.map_or(0, |kind| 1 << 2 | (kind as u8) << 3);
        let to_right = |side| u8::from(side == Side::Right);
        let dart = self.dart.map_or(0, |side| 1 << 5 | to_right(side) << 6);
        held | flap | dart
    }

    /// The tick a recorded byte holds.
    pub fn from_byte(byte: u8) -> Input {
        let bit = |n: u8| byte >> n & 1 == 1;
        let kind = Input::FLAPS[usize::from(byte >> 3 & 3)];
        let side = if bit(6) { Side::Right } else { Side::Left };
        Input {
            left: bit(0),
            right: bit(1),
            flap: bit(2).then_some(kind),
            dart: bit(5).then_some(side),
        }
    }
}

/// Enums that a save knows by name.
macro_rules! named {
    ($(
        $(#[$doc:meta])*
        $name:ident { $($variant:ident = $text:literal),+ $(,)? }
    )+) => {$(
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
    Shell {
        Attract = "ATTRACT", Play = "PLAY", Pause = "PAUSE",
        GameOver = "GAMEOVER",
    }
    Lava { Safe = "SAFE", Sink = "SINK", Rescued = "RESCUED" }
    Kind { Rival = "RIVAL", Rider = "RIDER", Egg = "EGG" }
    Class { Bounder = "BOUNDER", Hunter = "HUNTER", Shadow = "SHADOW" }
    /// How a rival chooses where to fly. A chaser makes for the player, an
    /// ambusher for where the player will be, and a mirror flies as the image of
    /// the player; a shy one chases until it comes near.
    Manner {
        Chaser = "CHASER", Ambusher = "AMBUSHER", Mirror = "MIRROR",
        Shy = "SHY",
    }
    Life {
        Spawning = "SPAWNING", Mounted = "MOUNTED", Dismounted = "DISMOUNTED",
        Egg = "EGG", Hatching = "HATCHING", Remounting = "REMOUNTING",
    }
    Side { Left = "LEFT", Right = "RIGHT" }
    /// The wings of a beat: one of them, or both for straight up. A `Late` wing
    /// is the second of a beat that the first has begun.
    Flap {
        Left = "LEFT", Right = "RIGHT", Straight = "STRAIGHT", Late = "LATE",
    }
}

impl Class {
    /// How long a rival's wings rest after a beat. The next can come a tick
    /// later.
    pub fn flap_period(self) -> i64 {
        match self {
            Class::Bounder => 10,
            Class::Hunter | Class::Shadow => 8,
        }
    }
}

impl Manner {
    pub const ALL: [Manner; 4] =
        [Manner::Chaser, Manner::Ambusher, Manner::Mirror, Manner::Shy];
}

impl Life {
    /// Whether it flies, walks or falls. What is hatching lies still, and goes
    /// only where its island takes it.
    pub fn moves(self) -> bool {
        matches!(self, Life::Mounted | Life::Dismounted | Life::Egg)
    }

    /// Whether it has lost its bird and not yet found another.
    pub fn unseated(self) -> bool {
        !matches!(self, Life::Spawning | Life::Mounted)
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_input_survives_its_byte() {
        let flaps = Input::FLAPS.map(Some).into_iter().chain([None]);
        let darts = [None, Some(Side::Left), Some(Side::Right)];
        for held in 0..4 {
            let (left, right) = (held & 1 == 1, held & 2 == 2);
            for flap in flaps.clone() {
                for dart in darts {
                    let input = Input { left, right, flap, dart };
                    assert_eq!(Input::from_byte(input.to_byte()), input);
                }
            }
        }
    }
}
