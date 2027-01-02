//! The keyboard: which key is which wing in flight, and which way it moves a
//! menu. Keys are known by their `KeyboardEvent.code`, the place on the board
//! and not the letter printed there, so WASD is the same cluster on every
//! layout.
use super::beats::Dart;
use super::wings::{Holder, Wings};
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
            InFlight::Beat(wings) => self.hold(Holder::Key(code.into()), wings),
            InFlight::Dart => {
                self.beats.dart(match self.held() {
                    Some(Wings::One(side)) => Dart::Towards(side),
                    _ => Dart::Ahead,
                });
            }
            InFlight::Pause => self.say(Move::Pause),
        }
    }

    pub(super) fn key_up(&mut self, code: &str) {
        if KEYS_THAT_SWALLOW_RELEASES.contains(&code) {
            self.holders
                .retain(|(holder, _)| !matches!(holder, Holder::Key(_)));
        } else {
            self.release(&Holder::Key(code.into()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Bird;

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

    /// The keys that beat a wing or both, in flight, and what they beat.
    fn wing_keys() -> impl Iterator<Item = (&'static str, Wings)> {
        KEYS.into_iter().filter_map(|(code, in_flight, _)| match in_flight {
            InFlight::Beat(wings) => Some((code, wings)),
            _ => None,
        })
    }

    fn flying() -> Controls {
        let mut controls = Controls::new(Device::Keys);
        controls.set_mode(Mode::Flying);
        controls
    }

    fn held(controls: &Controls) -> [bool; 2] {
        [Side::Left, Side::Right].map(|side| controls.wing_held(side))
    }

    #[test]
    fn a_key_that_comes_up_takes_no_wing_from_another() {
        for (kept, wings) in wing_keys() {
            for (tapped, _) in wing_keys().filter(|(code, _)| *code != kept) {
                let mut controls = flying();
                controls.key_down(kept);
                controls.key_down(tapped);
                controls.key_up(tapped);
                assert_eq!(
                    held(&controls),
                    [Side::Left, Side::Right].map(|side| wings.has(side)),
                    "{kept} is held, and {tapped} was tapped"
                );
                controls.key_up(kept);
                assert_eq!(held(&controls), [false; 2], "{kept} is up");
            }
        }
    }

    #[test]
    fn every_key_that_goes_down_beats_its_wings() {
        let bird = Bird { can_flap: true, facing: Side::Right };
        for (kept, _) in wing_keys() {
            // It may be the same key, whose release went unheard.
            for (pressed, wings) in wing_keys() {
                let mut controls = flying();
                controls.key_down(kept);
                assert!(controls.tick(bird).flap.is_some());
                controls.now_ms = 1000.0;
                controls.key_down(pressed);
                assert_eq!(
                    controls.tick(bird).flap,
                    Some(wings.flap()),
                    "{kept} is held, and {pressed} goes down"
                );
            }
        }
    }

    #[test]
    fn a_key_the_game_has_no_use_for_is_nothing() {
        for code in ["", "KeyQ", "arrowleft", "MetaLeft", "Tab", "F5"] {
            assert_eq!(named(code), None, "{code:?}");
        }
    }
}
