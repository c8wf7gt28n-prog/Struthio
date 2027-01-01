//! The air of the night: the soft light between the player and the painted
//! city.
//!
//! Everything bright on the rear plate glows into the air around it, as lamps
//! do on a damp night, and clouds of starlight hang in the sky. Light this soft
//! needs no fine grid: it is worked out on one a quarter of the plate's size
//! and laid over the plate for good, once, as it loads. A frame pays nothing
//! for it.
use super::grade::{Graded, Light, mix, mood_at};
use super::night::HORIZON;
use super::waves::billows;
use super::{PAINTED_ROWS, PLATE_ROWS, WIDTH};
use crate::gfx::ease;

/// A cell of the grid is this many pixels of the plate square.
const CELL: usize = 4;
const ACROSS: usize = WIDTH / CELL;
const DOWN: usize = PLATE_ROWS / CELL;

/// Paint brighter than this, of 1, gives off light.
const BRIGHT: f32 = 0.25;
/// It glows close around itself and also far and wide: how many cells away the
/// light has fallen to about a third, and how much of it there is.
const GLOWS: [(f32, f32); 2] = [(1.5, 0.5), (14.0, 1.0)];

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

/// The light in the air over a plate, as it is seen, cell by cell and row after
/// row.
struct Air(Vec<Light>);

/// Lays the light in the air over the rear plate.
pub(super) fn lay_over(plate: &mut [Graded]) {
    let air = Air::over(plate);
    let columns: Vec<Between> =
        (0..WIDTH).map(|x| Between::cells(x, ACROSS)).collect();
    for (y, row) in plate.as_chunks_mut::<WIDTH>().0.iter_mut().enumerate() {
        let light = air.across(y);
        for (x, (point, column)) in row.iter_mut().zip(&columns).enumerate() {
            let light =
                mix(light[column.first], light[column.second], column.along);
            point.colour = through(point.colour, light, grain(x, y));
        }
    }
}

/// Where a pixel lies between the middles of two neighbouring cells, of which
/// there may be only one at an edge.
struct Between {
    first: usize,
    second: usize,
    along: f32,
}

impl Between {
    fn cells(pixel: usize, count: usize) -> Between {
        let along = ((pixel as f32 + 0.5) / CELL as f32 - 0.5).max(0.0);
        let first = along as usize;
        Between {
            first,
            second: (first + 1).min(count - 1),
            along: along - first as f32,
        }
    }
}

/// A colour with light in front of it: the darker the colour, the more of the
/// light is seen.
fn through(colour: [u8; 3], light: Light, grain: f32) -> [u8; 3] {
    std::array::from_fn(|channel| {
        let behind = f32::from(colour[channel]);
        (behind + light[channel].min(1.0) * (255.0 - behind) + grain) as u8
    })
}

/// What is added to a colour before it is cut to a whole byte, from 0 to 1 in a
/// fine pattern, so that soft light does not lie in bands.
fn grain(x: usize, y: usize) -> f32 {
    const PATTERN: [[u8; 4]; 4] =
        [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    (f32::from(PATTERN[y % 4][x % 4]) + 0.5) / 16.0
}

impl Air {
    /// All the light in front of a plate: its clouds, and the glow of
    /// everything bright on it.
    fn over(plate: &[Graded]) -> Air {
        let mut air: Vec<Light> = (0..ACROSS * DOWN)
            .map(|cell| cloud(cell % ACROSS, cell / ACROSS))
            .collect();
        let lamps = Air::given_off_by(plate);
        for (reach, share) in GLOWS {
            for (light, glow) in air.iter_mut().zip(lamps.spread(reach).0) {
                *light = std::array::from_fn(|channel| {
                    light[channel] + glow[channel] * share
                });
            }
        }
        Air(air)
    }

    /// The light that the bright paint of a plate gives off, before it goes
    /// anywhere.
    fn given_off_by(plate: &[Graded]) -> Air {
        let mut air = Air(vec![[0.0; 3]; ACROSS * DOWN]);
        for (y, row) in plate.as_chunks::<WIDTH>().0.iter().enumerate() {
            for (x, point) in row.iter().enumerate() {
                let light =
                    point.colour.map(|channel| f32::from(channel) / 255.0);
                let brightest = light[0].max(light[1]).max(light[2]);
                if brightest <= BRIGHT {
                    continue;
                }
                let share = (brightest - BRIGHT)
                    / (1.0 - BRIGHT)
                    / (CELL * CELL) as f32;
                let cell = &mut air.0[y / CELL * ACROSS + x / CELL];
                *cell = std::array::from_fn(|channel| {
                    cell[channel] + light[channel] * share
                });
            }
        }
        air
    }

    /// The same light spread every way, to fall to about a third over `reach`
    /// cells.
    fn spread(&self, reach: f32) -> Air {
        let keep = (-1.0 / reach).exp();
        let mut light = self.0.clone();
        // Once would leave every glow a diamond; twice makes it round.
        for _ in 0..2 {
            (0..DOWN).for_each(|row| {
                smear(&mut light, row * ACROSS, 1, ACROSS, keep)
            });
            (0..ACROSS).for_each(|column| {
                smear(&mut light, column, ACROSS, DOWN, keep)
            });
        }
        Air(light)
    }

    /// The light over the middle of every cell's columns, at a row of the
    /// plate.
    fn across(&self, y: usize) -> [Light; ACROSS] {
        let Between { first, second, along } = Between::cells(y, DOWN);
        std::array::from_fn(|column| {
            mix(
                self.0[first * ACROSS + column],
                self.0[second * ACROSS + column],
                along,
            )
        })
    }
}

/// Smears the light of `count` cells that lie `step` apart, there and back
/// again. Each cell keeps what it does not take from its neighbour, so no light
/// is made and none is lost but at the ends.
fn smear(
    light: &mut [Light],
    first: usize,
    step: usize,
    count: usize,
    keep: f32,
) {
    for at in (1..count).map(|cell| first + cell * step) {
        light[at] = mix(light[at], light[at - step], keep);
    }
    for at in (0..count - 1).rev().map(|cell| first + cell * step) {
        light[at] = mix(light[at], light[at + step], keep);
    }
}

/// The light of the cloud over a cell.
fn cloud(column: usize, row: usize) -> Light {
    let plate_row = (row * CELL) as f32;
    let sky = 1.0 - ease(CLOUDS_END[0] as f32, CLOUDS_END[1] as f32, plate_row);
    if sky <= 0.0 {
        return [0.0; 3];
    }
    let (x, y) = (column as f32 / BILLOW[0], row as f32 / BILLOW[1]);
    let fold = CURL * (billows(0.7 * x + 31.0, 0.7 * y + 7.0) - 0.5);
    let mist = billows(x + fold, y - LEAN * x + fold / CURL);
    let thickness = ease(MIST[0], MIST[1], mist) * sky;
    mood_at(1.0 - plate_row / PAINTED_ROWS as f32)
        .cloud
        .map(|channel| channel * thickness)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLACK: Graded = Graded { old: [0; 3], colour: [0; 3], alpha: 255 };
    /// Well below the horizon, where there are no clouds.
    const ROW: usize = PLATE_ROWS - 300;

    fn brightness(plate: &[Graded], x: usize, y: usize) -> u32 {
        plate[y * WIDTH + x].colour.into_iter().map(u32::from).sum()
    }

    #[test]
    fn a_lamp_glows_into_the_dark_around_it_and_less_the_further_away() {
        let mut plate = vec![BLACK; WIDTH * PLATE_ROWS];
        for y in ROW..ROW + 40 {
            plate[y * WIDTH + 300..][..40]
                .fill(Graded { colour: [80, 220, 255], ..BLACK });
        }
        lay_over(&mut plate);
        let [near, further, far] =
            [20, 60, 380].map(|away| brightness(&plate, 340 + away, ROW + 20));
        assert!(near > further + 10 && further > far, "{near} {further} {far}");
        assert_eq!(far, 0, "and at last there is none");
        assert!(
            brightness(&plate, 320, ROW + 20) >= 555,
            "the lamp itself is no darker"
        );
        let [red, green, blue] = plate[(ROW + 20) * WIDTH + 360].colour;
        assert!(
            blue >= green && green > red,
            "the glow has the lamp's colour: {red} {green} {blue}"
        );
    }

    #[test]
    fn light_is_spread_and_never_made() {
        let mut lamp = Air(vec![[0.0; 3]; ACROSS * DOWN]);
        lamp.0[DOWN / 2 * ACROSS + ACROSS / 2] = [1.0; 3];
        for (reach, _) in GLOWS {
            let light: f32 =
                lamp.spread(reach).0.iter().map(|light| light[0]).sum();
            assert!((0.95..1.001).contains(&light), "{light} of it is left");
        }
    }

    #[test]
    fn there_are_clouds_in_the_sky_and_none_over_the_floor() {
        let thick = |rows: std::ops::Range<usize>| {
            let cells = rows.flat_map(|row| {
                (0..ACROSS).map(move |column| cloud(column, row))
            });
            cells.filter(|light| light[2] > 0.05).count()
        };
        let (sky, cells) =
            (0..CLOUDS_END[0] / CELL, CLOUDS_END[0] / CELL * ACROSS);
        let share = thick(sky) as f32 / cells as f32;
        assert!(
            (0.15..0.6).contains(&share),
            "clouds, and the night between them: {share}"
        );
        assert_eq!(thick(CLOUDS_END[1] / CELL + 1..DOWN), 0);
    }

    #[test]
    fn a_plate_is_never_darker_for_the_air_in_front_of_it() {
        let grey = Graded { colour: [90, 100, 110], ..BLACK };
        let mut plate = vec![grey; WIDTH * PLATE_ROWS];
        lay_over(&mut plate);
        assert!(plate.iter().all(|point| {
            (0..3).all(|channel| point.colour[channel] >= grey.colour[channel])
        }));
    }
}
