//! Fingers, keys and pads turned into wing beats.
//!
//! One [`Controls`] hears every [`Signal`] the host sends and reads the same
//! devices two ways. While the bird flies ([`Mode::Flying`]) it answers, once a
//! tick, with the [`Input`] the rules want: which wing is held, the wing beat
//! that has waited longest, a dart. On a menu ([`Mode::Menu`]) it answers with
//! [`Move`]s: up, down, left, right, accept, back, and taps at a place on the
//! frame.
//!
//! The wings are the left and right arrows (or A and D), the two wing pads
//! under the thumbs, and a controller's stick or d-pad. Two wings pressed
//! together are one hard, straight-up flap; so is the spot between them, Up, W,
//! Space, Enter, or a controller's face buttons, bumpers and triggers. When two
//! presses are one beat is told in `thumbs.rs`. A downward flick on a wing pad,
//! or Down or S, is a dart.
//!
//! What the arcade does with it:
//!
//! - hands over every signal as it arrives, with the time of its frame:
//!   `controls.hear(&signal, now_ms)`;
//! - says where the wing pads are whenever the frame's layout changes
//!   ([`Controls::set_wing_pads`]), and whether the bird is flying
//!   ([`Controls::set_mode`]): a change of mode lets go of everything, so the
//!   press that left a menu is not also a wing beat;
//! - once for every tick flown, steps the rules with
//!   `controls.tick(Bird::of(&state))`, and calls [`Controls::let_go`] when the
//!   bird dies;
//! - once a tick, reads [`Controls::moves`]: in flight there is only
//!   [`Move::Pause`]; on a menu, what each move means is the menu's business;
//! - draws the pads lit by [`Controls::wing_held`], and chooses its prompts
//!   (and whether to draw the pads at all) by [`Controls::device`].
//!
//! Places are frame pixels: x to the right, y down, from the frame's top left.
//!
//! ```
//! use struthio::host::Signal;
//! use struthio::input::{Bird, Controls, Device, Mode, Move};
//! use struthio::sim::state::{Flap, Side};
//!
//! let key = |code: &str| {
//!     Signal::Key { code: code.into(), down: true, repeat: false }
//! };
//! let mut controls = Controls::new(Device::Touch);
//!
//! // On a menu the keys choose.
//! controls.hear(&key("ArrowDown"), 0.0);
//! controls.hear(&key("Enter"), 16.0);
//! assert_eq!(controls.moves(), [Move::Down, Move::Accept]);
//!
//! // In flight they beat the wings: two arrows pressed close together are one
//! // straight flap, which the next tick hands to the rules.
//! controls.set_mode(Mode::Flying);
//! controls.hear(&key("ArrowLeft"), 1000.0);
//! controls.hear(&key("ArrowRight"), 1040.0);
//! let input = controls.tick(Bird { can_flap: true, facing: Side::Right });
//! assert_eq!((input.flap, input.chord), (Some(Flap::Straight), true));
//! assert_eq!(controls.device(), Device::Keys);
//! ```
mod beats;
mod fingers;
mod keys;
mod pads;
mod thumbs;
mod wing_pads;
mod wings;

use std::collections::BTreeMap;

use crate::host::Signal;
use crate::sim::state::{Shell, Side};
use crate::sim::{Input, State};
use beats::Beats;
use fingers::Finger;
use pads::{Pads, Reading};
use thumbs::Thumbs;
use wings::Wings;

pub use keys::is_wing_key;
pub use thumbs::Grace;
pub use wing_pads::{DART_TRAVEL, WingPads};

/// What the devices are being read for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// The bird is in the air: presses are wing beats.
    Flying,
    /// A title, a pause or a game over: presses move a menu.
    Menu,
}

/// The kind of device a player used last.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Device {
    /// A finger, a pen or a mouse, anywhere on the frame.
    Touch,
    Keys,
    Pad,
}

/// One thing a player did that a menu may care about.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Move {
    Up,
    Down,
    Left,
    Right,
    Accept,
    Back,
    /// Asked for in flight: Escape, or a controller's Start.
    Pause,
    /// A finger tapped the frame here, in frame pixels, away from the wings.
    Tap {
        x: f32,
        y: f32,
    },
}

/// What the controls must know about the bird to hand over a tick's input.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bird {
    /// It is ready for a wing beat. When it is not, a beat waits a few ticks
    /// rather than being wasted.
    pub can_flap: bool,
    /// The way it faces. A dart goes that way when no side was chosen, and the
    /// thumbs note it, to turn the bird back after a late second wing.
    pub facing: Side,
}

impl Bird {
    /// The bird of a run as it stands before its next tick. It is ready when
    /// its wings have rested from the last beat, it has breath left, and it is
    /// in sight. The rules let the wings rest first and look then, so they
    /// would take a beat one tick sooner.
    pub fn of(state: &State) -> Bird {
        let player = &state.player;
        let ready =
            player.flap_cooldown == 0 && player.wing > 0 && player.active();
        Bird {
            can_flap: state.shell != Shell::Play || ready,
            facing: Side::of(player.facing),
        }
    }
}

/// Everything a player holds, presses and touches, read as wing beats or as
/// moves on a menu. The arcade has one, hands it every signal, and asks it for
/// one `Input` a tick.
pub struct Controls {
    mode: Mode,
    device: Device,
    /// When the signal that is being heard arrived.
    now_ms: f64,
    thumbs: Thumbs,
    beats: Beats,
    wing_pads: WingPads,
    fingers: BTreeMap<u32, Finger>,
    /// The fingers on a menu's wings have had their say (both were down, or
    /// one was taken away): lifting the others moves nothing.
    menu_answered: bool,
    keys_held: Option<Wings>,
    pads: Pads,
    pads_said: Reading,
    /// The wings that sticks and d-pads hold. A pad's flap button beats both
    /// wings and holds neither, so that the stick goes on steering.
    pads_held: Option<Wings>,
    moves: Vec<Move>,
}

/// Moves nobody has asked for are kept up to this many; then the oldest go.
const MOVES_KEPT: usize = 32;

impl Controls {
    /// Controls on a menu, with nothing held and the wing pads lying over the
    /// bottom of the playfield. `device` is the one to assume until a player
    /// touches something.
    pub fn new(device: Device) -> Controls {
        Controls::with_grace(device, Grace::GIVEN)
    }

    /// The same, more or less forgiving than this game is.
    pub fn with_grace(device: Device, grace: Grace) -> Controls {
        Controls {
            mode: Mode::Menu,
            device,
            now_ms: 0.0,
            thumbs: Thumbs::new(grace),
            beats: Beats::default(),
            wing_pads: WingPads::default(),
            fingers: BTreeMap::new(),
            menu_answered: false,
            keys_held: None,
            pads: Pads::default(),
            pads_said: Reading::default(),
            pads_held: None,
            moves: Vec::new(),
        }
    }

    /// Something happened outside. `now_ms` is the time of the frame the
    /// signal arrived in, on any steady clock: it decides whether two presses
    /// are one beat. Signals that are not about controls are ignored.
    pub fn hear(&mut self, signal: &Signal, now_ms: f64) {
        self.now_ms = now_ms;
        match signal {
            Signal::Pointer { id, phase, x, y, .. } => {
                self.touch(*id, *phase, [*x, *y])
            }
            Signal::Key { code, down: true, repeat: false } => {
                self.key_down(code)
            }
            Signal::Key { code, down: false, .. } => self.key_up(code),
            Signal::Pad { index, standard, buttons, axes } => {
                let said = self.pads.read(*index, *standard, *buttons, axes);
                self.pads_say(said);
            }
            Signal::PadGone { index } => {
                let said = self.pads.unplug(*index);
                self.pads_say(said);
            }
            Signal::Focus(false) => self.drop_everything(),
            _ => {}
        }
    }

    /// Where the wing pads are now. A finger already down keeps the wing it
    /// landed on. The pads are there to be touched even when the screen does
    /// not draw them, and a finger near one or in the gap between them means
    /// the nearer wing.
    pub fn set_wing_pads(&mut self, pads: WingPads) {
        self.wing_pads = pads;
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// Switches between flying and a menu. A change lets go of everything:
    /// what is still held down does nothing until it is pressed again. The
    /// wings under a finger that chose on the menu stay lit.
    pub fn set_mode(&mut self, mode: Mode) {
        if mode == self.mode {
            return;
        }
        self.mode = mode;
        self.fingers.retain(|_, finger| {
            mode == Mode::Flying && matches!(finger, Finger::Choosing { .. })
        });
        self.menu_answered = false;
        self.let_go();
    }

    /// Lets go of every wing and forgets every beat that waits: for when the
    /// bird dies. Keys and buttons still down stay unheard until released.
    pub fn let_go(&mut self) {
        self.thumbs.let_go();
        self.beats.clear();
        self.keys_held = None;
        self.pads_held = None;
        for finger in self.fingers.values_mut() {
            if let Finger::Flapping { holds, .. } = finger {
                *holds = None;
            }
        }
    }

    /// The player has looked away, and no lift will be heard.
    fn drop_everything(&mut self) {
        self.fingers.clear();
        self.menu_answered = false;
        self.let_go();
    }

    /// The input for the next tick of the rules. Call it once for every tick
    /// flown; on a menu there is none. The flap it carries is never
    /// `Flap::Plain`: that kind belongs to recordings that say nothing of
    /// wings.
    pub fn tick(&mut self, bird: Bird) -> Input {
        if self.mode == Mode::Menu {
            return Input::default();
        }
        let beat = self.beats.next_flap(bird.can_flap);
        let late_wing = beat.is_some_and(|beat| beat.late);
        let towards = self.thumbs.steer(self.held(), bird.facing, late_wing);
        Input {
            left: towards == Some(Side::Left),
            right: towards == Some(Side::Right),
            flap: beat.map(|beat| beat.wings.flap()),
            chord: beat.is_some_and(|beat| beat.wings == Wings::Both),
            dart: self.beats.next_dart(bird.facing),
        }
    }

    /// The moves made since this was last asked, oldest first. On a menu a
    /// finger on a wing is `Left` or `Right` when it lifts, both wings down
    /// together (or the spot for both) are `Accept`, and a finger anywhere
    /// else is a `Tap`.
    pub fn moves(&mut self) -> Vec<Move> {
        std::mem::take(&mut self.moves)
    }

    /// Whether a wing is down now, by any device: its pad lights up.
    pub fn wing_held(&self, side: Side) -> bool {
        let lit = self.fingers.values().filter_map(Finger::lit);
        self.held().into_iter().chain(lit).any(|wings| wings.has(side))
    }

    /// Whether a finger now down has flicked into a dart: the pads flare.
    pub fn darting(&self) -> bool {
        self.fingers.values().any(|finger| {
            matches!(finger, Finger::Flapping { darted: true, .. })
        })
    }

    /// The kind of device used last: which prompts to show, and whether to
    /// show the wing pads at all.
    pub fn device(&self) -> Device {
        self.device
    }

    /// Wings were pressed in flight, by whatever means: that is a beat of
    /// their own, unless a single wing joins the other one's.
    fn press(&mut self, wings: Wings) {
        let Wings::One(side) = wings else { return self.beats.flap(wings) };
        let first = side.other();
        let first_held = self.held().is_some_and(|held| held.has(first));
        if self.thumbs.join(side, self.now_ms, first_held) {
            self.beats.straighten(first, self.thumbs.grace.in_the_air);
        } else {
            self.beats.flap(wings);
        }
    }

    /// The wings that are held, by all the devices together.
    fn held(&self) -> Option<Wings> {
        self.fingers
            .values()
            .filter_map(Finger::held)
            .chain(self.keys_held)
            .chain(self.pads_held)
            .fold(None, |all, wings| Some(wings.and(all)))
    }

    fn say(&mut self, a_move: Move) {
        if self.moves.len() == MOVES_KEPT {
            self.moves.remove(0);
        }
        self.moves.push(a_move);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{Phase, Tool};
    use crate::sim::state::Flap;

    const ON_LEFT: [f32; 2] = [100.0, 1000.0];
    const ON_RIGHT: [f32; 2] = [600.0, 1000.0];
    const OFF_THE_WINGS: [f32; 2] = [384.0, 400.0];
    const BIRD: Bird = Bird { can_flap: true, facing: Side::Right };

    fn key(code: &str, down: bool) -> Signal {
        Signal::Key { code: code.into(), down, repeat: false }
    }

    fn finger(id: u32, phase: Phase, [x, y]: [f32; 2]) -> Signal {
        Signal::Pointer { id, phase, tool: Tool::Finger, x, y }
    }

    fn pad(buttons: u32) -> Signal {
        Signal::Pad { index: 0, standard: true, buttons, axes: vec![0.0, 0.0] }
    }

    fn flying() -> Controls {
        let mut controls = Controls::new(Device::Touch);
        controls.set_mode(Mode::Flying);
        controls
    }

    fn hear(controls: &mut Controls, signals: &[Signal]) {
        for signal in signals {
            controls.hear(signal, 0.0);
        }
    }

    #[test]
    fn on_a_menu_the_keys_move_and_choose() {
        let mut controls = Controls::new(Device::Touch);
        let moved = [
            ("ArrowUp", Move::Up),
            ("KeyW", Move::Up),
            ("ArrowDown", Move::Down),
            ("KeyS", Move::Down),
            ("ArrowLeft", Move::Left),
            ("KeyA", Move::Left),
            ("ArrowRight", Move::Right),
            ("KeyD", Move::Right),
            ("Space", Move::Accept),
            ("Enter", Move::Accept),
            ("Escape", Move::Back),
        ];
        for (code, a_move) in moved {
            hear(&mut controls, &[key(code, true), key(code, false)]);
            assert_eq!(controls.moves(), [a_move], "{code}");
        }
        assert_eq!(
            controls.tick(BIRD),
            Input::default(),
            "and none of it reaches the bird"
        );
        assert!(
            !controls.wing_held(Side::Left) && !controls.wing_held(Side::Right)
        );
    }

    #[test]
    fn a_key_held_down_moves_a_menu_once() {
        let mut controls = Controls::new(Device::Touch);
        controls.hear(&key("ArrowDown", true), 0.0);
        for _ in 0..30 {
            controls.hear(
                &Signal::Key {
                    code: "ArrowDown".into(),
                    down: true,
                    repeat: true,
                },
                0.0,
            );
        }
        assert_eq!(controls.moves(), [Move::Down]);
    }

    #[test]
    fn moves_are_handed_over_once() {
        let mut controls = flying();
        controls.hear(&key("Escape", true), 0.0);
        assert_eq!(controls.moves(), [Move::Pause]);
        assert_eq!(controls.moves(), []);
    }

    #[test]
    fn moves_nobody_asks_for_do_not_pile_up_for_ever() {
        let mut controls = Controls::new(Device::Touch);
        for _ in 0..1000 {
            controls.hear(&key("ArrowUp", true), 0.0);
        }
        controls.hear(&key("Enter", true), 0.0);
        let moves = controls.moves();
        assert_eq!(moves.len(), MOVES_KEPT);
        assert_eq!(
            moves.last(),
            Some(&Move::Accept),
            "the newest are the ones kept"
        );
    }

    #[test]
    fn a_tap_on_a_menu_is_reported_where_the_finger_landed() {
        let mut controls = Controls::new(Device::Keys);
        hear(
            &mut controls,
            &[
                finger(1, Phase::Down, OFF_THE_WINGS),
                finger(1, Phase::Move, [390.0, 410.0]),
                finger(1, Phase::Up, [390.0, 410.0]),
            ],
        );
        assert_eq!(controls.moves(), [Move::Tap { x: 384.0, y: 400.0 }]);
    }

    #[test]
    fn a_finger_that_wandered_or_was_taken_away_has_not_tapped() {
        let mut controls = Controls::new(Device::Touch);
        hear(
            &mut controls,
            &[
                finger(1, Phase::Down, OFF_THE_WINGS),
                finger(1, Phase::Up, [384.0, 431.0]),
            ],
        );
        hear(
            &mut controls,
            &[
                finger(2, Phase::Down, OFF_THE_WINGS),
                finger(2, Phase::Cancel, OFF_THE_WINGS),
            ],
        );
        hear(
            &mut controls,
            &[
                finger(3, Phase::Down, OFF_THE_WINGS),
                Signal::Focus(false),
                finger(3, Phase::Up, OFF_THE_WINGS),
            ],
        );
        assert_eq!(controls.moves(), []);
    }

    #[test]
    fn in_flight_a_touch_off_the_wings_does_nothing() {
        let mut controls = flying();
        hear(
            &mut controls,
            &[
                finger(1, Phase::Down, OFF_THE_WINGS),
                finger(1, Phase::Up, OFF_THE_WINGS),
            ],
        );
        assert_eq!(controls.tick(BIRD), Input::default());
        assert_eq!(controls.moves(), []);
    }

    #[test]
    fn a_held_mouse_button_on_a_pad_is_a_finger() {
        let mut controls = flying();
        let mouse = |phase, [x, y]: [f32; 2]| Signal::Pointer {
            id: 0,
            phase,
            tool: Tool::Mouse,
            x,
            y,
        };
        controls.hear(&mouse(Phase::Move, ON_RIGHT), 0.0);
        assert_eq!(
            controls.tick(BIRD),
            Input::default(),
            "a mouse passing over a pad presses nothing"
        );
        controls.hear(&mouse(Phase::Down, ON_RIGHT), 0.0);
        let input = controls.tick(BIRD);
        assert_eq!((input.right, input.flap), (true, Some(Flap::Right)));
        controls.hear(&mouse(Phase::Move, [600.0, 1100.0]), 0.0);
        assert_eq!(controls.tick(BIRD).dart, Some(Side::Right));
        controls.hear(&mouse(Phase::Up, [600.0, 1100.0]), 0.0);
        assert!(!controls.wing_held(Side::Right));
    }

    #[test]
    fn a_finger_that_lands_again_without_lifting_starts_afresh() {
        let mut controls = flying();
        hear(
            &mut controls,
            &[
                finger(1, Phase::Down, ON_LEFT),
                finger(1, Phase::Down, ON_RIGHT),
            ],
        );
        assert!(
            !controls.wing_held(Side::Left) && controls.wing_held(Side::Right)
        );
        controls.hear(&finger(1, Phase::Up, ON_RIGHT), 0.0);
        assert!(!controls.wing_held(Side::Right));
    }

    #[test]
    fn the_pads_flare_while_a_finger_that_darted_stays_down() {
        let mut controls = flying();
        controls.hear(&finger(1, Phase::Down, ON_LEFT), 0.0);
        assert!(!controls.darting());
        controls.hear(&finger(1, Phase::Move, [100.0, 1100.0]), 0.0);
        assert!(controls.darting());
        controls.hear(&finger(1, Phase::Up, [100.0, 1100.0]), 0.0);
        assert!(!controls.darting());
    }

    #[test]
    fn the_device_used_last_is_remembered() {
        let mut controls = Controls::new(Device::Keys);
        assert_eq!(controls.device(), Device::Keys);
        controls.hear(&finger(1, Phase::Down, OFF_THE_WINGS), 0.0);
        assert_eq!(controls.device(), Device::Touch);
        controls.hear(&pad(0), 0.0);
        assert_eq!(
            controls.device(),
            Device::Touch,
            "a pad that only lies there has not been used"
        );
        controls.hear(&pad(1), 0.0);
        assert_eq!(controls.device(), Device::Pad);
        hear(
            &mut controls,
            &[
                key("ShiftLeft", true),
                key("KeyA", false),
                finger(1, Phase::Move, ON_LEFT),
                finger(1, Phase::Up, ON_LEFT),
            ],
        );
        assert_eq!(
            controls.device(),
            Device::Pad,
            "nor has a key the game does not know, a release or a moving mouse"
        );
        controls.hear(&key("Escape", true), 0.0);
        assert_eq!(
            controls.device(),
            Device::Pad,
            "nor has the way back, which a phone has without a keyboard"
        );
        controls.hear(&key("KeyA", true), 0.0);
        assert_eq!(controls.device(), Device::Keys);
    }

    #[test]
    fn the_key_that_leaves_a_menu_flaps_if_the_arcade_hands_it_over_again() {
        let mut controls = Controls::new(Device::Keys);
        let start = key("ArrowRight", true);
        controls.hear(&start, 0.0);
        assert_eq!(controls.moves(), [Move::Right]);
        controls.set_mode(Mode::Flying);
        assert_eq!(
            controls.tick(BIRD),
            Input::default(),
            "by itself the key that chose does not flap"
        );
        controls.hear(&start, 0.0);
        let input = controls.tick(BIRD);
        assert_eq!((input.right, input.flap), (true, Some(Flap::Right)));
    }

    #[test]
    fn unplugging_one_pad_does_not_press_the_other_again() {
        let mut controls = flying();
        let second =
            Signal::Pad { index: 1, standard: true, buttons: 0, axes: vec![] };
        hear(&mut controls, &[pad(1), second]);
        assert_eq!(controls.tick(BIRD).flap, Some(Flap::Straight));
        controls.hear(&Signal::PadGone { index: 1 }, 0.0);
        assert_eq!(controls.tick(BIRD).flap, None);
        hear(&mut controls, &[Signal::PadGone { index: 0 }, pad(1)]);
        assert_eq!(
            controls.tick(BIRD).flap,
            Some(Flap::Straight),
            "plugged in again, a button is heard at once"
        );
    }

    #[test]
    fn signals_about_other_things_change_nothing() {
        let mut controls = flying();
        let others = [
            Signal::Flag { name: "desk".into(), value: String::new() },
            Signal::Stored { key: "records".into(), value: "{}".into() },
            Signal::Forgetful,
            Signal::Entropy(7),
            Signal::Room { width: 390.0, height: 844.0 },
            Signal::Focus(true),
            Signal::MusicAt(12.5),
        ];
        controls.hear(&key("KeyA", true), 0.0);
        hear(&mut controls, &others);
        let input = controls.tick(BIRD);
        assert_eq!((input.left, input.flap), (true, Some(Flap::Left)));
        assert_eq!(controls.moves(), []);
    }

    #[test]
    fn two_taps_close_together_fly_as_one_straight_flap() {
        let flown = |apart| {
            let mut controls = flying();
            for (code, at_ms) in [("KeyA", 1000.0), ("KeyD", 1000.0 + apart)] {
                controls.hear(&key(code, true), at_ms);
                controls.hear(&key(code, false), at_ms);
            }
            [(); 3].map(|()| {
                let input = controls.tick(BIRD);
                (input.flap, input.chord)
            })
        };
        let nothing = (None, false);
        assert_eq!(
            flown(100.0),
            [(Some(Flap::Straight), true), nothing, nothing]
        );
        assert_eq!(
            flown(100.5),
            [(Some(Flap::Left), false), (Some(Flap::Right), false), nothing]
        );
    }

    #[test]
    fn a_new_bird_owes_nothing_to_the_wings_of_the_last() {
        let mut controls = flying();
        hear(&mut controls, &[key("KeyA", true)]);
        controls.tick(Bird { facing: Side::Right, ..BIRD });
        controls.let_go();

        hear(&mut controls, &[key("KeyD", true)]);
        assert!(controls.tick(Bird { facing: Side::Left, ..BIRD }).right);
        hear(&mut controls, &[key("KeyA", true)]);
        let straightened = controls.tick(Bird { facing: Side::Right, ..BIRD });
        assert!(
            straightened.left,
            "it turns back to where the new bird faced, not the last one"
        );
    }

    #[test]
    fn the_controls_never_send_a_plain_flap() {
        let mut controls = flying();
        let presses = [
            key("KeyA", true),
            key("Space", true),
            finger(1, Phase::Down, ON_RIGHT),
            pad(1),
        ];
        hear(&mut controls, &presses);
        let flaps: Vec<Flap> =
            (0..4).filter_map(|_| controls.tick(BIRD).flap).collect();
        assert_eq!(flaps.len(), 4);
        assert!(!flaps.contains(&Flap::Plain));
    }

    #[test]
    fn the_bird_can_flap_when_its_wings_are_rested_and_it_is_in_sight() {
        let mut state = State::new(7);
        state.shell = Shell::Play;
        assert_eq!(
            Bird::of(&state),
            Bird { can_flap: true, facing: Side::Right }
        );
        state.player.facing = -1;
        assert_eq!(Bird::of(&state).facing, Side::Left);
        state.player.flap_cooldown = 1;
        assert!(!Bird::of(&state).can_flap, "its wings are still coming down");
        state.player.flap_cooldown = 0;
        state.player.wing = 0;
        assert!(!Bird::of(&state).can_flap, "it is out of breath");
        state.player.wing = 1;
        state.player.invulnerable = crate::sim::rules::SHIMMER;
        assert!(
            Bird::of(&state).can_flap,
            "it has just shimmered back into sight"
        );
        state.player.invulnerable += 1;
        assert!(!Bird::of(&state).can_flap, "it is not back yet");
        state.shell = Shell::Pause;
        assert!(
            Bird::of(&state).can_flap,
            "off the field nothing holds a flap back"
        );
    }
}
