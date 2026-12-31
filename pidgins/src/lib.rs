//! PIDGINS fixed-step simulation. The JSON boundary matches the 4.0 checkpoints.
//! The host owns input sampling and display. Time only advances on a tick.
use serde_json::{json, Value as V};
mod ai;
mod combat;
mod flight;
mod pilot;
pub use pilot::{Flap, PilotInput, Wing};
pub mod picture;
#[allow(dead_code, unused_imports)] // Until the game flies by them.
mod sim;
mod start;
mod world;
use world::*;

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
const WRAP: i64 = 256 * 256;
fn delta(from: i64, to: i64) -> i64 {
    let d = to - from;
    if d > WRAP / 2 {
        d - WRAP
    } else if d < -WRAP / 2 {
        d + WRAP
    } else {
        d
    }
}
fn player_active(s: &V) -> bool {
    n(&s["player"]["invulnerableTicks"]) <= 90
}
fn empty_player(x: i64, y: i64) -> V {
    json!({"x":x*256,"y":y*256,"vx":0,"vy":0,"groundedPlatformId":null,"facing":1,"wing":64,
    "flapCooldown":0,"footingTicks":0,"lavaPhase":"SAFE","lavaTicks":0,"invulnerableTicks":0})
}
fn player_death(s: &mut V, c: &V, events: &mut Vec<V>, cause: &str) {
    let p = &s["player"];
    events.push(
        json!({"type":"PLAYER_DEATH","cause":cause,"x":n(&p["x"])/256+14,"y":n(&p["y"])/256+18}),
    );
    s["player"] = empty_player(n(&c["playerSpawn"][0]), n(&c["playerSpawn"][1]));
    s["player"]["invulnerableTicks"] = json!(174);
    let lives = (n(&s["sim"]["lives"]) - 1).max(0);
    s["sim"]["lives"] = json!(lives);
    s["_pendingGameOver"] = json!(lives == 0);
    s["_deathThisTick"] = json!(true);
}
fn boss_clock_start(c: &V) -> i64 {
    n(&c["record"]["transition"]["unlockAt"]).max(n(&c["boss"]["lineWindowTicks"][1]) + 1)
}
fn timers(s: &mut V) {
    fn count_down(x: &mut V) {
        if n(x) > 0 {
            *x = json!(n(x) - 1)
        }
    }
    let p = &mut s["player"];
    count_down(&mut p["flapCooldown"]);
    count_down(&mut p["invulnerableTicks"]);
    if p["lavaPhase"] == "SINK" {
        count_down(&mut p["lavaTicks"])
    }
    count_down(&mut s["boss"]["hurt"]);
    for actor in s["actors"].as_array_mut().unwrap() {
        if actor["lifecycle"] == "MOUNTED" {
            actor["timer"] = json!((n(&actor["timer"]) + 1).min(1200));
        } else {
            count_down(&mut actor["timer"])
        }
    }
}
pub struct Engine {
    authority: V,
    arena_key: Option<[V; 7]>,
    content: V,
}
impl Engine {
    pub fn new(authority: V) -> Self {
        Self {
            authority,
            arena_key: None,
            content: V::Null,
        }
    }
    pub fn new_state(&self, mode: &str, seed: u32) -> V {
        start::new_state(&self.authority, &json!(mode), seed)
    }
    pub fn activate(&self, s: &mut V) -> Vec<V> {
        let mut events = Vec::new();
        activate_arena(&self.authority, s, &mut events);
        events
    }
    pub fn tick(&mut self, s: &mut V, input: &PilotInput) -> Vec<V> {
        let a = &self.authority;
        let mut events = Vec::new();
        s["_lifecycle"] = json!([]);
        match string(&s["sim"]["shell"]) {
            "CINEMA_SKY" => combat::step_cinema(a, s, input, &mut events),
            "PLAY" => {
                // Content is immutable across frames. Include both cursors so
                // a restored save or Rush round cannot reuse the wrong roster.
                // Borrow keys on steady frames. Clone the seven fields only
                // when an arena or a boss phase actually changes.
                let key = [
                    &s["sim"]["mode"],
                    &s["circuit"]["levelCursor"],
                    &s["circuit"]["waveCursor"],
                    &s["boss"]["milestone"],
                    &s["boss"]["phase"],
                    &s["objectives"]["routeId"],
                    &s["objectives"]["waveId"],
                ];
                if self
                    .arena_key
                    .as_ref()
                    .is_none_or(|cached| cached.each_ref() != key)
                {
                    self.content = arena_content(a, s);
                    self.arena_key = Some(key.map(Clone::clone));
                }
                let c = &self.content;
                if s["boss"]["phase"] == "TRANSITION" {
                    combat::boss_stage(a, s, c, &mut events)
                } else {
                    timers(s);
                    let intent = flight::player_intent(a, s, input, &mut events);
                    let rivals = ai::intents(a, s, c, &mut events);
                    flight::advance(a, s, c, intent, rivals, &mut events);
                    combat::combat(a, s, c, &mut events);
                }
            }
            _ => {}
        }
        let mut serial = n(&s["sim"]["eventSerial"]);
        for e in &mut events {
            serial += 1;
            e["serial"] = json!(serial);
        }
        s["sim"]["eventSerial"] = json!(serial);
        s["sim"]["tick"] = json!(n(&s["sim"]["tick"]) + 1);
        s.as_object_mut()
            .unwrap()
            .retain(|k, _| !k.starts_with('_'));
        events
    }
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
    let width = if std::env::args().nth(1).as_deref() == Some("--record") {
        720
    } else {
        468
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
