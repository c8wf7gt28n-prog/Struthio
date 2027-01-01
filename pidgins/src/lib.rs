//! PIDGINS. The rules of the game are in `sim`, which knows nothing of
//! screens, sound or files. Everything else shows a flight, sounds it, or
//! keeps it.
mod pilot;
pub use pilot::{Flap, PilotInput, Wing};
mod sim;

#[cfg(target_os = "android")]
mod android;
mod arena;
mod art;
mod audio;
mod controls;
mod game;
#[cfg(target_os = "ios")]
mod ios;
mod saves;
mod story;
mod ui;
use art::{disc, gold, hex, navy, panel, ring, smooth, texture, Art};

#[cfg(target_os = "android")]
use android as platform;
#[cfg(target_os = "ios")]
use ios as platform;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
use web as platform;
#[cfg(not(any(target_os = "ios", target_os = "android", target_arch = "wasm32")))]
mod platform {
    use std::{env, path::PathBuf};
    pub fn save_dir() -> PathBuf {
        env::var_os("PIDGINS_SAVE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                env::var_os("XDG_DATA_HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| {
                        PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".local/share")
                    })
                    .join("pidgins")
            })
    }
    pub fn insets() -> (f32, f32) {
        (0., 0.)
    }
    pub fn paused() -> bool {
        false
    }
}
pub fn main() {
    use macroquad::prelude::*;
    #[cfg(target_os = "linux")]
    let (width, height) = match std::env::args().nth(1).as_deref() {
        Some("--record") => (720, 1440),
        Some("--trailer") => (
            game::studio::Glass::IPHONE.width,
            game::studio::Glass::IPHONE.height,
        ),
        Some("--capture" | "--motion" | "--screening") => {
            let glass = game::studio::Glass::asked();
            (glass.width, glass.height)
        }
        _ => (468, 936),
    };
    #[cfg(not(target_os = "linux"))]
    let (width, height) = (468, 936);
    let conf = Conf {
        window_title: "PIDGINS".into(),
        window_width: width,
        window_height: height,
        high_dpi: true,
        sample_count: 1,
        ..Default::default()
    };
    #[cfg(target_os = "android")]
    android::launch(conf);
    #[cfg(not(target_os = "android"))]
    macroquad::Window::from_config(conf, game::run());
}
#[cfg(target_os = "ios")]
#[no_mangle]
pub extern "C" fn pidgins_start() {
    main()
}

mod book;
#[cfg(any(test, target_os = "linux"))]
mod replay;

#[cfg(all(test, not(target_os = "ios")))]
#[path = "ios/contacts.rs"]
mod ios_contact_tests;
