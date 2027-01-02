//! Game controllers. Android tells of each button and each stick as it moves;
//! the game hears how the whole controller stands.
use crate::buttons::{Button, bits};
use android_activity::input::{
    Axis, KeyAction, KeyEvent, Keycode, MotionAction, MotionEvent, Source,
};
use std::collections::BTreeMap;
use struthio::host::Signal;

/// The controllers that have said something, by what Android calls them.
#[derive(Default)]
pub struct Gamepads(BTreeMap<i32, Gamepad>);

/// How a controller stands.
#[derive(Default)]
struct Gamepad {
    /// What the game calls it: the first to say something is 0.
    index: u8,
    /// The buttons that are down, of those that Android takes for keys…
    keys: u32,
    /// …and of those that it takes for something to steer with.
    levers: u32,
    stick: [f32; 2],
}

impl Gamepads {
    /// What to tell the game of a key, if it is a button of a controller.
    pub fn press(&mut self, event: &KeyEvent<'_>) -> Option<Signal> {
        let button =
            button_of(event.key_code(), is_a_controller(event.source()))?;
        let bit = bits([(button, true)]);
        let gamepad = self.find(event.device_id());
        if event.action() == KeyAction::Down {
            gamepad.keys |= bit;
        } else {
            gamepad.keys &= !bit;
        }
        Some(gamepad.signal())
    }

    /// What to tell the game of a stick that has moved, or of anything else on
    /// a controller that moves as one.
    pub fn steer(&mut self, event: &MotionEvent<'_>) -> Signal {
        // When a controller is switched off, or its battery dies, Android takes
        // its last event back. That still says how the stick stood, but nobody
        // holds it any more.
        let is_held = event.action() != MotionAction::Cancel;
        let axes = event.pointer_at_index(0);
        let value = |axis| if is_held { axes.axis_value(axis) } else { 0.0 };
        // Most of the way to one of its ends.
        let is_at = |axis, end: f32| value(axis) * end > 0.5;
        let gamepad = self.find(event.device_id());
        gamepad.levers = bits([
            (Button::L2, is_at(Axis::Ltrigger, 1.0) || is_at(Axis::Brake, 1.0)),
            (Button::R2, is_at(Axis::Rtrigger, 1.0) || is_at(Axis::Gas, 1.0)),
            (Button::Up, is_at(Axis::HatY, -1.0)),
            (Button::Down, is_at(Axis::HatY, 1.0)),
            (Button::Left, is_at(Axis::HatX, -1.0)),
            (Button::Right, is_at(Axis::HatX, 1.0)),
        ]);
        gamepad.stick = [Axis::X, Axis::Y].map(value);
        gamepad.signal()
    }

    /// The one that Android calls so. It is a new one if it has said nothing
    /// before.
    fn find(&mut self, device: i32) -> &mut Gamepad {
        let index = self.0.len() as u8;
        let new = Gamepad { index, ..Gamepad::default() };
        self.0.entry(device).or_insert(new)
    }
}

impl Gamepad {
    fn signal(&self) -> Signal {
        Signal::Pad {
            index: self.index,
            standard: true,
            buttons: self.keys | self.levers,
            axes: self.stick.to_vec(),
        }
    }
}

fn is_a_controller(source: Source) -> bool {
    let controller = u32::from(Source::Gamepad);
    u32::from(source) & controller == controller
}

/// The button that Android means by a key. Keyboards have arrows too: those are
/// not buttons of a controller.
fn button_of(key: Keycode, on_a_controller: bool) -> Option<Button> {
    Some(match key {
        Keycode::ButtonA => Button::A,
        Keycode::ButtonB => Button::B,
        Keycode::ButtonX => Button::X,
        Keycode::ButtonY => Button::Y,
        Keycode::ButtonL1 => Button::L1,
        Keycode::ButtonR1 => Button::R1,
        Keycode::ButtonL2 => Button::L2,
        Keycode::ButtonR2 => Button::R2,
        Keycode::ButtonSelect => Button::Select,
        Keycode::ButtonStart => Button::Start,
        Keycode::DpadUp if on_a_controller => Button::Up,
        Keycode::DpadDown if on_a_controller => Button::Down,
        Keycode::DpadLeft if on_a_controller => Button::Left,
        Keycode::DpadRight if on_a_controller => Button::Right,
        _ => return None,
    })
}
