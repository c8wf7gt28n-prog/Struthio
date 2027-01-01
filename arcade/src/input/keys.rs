//! The keyboard: which key is which wing in flight, and which way it moves a
//! menu. Keys are known by their `KeyboardEvent.code`, the place on the board
//! and not the letter printed there, so WASD is the same cluster on every
//! layout.
use super::beats::Dart;
use super::wings::Wings;
use super::{Controls, Device, Mode, Move};
use crate::sim::state::Side;

/// What a key does while the bird flies.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum InFlight {
    Beat(Wings),
    Dart,
    Pause,
}

const LEFT: InFlight = InFlight::Beat(Wings::One(Side::Left));
const RIGHT: InFlight = InFlight::Beat(Wings::One(Side::Right));
const BOTH: InFlight = InFlight::Beat(Wings::Both);

/// Every key the game has a use for: in flight, and on a menu.
const KEYS: [(&str, InFlight, Move); 11] = [
    ("ArrowLeft", LEFT, Move::Left),
    ("KeyA", LEFT, Move::Left),
    ("ArrowRight", RIGHT, Move::Right),
    ("KeyD", RIGHT, Move::Right),
    ("ArrowUp", BOTH, Move::Up),
    ("KeyW", BOTH, Move::Up),
    ("Space", BOTH, Move::Accept),
    ("Enter", BOTH, Move::Accept),
    ("ArrowDown", InFlight::Dart, Move::Down),
    ("KeyS", InFlight::Dart, Move::Down),
    ("Escape", InFlight::Pause, Move::Back),
];

/// While one of these is down a Mac sends no key-up for the other keys, so
/// its own release lets go of every key held.
const KEYS_THAT_SWALLOW_RELEASES: [&str; 2] = ["MetaLeft", "MetaRight"];

/// What the key with this code does in flight and on a menu, if the game has a
/// use for it.
fn named(code: &str) -> Option<(InFlight, Move)> {
    KEYS.iter()
        .find(|(name, ..)| *name == code)
        .map(|&(_, in_flight, in_menu)| (in_flight, in_menu))
}

/// Whether the key with this code beats a wing, or both, in flight.
pub fn is_wing_key(code: &str) -> bool {
    matches!(named(code), Some((InFlight::Beat(_), _)))
}

impl Controls {
    pub(super) fn key_down(&mut self, code: &str) {
        let Some((in_flight, in_menu)) = named(code) else { return };
        // A phone's own way back is told as Escape: it does not mean that there
        // is a keyboard.
        if in_flight != InFlight::Pause {
            self.device = Device::Keys;
        }
        if self.mode == Mode::Menu {
            return self.say(in_menu);
        }
        match in_flight {
            InFlight::Beat(wings) => self.hold_keys(wings),
            InFlight::Dart => {
                self.beats.dart(match self.keys_held {
                    Some(Wings::One(side)) => Dart::Towards(side),
                    _ => Dart::Ahead,
                });
            }
            InFlight::Pause => self.say(Move::Pause),
        }
    }

    /// A key beats its wings, unless another key holds them already.
    fn hold_keys(&mut self, wings: Wings) {
        let before = self.keys_held;
        self.keys_held = Some(wings.and(before));
        if self.keys_held != before {
            self.press(wings);
        }
    }

    pub(super) fn key_up(&mut self, code: &str) {
        if KEYS_THAT_SWALLOW_RELEASES.contains(&code) {
            self.keys_held = None;
        } else if let Some((InFlight::Beat(wings), _)) = named(code) {
            self.keys_held =
                self.keys_held.and_then(|held| held.without(wings));
        }
    }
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
