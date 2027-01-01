//! The backdrop on show: the night at five heights of the tower, and one
//! sheet of the things in it that move, each caught at a few moments.
//!
//!     cargo run --example backdrop_show -- /tmp/pictures
use std::path::{Path, PathBuf};
use struthio::gfx::{Surface, png};

use struthio::view::backdrop::{
    Backdrop, Moment, Motion, PLAYFIELD_ROWS, WIDTH,
};

fn main() {
    let folder =
        PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    let mut backdrop = Backdrop::load();

    for percent in [0, 25, 50, 75, 100] {
        let moment = Moment {
            climb: f64::from(percent) / 100.0,
            seconds: 2.4,
            moon_turn: 0.0,
            beat: 0.0,
            motion: Motion::Full,
        };
        let mut frame = Surface::new(WIDTH, PLAYFIELD_ROWS);
        backdrop.draw(&mut frame, 0, &moment);
        write(&folder.join(format!("backdrop_{percent:03}.png")), &frame);
    }
    write(&folder.join("backdrop_moving.png"), &moving(&mut backdrop));
}

/// Something that moves, and four moments to catch it at.
struct Subject {
    climb: f64,
    /// The first playfield row of the strip that shows it.
    strip_top: usize,
    seconds: [f64; 4],
}

/// How many rows of the playfield each strip of the sheet shows.
const STRIP_ROWS: usize = 384;

/// The moon turning over twinkling stars; a shooting star crossing; light
/// climbing the city's spires; pulses sliding along the grid floor.
const SUBJECTS: [Subject; 4] = [
    Subject { climb: 1.0, strip_top: 40, seconds: [30.0, 33.0, 36.0, 39.0] },
    Subject { climb: 0.6, strip_top: 130, seconds: [22.7, 22.85, 23.0, 23.15] },
    Subject { climb: 0.25, strip_top: 380, seconds: [1.0, 1.6, 2.2, 2.8] },
    Subject { climb: 0.0, strip_top: 640, seconds: [0.0, 0.4, 0.8, 1.2] },
];

/// A sheet with a row of strips for each subject, one strip a moment.
fn moving(backdrop: &mut Backdrop) -> Surface {
    let mut sheet = Surface::new(WIDTH * 4, STRIP_ROWS * SUBJECTS.len());
    let mut frame = Surface::new(WIDTH, PLAYFIELD_ROWS);
    for (down, subject) in SUBJECTS.iter().enumerate() {
        for (across, seconds) in subject.seconds.into_iter().enumerate() {
            let beat = 1.0 - across as f32 / 3.0;
            let moment = Moment {
                climb: subject.climb,
                seconds,
                moon_turn: seconds as f32 / 50.0,
                beat,
                motion: Motion::Full,
            };
            backdrop.draw(&mut frame, 0, &moment);
            for y in 0..STRIP_ROWS {
                let strip = &frame.row(subject.strip_top + y)[..WIDTH];
                sheet.row_mut(down * STRIP_ROWS + y)[across * WIDTH..][..WIDTH]
                    .copy_from_slice(strip);
            }
        }
    }
    sheet
}

fn write(path: &Path, picture: &Surface) {
    std::fs::write(path, png::encode(picture))
        .expect("the picture could not be written");
    println!("{}", path.display());
}
