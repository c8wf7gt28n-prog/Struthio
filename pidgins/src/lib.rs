//! PIDGINS. The rules of the game are in `sim`, which knows nothing of
//! screens, sound or files. Everything else shows a flight, sounds it, or
//! keeps it.
use serde_json::{json, Value as V};
mod pilot;
pub use pilot::{Flap, PilotInput, Wing};
pub mod picture;
mod sim;

// Readers of the JSON that is still kept as a tree: the save book, and the
// tables that come with the art.
fn n(x: &V) -> i64 {
    x.as_i64().unwrap_or(0)
}
fn flag(x: &V) -> bool {
    x.as_bool().unwrap_or(false)
}
fn arr(x: &V) -> &[V] {
    x.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn string(x: &V) -> &str {
    x.as_str().unwrap_or_default()
}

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
mod ui;
use art::{disc, hex, texture, Art};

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
    let width = match std::env::args().nth(1).as_deref() {
        Some("--record") => 720,
        // `--capture DIR [WIDTH]`: 468 is the width the comparisons are kept at.
        Some("--capture") => std::env::args()
            .nth(3)
            .and_then(|width| width.parse().ok())
            .unwrap_or(468),
        _ => 468,
    };
    #[cfg(not(target_os = "linux"))]
    let width = 468;
    let conf = Conf {
        window_title: "PIDGINS".into(),
        window_width: width,
        window_height: width * 2,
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
