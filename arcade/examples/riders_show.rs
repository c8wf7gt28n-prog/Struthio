//! The riders, shown: every pose of each livery on a dark ground, and a film
//! strip of the player over a stretch of the recorded climb.
//!
//!     cargo run --release --example riders_show -- <directory>
//!
//! writes riders_player.png, riders_bounder.png, riders_hunter.png,
//! riders_shadow.png and riders_gait.png there, and says how long the riders
//! took to load, how long a picture takes to make, and how much memory they all
//! hold.
use std::path::Path;
use std::time::Instant;
use struthio::art::riders::{Gait, Livery, Picture, Pose, Riders};
use struthio::gfx::surface::opaque;
use struthio::gfx::{Pixel, Rect, Stamp, Surface, png};
use struthio::sim::state::Side;
use struthio::sim::{Input, State, step};

/// The night the riders are shown against.
const NIGHT: Pixel = opaque(22, 26, 42);
/// The ground under a rider that stands on an island, in the film strip.
const GROUND: Pixel = opaque(96, 84, 60);
/// Poses to a row.
const COLUMNS: usize = 16;
/// The room each of them has, and where in it the middle of its feet is.
const ROOM: (usize, usize) = (160, 148);
const STANDING: (i32, i32) = (86, 134);

/// The film strip starts here in the recorded climb, on a stretch where the
/// player flaps from island to island, lands, runs and takes off again...
const STRIP_FROM_TICK: usize = 8787;
/// ...and shows a picture every so many ticks...
const STRIP_EVERY_TICKS: usize = 3;
/// ...for this many pictures.
const STRIP_PICTURES: usize = 16 * 6;
/// The ground is drawn one world pixel thick.
const GROUND_ROWS: i32 = 3;

fn main() {
    let directory = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let directory = Path::new(&directory);

    let started = Instant::now();
    let riders = Riders::load();
    let load_ms = started.elapsed().as_secs_f64() * 1000.0;
    let started = Instant::now();
    let pictures = Livery::ALL
        .into_iter()
        .flat_map(|livery| Pose::all().map(move |pose| (livery, pose)));
    let bytes: usize = pictures
        .map(|(livery, pose)| riders.picture(livery, pose).cutout().bytes())
        .sum();
    let each_ms = started.elapsed().as_secs_f64() * 1000.0
        / (Livery::ALL.len() * Pose::COUNT) as f64;
    println!(
        "loaded in {load_ms:.1} ms; {each_ms:.2} ms to a picture; {:.1} MB in all",
        bytes as f64 / 1048576.0
    );

    for livery in Livery::ALL {
        let name =
            format!("riders_{}.png", format!("{livery:?}").to_lowercase());
        write(&directory.join(name), &every_pose(&riders, livery));
    }
    write(&directory.join("riders_gait.png"), &film_strip(&riders));
}

/// A page with room for so many riders.
fn page_of(riders: usize) -> Surface {
    Surface::filled(COLUMNS * ROOM.0, riders.div_ceil(COLUMNS) * ROOM.1, NIGHT)
}

/// Where on a page the feet of a rider are.
fn feet(number: usize) -> (i32, i32) {
    let corner = (number % COLUMNS * ROOM.0, number / COLUMNS * ROOM.1);
    (corner.0 as i32 + STANDING.0, corner.1 as i32 + STANDING.1)
}

/// All the poses of one livery, in the order of their numbers.
fn every_pose(riders: &Riders, livery: Livery) -> Surface {
    let mut page = page_of(Pose::COUNT);
    for pose in Pose::all() {
        lay(
            &mut page,
            riders.picture(livery, pose),
            feet(pose.number()),
            Side::Right,
        );
    }
    page
}

/// The player's pose every few ticks of the recorded climb, read like a page.
fn film_strip(riders: &Riders) -> Surface {
    let mut page = page_of(STRIP_PICTURES);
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
        let Some(picture) = tick
            .checked_sub(STRIP_FROM_TICK)
            .filter(|since| since % STRIP_EVERY_TICKS == 0)
        else {
            continue;
        };
        let (x, y) = feet(picture / STRIP_EVERY_TICKS);
        if state.player.grounded.is_some() {
            page.fill(Rect::new(x - 48, y, 96, GROUND_ROWS), GROUND);
        }
        if let Some(pose) = gait.player() {
            lay(
                &mut page,
                riders.picture(Livery::Player, pose),
                (x, y),
                Side::of(state.player.facing),
            );
        }
    }
    page
}

/// Draws a rider with the middle of its feet at a point of the page.
fn lay(
    page: &mut Surface,
    picture: &Picture,
    standing: (i32, i32),
    facing: Side,
) {
    let (left, top) = picture.corner(standing, facing);
    let whole = Rect::of(page);
    page.lay(
        picture.cutout(),
        left,
        top,
        Stamp::OVER.mirrored(facing == Side::Left),
        whole,
    );
}

fn write(path: &Path, picture: &Surface) {
    std::fs::write(path, png::encode(picture))
        .expect("the picture could not be written");
    println!("{}", path.display());
}
