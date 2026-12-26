//! The riders, shown: every pose of each livery on a dark ground, and a film
//! strip of the player over a stretch of the recorded climb.
//!
//!     cargo run --release --example riders_show -- <directory>
//!
//! writes riders_player.png, riders_bounder.png, riders_hunter.png,
//! riders_shadow.png and riders_gait.png there, and says how long the
//! riders took to load and how much memory they hold.
use std::path::Path;
use std::time::Instant;
use struthio::art::riders::{CELL, Gait, Livery, Picture, Pose, Riders};
use struthio::gfx::surface::{opaque, unpack};
use struthio::gfx::{Pixel, Surface, png};
use struthio::sim::state::Side;
use struthio::sim::{Input, State, step};

/// The night the riders are shown against.
const NIGHT: Pixel = opaque(22, 26, 42);
/// The ground under a rider that stands on an island, in the film strip.
const GROUND: Pixel = opaque(96, 84, 60);
/// Poses to a row: the sheet's own sixteen.
const COLUMNS: usize = 16;

/// The film strip starts here in the recorded climb, on a stretch where the
/// player flaps from island to island, lands, runs and takes off again...
const STRIP_FROM_TICK: usize = 8787;
/// ...and shows a picture every so many ticks...
const STRIP_EVERY_TICKS: usize = 3;
/// ...for this many pictures.
const STRIP_PICTURES: usize = 16 * 6;
/// The row of a cell a standing bird's feet are on: 4 world pixels of
/// headroom and 25 of bird, three frame pixels to each.
const FEET_ROW: usize = (4 + 25) * 3;
/// The ground is drawn one world pixel thick.
const GROUND_ROWS: usize = 3;

fn main() {
    let directory = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let directory = Path::new(&directory);

    let started = Instant::now();
    let riders = Riders::load();
    let load_ms = started.elapsed().as_secs_f64() * 1000.0;
    let pictures = Livery::ALL.into_iter().flat_map(|livery| Pose::all().map(move |pose| (livery, pose)));
    let mut seen = Vec::new();
    let mut bytes = 0;
    for (livery, pose) in pictures {
        let pixels = riders.picture(livery, pose).surface().pixels();
        if !seen.contains(&pixels.as_ptr()) {
            seen.push(pixels.as_ptr());
            bytes += size_of_val(pixels);
        }
    }
    println!("loaded in {load_ms:.1} ms: {} pictures, {:.2} MB", seen.len(), bytes as f64 / f64::from(1 << 20));

    for livery in Livery::ALL {
        let name = format!("riders_{}.png", format!("{livery:?}").to_lowercase());
        write(&directory.join(name), &every_pose(&riders, livery));
    }
    write(&directory.join("riders_gait.png"), &film_strip(&riders));
}

/// All 192 poses of one livery, laid out as the sheet is.
fn every_pose(riders: &Riders, livery: Livery) -> Surface {
    let mut page = Surface::filled(COLUMNS * CELL, Pose::COUNT / COLUMNS * CELL, NIGHT);
    for pose in Pose::all() {
        let (left, top) = (pose.number() % COLUMNS * CELL, pose.number() / COLUMNS * CELL);
        stamp(&mut page, riders.picture(livery, pose), left, top, Side::Right);
    }
    page
}

/// The player's pose every few ticks of the recorded climb, read like a page.
fn film_strip(riders: &Riders) -> Surface {
    let mut page = Surface::filled(COLUMNS * CELL, STRIP_PICTURES / COLUMNS * CELL, NIGHT);
    let mut state = State::new(11);
    let mut gait = Gait::new();
    let frames = include_bytes!("../tests/golden/climb.frames");
    let last_tick = STRIP_FROM_TICK + STRIP_PICTURES * STRIP_EVERY_TICKS;
    for (tick, byte) in frames.iter().enumerate().take(last_tick) {
        // The climb was recorded with the player shielded.
        state.lives = state.lives.max(3);
        state.player.invulnerable = state.player.invulnerable.max(2);
        step(&mut state, &Input::from_byte(*byte));
        gait.watch(&state, false);
        let Some(picture) = tick.checked_sub(STRIP_FROM_TICK).filter(|since| since % STRIP_EVERY_TICKS == 0) else {
            continue;
        };
        let picture = picture / STRIP_EVERY_TICKS;
        let (left, top) = (picture % COLUMNS * CELL, picture / COLUMNS * CELL);
        if state.player.grounded.is_some() {
            for row in FEET_ROW..FEET_ROW + GROUND_ROWS {
                page.row_mut(top + row)[left..left + CELL].fill(GROUND);
            }
        }
        if let Some(pose) = gait.player() {
            stamp(&mut page, riders.picture(Livery::Player, pose), left, top, Side::of(state.player.facing));
        }
    }
    page
}

/// Draws a picture into the cell whose corner is at (`left`, `top`).
fn stamp(page: &mut Surface, picture: &Picture, left: usize, top: usize, facing: Side) {
    let left = left + picture.left(facing) as usize;
    for (y, row) in picture.surface().rows().enumerate() {
        let under = &mut page.row_mut(top + picture.top() as usize + y)[left..left + row.len()];
        for (x, under) in under.iter_mut().enumerate() {
            let over = if facing == Side::Left { row[row.len() - 1 - x] } else { row[x] };
            *under = blend(over, *under);
        }
    }
}

/// One premultiplied pixel over another.
fn blend(over: Pixel, under: Pixel) -> Pixel {
    let (over, under) = (unpack(over), unpack(under));
    let rest = 255 - u32::from(over[3]);
    let channel = |at: usize| (u32::from(over[at]) + (u32::from(under[at]) * rest + 127) / 255) as u8;
    Pixel::from_le_bytes([channel(0), channel(1), channel(2), channel(3)])
}

fn write(path: &Path, picture: &Surface) {
    std::fs::write(path, png::encode(picture)).expect("the picture could not be written");
    println!("{}", path.display());
}
