//! How long the backdrop takes: to load once, and to draw a whole playfield
//! at each height of the tower.
//!
//!     cargo run --example backdrop_bench
use std::time::Instant;
use struthio::gfx::Surface;
use struthio::view::backdrop::{Backdrop, Moment, Motion, PLAYFIELD_ROWS, WIDTH, moon_turn_after_tick};

/// Frames drawn at each height: eight seconds of play.
const FRAMES: usize = 480;

fn main() {
    let started = Instant::now();
    let backdrop = Backdrop::load();
    println!("load {:>24.1} ms", started.elapsed().as_secs_f64() * 1e3);

    let mut frame = Surface::new(WIDTH, PLAYFIELD_ROWS);
    let mut all = Vec::new();
    for climb in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let mut moon_turn = 0.0;
        let mut times: Vec<f64> = (0..FRAMES)
            .map(|tick| {
                let seconds = tick as f64 / 60.0;
                let beat = 1.0 - (seconds * 2.0).fract() as f32;
                moon_turn = moon_turn_after_tick(moon_turn, beat);
                let moment = Moment { climb, seconds, moon_turn, beat, motion: Motion::Full };
                let started = Instant::now();
                backdrop.draw(&mut frame, 0, &moment);
                started.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        println!(
            "draw at climb {climb:<4} median {:.3} ms, worst {:.3} ms",
            median(&mut times),
            times[times.len() - 1]
        );
        all.extend(times);
    }
    println!("draw, every height: median {:.3} ms", median(&mut all));
}

/// Sorts the times and returns the middle one.
fn median(times: &mut [f64]) -> f64 {
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}
