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
//! Space, Enter or any face button of a pad. Nobody's thumbs land together to
//! the tick, or lift together, so there is some grace: the second wing may come
//! a little late, and the one that is left down a little longer does not steer.
//! A downward flick on a wing pad, or Down or S, is a dart.
//!
//! What the session does with it:
//!
//! - hands over every signal as it arrives, with the time of its frame:
//!   `controls.signal(&signal, now_ms)`;
//! - says where the wing pads are whenever the frame's layout changes
//!   ([`Controls::set_wing_pads`]), and whether the bird is flying
//!   ([`Controls::set_mode`]): a change of mode lets go of everything, so the
//!   press that left a menu is not also a wing beat;
//! - once for every tick flown, steps the rules with
//!   `controls.tick(Bird::of(&state))`, and calls [`Controls::let_go`] when the
//!   bird dies;
//! - once a frame, reads [`Controls::moves`]: in flight there is only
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
//! let key = |code: &str| Signal::Key { code: code.into(), down: true, repeat: false };
//! let mut controls = Controls::new(Device::Touch);
//!
//! // On a menu the keys choose.
//! controls.signal(&key("ArrowDown"), 0.0);
//! controls.signal(&key("Enter"), 16.0);
//! assert_eq!(controls.moves(), [Move::Down, Move::Accept]);
//!
//! // In flight they beat the wings: both arrows inside the chord window are
//! // one straight flap, which the next tick hands to the rules.
//! controls.set_mode(Mode::Flying);
//! controls.signal(&key("ArrowLeft"), 1000.0);
//! controls.signal(&key("ArrowRight"), 1040.0);
//! let input = controls.tick(Bird { can_flap: true, facing: Side::Right });
//! assert_eq!((input.flap, input.chord), (Some(Flap::Straight), true));
//! assert_eq!(controls.device(), Device::Keys);
//! ```
mod beats;
mod deck;
mod grace;
mod keys;
mod pads;

use std::collections::BTreeMap;

use crate::host::{Phase, Signal};
use crate::sim::state::{Shell, Side};
use crate::sim::{Input, State};
use beats::{Beats, Dart};
use deck::{Flick, Spot};
use keys::InFlight;
use pads::{Pads, Reading};

pub use deck::{LEFT_WING_PAD, RIGHT_WING_PAD, WingPads};
pub use grace::Grace;

/// A finger that lifts within this many frame pixels of where it landed has
/// tapped; one that travelled further was doing something else.
const TAP_SLOP_PIXELS: f32 = 30.0;
/// Moves nobody has asked for are kept up to this many; then the oldest go.
const MOVES_KEPT: usize = 32;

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
    /// A finger, a pen, or a mouse on the wing pads.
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
    /// The rules would act on a wing beat this tick. When they would not, the
    /// beat waits a few ticks rather than being wasted.
    pub can_flap: bool,
    /// The way a dart goes when no side was chosen.
    pub facing: Side,
}

impl Bird {
    /// The bird of a run as it stands before its next tick.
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

/// One wing or the other, each held or not.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
struct Wings {
    left: bool,
    right: bool,
}

impl Wings {
    const BOTH: Wings = Wings { left: true, right: true };

    fn under(spot: Spot) -> Wings {
        match spot {
            Spot::Wing(side) => {
                Wings { left: side == Side::Left, right: side == Side::Right }
            }
            Spot::Both => Wings::BOTH,
        }
    }

    fn has(self, side: Side) -> bool {
        match side {
            Side::Left => self.left,
            Side::Right => self.right,
        }
    }

    fn wing(&mut self, side: Side) -> &mut bool {
        match side {
            Side::Left => &mut self.left,
            Side::Right => &mut self.right,
        }
    }
}

/// A finger on the frame, and what it is there for.
enum Touch {
    /// It landed on a wing in flight, or on both. `holding` ends when the
    /// controls let go (the bird died under it), yet a flick of the same
    /// finger still darts.
    Flapping { wings: Wings, holding: bool, flick: Flick, darted: bool },
    /// It landed on a wing on a menu, and will move the menu when it lifts.
    Choosing { side: Side },
    /// It chose, and has stayed down into the flight that followed: the wings
    /// under it stay lit, and it does nothing more.
    Resting { wings: Wings },
    /// It landed on a menu away from the wings.
    Pointing { landed: [f32; 2] },
}

/// A wing direction or flap button on a controller.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Hold {
    Up,
    Held,
    /// Down since before the controls last let go: unheard until it is
    /// released.
    Blocked,
}

/// The controller inputs that are held like wings: left, right, and the flap
/// buttons, which are both wings at once.
const PAD_WINGS: [Option<Side>; 3] =
    [Some(Side::Left), Some(Side::Right), None];

/// Whether the key with this code beats a wing, or both, in flight.
pub fn is_wing_key(code: &str) -> bool {
    keys::named(code).is_some_and(|key| {
        matches!(key.in_flight, InFlight::Wing(_) | InFlight::BothWings)
    })
}

/// Everything a player holds, presses and touches, read as wing beats or as
/// moves on a menu. The session owns one, hands it every signal, and asks it
/// for one `Input` a tick.
pub struct Controls {
    mode: Mode,
    device: Device,
    grace: Grace,
    wing_pads: WingPads,
    beats: Beats,
    touches: BTreeMap<u32, Touch>,
    /// The fingers on a menu's wings have had their say (both were down, or
    /// one was taken away): lifting the others moves nothing.
    menu_spoken: bool,
    keys_held: Wings,
    pads: Pads,
    pads_said: Reading,
    pad_holds: [Hold; 3],
    /// Ticks until a wing that is left down of two pressed as one steers.
    lift_ticks: u32,
    /// The way the bird faced when a wing last came down with none held.
    faced: Option<Side>,
    moves: Vec<Move>,
}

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
            grace,
            wing_pads: WingPads::default(),
            beats: Beats::default(),
            touches: BTreeMap::new(),
            menu_spoken: false,
            keys_held: Wings::default(),
            pads: Pads::default(),
            pads_said: Reading::default(),
            pad_holds: [Hold::Up; 3],
            lift_ticks: 0,
            faced: None,
            moves: Vec::new(),
        }
    }

    /// Something happened outside. `now_ms` is the time of the frame the
    /// signal arrived in, on any steady millisecond clock; two wings are a
    /// chord by it. Signals that are not about controls are ignored.
    pub fn signal(&mut self, signal: &Signal, now_ms: f64) {
        match signal {
            Signal::Pointer { id, phase, x, y, .. } => {
                self.pointer(*id, *phase, [*x, *y], now_ms)
            }
            Signal::Key { code, down: true, repeat: false } => {
                self.key_down(code, now_ms)
            }
            Signal::Key { code, down: false, .. } => self.key_up(code),
            Signal::Pad { index, standard, buttons, axes } => {
                let said = self.pads.read(*index, *standard, *buttons, axes);
                self.pads_say(said, now_ms);
            }
            Signal::PadGone { index } => {
                let said = self.pads.unplug(*index);
                self.pads_say(said, now_ms);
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
    /// what is still held down does nothing until it is pressed again.
    pub fn set_mode(&mut self, mode: Mode) {
        if mode == self.mode {
            return;
        }
        self.mode = mode;
        self.touches = std::mem::take(&mut self.touches)
            .into_iter()
            .filter_map(|(id, touch)| match (mode, touch) {
                (Mode::Flying, Touch::Choosing { side }) => Some((
                    id,
                    Touch::Resting { wings: Wings::under(Spot::Wing(side)) },
                )),
                (Mode::Flying, Touch::Resting { wings }) => {
                    Some((id, Touch::Resting { wings }))
                }
                _ => None,
            })
            .collect();
        self.menu_spoken = false;
        self.let_go();
    }

    /// Lets go of every wing and forgets every beat that waits: for when the
    /// bird dies. Keys and buttons still down stay unheard until released.
    pub fn let_go(&mut self) {
        self.beats.clear();
        self.faced = None;
        self.keys_held = Wings::default();
        for hold in &mut self.pad_holds {
            if *hold == Hold::Held {
                *hold = Hold::Blocked;
            }
        }
        for touch in self.touches.values_mut() {
            if let Touch::Flapping { holding, .. } = touch {
                *holding = false;
            }
        }
    }

    /// The input for the next tick of the rules. Call it once for every tick
    /// flown. The flap it carries is never `Flap::Plain`: that kind belongs
    /// to recordings that say nothing of wings.
    pub fn tick(&mut self, bird: Bird) -> Input {
        let flying = self.mode == Mode::Flying;
        let beat = self.beats.next_flap(bird.can_flap);
        let towards = self
            .steers(bird.facing, beat.is_some_and(|beat| beat.late))
            .filter(|_| flying);
        Input {
            left: towards == Some(Side::Left),
            right: towards == Some(Side::Right),
            flap: beat.map(|beat| beat.kind),
            chord: beat.is_some_and(|beat| beat.chord),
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
        let rests = |touch: &Touch| match touch {
            Touch::Choosing { side: on } => *on == side,
            Touch::Resting { wings } => wings.has(side),
            _ => false,
        };
        self.holds(side) || self.touches.values().any(rests)
    }

    /// Whether a finger now down has flicked into a dart: the pads flare.
    pub fn darting(&self) -> bool {
        self.touches
            .values()
            .any(|touch| matches!(touch, Touch::Flapping { darted: true, .. }))
    }

    /// The kind of device used last: which prompts to show, and whether to
    /// show the wing pads at all.
    pub fn device(&self) -> Device {
        self.device
    }

    /// The side the wings steer to in a tick that finds the bird facing one
    /// way, and may bring the late wing of a chord.
    fn steers(&mut self, facing: Side, late_wing: bool) -> Option<Side> {
        let (left, right) = (self.holds(Side::Left), self.holds(Side::Right));
        let faced = if left || right {
            *self.faced.get_or_insert(facing)
        } else {
            facing
        };
        if !left && !right {
            self.faced = None;
        }
        if late_wing {
            // The first wing has turned the bird its own way. It turns back:
            // the two were meant as one.
            return Some(faced).filter(|faced| *faced != facing);
        }
        if left && right {
            return None;
        }
        if self.lift_ticks > 0 {
            self.lift_ticks -= 1;
            return None;
        }
        [(left, Side::Left), (right, Side::Right)]
            .into_iter()
            .find_map(|(held, side)| held.then_some(side))
    }

    /// A wing was pressed in flight, by whatever means.
    fn beat(&mut self, side: Side, now_ms: f64) {
        let other_held = self.holds(side.other());
        let joined = self.beats.wing(side, now_ms, other_held, &self.grace);
        self.lift_ticks = if joined { self.grace.lift_ticks } else { 0 };
    }

    /// Whether a wing is held as the rules mean it.
    fn holds(&self, side: Side) -> bool {
        let finger = |touch: &Touch| matches!(touch, Touch::Flapping { wings, holding: true, .. } if wings.has(side));
        let pad = PAD_WINGS
            .iter()
            .zip(&self.pad_holds)
            .any(|(wing, hold)| *wing == Some(side) && *hold == Hold::Held);
        self.keys_held.has(side) || pad || self.touches.values().any(finger)
    }

    fn say(&mut self, a_move: Move) {
        if self.moves.len() == MOVES_KEPT {
            self.moves.remove(0);
        }
        self.moves.push(a_move);
    }

    fn drop_everything(&mut self) {
        self.touches.clear();
        self.menu_spoken = false;
        self.let_go();
    }

    fn pointer(&mut self, id: u32, phase: Phase, at: [f32; 2], now_ms: f64) {
        match phase {
            Phase::Down => {
                self.lift(id, at, Phase::Cancel);
                self.land(id, at, now_ms);
            }
            Phase::Move => {
                if let Some(touch) = self.touches.get_mut(&id) {
                    watch_for_dart(touch, at, &mut self.beats);
                }
            }
            Phase::Up | Phase::Cancel => self.lift(id, at, phase),
        }
    }

    fn land(&mut self, id: u32, at: [f32; 2], now_ms: f64) {
        self.device = Device::Touch;
        let touch = match (self.mode, self.wing_pads.spot_at(at)) {
            (Mode::Flying, Some(spot)) => {
                match spot {
                    Spot::Wing(side) => self.beat(side, now_ms),
                    Spot::Both => self.beats.both_wings(),
                }
                let flick = self.wing_pads.flick_from(spot, at);
                Touch::Flapping {
                    wings: Wings::under(spot),
                    holding: true,
                    flick,
                    darted: false,
                }
            }
            (Mode::Flying, None) => return,
            (Mode::Menu, Some(Spot::Wing(side))) => Touch::Choosing { side },
            (Mode::Menu, Some(Spot::Both)) => {
                self.say(Move::Accept);
                Touch::Resting { wings: Wings::BOTH }
            }
            (Mode::Menu, None) => Touch::Pointing { landed: at },
        };
        self.touches.insert(id, touch);
        if !self.menu_spoken
            && self.choosing(Side::Left)
            && self.choosing(Side::Right)
        {
            self.menu_spoken = true;
            self.say(Move::Accept);
        }
    }

    fn lift(&mut self, id: u32, at: [f32; 2], phase: Phase) {
        let Some(mut touch) = self.touches.remove(&id) else { return };
        let taken_away = phase == Phase::Cancel;
        match touch {
            Touch::Flapping { .. } if !taken_away => {
                watch_for_dart(&mut touch, at, &mut self.beats)
            }
            Touch::Flapping { .. } | Touch::Resting { .. } => {}
            Touch::Choosing { side } => {
                if taken_away {
                    self.menu_spoken = true;
                } else if !self.menu_spoken {
                    self.say(match side {
                        Side::Left => Move::Left,
                        Side::Right => Move::Right,
                    });
                }
                if !self.choosing(Side::Left) && !self.choosing(Side::Right) {
                    self.menu_spoken = false;
                }
            }
            Touch::Pointing { landed: [x, y] } => {
                if !taken_away
                    && (at[0] - x).hypot(at[1] - y) <= TAP_SLOP_PIXELS
                {
                    self.say(Move::Tap { x, y });
                }
            }
        }
    }

    fn choosing(&self, side: Side) -> bool {
        self.touches.values().any(|touch| matches!(touch, Touch::Choosing { side: on } if *on == side))
    }

    fn key_down(&mut self, code: &str, now_ms: f64) {
        let Some(key) = keys::named(code) else { return };
        // A phone's own way back is told as Escape: it does not mean that there
        // is a keyboard.
        if key.in_flight != InFlight::Pause {
            self.device = Device::Keys;
        }
        if self.mode == Mode::Menu {
            self.say(key.in_menu);
            return;
        }
        match key.in_flight {
            InFlight::Wing(side) => {
                if !std::mem::replace(self.keys_held.wing(side), true) {
                    self.beat(side, now_ms);
                }
            }
            InFlight::BothWings => {
                if self.keys_held != Wings::BOTH {
                    self.keys_held = Wings::BOTH;
                    self.beats.both_wings();
                }
            }
            InFlight::Dart => {
                self.beats.dart(match self.keys_held {
                    Wings { left: true, right: false } => {
                        Dart::Towards(Side::Left)
                    }
                    Wings { left: false, right: true } => {
                        Dart::Towards(Side::Right)
                    }
                    _ => Dart::Ahead,
                });
            }
            InFlight::Pause => self.say(Move::Pause),
        }
    }

    fn key_up(&mut self, code: &str) {
        if keys::swallows_releases(code) {
            self.keys_held = Wings::default();
            return;
        }
        match keys::named(code).map(|key| key.in_flight) {
            Some(InFlight::Wing(side)) => *self.keys_held.wing(side) = false,
            Some(InFlight::BothWings) => self.keys_held = Wings::default(),
            _ => {}
        }
    }

    /// Acts on what all the controllers say together, against what they said
    /// before.
    fn pads_say(&mut self, now: Reading, now_ms: f64) {
        let before = std::mem::replace(&mut self.pads_said, now);
        let pointed = [
            (now.left && !before.left, Move::Left),
            (now.right && !before.right, Move::Right),
            (now.up && !before.up, Move::Up),
            (now.down && !before.down, Move::Down),
        ];
        let started = now.start && !before.start;
        if started
            || (now.flap && !before.flap)
            || pointed.iter().any(|(pressed, _)| *pressed)
        {
            self.device = Device::Pad;
        }
        if self.mode == Mode::Menu {
            for (_, a_move) in
                pointed.into_iter().filter(|(pressed, _)| *pressed)
            {
                self.say(a_move);
            }
        }
        if started {
            self.say(match self.mode {
                Mode::Flying => Move::Pause,
                Mode::Menu => Move::Accept,
            });
        }
        for (slot, down) in
            [now.left, now.right, now.flap].into_iter().enumerate()
        {
            if !down {
                self.pad_holds[slot] = Hold::Up;
            } else if self.pad_holds[slot] == Hold::Up {
                self.pad_holds[slot] = Hold::Held;
                self.pad_pressed(PAD_WINGS[slot], now_ms);
            }
        }
    }

    /// A controller's wing (or, with no side, its flap button) went down
    /// afresh.
    fn pad_pressed(&mut self, wing: Option<Side>, now_ms: f64) {
        match (self.mode, wing) {
            (Mode::Flying, Some(side)) => self.beat(side, now_ms),
            (Mode::Flying, None) => self.beats.both_wings(),
            (Mode::Menu, None) => self.say(Move::Accept),
            (Mode::Menu, Some(_)) => {}
        }
    }
}

/// Watches a finger on a wing for the flick that darts. Each finger darts at
/// most once; if no more darts can wait, it may try again as it moves on.
fn watch_for_dart(touch: &mut Touch, at: [f32; 2], beats: &mut Beats) {
    if let Touch::Flapping { flick, darted: darted @ false, .. } = touch
        && let Some(dart) = flick.dart(at)
    {
        *darted = beats.dart(dart);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::Tool;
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
            controls.signal(signal, 0.0);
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
        controls.signal(&key("ArrowDown", true), 0.0);
        for _ in 0..30 {
            controls.signal(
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
        controls.signal(&key("Escape", true), 0.0);
        assert_eq!(controls.moves(), [Move::Pause]);
        assert_eq!(controls.moves(), []);
    }

    #[test]
    fn moves_nobody_asks_for_do_not_pile_up_for_ever() {
        let mut controls = Controls::new(Device::Touch);
        for _ in 0..1000 {
            controls.signal(&key("ArrowUp", true), 0.0);
        }
        controls.signal(&key("Enter", true), 0.0);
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
        controls.signal(&mouse(Phase::Move, ON_RIGHT), 0.0);
        assert_eq!(
            controls.tick(BIRD),
            Input::default(),
            "a mouse passing over a pad presses nothing"
        );
        controls.signal(&mouse(Phase::Down, ON_RIGHT), 0.0);
        let input = controls.tick(BIRD);
        assert_eq!((input.right, input.flap), (true, Some(Flap::Right)));
        controls.signal(&mouse(Phase::Move, [600.0, 1100.0]), 0.0);
        assert_eq!(controls.tick(BIRD).dart, Some(Side::Right));
        controls.signal(&mouse(Phase::Up, [600.0, 1100.0]), 0.0);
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
        controls.signal(&finger(1, Phase::Up, ON_RIGHT), 0.0);
        assert!(!controls.wing_held(Side::Right));
    }

    #[test]
    fn the_pads_flare_while_a_finger_that_darted_stays_down() {
        let mut controls = flying();
        controls.signal(&finger(1, Phase::Down, ON_LEFT), 0.0);
        assert!(!controls.darting());
        controls.signal(&finger(1, Phase::Move, [100.0, 1100.0]), 0.0);
        assert!(controls.darting());
        controls.signal(&finger(1, Phase::Up, [100.0, 1100.0]), 0.0);
        assert!(!controls.darting());
    }

    #[test]
    fn the_device_used_last_is_remembered() {
        let mut controls = Controls::new(Device::Keys);
        assert_eq!(controls.device(), Device::Keys);
        controls.signal(&finger(1, Phase::Down, OFF_THE_WINGS), 0.0);
        assert_eq!(controls.device(), Device::Touch);
        controls.signal(&pad(0), 0.0);
        assert_eq!(
            controls.device(),
            Device::Touch,
            "a pad that only lies there has not been used"
        );
        controls.signal(&pad(1), 0.0);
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
        controls.signal(&key("Escape", true), 0.0);
        assert_eq!(
            controls.device(),
            Device::Pad,
            "nor has the way back, which a phone has without a keyboard"
        );
        controls.signal(&key("KeyA", true), 0.0);
        assert_eq!(controls.device(), Device::Keys);
    }

    #[test]
    fn the_key_that_leaves_a_menu_flaps_if_the_session_hands_it_over_again() {
        let mut controls = Controls::new(Device::Keys);
        let start = key("ArrowRight", true);
        controls.signal(&start, 0.0);
        assert_eq!(controls.moves(), [Move::Right]);
        controls.set_mode(Mode::Flying);
        assert_eq!(
            controls.tick(BIRD),
            Input::default(),
            "by itself the key that chose does not flap"
        );
        controls.signal(&start, 0.0);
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
        controls.signal(&Signal::PadGone { index: 1 }, 0.0);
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
            Signal::Viewport { width: 390.0, height: 844.0 },
            Signal::Focus(true),
            Signal::MusicAt(12.5),
        ];
        controls.signal(&key("KeyA", true), 0.0);
        hear(&mut controls, &others);
        let input = controls.tick(BIRD);
        assert_eq!((input.left, input.flap), (true, Some(Flap::Left)));
        assert_eq!(controls.moves(), []);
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
