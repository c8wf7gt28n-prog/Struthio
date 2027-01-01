//! Game controllers: before every picture, each is asked how it stands.
use crate::buttons::{Button, bits};
use objc2_game_controller::{GCController, GCExtendedGamepad};
use struthio::host::Signal;

#[derive(Default)]
pub struct Gamepads {
    /// How many there were when they were last asked.
    count: u8,
}

impl Gamepads {
    /// How each of them stands, and which are gone.
    pub fn ask(&mut self) -> Vec<Signal> {
        // SAFETY: the list, and what is on it, may be read on the main thread,
        // where a view lives.
        let gamepads = unsafe { GCController::controllers() }
            .into_iter()
            .filter_map(|one| unsafe { one.extendedGamepad() });
        let mut said: Vec<Signal> =
            gamepads.zip(0..).map(|(one, index)| signal(&one, index)).collect();
        let count = said.len() as u8;
        said.extend((count..self.count).map(|index| Signal::PadGone { index }));
        self.count = count;
        said
    }
}

fn signal(gamepad: &GCExtendedGamepad, index: u8) -> Signal {
    // SAFETY: as above.
    unsafe {
        let (cross, stick) = (gamepad.dpad(), gamepad.leftThumbstick());
        let buttons = [
            (Button::A, gamepad.buttonA().isPressed()),
            (Button::B, gamepad.buttonB().isPressed()),
            (Button::X, gamepad.buttonX().isPressed()),
            (Button::Y, gamepad.buttonY().isPressed()),
            (Button::L1, gamepad.leftShoulder().isPressed()),
            (Button::R1, gamepad.rightShoulder().isPressed()),
            (Button::L2, gamepad.leftTrigger().isPressed()),
            (Button::R2, gamepad.rightTrigger().isPressed()),
            (
                Button::Select,
                gamepad.buttonOptions().is_some_and(|one| one.isPressed()),
            ),
            (Button::Start, gamepad.buttonMenu().isPressed()),
            (Button::Up, cross.up().isPressed()),
            (Button::Down, cross.down().isPressed()),
            (Button::Left, cross.left().isPressed()),
            (Button::Right, cross.right().isPressed()),
        ];
        Signal::Pad {
            index,
            standard: true,
            buttons: bits(buttons),
            // The game counts downwards, as a picture does.
            axes: vec![stick.xAxis().value(), -stick.yAxis().value()],
        }
    }
}
