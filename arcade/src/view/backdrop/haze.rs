//! The haze of the night: the soft light between the player and the painted
//! city.
//!
//! Everything bright on the rear plate glows into the air around it, as lamps
//! do on a damp night, and clouds of starlight hang in the sky. Light this soft
//! needs no fine grid: it is worked out on one a quarter of the plate's size
//! and laid over the plate for good, once, as it loads. A frame pays nothing
//! for it.
use super::WIDTH;
use super::clouds::cloud;
use super::grade::{Graded, Light, between};
use super::night::PLATE_ROWS;
use std::array::from_fn;

/// A cell of the grid is this many pixels of the plate square.
pub(super) const CELL: usize = 4;
pub(super) const CELLS_ACROSS: usize = WIDTH / CELL;
pub(super) const CELLS_DOWN: usize = PLATE_ROWS / CELL;
const CELLS: usize = CELLS_ACROSS * CELLS_DOWN;

/// Paint brighter than this, of 1, gives off light.
const BRIGHT: f32 = 0.25;
/// It glows close around itself and also far and wide: how many cells away the
/// light has fallen to about a third, and how much of it there is.
const GLOWS: [(f32, f32); 2] = [(1.5, 0.5), (14.0, 1.0)];

/// Lays the light in the air over the rear plate.
pub(super) fn lay_over(plate: &mut [Graded]) {
    let air = light_over(plate);
    let columns: Vec<_> =
        (0..WIDTH).map(|x| cells_about(x, CELLS_ACROSS)).collect();
    for (y, row) in plate.chunks_mut(WIDTH).enumerate() {
        let (above, below, down) = cells_about(y, CELLS_DOWN);
        let line: [Light; CELLS_ACROSS] = from_fn(|column| {
            let [above, below] =
                [above, below].map(|row| air[row * CELLS_ACROSS + column]);
            between(above, below, down)
        });
        for (x, (point, column)) in row.iter_mut().zip(&columns).enumerate() {
            let &(left, right, across) = column;
            let light = between(line[left], line[right], across);
            point.colour = through(point.colour, light, grain(x, y));
        }
    }
}

/// The two cells of a line of so many between whose middles a pixel lies, and
/// how far it is from the one to the other. Past the last there is only one.
fn cells_about(pixel: usize, count: usize) -> (usize, usize, f32) {
    let along = ((pixel as f32 + 0.5) / CELL as f32 - 0.5).max(0.0);
    let first = along as usize;
    (first, (first + 1).min(count - 1), along - first as f32)
}

/// A colour with light in front of it: the darker the colour, the more of the
/// light is seen.
fn through(colour: [u8; 3], light: Light, grain: f32) -> [u8; 3] {
    from_fn(|channel| {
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

/// All the light in front of a plate, cell by cell and row after row: its
/// clouds, and the glow of everything bright on it.
fn light_over(plate: &[Graded]) -> Vec<Light> {
    let mut air: Vec<Light> = (0..CELLS)
        .map(|cell| cloud(cell % CELLS_ACROSS, cell / CELLS_ACROSS))
        .collect();
    let lamps = lamps_on(plate);
    for (reach, share) in GLOWS {
        for (light, glow) in air.iter_mut().zip(spread(&lamps, reach)) {
            *light = lit_by(*light, glow, share);
        }
    }
    air
}

/// The light that the bright paint of a plate gives off, before it goes
/// anywhere.
fn lamps_on(plate: &[Graded]) -> Vec<Light> {
    let mut lamps = vec![[0.0; 3]; CELLS];
    for (y, row) in plate.chunks(WIDTH).enumerate() {
        for (x, point) in row.iter().enumerate() {
            let light = point.colour.map(|channel| f32::from(channel) / 255.0);
            let brightest = light[0].max(light[1]).max(light[2]);
            if brightest > BRIGHT {
                let share = (brightest - BRIGHT)
                    / (1.0 - BRIGHT)
                    / (CELL * CELL) as f32;
                let cell = &mut lamps[y / CELL * CELLS_ACROSS + x / CELL];
                *cell = lit_by(*cell, light, share);
            }
        }
    }
    lamps
}

/// A light with a share of another added.
fn lit_by(light: Light, other: Light, share: f32) -> Light {
    from_fn(|channel| light[channel] + other[channel] * share)
}

/// Light spread every way, to fall to about a third over `reach` cells.
fn spread(light: &[Light], reach: f32) -> Vec<Light> {
    let keep = (-1.0 / reach).exp();
    let mut light = light.to_vec();
    // Once would leave every glow a diamond; twice makes it round.
    for _ in 0..2 {
        for row in 0..CELLS_DOWN {
            smear(
                &mut light,
                row * CELLS_ACROSS..(row + 1) * CELLS_ACROSS,
                keep,
            );
        }
        for column in 0..CELLS_ACROSS {
            smear(&mut light, (column..CELLS).step_by(CELLS_ACROSS), keep);
        }
    }
    light
}

/// Smears light along a line of cells, there and back again. Each cell keeps
/// what it does not take from its neighbour, so no light is made and none is
/// lost but at the ends.
fn smear(
    light: &mut [Light],
    line: impl DoubleEndedIterator<Item = usize> + Clone,
    keep: f32,
) {
    let mut take = |(from, to)| {
        light[to] = between(light[to], light[from], keep);
    };
    line.clone().zip(line.clone().skip(1)).for_each(&mut take);
    line.clone().rev().zip(line.rev().skip(1)).for_each(&mut take);
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLACK: Graded =
        Graded { painted: [0; 3], colour: [0; 3], alpha: 255 };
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
        let mut lamp = vec![[0.0; 3]; CELLS];
        lamp[CELLS_DOWN / 2 * CELLS_ACROSS + CELLS_ACROSS / 2] = [1.0; 3];
        for (reach, _) in GLOWS {
            let light: f32 =
                spread(&lamp, reach).iter().map(|light| light[0]).sum();
            assert!((0.95..1.001).contains(&light), "{light} of it is left");
        }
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
