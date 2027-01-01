//! PIDGINS offline bird studio. Render the entire cast from a pose rig,
//! analytic surfaces and orthographic rays. The pilot uses the artist’s cover painting as its UV plate.
//! Usage: rustc --edition=2021 -O main.rs -o studio && ./studio OUTPUT_DIR

mod painting;
mod rig;
mod studio;
mod surface;
mod vector;

use painting::moods::Moods;
use painting::parts;
use rig::DRAWINGS;
use std::{env, fs, io, path::PathBuf, thread};
use studio::Studio;
use vector::{mix, rgb, sat, v3, V, X, Y, Z};

// The authored curves use this precision. Preserve it when generating
// legacy sheets, including points directly on a pixel boundary.
#[allow(clippy::approx_constant)]
const PI: f64 = 3.141_592_653_59;

/// Role order is part of the app's sprite and save-file format.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
enum Role {
    Pidgin,
    Crumb,
    Pepper,
    Dusk,
    Watcher,
    CartKing,
    Doorkeeper,
    Captain,
    Veteran,
    Messenger,
}
use Role::*;
const CAST: [Role; 10] = [
    Pidgin, Crumb, Pepper, Dusk, Watcher, CartKing, Doorkeeper, Captain, Veteran, Messenger,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Expression {
    Neutral,
    LowerLid,
    Blink,
    Smile,
    Curious,
    Brace,
    Dive,
    Rest,
    InFlight,
    Startled,
    Wink,
}

/// Some materials are uniform. Others evaluate a local pattern or a
/// deformation, then select the shading model at each visible point.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Finish {
    Satin,
    Down,
    Gold,
    Glass,
    Glow,
    Eye,
    BossCoat,
    Face(Role, Expression),
    Bill(u8),
}
use Finish::*;

const GALLERY: [i32; 14] = [0, 1, 3, 42, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66];

/// A bird's sheet of portraits: columns and rows of cells, the size of a
/// cell in boxes of 96, and samples per world unit.
const PORTRAITS: (usize, usize, usize, usize) = (4, 4, 4, 12);

/// Every pose of the gallery, a portrait of one bird in each.
fn portraits(role: Role, workers: usize) -> Vec<u8> {
    let (cols, rows, scale, samples) = PORTRAITS;
    let edge = 96 * scale;
    let pitch = cols * edge * 4;
    let mut output = vec![0; pitch * rows * edge];
    let poses: Vec<(usize, i32)> = GALLERY.into_iter().enumerate().collect();
    // Each worker reuses its depth and contour buffers. Scatter complete
    // cells on the calling thread so writes never overlap.
    thread::scope(|scope| {
        let (tx, rx) = std::sync::mpsc::channel();
        for tasks in poses.chunks(poses.len().div_ceil(workers)) {
            let tx = tx.clone();
            scope.spawn(move || {
                let mut studio = Studio::new(samples);
                for &(index, frame) in tasks {
                    studio.clear();
                    let cell = rig::cell(role, frame, &mut studio, scale);
                    tx.send((index, cell)).unwrap();
                }
            });
        }
        drop(tx);
        for (index, cell) in rx {
            let origin = (index / cols * edge * pitch) + (index % cols * edge * 4);
            for (row, bytes) in cell.chunks_exact(edge * 4).enumerate() {
                let offset = origin + row * pitch;
                output[offset..offset + bytes.len()].copy_from_slice(bytes);
            }
        }
    });
    output
}

fn main() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let output = args
        .next()
        .map(PathBuf::from)
        .filter(|_| args.next().is_none())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "usage: studio OUTPUT_DIR"))?;
    fs::create_dir_all(&output)?;
    let workers = thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1)
        .min(4);
    for role in CAST {
        let path = output.join(format!("face{}.rgba", role as usize));
        fs::write(&path, portraits(role, workers))?;
        eprintln!("Rendered {}", path.display());
    }
    let places = parts::layout();
    for role in CAST {
        let path = output.join(format!("parts{}.rgba", role as usize));
        fs::write(&path, parts::paint(role, &places))?;
        eprintln!("Rendered {}", path.display());
    }
    fs::write(output.join("parts.json"), parts(&places))?;
    fs::write(output.join("figures.json"), figures())?;
    let sheet = Moods::paint();
    fs::write(output.join("moods.rgba"), &sheet.rgba)?;
    fs::write(output.join("moods.json"), moods(&sheet))
}

/// Where the parts of the painting lie, for the game to move them itself:
/// the side of a bird's sheet and its detail, and each part's box on the
/// cover and the corner of that box on the sheet.
fn parts(places: &[parts::Place; 6]) -> String {
    let rows: Vec<String> = parts::NAMES
        .iter()
        .zip(places)
        .map(|(name, place)| {
            let [x, y, wide, high] = place.cover;
            let [across, down] = place.sheet;
            format!("    \"{name}\": [{x},{y},{wide},{high},{across},{down}]")
        })
        .collect();
    format!(
        "{{\n  \"side\": {},\n  \"detail\": {},\n  \"parts\": {{\n{}\n  }}\n}}\n",
        parts::SIDE,
        parts::DETAIL,
        rows.join(",\n"),
    )
}

/// Every drawing as the game's own skeleton takes it, with how far below
/// its hip each foot reaches when it stands, and what that skeleton is held
/// to: where this one carries a few points of the painting in each drawing,
/// from the chest, in the cover's pixels.
fn figures() -> String {
    let probes: Vec<String> = painting::PROBES
        .iter()
        .map(|&(part, x, y)| format!("[\"{}\",{x},{y}]", parts::NAMES[part as usize]))
        .collect();
    let drawings: Vec<String> = (0..DRAWINGS)
        .map(|drawing| {
            let action = rig::action(drawing);
            let told: Vec<String> = action
                .figure()
                .into_iter()
                .map(|(name, value)| format!("\"{name}\":{value:.5}"))
                .collect();
            let carried: Vec<String> = action
                .carried()
                .into_iter()
                .map(|[x, y]| format!("{x:.2},{y:.2}"))
                .collect();
            format!(
                "    {{{},\"carried\":[{}]}}",
                told.join(","),
                carried.join(",")
            )
        })
        .collect();
    let [near, far] = painting::toes();
    format!(
        "{{\n  \"toes\": [{near:.3},{far:.3}],\n  \"probes\": [{}],\n  \"drawings\": [\n{}\n  ]\n}}\n",
        probes.join(","),
        drawings.join(",\n"),
    )
}

/// Where the pieces of a face lie, for the game to lay them over a drawing:
/// the sheet's size and detail, the birds it has a row for and how far
/// apart the rows are, and each piece's box on the cover and its place in
/// the first row.
fn moods(sheet: &Moods) -> String {
    let pieces: Vec<String> = painting::moods::PIECES
        .iter()
        .zip(&sheet.places)
        .map(|(piece, place)| {
            let [x, y, wide, high] = place.cover;
            let [across, down] = place.sheet;
            format!(
                "    \"{}\": [{x:.3},{y:.3},{wide:.3},{high:.3},{across},{down}]",
                piece.name
            )
        })
        .collect();
    let birds: Vec<String> = painting::moods::FACES
        .iter()
        .map(|&role| (role as usize).to_string())
        .collect();
    format!(
        "{{\n  \"sheet\": [{},{}],\n  \"detail\": {},\n  \"birds\": [{}],\n  \"row\": {},\n  \"pieces\": {{\n{}\n  }}\n}}\n",
        sheet.wide,
        sheet.high,
        painting::moods::DETAIL,
        birds.join(","),
        sheet.row,
        pieces.join(",\n"),
    )
}

#[cfg(test)]
mod tests;
