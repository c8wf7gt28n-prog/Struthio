//! The keys that a phone has, and those of a keyboard, for those who play with
//! one.
use android_activity::input::{KeyAction, KeyEvent, Keycode};
use struthio::host::Signal;

/// What to tell the game of a key, if it uses it.
pub fn press(event: &KeyEvent<'_>) -> Option<Signal> {
    Some(Signal::Key {
        code: name_of(event.key_code())?.to_string(),
        down: event.action() == KeyAction::Down,
        repeat: event.repeat_count() > 0,
    })
}

/// The game's name for a key.
fn name_of(key: Keycode) -> Option<&'static str> {
    Some(match key {
        Keycode::DpadLeft => "ArrowLeft",
        Keycode::DpadRight => "ArrowRight",
        Keycode::DpadUp => "ArrowUp",
        Keycode::DpadDown => "ArrowDown",
        Keycode::A => "KeyA",
        Keycode::D => "KeyD",
        Keycode::W => "KeyW",
        Keycode::S => "KeyS",
        Keycode::Space => "Space",
        Keycode::Enter | Keycode::DpadCenter => "Enter",
        // Android's own way back is a button on some phones and a gesture on
        // others.
        Keycode::Escape | Keycode::Back => "Escape",
        _ => return None,
    })
}
