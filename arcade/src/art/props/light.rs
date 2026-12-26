//! The light on an egg. The old game's was the same ivory all over; this one is round: the moon lights it from the
//! upper left, its foot lies in its own shade, and the lava warms its lower edge.
use super::paint::smooth;
use crate::art::light::{LAVALIGHT, MOONLIGHT, lit, touched};
use crate::gfx::Surface;
use crate::gfx::surface::unpack;

/// Half the width and half the height of the shell, in frame pixels.
const RADII: [f64; 2] = [10.35, 12.15];
/// The way to the light: left, up, and out of the picture.
const TOWARDS_THE_LIGHT: [f64; 3] = [-0.42, -0.62, 0.66];
/// How bright the shell is where no light reaches it, and what the light adds, as shares of its own colour.
const SHADE: f64 = 0.38;
const LIGHT: f64 = 0.72;
/// How much moonlight and lavalight lies on the edges, of 255.
const MOONLIT: f64 = 190.0;
const LAVALIT: f64 = 230.0;

/// Lets the light fall on an egg whose shell has its middle here.
pub(super) fn fall_on(egg: &mut Surface, [middle_x, middle_y]: [f64; 2]) {
    let [left, up, out] = TOWARDS_THE_LIGHT;
    for y in 0..egg.height() {
        for (x, pixel) in egg.row_mut(y).iter_mut().enumerate() {
            let (across, down) = ((x as f64 + 0.5 - middle_x) / RADII[0], (y as f64 + 0.5 - middle_y) / RADII[1]);
            let from_middle = across.hypot(down);
            let facing = (1.0 - from_middle * from_middle).max(0.0).sqrt();
            let light = (across * left + down * up + facing * out).max(0.0);
            // The edge of the shell: not the ink around it, nor the dark inside one that has opened.
            let ivory = f64::from(unpack(*pixel)[0]) / 255.0;
            let edge = smooth(0.66, 0.9, from_middle) * smooth(1.02, 0.94, from_middle) * ivory;
            *pixel = lit(*pixel, (SHADE + LIGHT * light) as f32);
            *pixel = touched(*pixel, MOONLIGHT, (MOONLIT * edge * (-down).max(0.0)) as u32);
            *pixel = touched(*pixel, LAVALIGHT, (LAVALIT * edge * down.max(0.0)) as u32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::rgb;

    #[test]
    fn an_egg_is_bright_above_dark_below_and_warm_along_its_foot() {
        let mut egg = Surface::filled(36, 36, rgb(0xC0C0C0));
        fall_on(&mut egg, [18.0, 18.0]);
        let at = |x: usize, y: usize| unpack(egg.at(x, y)).map(u32::from);
        assert!(at(14, 12)[1] > at(18, 18)[1] && at(18, 18)[1] > at(22, 25)[1] + 20, "lit from the upper left");
        let ([red, _, blue, _], [cold, _, bluer, _]) = (at(18, 29), at(18, 7));
        assert!(red > blue + 40 && bluer > cold, "{red} {blue}, {cold} {bluer}");
    }

    #[test]
    fn the_dark_inside_an_egg_stays_dark() {
        let mut hollow = Surface::filled(36, 36, rgb(0x020406));
        fall_on(&mut hollow, [18.0, 18.0]);
        assert!(hollow.pixels().iter().all(|pixel| unpack(*pixel)[..3].iter().all(|channel| *channel < 16)));
    }
}
