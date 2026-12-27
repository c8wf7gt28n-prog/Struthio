//! A keyboard, for those who play on an iPad that has one.
use objc2_ui_kit::UIKeyboardHIDUsage;

/// The game's name for a key, if it uses it.
pub fn name_of(key: UIKeyboardHIDUsage) -> Option<&'static str> {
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
