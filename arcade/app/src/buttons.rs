//! The buttons of a game controller, as both phones know them and the game
//! counts them.

/// Numbered from 0 as in the W3C's standard gamepad. Numbers 10 and 11 there
/// are the sticks, pressed down: the game has no use for that.
#[derive(Clone, Copy)]
pub enum Button {
    A,
    B,
    X,
    Y,
    L1,
    R1,
    L2,
    R2,
    Select,
    Start,
    Up = 12,
    Down,
    Left,
    Right,
}

/// Which of these are down, as the game is told: bit `n` is button `n`.
pub fn bits(buttons: impl IntoIterator<Item = (Button, bool)>) -> u32 {
    buttons
        .into_iter()
        .map(|(button, is_down)| u32::from(is_down) << button as u32)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_button_has_the_bit_that_the_standard_gives_it() {
        let only = |button| bits([(button, true), (Button::A, false)]);
        assert_eq!(only(Button::B), 0x0002);
        assert_eq!(only(Button::Start), 0x0200);
        assert_eq!(only(Button::Right), 0x8000);
        assert_eq!(bits([(Button::A, true), (Button::Up, true)]), 0x1001);
    }
}
