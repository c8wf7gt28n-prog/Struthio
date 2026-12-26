//! The light on a rider. The painter filled the bird with flat colour between lines of ink, and the old game showed it
//! so. This one rounds it off: every stretch of paint is bright at its top and falls into shade towards its foot, the
//! moon catches its upper edge, and from far below the lava warms its lower one.
use super::sheet::{Cut, Patch};
use crate::art::light::{LAVALIGHT, MOONLIGHT, lit, touched};
use crate::gfx::Surface;

/// How bright a stretch of paint is at its top and at its foot, as a share of its own colour. Feathers are rounder
/// than leather and steel.
const FEATHERS: [f32; 2] = [1.30, 0.68];
const ANYTHING_ELSE: [f32; 2] = [1.18, 0.76];
/// How much moonlight and lavalight lies on the edges, of 255.
const MOONLIT: u32 = 140;
const LAVALIT: u32 = 80;

/// Lets the light fall on a bird, dyed from this cut in flat colour.
pub(super) fn fall_on(bird: &mut Surface, cut: &Cut) {
    let painted = |x: usize, y: usize| !matches!(cut.patches[y * cut.width + x], Patch::Clear | Patch::Ink);
    for x in 0..cut.width {
        let mut top = 0;
        while top < cut.height {
            let stretch = (top..cut.height).take_while(|&y| painted(x, y)).count();
            for y in top..top + stretch {
                let feathers = matches!(cut.patches[y * cut.width + x], Patch::Plumage { .. });
                let [bright, shade] = if feathers { FEATHERS } else { ANYTHING_ELSE };
                let down = ((y - top) as f32 + 0.5) / stretch as f32;
                let pixel = &mut bird.row_mut(y)[x];
                *pixel = lit(*pixel, bright + (shade - bright) * down);
                if y == top {
                    *pixel = touched(*pixel, MOONLIGHT, MOONLIT);
                } else if y + 1 == top + stretch {
                    *pixel = touched(*pixel, LAVALIGHT, LAVALIT);
                }
            }
            top += stretch.max(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::rgb;
    use crate::gfx::surface::unpack;

    /// How bright each pixel is of a stretch of feathers a pixel wide and `tall` high between two dots of ink.
    fn feathers(tall: usize) -> Vec<u32> {
        let mut patches = vec![Patch::Plumage { shade: 255 }; tall];
        patches.insert(0, Patch::Ink);
        patches.push(Patch::Ink);
        let mut bird = Surface::filled(1, tall + 2, rgb(0x406080));
        fall_on(&mut bird, &Cut { left: 0, top: 0, width: 1, height: tall + 2, patches });
        assert_eq!((bird.at(0, 0), bird.at(0, tall + 1)), (rgb(0x406080), rgb(0x406080)), "ink takes no light");
        (1..=tall).map(|y| unpack(bird.at(0, y))[..3].iter().map(|channel| u32::from(*channel)).sum()).collect()
    }

    #[test]
    fn paint_falls_from_light_into_shade_between_two_lines_of_ink() {
        let light = feathers(12);
        assert!(light[0] > light[1] + 100, "the moon on the upper edge");
        assert!(light[1..11].windows(2).all(|pair| pair[0] >= pair[1]) && light[1] > light[10] + 60, "{light:?}");
    }

    #[test]
    fn the_lava_warms_the_lower_edge() {
        let mut bird = Surface::filled(1, 6, rgb(0x406080));
        let patches = vec![Patch::Plumage { shade: 255 }; 6];
        fall_on(&mut bird, &Cut { left: 0, top: 0, width: 1, height: 6, patches });
        let red = |y: usize| unpack(bird.at(0, y))[0];
        assert!(red(5) > red(4) + 20);
    }

    #[test]
    fn a_line_a_pixel_thin_is_moonlit() {
        assert!(feathers(1)[0] > 0x40 + 0x60 + 0x80);
    }
}
