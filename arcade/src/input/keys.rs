//! The keyboard: which key is which wing in flight, and which way it moves a
//! menu. Keys are known by their `KeyboardEvent.code`, the place on the board
//! and not the letter printed there, so WASD is the same cluster on every
//! layout.
use super::Move;
use crate::sim::state::Side;

/// What a key does while the bird flies.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InFlight {
    Wing(Side),
    /// A hard, straight-up flap, as if both wings were pressed at once.
    BothWings,
    Dart,
    Pause,
}

/// A key the game knows.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Key {
    pub in_flight: InFlight,
    pub in_menu: Move,
}

const KEYS: [(&str, InFlight, Move); 11] = [
    ("ArrowLeft", InFlight::Wing(Side::Left), Move::Left),
    ("KeyA", InFlight::Wing(Side::Left), Move::Left),
    ("ArrowRight", InFlight::Wing(Side::Right), Move::Right),
    ("KeyD", InFlight::Wing(Side::Right), Move::Right),
    ("ArrowUp", InFlight::BothWings, Move::Up),
    ("KeyW", InFlight::BothWings, Move::Up),
    ("Space", InFlight::BothWings, Move::Accept),
    ("Enter", InFlight::BothWings, Move::Accept),
    ("ArrowDown", InFlight::Dart, Move::Down),
    ("KeyS", InFlight::Dart, Move::Down),
    ("Escape", InFlight::Pause, Move::Back),
];

/// While one of these is down a Mac sends no key-up for the other keys, so
/// its own release lets go of every key held.
const KEYS_THAT_SWALLOW_RELEASES: [&str; 2] = ["MetaLeft", "MetaRight"];

/// The key with this code, if the game has a use for it.
pub fn named(code: &str) -> Option<Key> {
    KEYS.iter()
        .find(|(name, ..)| *name == code)
        .map(|&(_, in_flight, in_menu)| Key { in_flight, in_menu })
}

/// Whether releasing this key must release every other.
pub fn swallows_releases(code: &str) -> bool {
    KEYS_THAT_SWALLOW_RELEASES.contains(&code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrows_and_wasd_are_the_same_keys() {
        for (arrow, letter) in [
            ("ArrowLeft", "KeyA"),
            ("ArrowRight", "KeyD"),
            ("ArrowUp", "KeyW"),
            ("ArrowDown", "KeyS"),
        ] {
            assert!(named(arrow).is_some(), "{arrow}");
            assert_eq!(named(arrow), named(letter), "{arrow} and {letter}");
        }
    }

    #[test]
    fn a_key_the_game_has_no_use_for_is_nothing() {
        for code in ["", "KeyQ", "arrowleft", "MetaLeft", "Tab", "F5"] {
            assert_eq!(named(code), None, "{code:?}");
        }
    }
}
