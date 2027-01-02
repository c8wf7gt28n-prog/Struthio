//! The painter of the shimmer that a rider arrives in: a tall star of light,
//! like the one that hangs over the window of the game's box. It stands on a
//! hoop of light where the rider is going to stand, and sparks rise round it.
use super::{SHIMMER_FLICKERS, outside_an_ellipse};
use crate::gfx::colour::{WHITE, dimmed, of_255, over, rgb};
use crate::gfx::plane::{from_to, length_of};
use crate::gfx::{Pixel, Point, Stamp, Surface, ease, glint};
use std::f32::consts::PI;

/// A shimmer's picture is as large as the cell of a rider: a square with this
/// many pixels to a side.
const SIDE: usize = 96;
const LIGHT: Pixel = rgb(0x30BCFF);
/// The middle of the star, and how far its rays reach up, down, and to either
/// side.
const STAR: Point = [45.0, 47.0];
const RAYS_UP: f32 = 46.0;
const RAYS_DOWN: f32 = 38.0;
const RAYS_ASIDE: f32 = 25.0;
/// How large it is at each of its flickers.
const PULSE: [f32; SHIMMER_FLICKERS] = [1.0, 0.82, 0.94, 0.74];
/// How far the light round its middle reaches, and the column of light that it
/// stands in to either side, and how bright they are.
const GLOW_REACH: f32 = 30.0;
const GLOW_LIGHT: f32 = 0.62;
const COLUMN_HALF: f32 = 12.0;
const COLUMN_LIGHT: f32 = 0.42;
/// The hoop on the ground: its middle, how far it reaches across and down, and
/// half its line.
const HOOP: Point = [45.0, 84.0];
const HOOP_REACH: [f32; 2] = [21.0, 5.0];
const HOOP_HALF: f32 = 1.2;

/// The streams of sparks that rise beside the star: how far to the right of it
/// each is, how far the rays of its sparks reach, and how much of the way from
/// one spark to the next its first has come at the first flicker.
const STREAMS: [(f32, f32, f32); 4] =
    [(-13.0, 5.0, 0.0), (9.0, 3.6, 0.35), (16.0, 5.0, 0.6), (-7.0, 3.2, 0.8)];
/// The sparks of a stream are so many rows apart, and sway so far as they rise.
const SPARKS_APART: f32 = 28.0;
const SWAY: f32 = 2.5;

/// The shimmer at one of its flickers. They come round again without a seam.
pub fn paint(flicker: usize) -> Surface {
    let mut shimmer = Surface::painted(SIDE, SIDE, |at| {
        let [shine, heart] = light_at(at, PULSE[flicker]);
        over(dimmed(LIGHT, shine), dimmed(WHITE, heart))
    });
    for (aside, reach, begun) in STREAMS {
        let spark = glint(reach, LIGHT);
        for [x, y] in sparks(aside, begun, flicker) {
            // They come out of the ground, and are gone before they reach the
            // top.
            let seen = ease(HOOP[1], HOOP[1] - 12.0, y) * ease(4.0, 30.0, y);
            let middle = (x.round() as i32, y.round() as i32);
            let how = Stamp::OVER.faded(of_255(seen));
            shimmer.stamp_centred(&spark, middle, how);
        }
    }
    shimmer
}

/// Where the sparks of a stream are at a flicker, from the lowest up. By the
/// next each has come a part of the way to where the one above it was, and
/// after the last of them all the way.
fn sparks(
    aside: f32,
    begun: f32,
    flicker: usize,
) -> impl Iterator<Item = Point> {
    let risen = (begun + flicker as f32 / SHIMMER_FLICKERS as f32).fract();
    (0..)
        .map(move |above| HOOP[1] - (risen + above as f32) * SPARKS_APART)
        .take_while(|y| *y > 0.0)
        .map(move |y| {
            [STAR[0] + aside + SWAY * (y / SPARKS_APART * PI).sin(), y]
        })
}

/// How much light there is at a point, and how much of it is white, for a star
/// of some size.
fn light_at(at: Point, pulse: f32) -> [f32; 2] {
    let [x, y] = from_to(STAR, at);
    let [aside, away] = [x.abs(), length_of([x, y])];
    // A ray, so far along it and so far beside it: thick where it begins, and
    // sharp at its end.
    let ray = |along: f32, beside: f32, reach: f32, thick: f32| {
        let left = (1.0 - along / (reach * pulse)).max(0.0);
        left.sqrt() * (1.0 - beside / (0.5 + thick * left * left)).max(0.0)
    };
    let upright =
        ray(y.abs(), aside, if y < 0.0 { RAYS_UP } else { RAYS_DOWN }, 7.0);
    let level = ray(aside, y.abs(), RAYS_ASIDE, 5.5);
    let star = upright.max(level);
    let near = (1.0 - away / GLOW_REACH).max(0.0);
    let glow = GLOW_LIGHT * pulse * near.powi(2);
    let ends =
        ease(0.0, 26.0, at[1]) * ease(HOOP[1] + 2.0, HOOP[1] - 8.0, at[1]);
    let column = COLUMN_LIGHT * (1.0 - aside / COLUMN_HALF).max(0.0) * ends;
    [glow + column + 1.6 * star + hoop_at(at), 1.7 * star - 0.55]
}

/// How bright the hoop on the ground is at a point: its near side more than its
/// far one.
fn hoop_at(at: Point) -> f32 {
    let at = from_to(HOOP, at);
    let outside = outside_an_ellipse(at, HOOP_REACH).abs() - HOOP_HALF;
    let near = 0.45 + 0.5 * ease(-1.0, 1.0, at[1] / HOOP_REACH[1]);
    near * (0.5 - outside).clamp(0.0, 1.0)
        + 0.3 * near * (1.0 - outside.abs() / 4.0).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::unpack;

    #[test]
    fn a_shimmer_is_a_star_white_at_heart_that_stands_on_its_hoop() {
        let sizes: Vec<u32> = (0..SHIMMER_FLICKERS)
            .map(|flicker| {
                let shimmer = paint(flicker);
                let cover = |x: usize, y: usize| unpack(shimmer.at(x, y))[3];
                let [column, middle] = STAR.map(|side| side as usize);
                assert_eq!(shimmer.at(column, middle), WHITE);
                assert!(
                    cover(column, 20) > 150 && cover(column, 75) > 100,
                    "its rays reach far up and down"
                );
                assert!(
                    cover(column + 14, middle)
                        > cover(column + 14, middle + 8) + 60,
                    "and to its sides"
                );
                assert!(
                    cover(column - HOOP_REACH[0] as usize, HOOP[1] as usize)
                        > 120
                );
                assert_eq!(
                    [cover(0, 0), cover(95, 0), cover(0, 95), cover(95, 95)],
                    [0; 4]
                );
                shimmer.pixels().iter().map(|pixel| pixel >> 24).sum()
            })
            .collect();
        assert!(
            sizes[0] > sizes[1] && sizes[1] < sizes[2] && sizes[2] > sizes[3],
            "it flickers: {sizes:?}"
        );
    }

    #[test]
    fn sparks_rise_without_a_seam() {
        for (aside, _, begun) in STREAMS {
            for flicker in 0..SHIMMER_FLICKERS {
                let next: Vec<f32> =
                    sparks(aside, begun, (flicker + 1) % SHIMMER_FLICKERS)
                        .map(|[_, y]| y)
                        .collect();
                let step = SPARKS_APART / SHIMMER_FLICKERS as f32;
                for y in sparks(aside, begun, flicker)
                    .map(|[_, y]| y - step)
                    .filter(|y| *y > 0.1)
                {
                    assert!(
                        next.iter().any(|next| (next - y).abs() < 0.01),
                        "a spark that came to {y} is lost"
                    );
                }
            }
        }
    }

    #[test]
    fn no_light_is_brighter_than_it_is_there() {
        let possible = |pixel: &Pixel| {
            unpack(*pixel).iter().all(|channel| *channel <= unpack(*pixel)[3])
        };
        assert!(
            (0..SHIMMER_FLICKERS)
                .all(|flicker| paint(flicker).pixels().iter().all(possible))
        );
    }
}
