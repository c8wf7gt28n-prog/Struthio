//! What lies beneath the paintings. A tall phone shows more of the world than was ever painted: under the player's
//! thumbs the night goes on below the foot of the tower.
use super::night::HORIZON;
use super::{MOST_ROWS_BELOW, WIDTH};
use crate::gfx::colour::mix;
use crate::gfx::{Pixel, Surface, ease};

/// The painted ground goes over into what follows it in so many rows.
const SEAM_ROWS: usize = 120;

/// The rear painting, with the grid floor going on towards the player.
///
/// The floor is a plain, seen from above its middle, and drawn larger about its vanishing point such a plain is the
/// same plain: every line runs on where it ran. So the painting goes on in an enlargement of itself.
pub(super) fn of_the_night(painting: &Surface) -> Surface {
    let rows = painting.height();
    let larger = (rows + MOST_ROWS_BELOW - HORIZON) as f32 / (rows - HORIZON) as f32;
    let from = |place: usize, still: usize| still as f32 + (place as f32 + 0.5 - still as f32) / larger - 0.5;
    let mut plate = longer(painting);
    for (y, row) in plate.rows_mut().enumerate().skip(rows - SEAM_ROWS) {
        let share = ease((rows - SEAM_ROWS) as f32, rows as f32, y as f32) * 255.0;
        for (x, pixel) in row.iter_mut().enumerate() {
            let enlarged = seen_at(painting, [from(x, WIDTH / 2), from(y, HORIZON)]);
            *pixel = mix(*pixel, enlarged, share as u32);
        }
    }
    plate
}

/// The near painting, with its pillars standing on legs as long as it takes.
pub(super) fn of_the_pillars(painting: &Surface) -> Surface {
    longer(painting)
}

/// A painting that goes on below its last row with that row, over and over.
fn longer(painting: &Surface) -> Surface {
    let mut longer = Surface::new(painting.width(), painting.height() + MOST_ROWS_BELOW);
    let last = painting.row(painting.height() - 1);
    for (to, from) in longer.rows_mut().zip(painting.rows().chain(std::iter::repeat(last))) {
        to.copy_from_slice(from);
    }
    longer
}

/// The colour of a painting at a place between its pixels.
fn seen_at(painting: &Surface, [x, y]: [f32; 2]) -> Pixel {
    let (left, above) = (x.max(0.0) as usize, y.max(0.0) as usize);
    let (right, below) = ((left + 1).min(painting.width() - 1), (above + 1).min(painting.height() - 1));
    let [along, down] = [x - left as f32, y - above as f32].map(|part| (part.clamp(0.0, 1.0) * 255.0) as u32);
    let across = |row: usize| mix(painting.at(left, row), painting.at(right, row), along);
    mix(across(above), across(below), down)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{WHITE, rgb};
    use crate::gfx::surface::unpack;

    const ROWS: usize = 2304;

    #[test]
    fn a_road_across_the_plain_runs_on_without_a_bend() {
        // From the vanishing point to a place on the last painted row.
        let way = |row: usize| 384.0 + (row as f32 + 0.5 - HORIZON as f32) * 0.3;
        let mut painting = Surface::filled(WIDTH, ROWS, rgb(0));
        for (y, row) in painting.rows_mut().enumerate().skip(HORIZON) {
            let wide = (y - HORIZON) as f32 / 100.0 + 1.0;
            row.iter_mut().enumerate().for_each(|(x, pixel)| {
                if (x as f32 + 0.5 - way(y)).abs() < wide {
                    *pixel = WHITE;
                }
            });
        }
        let plate = of_the_night(&painting);
        assert_eq!(plate.height(), ROWS + MOST_ROWS_BELOW);
        for y in [ROWS - SEAM_ROWS / 2, ROWS - 1, ROWS, ROWS + 200, ROWS + MOST_ROWS_BELOW - 1] {
            let light = |x: usize| f32::from(unpack(plate.at(x, y))[0]);
            let sum: f32 = (0..WIDTH).map(light).sum();
            let middle = (0..WIDTH).map(|x| light(x) * (x as f32 + 0.5)).sum::<f32>() / sum;
            assert!((middle - way(y)).abs() < 1.0, "on row {y} it is at {middle}, not {}", way(y));
        }
    }

    #[test]
    fn what_was_painted_stays_and_pillars_stand_on() {
        let mut painting = Surface::new(4, ROWS);
        painting.row_mut(ROWS - 1)[2] = WHITE;
        painting.row_mut(7)[1] = WHITE;
        let plate = of_the_pillars(&painting);
        assert!((0..ROWS).all(|y| plate.row(y) == painting.row(y)));
        assert!((ROWS..plate.height()).all(|y| plate.row(y) == [0, 0, WHITE, 0]));
    }
}
