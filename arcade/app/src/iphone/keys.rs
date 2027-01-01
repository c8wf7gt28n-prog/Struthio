//! A keyboard, for those who play on an iPad that has one.
use objc2_ui_kit::{UIKey, UIKeyboardHIDUsage};
use struthio::host::Signal;

/// What to tell the game of a key, if it uses it.
pub fn press(key: &UIKey, down: bool) -> Option<Signal> {
    Some(Signal::Key {
        code: name_of(key.keyCode())?.to_string(),
        down,
        repeat: false,
    })
}

/// The game's name for a key.
fn name_of(key: UIKeyboardHIDUsage) -> Option<&'static str> {
    Some(match key {
        UIKeyboardHIDUsage::KeyboardLeftArrow => "ArrowLeft",
        UIKeyboardHIDUsage::KeyboardRightArrow => "ArrowRight",
        UIKeyboardHIDUsage::KeyboardUpArrow => "ArrowUp",
        UIKeyboardHIDUsage::KeyboardDownArrow => "ArrowDown",
        UIKeyboardHIDUsage::KeyboardA => "KeyA",
        UIKeyboardHIDUsage::KeyboardD => "KeyD",
        UIKeyboardHIDUsage::KeyboardW => "KeyW",
        UIKeyboardHIDUsage::KeyboardS => "KeyS",
        UIKeyboardHIDUsage::KeyboardSpacebar => "Space",
        UIKeyboardHIDUsage::KeyboardReturnOrEnter => "Enter",
        UIKeyboardHIDUsage::KeyboardEscape => "Escape",
        _ => return None,
    })
}
