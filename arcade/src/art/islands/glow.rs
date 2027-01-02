//! The light of an island, which is kept beside its picture and added over it.
//!
//! Most of an island is dark rock, so its light is kept as short runs of pixels
//! and not as a second picture.
use crate::gfx::colour::{CLEAR, lit, pack, unpack};
use crate::gfx::{Pixel, Surface};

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
}
