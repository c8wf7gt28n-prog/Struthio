//! The keys that a phone has, and those of a keyboard, for those who play with
//! one.
use android_activity::input::Keycode;

/// The game's name for a key, if it uses it.
pub fn name_of(key: Keycode) -> Option<&'static str> {
    Some(match key {
        // Android's own way back, a button on some phones and a gesture on
        // others.
        Keycode::Back | Keycode::Escape => "Escape",
        Keycode::DpadLeft => "ArrowLeft",
        Keycode::DpadRight => "ArrowRight",
        Keycode::DpadUp => "ArrowUp",
        Keycode::DpadDown => "ArrowDown",
        Keycode::DpadCenter | Keycode::Enter => "Enter",
        Keycode::A => "KeyA",
        Keycode::D => "KeyD",
        Keycode::W => "KeyW",
        Keycode::S => "KeyS",
        Keycode::Space => "Space",
        _ => return None,
    })
}
