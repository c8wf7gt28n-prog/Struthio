//! UIKit notifications arrive even when Miniquad has suspended the render loop.
mod contacts;
mod uikit;

use crate::controls::Event;
use macroquad::prelude::vec2;
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Mutex,
    },
};
static INTERRUPTED: AtomicBool = AtomicBool::new(false);
static INSETS: AtomicU64 = AtomicU64::new(0);
static TOUCHES: Mutex<Vec<Event>> = Mutex::new(Vec::new());

pub fn save_dir() -> PathBuf {
    let dir = PathBuf::from(std::env::var_os("HOME").expect("iOS sandbox home"))
        .join("Library/Application Support/Pidgins");
    let _ = std::fs::create_dir_all(&dir);
    dir
}
pub fn paused() -> bool {
    INTERRUPTED.swap(false, Ordering::AcqRel)
}
pub fn insets() -> (f32, f32) {
    let area = INSETS.load(Ordering::Acquire);
    (
        f32::from_bits((area >> 32) as u32),
        f32::from_bits(area as u32),
    )
}
pub fn drain(events: &mut Vec<Event>) {
    events.append(&mut TOUCHES.lock().unwrap());
}
#[unsafe(no_mangle)]
pub extern "C" fn pidgins_safe_area(top: f32, bottom: f32) {
    INSETS.store(
        ((top.to_bits() as u64) << 32) | bottom.to_bits() as u64,
        Ordering::Release,
    );
}
#[unsafe(no_mangle)]
pub extern "C" fn pidgins_active(active: i32) {
    if active == 0 {
        TOUCHES.lock().unwrap().clear();
        INTERRUPTED.store(true, Ordering::Release);
    }
    crate::audio::background(active == 0);
}
#[unsafe(no_mangle)]
pub extern "C" fn pidgins_touch(id: u64, phase: i32, x: f32, y: f32) {
    let event = match phase {
        0 => Event::Down(id, vec2(x, y)),
        1 => Event::Move(id, vec2(x, y)),
        2 | 3 => Event::Up(id, phase == 3),
        _ => return,
    };
    TOUCHES.lock().unwrap().push(event);
}

pub fn haptic(strong: bool) {
    uikit::haptic(strong);
}
pub fn share(score: i64) {
    uikit::share(score);
}
