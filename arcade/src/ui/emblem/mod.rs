//! The pictures on the controls: a wing in its ring, and between the two of
//! them the winged point, for both.
//!
//! They are not stored but drawn, in the hand of what they lie among: feathers
//! in streaks from deep to pale, as the crystal under the islands is painted,
//! gold with the light on it from above, and the gauge a hoop of light like the
//! rings of the tower.
mod wing;

use super::medal::{EDGE, Head, Medal, band, facing_the_light};
use super::palette::INK;
use super::theme::Theme;
use crate::gfx::colour::{mix, of_255};
use crate::gfx::plane::length_of;
use crate::gfx::{Point, Stamp, Surface, chance, covered};
use std::f32::consts::TAU;
use wing::{Feather, up_from_level};

/// How far a wing and all that is around it reach from its middle, in pixels.
pub const WING_REACH: i32 = 84;
/// From the middle of a wing to the middle of its ring of gold, and to that of
/// the gauge.
const RING: f32 = 65.0;
const GAUGE: f32 = 74.0;

/// Half the thickness of the ring, of the fine line within it, and how far
/// apart the two are.
const RING_HALF: f32 = 2.4;
const LINE_HALF: f32 = 0.6;
const LINE_WITHIN: f32 = 7.6;
/// The points of the compass on the ring: how far out they stand, and half
/// their length and their breadth.
const COMPASS: f32 = 71.0;
const POINT: [f32; 2] = [11.0, 2.6];

/// Half the thickness of the gauge's line, how far to each side its light
/// reaches, and how bright that is, of 1.
const GAUGE_HALF: f32 = 1.4;
const GAUGE_GLOWS: f32 = 6.0;
const GAUGE_GLOW: f32 = 0.55;
/// The gauge keeps this clear of the points of the compass.
const GAUGE_CLEARANCE: f32 = 5.5;

/// How far the picture for both wings reaches from its middle, across and down,
/// and where in it things are: the tip of the point and its head, and where the
/// feathers of the left wing are rooted, with how far each points up from
/// level, in degrees, and its length.
const BOTH_REACH: (i32, i32) = (52, 32);
const TIP: Point = [0.0, -27.0];
const HEAD: Head = Head { barbs: 46.0, notch: 38.0, half: 12.0 };
const WING_ROOT: Point = [-5.0, 10.0];
const WING_FEATHERS: [(f32, f32); 3] =
    [(-12.0, 27.0), (13.0, 35.0), (38.0, 42.0)];

/// The left wing in its ring, and its gauge dark.
pub fn wing(theme: &Theme) -> Surface {
    let mut medal = Medal::new(WING_REACH, WING_REACH);
    paint_well(&mut medal, theme);
    paint_ring(&mut medal, theme);
    medal.paint(medal.whole(), band(GAUGE, GAUGE_HALF), |_| theme.haze);
    for way in [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]] {
        // The gauge is broken where they stand.
        let place = way.map(|part| part * COMPASS);
        medal.paint_point(place, way, POINT, theme.metal);
    }
    let mut wing = Medal::new(WING_REACH, WING_REACH);
    wing::draw(&mut wing, &theme.feathers);
    // The wing comes from behind the ring on the side where the bird is, and
    // spreads over it on the other.
    medal.lay(&wing, |at| {
        if at[0] < 0.0 {
            -1.0
        } else {
            length_of(at) - (RING - RING_HALF - EDGE)
        }
    });
    medal.picture
}

/// The dark inside the ring, a little lighter behind the wing.
fn paint_well(medal: &mut Medal, theme: &Theme) {
    let outside = |at: Point| length_of(at) - RING;
    medal.paint(medal.whole(), outside, |[x, y]| {
        let near = 1.0 - length_of([x + 8.0, y - 2.0]) / RING;
        mix(theme.well, theme.haze, (near.max(0.0) * 230.0) as u32)
    });
}

/// The ring of gold, and the fine line within it.
fn paint_ring(medal: &mut Medal, theme: &Theme) {
    let [pale, plain, shaded] = theme.metal;
    let line = band(RING - LINE_WITHIN, LINE_HALF);
    medal.paint(medal.whole(), line, |[_, y]| {
        mix(theme.well, shaded, (110.0 - 50.0 * y / RING) as u32)
    });
    let golds = [pale, plain, shaded, mix(shaded, INK, 120)];
    medal.paint_edged(medal.whole(), band(RING, RING_HALF), |at| {
        // The outer half of the ring faces the light above, and the inner half
        // below.
        let outer = (length_of(at) - RING) / RING_HALF;
        let up = facing_the_light(at);
        let round = at[1].atan2(at[0]) / TAU + 0.5;
        let grain = chance((round * 150.0) as u32, 3) - 0.5;
        wing::tone(&golds, 0.55 + 0.42 * outer * up + 0.2 * up + 0.14 * grain)
    });
}

/// The winged point for both wings: it needs no word.
pub fn both(theme: &Theme) -> Surface {
    let mut medal = Medal::new(BOTH_REACH.0, BOTH_REACH.1);
    let inks = wing::inks(&theme.feathers);
    for (number, (angle, length)) in (0..).zip(WING_FEATHERS) {
        let feather = Feather {
            root: WING_ROOT,
            way: up_from_level(angle),
            length,
            bow: 2.6,
            half: 4.8,
            shades: [-0.1, 1.05],
            grain: number,
        };
        feather.draw(&mut medal, &inks);
    }
    let left = medal.picture.clone();
    medal.picture.stamp(&left, (0, 0), Stamp::OVER.mirrored());
    medal.paint_head(TIP, [0.0, -1.0], &HEAD, [inks[0], inks[1], inks[2]]);
    medal.picture
}

/// A bead of the gauge: one pixel of the line around the left wing's ring. The
/// right wing's gauge is its mirror image.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Bead {
    /// Its place, from the middle of the wing.
    pub x: i32,
    pub y: i32,
    /// How far round the ring it is, from 0 at the top, anticlockwise, to 1: it
    /// is lit while more than this share of the wing's strength is left.
    pub along: f32,
    /// How much of it the line covers, and how much of the line's light falls
    /// on it, of 255.
    pub line: u32,
    pub glow: u32,
}

/// The gauge in order round the ring: it goes dark from the far end as a wing
/// tires.
pub fn gauge() -> Vec<Bead> {
    let reach = (GAUGE + GAUGE_GLOWS) as i32;
    let places =
        (-reach..reach).flat_map(|y| (-reach..reach).map(move |x| (x, y)));
    let mut gauge: Vec<Bead> = places.filter_map(bead).collect();
    gauge.sort_by(|a, b| a.along.total_cmp(&b.along));
    gauge
}

/// The bead at a place, if any light of the gauge falls there.
fn bead((x, y): (i32, i32)) -> Option<Bead> {
    let at = [x, y].map(|side| side as f32 + 0.5);
    let away = (length_of(at) - GAUGE).abs();
    let along = (-at[0]).atan2(-at[1]).rem_euclid(TAU) / TAU;
    // How far it is into the gap that is left for a point of the compass.
    let quarter = along * 4.0;
    let gap =
        GAUGE_CLEARANCE - (quarter - quarter.round()).abs() * TAU / 4.0 * GAUGE;
    let near = (1.0 - away / GAUGE_GLOWS).max(0.0)
        * (1.0 - gap / GAUGE_GLOWS).clamp(0.0, 1.0);
    let glow = of_255(near * near * GAUGE_GLOW);
    let line = covered((away - GAUGE_HALF).max(gap));
    (glow > 0).then_some(Bead { x, y, along, line, glow })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Pixel;
    use crate::gfx::colour::unpack;
    use crate::save::Plumage;

    /// Where a wing's picture has any colour, from its middle.
    fn painted(picture: &Surface) -> impl Iterator<Item = Point> {
        let side = 2 * WING_REACH;
        let places =
            (0..side).flat_map(move |y| (0..side).map(move |x| (x, y)));
        let inked =
            places.filter(|(x, y)| picture.at(*x as usize, *y as usize) != 0);
        inked.map(|place| {
            <[i32; 2]>::from(place)
                .map(|place| (place - WING_REACH) as f32 + 0.5)
        })
    }

    #[test]
    fn the_wing_spreads_over_its_ring_but_not_over_the_gauge() {
        let mut medal = Medal::new(WING_REACH, WING_REACH);
        wing::draw(&mut medal, &Theme::of(Plumage::Azure).feathers);
        let farthest = painted(&medal.picture)
            .filter(|at| at[0] < 0.0)
            .map(length_of)
            .fold(0.0, f32::max);
        assert!(
            (RING + RING_HALF..GAUGE - GAUGE_HALF).contains(&farthest),
            "{farthest}"
        );
    }

    #[test]
    fn nothing_reaches_out_of_a_wings_circle() {
        let wing = wing(&Theme::of(Plumage::Azure));
        assert_eq!(
            (wing.width() as i32, wing.height() as i32),
            (2 * WING_REACH, 2 * WING_REACH)
        );
        assert!(painted(&wing).all(|at| length_of(at) < WING_REACH as f32));
        assert!(
            gauge()
                .iter()
                .all(|bead| length_of([bead.x as f32, bead.y as f32])
                    <= WING_REACH as f32)
        );
    }

    #[test]
    fn no_colour_is_brighter_than_it_is_there() {
        for theme in Plumage::ALL.map(Theme::of) {
            for picture in [wing(&theme), both(&theme), wing(&theme.lit(64))] {
                let possible = |pixel: &Pixel| {
                    unpack(*pixel)
                        .iter()
                        .all(|channel| *channel <= unpack(*pixel)[3])
                };
                assert!(picture.pixels().iter().all(possible));
            }
        }
    }

    #[test]
    fn the_gauge_runs_the_whole_way_round_from_the_top() {
        let gauge = gauge();
        assert!(gauge.is_sorted_by(|bead, next| bead.along <= next.along));
        let (first, last) = (gauge[0], gauge[gauge.len() - 1]);
        assert!(
            first.x < 0 && last.x >= 0 && first.y < 0 && last.y < 0,
            "{first:?} {last:?}"
        );
        for sector in 0..32 {
            let within = |bead: &&Bead| (bead.along * 32.0) as i32 == sector;
            assert!(
                gauge.iter().filter(within).any(|bead| bead.line == 255),
                "{sector}"
            );
        }
    }

    #[test]
    fn the_gauge_stops_short_of_the_points_of_the_compass() {
        let wing = wing(&Theme::of(Plumage::Moon));
        let beside = |bead: &Bead| {
            bead.x.min(bead.y).abs().min(bead.x.max(bead.y).abs()) < 4
        };
        assert!(
            gauge()
                .iter()
                .filter(|bead| beside(bead))
                .all(|bead| bead.line == 0)
        );
        let middle = WING_REACH as usize;
        let point = wing.at(middle, middle - COMPASS as usize - 3);
        assert!(
            unpack(point)[..3].iter().all(|channel| *channel > 120),
            "a point of silver stands there"
        );
    }
}
