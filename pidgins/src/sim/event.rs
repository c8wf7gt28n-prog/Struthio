//! What a tick did, for the screens, the sound and the save to act on.
//! Places are in pixels.
use super::state::{Class, Habit};
use crate::pilot::Wing;

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The flight came into a room, by its name and the mood of its music.
    ArenaActivate {
        content_id: String,
        audio_state: String,
    },
    /// A wing beat that lifted the pilot, and the way it leaned.
    Flap(Option<Wing>),
    /// Two thumbs that landed a moment apart, made one straight beat.
    FlapChord,
    Dart(Wing),
    HeadBump {
        x: i64,
        y: i64,
    },
    Land {
        platform: String,
        x: i64,
        y: i64,
        impact: i64,
    },
    WingRefill {
        wing: i64,
    },

    Spawn {
        actor: i64,
        class: Class,
        habit: Habit,
    },
    Mount {
        actor: i64,
    },
    Remount {
        actor: i64,
    },
    Hatch {
        actor: i64,
    },
    /// Two birds met and neither won. The pilot flies as number zero.
    Clash {
        a: i64,
        b: i64,
        x: i64,
        y: i64,
    },
    /// The pilot came down on a rival, or climbed straight up into it.
    Bonk {
        rival: i64,
        class: Class,
        x: i64,
        y: i64,
    },
    /// An egg was caught, in the air if its rider had not yet landed.
    Egg {
        actor: i64,
        airborne: bool,
        x: i64,
        y: i64,
    },
    PlayerDeath {
        x: i64,
        y: i64,
    },
    RespawnScheduled,
    ExtraLife {
        lives: i64,
    },
    Gameover,

    /// A Spark of a room, flown in its turn. It moves the climb on unless
    /// the room's Sparks were flown before.
    Ring {
        ring_id: String,
        order: i64,
        progression: bool,
    },
    /// A Spark of a boss's trial, and those flown so far.
    TrialRing {
        ring_id: String,
        mask: i64,
    },
    /// The last Spark of a room sent home the rivals that were left.
    SparkClear {
        remaining: i64,
    },
    HostileClear {
        progression: bool,
    },
    LevelCommit,
    LevelReadyCommit,
    WaveCommit,
    WaveReady,
    WaveScoreOnly,
    CircuitSync,

    BossEnter,
    BossRingsComplete {
        milestone: i64,
    },
    BossTrialTimeout {
        milestone: i64,
    },
    BossPlatformsRemoved {
        phase_tick: i64,
    },
    BossGroundRestored {
        phase_tick: i64,
    },
    BossActorsPlaced {
        phase_tick: i64,
        actor: i64,
    },
    BossDuelUnlock {
        phase_tick: i64,
    },
    BossWindup(Lunge),
    BossCommit(Lunge),
    BossHit {
        rival: i64,
        hits: i64,
        remaining: i64,
        x: i64,
        y: i64,
    },
    BossClear {
        milestone: i64,
    },

    CinemaStart {
        film_id: String,
        milestone: i64,
    },
    CinemaShot {
        shot_index: usize,
        shot_id: String,
    },
    /// A shot has shown all it has to show and waits to be read.
    CinemaHold {
        shot_index: usize,
        shot_id: String,
    },
    CinemaAdvance {
        shot_index: usize,
    },
    CinemaComplete {
        milestone: i64,
        how: Ending,
    },
    Winner,

    /// A moment worth saving the flight at.
    Checkpoint(Reason),
}

/// A boss's charge: who, where from, and which way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lunge {
    pub actor: i64,
    pub milestone: i64,
    pub x: i64,
    pub y: i64,
    pub direction: i64,
}

/// How a film came to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    Watched,
    Advanced,
    Skipped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    CircuitTransaction,
    ArenaActivate,
    BossEnter,
    BossTrialRetry,
    BossDuel,
    BossClear,
    CinemaComplete,
    Death,
    Gameover,
}
