//! The digest of a tick, exactly as the old game took it: the fingerprint of
//! canonical JSON (the keys in the order of the alphabet, whole numbers only)
//! that holds everything that happened in the tick and the state it left. Each
//! digest is chained to the one before, so two runs that end in the same link
//! are the same run.
#![allow(dead_code)]
use struthio::fingerprint::fingerprint;
use struthio::save::state;
use struthio::sim::event::{Award, Checkpoint, Death};
use struthio::sim::tower::ISLANDS;
use struthio::sim::{Event, State, rng};

/// The first link of a run's chain.
pub fn chain_start(seed: u32) -> String {
    let seed = rng::seed(seed);
    let text = format!(r#"{{"game":"STRUTHIO-ARCADE","seed":{seed}}}"#);
    fingerprint(text.as_bytes())
}

pub fn chain_next(link: &str, tick: &str) -> String {
    let text = format!(r#"{{"prev":"{link}","tick":"{tick}"}}"#);
    fingerprint(text.as_bytes())
}

/// The digest of a tick: its events, and the state it left.
pub fn tick_digest(state: &State, events: &[Event]) -> String {
    let first_serial = state.event_serial - events.len() as i64 + 1;
    let events: Vec<String> = events
        .iter()
        .zip(first_serial..)
        .map(|(event, serial)| event_json(event, serial))
        .collect();
    let (events, state) = (events.join(","), state::write(state));
    let text = format!(r#"{{"events":[{events}],"state":{state}}}"#);
    fingerprint(text.as_bytes())
}

fn event_json(event: &Event, serial: i64) -> String {
    let mut fields = spelled(event);
    fields.push(int("serial", serial));
    fields.sort_by_key(|(name, _)| *name);
    let fields: Vec<String> = fields
        .iter()
        .map(|(name, value)| format!(r#""{name}":{value}"#))
        .collect();
    format!("{{{}}}", fields.join(","))
}

/// A field of an event: its name, and its value as JSON.
pub type Field = (&'static str, String);

fn int(name: &'static str, n: i64) -> Field {
    (name, n.to_string())
}

fn flag(name: &'static str, set: bool) -> Field {
    (name, set.to_string())
}

fn text(name: &'static str, text: &str) -> Field {
    (name, format!("\"{text}\""))
}

/// An event in the old game's words.
pub fn spelled(event: &Event) -> Vec<Field> {
    let (kind, mut fields) = match *event {
        Event::Score { award, amount } => {
            let mut fields = spelled_award(award);
            fields.push(int("amount", amount));
            ("SCORE_AWARD", fields)
        }
        Event::ExtraLife { lives } => ("EXTRA_LIFE", vec![int("lives", lives)]),
        Event::Checkpoint(moment) => {
            let reason = match moment {
                Checkpoint::Death => "DEATH",
                Checkpoint::RoundStart => "ROUND_START",
                Checkpoint::RoundClear => "ROUND_CLEAR",
                Checkpoint::GameOver => "GAMEOVER",
            };
            ("CHECKPOINT_REQUEST", vec![text("reason", reason)])
        }
        Event::GameOver => ("GAMEOVER", vec![]),
        Event::Flap(kind) => ("FLAP", vec![text("kind", kind.name())]),
        Event::FlapChord => ("FLAP_CHORD", vec![]),
        Event::Dart(side) => ("DART", vec![text("side", side.name())]),
        Event::LavaContact => ("LAVA_CONTACT", vec![]),
        Event::LavaRescue => ("LAVA_RESCUE", vec![]),
        Event::PlayerDeath(cause) => {
            let cause = match cause {
                Death::Joust => "JOUST",
                Death::Lava => "LAVA",
            };
            ("PLAYER_DEATH", vec![text("cause", cause)])
        }
        Event::RespawnScheduled => ("RESPAWN_SCHEDULED", vec![]),
        Event::Check { island } => {
            ("TOWER_CHECK", vec![text("island", ISLANDS[island].id)])
        }
        Event::JoustClash { a, b } => {
            ("JOUST_CLASH", vec![int("a", a), int("b", b)])
        }
        Event::JoustWin { rival, class } => {
            ("JOUST_WIN", vec![int("rival", rival), text("cls", class.name())])
        }
        Event::Spawn { actor, class, ghost, from_above } => {
            let fields = vec![
                int("actor", actor),
                text("cls", class.name()),
                text("ghost", ghost.name()),
                flag("fromAbove", from_above),
            ];
            ("SPAWN", fields)
        }
        Event::Mount { actor } => ("MOUNT", vec![int("actor", actor)]),
        Event::Despawn { actor } => ("DESPAWN", vec![int("actor", actor)]),
        Event::EggTaken { actor, chain } => {
            ("EGG", vec![int("actor", actor), int("chain", chain)])
        }
        Event::Hatch { actor } => ("HATCH", vec![int("actor", actor)]),
        Event::Remount { actor } => ("REMOUNT", vec![int("actor", actor)]),
        Event::RoundStart { round } => {
            ("ROUND_START", vec![int("round", round)])
        }
        Event::Go { round } => ("TOWER_GO", vec![int("round", round)]),
        Event::Ring { order, count } => {
            let fields = vec![
                text("ringId", &format!("TWR_R{order}")),
                int("order", order),
                int("count", count),
                int("total", 6),
            ];
            ("RING", fields)
        }
        Event::GoldRingOpen { round } => {
            ("GOLD_RING_OPEN", vec![int("round", round)])
        }
        Event::GoldRing => {
            let fields = vec![
                text("ringId", "TWR_GOLD"),
                int("order", 7),
                flag("gold", true),
                int("count", 6),
                int("total", 6),
            ];
            ("RING", fields)
        }
        Event::Blast { actor, x, y, armed, amount } => {
            let fields = vec![
                int("actor", actor),
                int("x", x),
                int("y", y),
                flag("armed", armed),
                int("amount", amount),
            ];
            ("TOWER_BLAST", fields)
        }
        Event::RoundClear { round, blasted, clean } => {
            let fields = vec![
                int("round", round),
                int("blasted", blasted),
                flag("clean", clean),
            ];
            ("ROUND_CLEAR", fields)
        }
    };
    fields.push(text("type", kind));
    fields
}

fn spelled_award(award: Award) -> Vec<Field> {
    let (kind, mut fields) = match award {
        Award::Joust { class, tier } => {
            ("JOUST", vec![text("cls", class.name()), int("tier", tier)])
        }
        Award::Egg { chain } => ("EGG", vec![int("chain", chain)]),
        Award::Ring { order } => ("RING", vec![int("order", order)]),
        Award::Blast { class } => ("BLAST", vec![text("cls", class.name())]),
        Award::CleanRound => ("SURVIVAL", vec![]),
        Award::RoundClear { round } => {
            ("ROUND_CLEAR", vec![int("round", round)])
        }
    };
    fields.push(text("kind", kind));
    fields
}
