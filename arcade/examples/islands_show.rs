//! The islands on show: every island's picture on one sheet, numbered, with a
//! faint line across each at its walkable top; the whole tower, eight screens
//! tall, with every island at its resting place; and one island three times
//! over: dark, glowing as a beat lands, and its light alone.
//!
//!     cargo run --release --example islands_show -- <directory>
//!
//! writes islands_sheet.png, islands_tower.png and islands_glow.png there.
use std::path::Path;
use std::time::Instant;
use struthio::art::islands::{Glow, IslandArt, Islands, glow_gain};
use struthio::gfx::surface::{opaque, unpack};
use struthio::gfx::{Pixel, Surface, png};
use struthio::sim::tower::{ISLAND_COUNT, ISLANDS};
use struthio::view::camera::{FLOOR_TOP, SCREEN, SUMMIT_TOP, View, column};

const NIGHT: Pixel = opaque(13, 15, 28);
const FAINT: Pixel = opaque(46, 52, 78);
const INK: Pixel = opaque(214, 220, 236);

/// The frame's width, and the world's.
const TOWER_WIDTH: usize = 768;
const SHEET_WIDTH: usize = 1920;
const MARGIN: usize = 36;

fn main() {
    let directory = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let directory = Path::new(&directory);
    let started = Instant::now();
    let islands = Islands::load();
    println!(
        "loaded in {:.1} ms, {} bytes of pictures and glow",
        started.elapsed().as_secs_f64() * 1000.0,
        islands.bytes()
    );
    write(&sheet(&islands), &directory.join("islands_sheet.png"));
    write(&tower(&islands), &directory.join("islands_tower.png"));
    write(
        &glowing(islands.art(SHOWN_GLOWING)),
        &directory.join("islands_glow.png"),
    );
}

fn write(picture: &Surface, path: &Path) {
    std::fs::write(path, png::encode(picture))
        .expect("the directory can be written to");
    println!(
        "{} ({} by {})",
        path.display(),
        picture.width(),
        picture.height()
    );
}

/// Every island side by side in shelves, in the order the tower numbers them.
fn sheet(islands: &Islands) -> Surface {
    let mut corners = Vec::with_capacity(ISLAND_COUNT);
    let (mut x, mut y, mut shelf) = (MARGIN, MARGIN, 0);
    for number in 0..ISLAND_COUNT {
        let picture = islands.art(number).picture();
        if x + picture.width() + MARGIN > SHEET_WIDTH {
            (x, y, shelf) = (MARGIN, y + shelf + MARGIN, 0);
        }
        corners.push([x as i64, y as i64]);
        x += picture.width() + MARGIN;
        shelf = shelf.max(picture.height());
    }
    let mut sheet = Surface::filled(SHEET_WIDTH, y + shelf + MARGIN, NIGHT);
    for (number, [left, top]) in corners.into_iter().enumerate() {
        let art = islands.art(number);
        let walkable_top = (top - art.offset[1]) as usize;
        let reach = left as usize - MARGIN / 2
            ..left as usize + art.cutout.width() + MARGIN / 2;
        sheet.row_mut(walkable_top)[reach].fill(FAINT);
        blend(&mut sheet, &art.picture(), [left, top]);
        number_at(&mut sheet, number, [left - 12, walkable_top as i64 + 12]);
    }
    sheet
}

/// The tower from the moon's sky down to the lava, a faint line where each
/// screen ends.
fn tower(islands: &Islands) -> Surface {
    let whole = View { top: SUMMIT_TOP };
    let mut tower = Surface::filled(
        TOWER_WIDTH,
        whole.row(FLOOR_TOP + SCREEN) as usize,
        NIGHT,
    );
    for screen in 1..(FLOOR_TOP + SCREEN - SUMMIT_TOP) / SCREEN {
        tower
            .row_mut(whole.row(SUMMIT_TOP + screen * SCREEN) as usize)
            .fill(FAINT);
    }
    for (number, island) in ISLANDS.iter().enumerate() {
        let art: &IslandArt = islands.art(number);
        let spot = [island.rect[0] * 256, island.rect[1] * 256];
        for place in art.places(spot, whole) {
            blend(&mut tower, &art.picture(), place);
        }
        number_at(
            &mut tower,
            number,
            [column(spot[0]) + 4, whole.row(spot[1]) + 30],
        );
    }
    tower
}

/// The island whose glow is shown: the wide rest island of the staircase.
const SHOWN_GLOWING: usize = 6;

/// One island dark, then with the glow of a beat landing on the crest of a
/// breath, then its light alone at full strength.
fn glowing(art: &IslandArt) -> Surface {
    let (width, height) =
        (art.cutout.width() + MARGIN, art.cutout.height() + 2 * MARGIN);
    let mut shown = Surface::filled(3 * width + MARGIN, height, NIGHT);
    let crest = (0..252).map(|tick| glow_gain(tick, 1.0)).fold(0.0, f32::max);
    for (place, (pictured, gain)) in
        [(true, 0.0), (true, crest), (false, 1.0)].into_iter().enumerate()
    {
        let corner = [(MARGIN + place * width) as i64, MARGIN as i64];
        if pictured {
            blend(&mut shown, &art.picture(), corner);
        }
        light(&mut shown, &art.glow, corner, gain);
    }
    shown
}

/// Adds `gain` of a glow to what is there. The corner is the picture's, and
/// the picture is taken to be wholly on the surface.
fn light(onto: &mut Surface, glow: &Glow, [left, top]: [i64; 2], gain: f32) {
    for run in glow.runs() {
        let row =
            &mut onto.row_mut(top as usize + run.y)[left as usize + run.x..];
        for (under, &light) in row.iter_mut().zip(run.light) {
            let (lit, mut colour) = (unpack(light), unpack(*under));
            for channel in 0..3 {
                colour[channel] = (f32::from(colour[channel])
                    + f32::from(lit[channel]) * gain)
                    .min(255.0) as u8;
            }
            *under = Pixel::from_le_bytes(colour);
        }
    }
}

/// Lays a picture over what is there, leaving out what falls off the edge.
fn blend(onto: &mut Surface, picture: &Surface, [left, top]: [i64; 2]) {
    for (y, row) in picture.rows().enumerate() {
        let Some(onto_row) =
            usize::try_from(top + y as i64).ok().filter(|&y| y < onto.height())
        else {
            continue;
        };
        for (x, &pixel) in row.iter().enumerate() {
            let Some(onto_x) = usize::try_from(left + x as i64)
                .ok()
                .filter(|&x| x < onto.width())
            else {
                continue;
            };
            let under = &mut onto.row_mut(onto_row)[onto_x];
            *under = over(pixel, *under);
        }
    }
}

fn over(pixel: Pixel, under: Pixel) -> Pixel {
    let (top, bottom) = (unpack(pixel), unpack(under));
    let through = 255 - u32::from(top[3]);
    let channel = |index: usize| {
        (u32::from(top[index])
            + (u32::from(bottom[index]) * through + 127) / 255)
            .min(255) as u8
    };
    Pixel::from_le_bytes([channel(0), channel(1), channel(2), channel(3)])
}

/// Three by five dots a digit, each row a number whose bits are its dots.
const DIGITS: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 1, 1, 1],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
];

const DOT: i64 = 3;

fn number_at(onto: &mut Surface, number: usize, [left, top]: [i64; 2]) {
    for (place, digit) in number.to_string().bytes().enumerate() {
        for (row, dots) in DIGITS[(digit - b'0') as usize].iter().enumerate() {
            for column in (0..3).filter(|column| dots >> (2 - column) & 1 == 1)
            {
                let corner = [
                    left + (place as i64 * 4 + column) * DOT,
                    top + row as i64 * DOT,
                ];
                blend(
                    onto,
                    &Surface::filled(DOT as usize, DOT as usize, INK),
                    corner,
                );
            }
        }
    }
}
