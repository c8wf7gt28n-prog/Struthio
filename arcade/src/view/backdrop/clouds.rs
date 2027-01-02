//! The clouds: starlight that hangs in the sky of the rear plate.
//!
//! Chance gives every whole point of a plane a thickness of mist, and between
//! them it is eased. Five such mists laid over one another, each twice as fine
//! as the last and half as thick, make billows with smaller ones on them. Where
//! the mist is thick enough there is a cloud.
use super::NIGHT_ROWS;
use super::grade::Light;
use super::haze::CELL;
use super::journey::mood_at;
use super::night::HORIZON;
use super::waves::chance_at;
use crate::gfx::ease;

/// How large the billows of a cloud are, in cells, across and down, and how far
/// they lean over.
const BILLOW: [f32; 2] = [44.0, 52.0];
const LEAN: f32 = 0.35;
/// Billows are folded by larger ones, this far, so that they curl.
const CURL: f32 = 1.6;
/// Mist this thick begins to show, and this thick is all cloud.
const MIST: [f32; 2] = [0.46, 0.82];
/// The clouds thin out over these rows of the plate, behind the spires.
const CLOUDS_END: [usize; 2] = [HORIZON - 420, HORIZON - 40];

/// The light of the cloud over a cell.
pub(super) fn cloud(column: usize, row: usize) -> Light {
    let plate_row = (row * CELL) as f32;
    let sky = 1.0 - ease(CLOUDS_END[0] as f32, CLOUDS_END[1] as f32, plate_row);
    if sky <= 0.0 {
        return [0.0; 3];
    }
    let (x, y) = (column as f32 / BILLOW[0], row as f32 / BILLOW[1]);
    let fold = CURL * (billows(0.7 * x + 31.0, 0.7 * y + 7.0) - 0.5);
    let mist = billows(x + fold, y - LEAN * x + fold / CURL);
    let thickness = ease(MIST[0], MIST[1], mist) * sky;
    mood_at(1.0 - plate_row / NIGHT_ROWS as f32)
        .cloud
        .map(|channel| channel * thickness)
}

/// A thickness at a point, from 0 to 1, like that of mist: billows a whole
/// number across, with half as large ones on them, and so on.
fn billows(x: f32, y: f32) -> f32 {
    const SIZES: [f32; 5] = [1.0, 2.0, 4.0, 8.0, 16.0];
    let whole: f32 = SIZES.iter().map(|finer| 1.0 / finer).sum();
    SIZES
        .iter()
        .map(|finer| billow((x + 17.0) * finer, (y + 5.0) * finer) / finer)
        .sum::<f32>()
        / whole
}

/// Billows of one size: a chance thickness at every whole point, eased in
/// between.
fn billow(x: f32, y: f32) -> f32 {
    let (left, top) = (x.floor(), y.floor());
    let (across, down) = (ease(0.0, 1.0, x - left), ease(0.0, 1.0, y - top));
    let between = |from: f32, to: f32, along: f32| from + (to - from) * along;
    let row = |row: f32| {
        between(chance_at(left, row), chance_at(left + 1.0, row), across)
    };
    between(row(top), row(top + 1.0), down)
}

#[cfg(test)]
mod tests {
    use super::super::haze::{CELLS_ACROSS, CELLS_DOWN};
    use super::*;

    #[test]
    fn there_are_clouds_in_the_sky_and_none_over_the_floor() {
        let thick = |rows: std::ops::Range<usize>| {
            let cells = rows.flat_map(|row| {
                (0..CELLS_ACROSS).map(move |column| cloud(column, row))
            });
            cells.filter(|light| light[2] > 0.05).count()
        };
        let (sky, cells) =
            (0..CLOUDS_END[0] / CELL, CLOUDS_END[0] / CELL * CELLS_ACROSS);
        let share = thick(sky) as f32 / cells as f32;
        assert!(
            (0.15..0.6).contains(&share),
            "clouds, and the night between them: {share}"
        );
        assert_eq!(thick(CLOUDS_END[1] / CELL + 1..CELLS_DOWN), 0);
    }
}
