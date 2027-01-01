//! Game controllers: before every picture, each is asked how it stands.
use objc2_game_controller::{
    GCController, GCControllerButtonInput, GCExtendedGamepad,
};

use struthio::host::Signal;

/// The controllers that are connected.
#[derive(Default)]
pub struct Pads {
    /// How many there were when they were last asked.
    count: u8,
}

impl Pads {
    pub fn ask(&mut self, mut tell: impl FnMut(Signal)) {
        // SAFETY: the list, and what is on it, may be read on the main thread,
        // where a view lives.
        let pads = unsafe { GCController::controllers() }
            .into_iter()
            .filter_map(|pad| unsafe { pad.extendedGamepad() });
        let mut count = 0;
        for pad in pads {
            tell(standing(count, &pad));
            count += 1;
        }
        (count..self.count).for_each(|index| tell(Signal::PadGone { index }));
        self.count = count;
    }
}

/// How a controller stands. The place of a button in the list is the number
/// that the game knows it by.
fn standing(index: u8, pad: &GCExtendedGamepad) -> Signal {
    // SAFETY: as above.
    unsafe {
        let (cross, stick) = (pad.dpad(), pad.leftThumbstick());
        let is_down = |button: &GCControllerButtonInput| button.isPressed();
        let buttons = [
            is_down(&pad.buttonA()),
            is_down(&pad.buttonB()),
            is_down(&pad.buttonX()),
            is_down(&pad.buttonY()),
            is_down(&pad.leftShoulder()),
            is_down(&pad.rightShoulder()),
            is_down(&pad.leftTrigger()),
            is_down(&pad.rightTrigger()),
            pad.buttonOptions().is_some_and(|button| is_down(&button)),
            is_down(&pad.buttonMenu()),
            false,
            false,
            is_down(&cross.up()),
            is_down(&cross.down()),
            is_down(&cross.left()),
            is_down(&cross.right()),
        ];
        Signal::Pad {
            index,
            standard: true,
            buttons: buttons
                .iter()
                .enumerate()
                .map(|(number, down)| u32::from(*down) << number)
                .sum(),
            // The game counts downwards, as a picture does.
            axes: vec![stick.xAxis().value(), -stick.yAxis().value()],
        }
    }
}
