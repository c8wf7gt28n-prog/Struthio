//! Game controllers. Android tells of each button and each stick as it moves;
//! the game hears how the whole controller stands.
use android_activity::input::{
    Axis, KeyAction, KeyEvent, Keycode, MotionEvent, Source,
};

use struthio::host::Signal;

/// The controllers that have said something, in the order in which they first
/// did.
#[derive(Default)]
pub struct Pads(Vec<Pad>);

/// How a controller stands. Bit by bit, its buttons are numbered as the game
/// numbers them.
struct Pad {
    /// What Android calls it.
    device: i32,
    /// The buttons that are down, of those that Android takes for keys…
    keys: u32,
    /// …and of those that it takes for something to steer with.
    levers: u32,
    stick: [f32; 2],
}

impl Pads {
    /// What to tell the game of a key, if it is a button of a controller.
    pub fn press(&mut self, event: &KeyEvent<'_>) -> Option<Signal> {
        let button =
            1 << button_of(event.key_code(), is_a_controller(event.source()))?;
        let down = event.action() == KeyAction::Down;
        Some(self.change(event.device_id(), |pad| {
            if down { pad.keys |= button } else { pad.keys &= !button }
        }))
    }

    /// What to tell the game of a stick that has moved, or of anything else on
    /// a controller that moves as one.
    pub fn steer(&mut self, event: &MotionEvent<'_>) -> Signal {
        let levers = event.pointer_at_index(0);
        let is_past = |axis, end: f32| levers.axis_value(axis) * end > 0.5;
        let down = [
            (6, is_past(Axis::Ltrigger, 1.0) || is_past(Axis::Brake, 1.0)),
            (7, is_past(Axis::Rtrigger, 1.0) || is_past(Axis::Gas, 1.0)),
            (12, is_past(Axis::HatY, -1.0)),
            (13, is_past(Axis::HatY, 1.0)),
            (14, is_past(Axis::HatX, -1.0)),
            (15, is_past(Axis::HatX, 1.0)),
        ];
        self.change(event.device_id(), |pad| {
            pad.levers = down
                .iter()
                .map(|(button, down)| u32::from(*down) << button)
                .sum();
            pad.stick =
                [levers.axis_value(Axis::X), levers.axis_value(Axis::Y)];
        })
    }

    fn change(&mut self, device: i32, change: impl FnOnce(&mut Pad)) -> Signal {
        let index =
            self.0.iter().position(|pad| pad.device == device).unwrap_or_else(
                || {
                    self.0.push(Pad {
                        device,
                        keys: 0,
                        levers: 0,
                        stick: [0.0; 2],
                    });
                    self.0.len() - 1
                },
            );
        let pad = &mut self.0[index];
        change(pad);
        Signal::Pad {
            index: index as u8,
            standard: true,
            buttons: pad.keys | pad.levers,
            axes: pad.stick.to_vec(),
        }
    }
}

fn is_a_controller(source: Source) -> bool {
    let controller = u32::from(Source::Gamepad);
    u32::from(source) & controller == controller
}

/// The number that the game knows a button by. Keyboards have arrows too: those
/// are not buttons of a controller.
fn button_of(key: Keycode, on_a_controller: bool) -> Option<u32> {
    Some(match key {
        Keycode::ButtonA => 0,
        Keycode::ButtonB => 1,
        Keycode::ButtonX => 2,
        Keycode::ButtonY => 3,
        Keycode::ButtonL1 => 4,
        Keycode::ButtonR1 => 5,
        Keycode::ButtonL2 => 6,
        Keycode::ButtonR2 => 7,
        Keycode::ButtonSelect => 8,
        Keycode::ButtonStart => 9,
        Keycode::DpadUp if on_a_controller => 12,
        Keycode::DpadDown if on_a_controller => 13,
        Keycode::DpadLeft if on_a_controller => 14,
        Keycode::DpadRight if on_a_controller => 15,
        _ => return None,
    })
}
