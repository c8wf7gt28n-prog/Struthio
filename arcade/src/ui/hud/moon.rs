//! The moon of the HUD: a map of lands and seas, wrapped round a ball.
use crate::gfx::colour::{mix, of_255, rgb};
use crate::gfx::{Globe, Pixel, Surface, chance, covered};
use std::f32::consts::{PI, TAU};

const RADIUS: f32 = 28.0;

/// The map, once round the moon and from pole to pole: `#` is land. The moon in
/// the sky has a larger one, with other lands; the two of them turn together.
const LAND: [&str; 20] = [
    "................................................",
    "................................................",
    "#..............##..............................#",
    "###...........####............................##",
    "###...........#####..........................###",
    "###.........#######...........................##",
    "##...........######.............##..........####",
    "##............####.............###...........###",
    "#.............#####...........................##",
    "##.............###..............##.............#",
    "................##.............####.............",
    "###...........................#####.............",
    ".#..............###...........######............",
    ".................#...........######.............",
    "............................#######.............",
    "..............................#####.............",
    "..............................####..............",
    "...............................##...............",
    "................................................",
    "................................................",
];

/// Columns and rows of the map as it is wrapped round the moon to each of
/// `LAND`.
const FINE: usize = 5;
/// How sharply land ends in the sea.
const COAST: f32 = 3.0;
/// A wire runs round the moon and over its poles for every thirty degrees. So
/// wide are they, in frame pixels.
const WIRES_APART: f32 = TAU / 12.0;
const WIRE: f32 = 1.3;
const SEA: Pixel = rgb(0x030A1E);
const WIRES: Pixel = rgb(0x35D0FF);
const GOLDEN: Pixel = rgb(0xFFC844);
/// What the wires are on land, and the specks in it: so much of it is specks,
/// and so much of a speck is this colour, of 255.
const CRACKS: Pixel = rgb(0x0C3F86);
const SPECKS: f32 = 0.14;
const SPECK: u32 = 204;

pub fn moon() -> Globe {
    Globe::new(map(), RADIUS)
}

/// The map: a dark sea with its bright wires, and gold land.
fn map() -> Surface {
    let (columns, rows) = (LAND[0].len() * FINE, LAND.len() * FINE);
    Surface::painted(columns, rows, |[x, y]| {
        let longitude = x / columns as f32 * TAU;
        let latitude = (y / rows as f32 - 0.5) * PI;
        let wire = wire_at(longitude, latitude);
        // A speck is two pixels of the map across, and two down.
        let speck = (y as usize / 2 * columns + x as usize / 2) as u32;
        let crack = if chance(speck, 0) < SPECKS { SPECK } else { wire };
        let land = (land_at(x, y) - 0.5) * COAST + 0.5;
        mix(mix(SEA, WIRES, wire), mix(GOLDEN, CRACKS, crack), of_255(land))
    })
}

/// How much of a wire covers a place on the moon, of 255, where the moon faces
/// the viewer.
fn wire_at(longitude: f32, latitude: f32) -> u32 {
    // Those that run over the poles draw together there.
    let narrowed = latitude.cos().max(0.01);
    let wires = [
        [longitude * narrowed, WIRES_APART * narrowed],
        [latitude + PI, WIRES_APART],
    ];
    let nearest = wires.map(|[place, apart]| {
        let past = place.rem_euclid(apart);
        past.min(apart - past) * RADIUS
    });
    covered(nearest[0].min(nearest[1]) - WIRE / 2.0)
}

/// How much of what lies around a place on the map is land, from 0 to 1.
fn land_at(x: f32, y: f32) -> f32 {
    let [across, down] = [x, y].map(|place| place / FINE as f32 - 0.5);
    let (left, above) = (across.floor(), down.floor());
    let is_land = |column: f32, row: f32| {
        let row = LAND[row.clamp(0.0, LAND.len() as f32 - 1.0) as usize];
        let column = column.rem_euclid(row.len() as f32) as usize;
        if row.as_bytes()[column] == b'#' { 1.0 } else { 0.0 }
    };
    let (right_share, below_share) = (across - left, down - above);
    let blend = |row| {
        is_land(left, row) * (1.0 - right_share)
            + is_land(left + 1.0, row) * right_share
    };
    blend(above) * (1.0 - below_share) + blend(above + 1.0) * below_share
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::unpack;

    /// Whether a pixel is land, and not sea, wire or the bright line around the
    /// moon.
    fn is_gold(pixel: Pixel) -> bool {
        let [red, _, blue, _] = unpack(pixel).map(u32::from);
        red > 80 && red > 2 * blue
    }

    #[test]
    fn the_moon_always_shows_some_gold_and_never_only_gold() {
        let moon = moon();
        for step in 0..24 {
            let mut disc = Surface::new(64, 64);
            moon.draw(&mut disc, (32, 32), step as f32 / 24.0);
            let gold =
                disc.pixels().iter().filter(|pixel| is_gold(**pixel)).count();
            assert!(
                (40..1000).contains(&gold),
                "{gold} pixels of gold at step {step}"
            );
        }
    }

    #[test]
    fn there_is_land_all_round_the_map_as_it_is_written() {
        let width = LAND[0].len();
        assert!(LAND.iter().all(|row| row.len() == width));
    }
}
