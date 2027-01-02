//! What is on record in `golden/`: the flights, and whatever else a test is
//! held to. `golden/README.md` says how it is recorded anew.
// Every test has a copy of this module of its own, and none needs all of it.
#![allow(dead_code)]
use std::path::PathBuf;
use struthio::sim::{Input, State};

/// A flight on record: the seed it starts from, and `name.frames`, which holds
/// what was pressed in every tick, a byte a tick.
pub struct Recording {
    pub name: &'static str,
    pub seed: u32,
    /// Whether its bird is kept alive: see `shield`.
    pub shielded: bool,
}

pub const CLIMB: Recording =
    Recording { name: "climb", seed: 11, shielded: true };
pub const MORTAL: Recording =
    Recording { name: "mortal", seed: 77, shielded: false };
pub const WILD: Recording =
    Recording { name: "wild", seed: 2024, shielded: true };
pub const WILD_MORTAL: Recording =
    Recording { name: "wild_mortal", seed: 5, shielded: false };
pub const NOUGHT: Recording =
    Recording { name: "nought", seed: 0, shielded: false };

impl Recording {
    pub fn file(&self) -> String {
        format!("{}.frames", self.name)
    }

    pub fn inputs(&self) -> Vec<Input> {
        read(&self.file()).into_iter().map(Input::from_byte).collect()
    }

    /// What is done before every tick of it.
    pub fn prepare(&self, state: &mut State) {
        if self.shielded {
            shield(state);
        }
    }
}

/// Keeps a run from ending, when it is done before every tick: there are
/// always lives left, and a lost joust is a clash. That is a device of the
/// tests and no part of the game, so that one flight climbs ten rounds and
/// meets everything on the way.
pub fn shield(state: &mut State) {
    state.lives = state.lives.max(3);
    state.player.invulnerable = state.player.invulnerable.max(2);
}

/// Whether everything is to be recorded anew.
pub fn anew() -> bool {
    std::env::var_os("STRUTHIO_BLESS").is_some()
}

fn place_of(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden").join(name)
}

pub fn read(name: &str) -> Vec<u8> {
    std::fs::read(place_of(name))
        .unwrap_or_else(|error| panic!("golden/{name}: {error}"))
}

pub fn write(name: &str, bytes: &[u8]) {
    std::fs::write(place_of(name), bytes)
        .unwrap_or_else(|error| panic!("golden/{name}: {error}"));
}

/// Holds what a test has made to what is on record, line by line.
pub fn hold(name: &str, made: &str) {
    if anew() {
        write(name, made.as_bytes());
    }
    let recorded = String::from_utf8(read(name)).expect("a text");
    for (i, (made, recorded)) in made.lines().zip(recorded.lines()).enumerate()
    {
        assert_eq!(made, recorded, "line {} of golden/{name}", i + 1);
    }
    assert_eq!(made.len(), recorded.len(), "the length of golden/{name}");
}
