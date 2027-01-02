//! The light of an island, which is kept beside its picture and added over it.
//!
//! Most of an island is dark rock, so its light is kept as short runs of pixels
//! and not as a second picture.
use crate::gfx::colour::{CLEAR, lit, pack, scaled, unpack};
use crate::gfx::{Pixel, Rect, Surface};

/// A row of burning pixels, placed on its island's picture: `light[0]` lies
/// over the picture's pixel (`x`, `y`) and the rest follow to its right.
///
/// A pixel of light is what is added to the picture's own when it burns at its
/// brightest. It has no alpha, for light hides nothing.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GlowRun {
    pub x: usize,
    pub y: usize,
    pub light: Vec<Pixel>,
}

/// The runs of light in a picture of light, where clear means dark, from its
/// top down.
pub fn runs(light: &Surface) -> Vec<GlowRun> {
    let mut runs = Vec::new();
    for (y, row) in light.rows().enumerate() {
        let mut x = 0;
        for run in
            row.chunk_by(|&left, &right| (left == CLEAR) == (right == CLEAR))
        {
            if run[0] != CLEAR {
                runs.push(GlowRun { x, y, light: run.to_vec() });
            }
            x += run.len();
        }
    }
    runs
}

/// Adds the light of a picture whose corner is at a place on the frame: of each
/// of its columns the `share` that it is to have, of 255.
pub fn add_light(
    frame: &mut Surface,
    glow: &[GlowRun],
    (left, top): (i32, i32),
    share: impl Fn(usize) -> u32,
) {
    for run in glow {
        let (x, y) = (left + run.x as i32, top + run.y as i32);
        let area = Rect::new(x, y, run.light.len() as i32, 1);
        let seen = area.intersection(frame.bounds());
        if seen.is_empty() {
            continue;
        }
        // What is beyond the left edge is passed over; at the right edge the
        // row comes to its end.
        let hidden = (seen.x - x) as usize;
        let row = &mut frame.row_mut(y as usize)[seen.x as usize..];
        let lights = row.iter_mut().zip(&run.light[hidden..]);
        for ((under, light), column) in lights.zip(run.x + hidden..) {
            *under = lit(*under, scaled(*light, share(column)));
        }
    }
}

/// Lava lights what is around it, as far as this in pixels of the frame.
const LAVA_LIGHTS: usize = 5;
/// Light dimmer than this in every colour, of 255, is none.
const DIMMEST: u8 = 6;

/// The light of lava, with half of it thrown on what is around it.
pub fn shining(lava: &Surface) -> Surface {
    let mut shining = spread(&spread(lava));
    for (light, own) in shining.pixels_mut().iter_mut().zip(lava.pixels()) {
        let [red, green, blue, _] = unpack(*light).map(|part| part / 2);
        *light = lit(*own, pack(red, green, blue, 0));
        if unpack(*light).iter().all(|part| *part < DIMMEST) {
            *light = CLEAR;
        }
    }
    shining
}

/// Every pixel's light averaged with that of its neighbours in its row, as far
/// as lava lights, in a picture turned on its side: spread once more, it is
/// spread both ways and upright again.
fn spread(light: &Surface) -> Surface {
    let mut turned = Surface::new(light.height(), light.width());
    for (y, row) in light.rows().enumerate() {
        for x in 0..row.len() {
            let end = (x + LAVA_LIGHTS + 1).min(row.len());
            let near = &row[x.saturating_sub(LAVA_LIGHTS)..end];
            // Most of an island is dark, and is passed over here for speed.
            if near.iter().all(|pixel| *pixel == CLEAR) {
                continue;
            }
            let average = |part: usize| {
                let light = near.iter().map(|pixel| unpack(*pixel)[part]);
                let sum: usize = light.map(usize::from).sum();
                (sum / (2 * LAVA_LIGHTS + 1)) as u8
            };
            turned.row_mut(x)[y] = pack(average(0), average(1), average(2), 0);
        }
    }
    turned
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;

    #[test]
    fn light_is_kept_as_runs_of_neighbouring_pixels() {
        let ember = pack(200, 40, 10, 0);
        let mut light = Surface::new(5, 2);
        light.row_mut(0)[1..3].fill(ember);
        light.row_mut(1)[4] = ember;
        assert_eq!(
            runs(&light),
            [
                GlowRun { x: 1, y: 0, light: vec![ember, ember] },
                GlowRun { x: 4, y: 1, light: vec![ember] }
            ]
        );
    }

    #[test]
    fn light_falls_on_as_much_of_an_island_as_is_on_the_frame() {
        let [ember, third] = [90, 30].map(|red| pack(red, 0, 0, 0));
        let glow = [GlowRun { x: 1, y: 0, light: vec![ember; 4] }];
        let lit_up = |corner| {
            let mut frame = Surface::filled(3, 1, BLACK);
            let share = |x| if x == 2 { 85 } else { 255 };
            add_light(&mut frame, &glow, corner, share);
            frame.row(0).to_vec()
        };
        let [full, dim] = [ember, third].map(|light| lit(BLACK, light));
        assert_eq!(lit_up((0, 0)), [BLACK, full, dim]);
        assert_eq!(lit_up((-2, 0)), [dim, full, full]);
        assert_eq!(lit_up((-5, 0)), [BLACK; 3]);
        assert_eq!(lit_up((0, 1)), [BLACK; 3]);
    }
}
