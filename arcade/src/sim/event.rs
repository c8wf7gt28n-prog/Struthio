//! What happened in a tick, for whoever listens: the picture, the sounds and
//! the run's records.
//!
//! Whoever it happened to may be gone when the tick is over, or be somewhere
//! else. Then the event says where it was: `x` and `y` are the place of a body,
//! as the rules keep it.
use super::state::{Class, Flap, Manner, Side};

#[rustfmt::skip]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    // The run.
    Score { award: Award, amount: i64 },
    ExtraLife { lives: i64 },
    Checkpoint(Checkpoint),
    GameOver,

    // The player.
    Flap(Flap),
    Dart(Side),
    LavaContact,
    LavaRescue,
    /// The bird was struck down there. By the end of the tick it waits where it
    /// will come back.
    PlayerDeath { cause: Death, x: i64, y: i64 },
    RespawnScheduled,
    /// The player stands on another island, and will come back to it.
    Check { island: usize },

    // Jousts. Nobody is unseated in a clash: two lances met level, or two
    // rivals met. The player is number 0.
    JoustClash { a: i64, b: i64 },
    JoustWin { rival: i64, class: Class, x: i64, y: i64 },

    // Rivals come and go.
    Spawn { actor: i64, class: Class, manner: Manner, from_above: bool },
    Mount { actor: i64 },
    Despawn { actor: i64 },
    EggTaken { actor: i64, chain: i64 },
    Hatch { actor: i64, x: i64, y: i64 },
    Remount { actor: i64 },

    // A round, from its first wing beat to its gold ring.
    RoundStart { round: i64 },
    Go { round: i64 },
    Ring { order: i64, count: i64 },
    GoldRingOpen { round: i64 },
    GoldRing,
    /// The gold ring struck down a rival, or whatever was left of one.
    Blast {
        actor: i64, class: Class, x: i64, y: i64, armed: bool, amount: i64,
    },
    RoundClear { round: i64, blasted: i64, clean: bool },
}

/// What points are given for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Award {
    Joust { class: Class, tier: i64 },
    Egg { chain: i64 },
    Ring { order: i64 },
    Blast { class: Class },
    CleanRound,
    RoundClear { round: i64 },
}

/// Moments worth saving the run at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Checkpoint {
    Death,
    RoundStart,
    RoundClear,
    GameOver,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Death {
    Joust,
    Lava,
}
