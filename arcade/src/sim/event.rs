//! What happened in a tick. The page plays sounds and effects from these.
use super::state::{Class, Flap, Ghost, Side};
use super::tower::ISLANDS;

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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    Score {
        award: Award,
        amount: i64,
    },
    ExtraLife {
        lives: i64,
    },
    Flap(Flap),
    FlapChord,
    Dart(Side),
    LavaContact,
    LavaRescue,
    /// Lances met level. The player is 0.
    JoustClash {
        a: i64,
        b: i64,
    },
    JoustWin {
        rival: i64,
        class: Class,
    },
    PlayerDeath(Death),
    RespawnScheduled,
    EggTaken {
        actor: i64,
        chain: i64,
    },
    Hatch {
        actor: i64,
    },
    Mount {
        actor: i64,
    },
    Remount {
        actor: i64,
    },
    Spawn {
        actor: i64,
        class: Class,
        ghost: Ghost,
        from_above: bool,
    },
    Despawn {
        actor: i64,
    },
    Go {
        round: i64,
    },
    Check {
        island: usize,
    },
    Ring {
        order: i64,
        count: i64,
    },
    GoldRingOpen {
        round: i64,
    },
    GoldRing,
    Blast {
        actor: i64,
        x: i64,
        y: i64,
        armed: bool,
        amount: i64,
    },
    RoundClear {
        round: i64,
        blasted: i64,
        clean: bool,
    },
    RoundStart {
        round: i64,
    },
    GameOver,
    Checkpoint(Checkpoint),
}

/// A field of an event as the digest writes it.
#[derive(Clone, Copy)]
pub enum Value {
    Int(i64),
    Bool(bool),
    Text(&'static str),
}

use Value::{Bool, Int, Text};

const RING_IDS: [&str; 6] =
    ["TWR_R1", "TWR_R2", "TWR_R3", "TWR_R4", "TWR_R5", "TWR_R6"];

impl Event {
    /// The event as named fields, for the digest.
    pub fn fields(&self) -> Vec<(&'static str, Value)> {
        let (kind, mut fields) = match *self {
            Event::Score { award, amount } => {
                let (kind, mut fields) = award.fields();
                fields.extend([("kind", Text(kind)), ("amount", Int(amount))]);
                ("SCORE_AWARD", fields)
            }
            Event::ExtraLife { lives } => {
                ("EXTRA_LIFE", vec![("lives", Int(lives))])
            }
            Event::Flap(kind) => ("FLAP", vec![("kind", Text(kind.name()))]),
            Event::FlapChord => ("FLAP_CHORD", vec![]),
            Event::Dart(side) => ("DART", vec![("side", Text(side.name()))]),
            Event::LavaContact => ("LAVA_CONTACT", vec![]),
            Event::LavaRescue => ("LAVA_RESCUE", vec![]),
            Event::JoustClash { a, b } => {
                ("JOUST_CLASH", vec![("a", Int(a)), ("b", Int(b))])
            }
            Event::JoustWin { rival, class } => (
                "JOUST_WIN",
                vec![("rival", Int(rival)), ("cls", Text(class.name()))],
            ),
            Event::PlayerDeath(cause) => {
                let cause = match cause {
                    Death::Joust => "JOUST",
                    Death::Lava => "LAVA",
                };
                ("PLAYER_DEATH", vec![("cause", Text(cause))])
            }
            Event::RespawnScheduled => ("RESPAWN_SCHEDULED", vec![]),
            Event::EggTaken { actor, chain } => {
                ("EGG", vec![("actor", Int(actor)), ("chain", Int(chain))])
            }
            Event::Hatch { actor } => ("HATCH", vec![("actor", Int(actor))]),
            Event::Mount { actor } => ("MOUNT", vec![("actor", Int(actor))]),
            Event::Remount { actor } => {
                ("REMOUNT", vec![("actor", Int(actor))])
            }
            Event::Spawn { actor, class, ghost, from_above } => {
                let who = [
                    ("actor", Int(actor)),
                    ("cls", Text(class.name())),
                    ("ghost", Text(ghost.name())),
                ];
                (
                    "SPAWN",
                    [&who[..], &[("fromAbove", Bool(from_above))]].concat(),
                )
            }
            Event::Despawn { actor } => {
                ("DESPAWN", vec![("actor", Int(actor))])
            }
            Event::Go { round } => ("TOWER_GO", vec![("round", Int(round))]),
            Event::Check { island } => {
                ("TOWER_CHECK", vec![("island", Text(ISLANDS[island].id))])
            }
            Event::Ring { order, count } => {
                let ring = [
                    ("ringId", Text(RING_IDS[order as usize - 1])),
                    ("order", Int(order)),
                ];
                (
                    "RING",
                    [&ring[..], &[("count", Int(count)), ("total", Int(6))]]
                        .concat(),
                )
            }
            Event::GoldRingOpen { round } => {
                ("GOLD_RING_OPEN", vec![("round", Int(round))])
            }
            Event::GoldRing => {
                let ring = [
                    ("ringId", Text("TWR_GOLD")),
                    ("order", Int(7)),
                    ("gold", Bool(true)),
                ];
                (
                    "RING",
                    [&ring[..], &[("count", Int(6)), ("total", Int(6))]]
                        .concat(),
                )
            }
            Event::Blast { actor, x, y, armed, amount } => {
                let place =
                    [("actor", Int(actor)), ("x", Int(x)), ("y", Int(y))];
                (
                    "TOWER_BLAST",
                    [
                        &place[..],
                        &[("armed", Bool(armed)), ("amount", Int(amount))],
                    ]
                    .concat(),
                )
            }
            Event::RoundClear { round, blasted, clean } => (
                "ROUND_CLEAR",
                vec![
                    ("round", Int(round)),
                    ("blasted", Int(blasted)),
                    ("clean", Bool(clean)),
                ],
            ),
            Event::RoundStart { round } => {
                ("ROUND_START", vec![("round", Int(round))])
            }
            Event::GameOver => ("GAMEOVER", vec![]),
            Event::Checkpoint(reason) => {
                let reason = match reason {
                    Checkpoint::Death => "DEATH",
                    Checkpoint::RoundStart => "ROUND_START",
                    Checkpoint::RoundClear => "ROUND_CLEAR",
                    Checkpoint::GameOver => "GAMEOVER",
                };
                ("CHECKPOINT_REQUEST", vec![("reason", Text(reason))])
            }
        };
        fields.push(("type", Text(kind)));
        fields
    }
}

impl Award {
    fn fields(&self) -> (&'static str, Vec<(&'static str, Value)>) {
        match *self {
            Award::Joust { class, tier } => (
                "JOUST",
                vec![("cls", Text(class.name())), ("tier", Int(tier))],
            ),
            Award::Egg { chain } => ("EGG", vec![("chain", Int(chain))]),
            Award::Ring { order } => ("RING", vec![("order", Int(order))]),
            Award::Blast { class } => {
                ("BLAST", vec![("cls", Text(class.name()))])
            }
            Award::CleanRound => ("SURVIVAL", vec![]),
            Award::RoundClear { round } => {
                ("ROUND_CLEAR", vec![("round", Int(round))])
            }
        }
    }
}
