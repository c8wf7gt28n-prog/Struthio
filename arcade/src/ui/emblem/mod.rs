//! The pictures on the controls: a wing in its ring, and the winged point over the word BOTH.
//!
//! They are not stored but drawn, in the hand of what they lie among: feathers in streaks from deep to pale, as the
//! crystal under the islands is painted, gold with the light on it from above, and the gauge a hoop of light like the
//! rings of the tower.
mod wing;

use std::f32::consts::TAU;

use super::palette::INK;
use super::theme::Theme;
use crate::gfx::brush::covered;
use crate::gfx::chance::chance;
use crate::gfx::colour::mix;
use crate::gfx::plane::{cross, direction, dot, length_of};
use crate::gfx::{Align, Pixel, Point, Rect, Stamp, Surface, Typeface};
use wing::Feather;

/// How far a wing and all that is around it reach from its middle, in pixels, and the side of its picture.
pub const WING_REACH: i32 = 84;
const WING_SIDE: i32 = 2 * WING_REACH;
/// From the middle of a wing to the middle of its ring of gold, and to that of the gauge.
const RING: f32 = 65.0;
const GAUGE: f32 = 74.0;

/// Half the thickness of the ring, of the fine line within it, and how far apart the two are.
const RING_HALF: f32 = 2.4;
const LINE_HALF: f32 = 0.6;
const LINE_WITHIN: f32 = 7.6;
/// The dark line around things of gold.
const EDGE: f32 = 1.3;
/// The points of the compass on the ring: how far out they stand, and half their length and their breadth.
const COMPASS: f32 = 71.0;
const POINT: [f32; 2] = [11.0, 2.6];

/// Half the thickness of the gauge's line, how far to each side its light reaches, and how bright that is, of 1.
const GAUGE_HALF: f32 = 1.4;
const GAUGE_GLOWS: f32 = 6.0;
const GAUGE_GLOW: f32 = 0.55;
/// The gauge keeps this clear of the points of the compass.
const GAUGE_CLEARANCE: f32 = 5.5;

/// The picture for both wings, and where in it things are, from its middle.
const BOTH_WIDTH: i32 = 96;
const BOTH_HEIGHT: i32 = 78;
const WORD_TOP: i32 = 41;
static WORD: Typeface = Typeface::heavy(21);
const FLOURISH: Point = [0.0, 31.0];

/// A picture that is measured from its middle.
struct Medal {
    picture: Surface,
    middle: Point,
}

impl Medal {
    fn new(width: i32, height: i32) -> Medal {
        Medal {
            picture: Surface::new(width as usize, height as usize),
            middle: [width, height].map(|side| side as f32 / 2.0),
        }
    }

    /// Paints a shape that lies between two corners, or up to `spare` pixels outside them.
    fn paint(&mut self, corners: [Point; 2], spare: f32, outside: impl Fn(Point) -> f32, ink: impl Fn(Point) -> Pixel) {
        let from_middle = |at: Point| [at[0] - self.middle[0], at[1] - self.middle[1]];
        let [across, down] = [0, 1].map(|axis| {
            let ends = corners.map(|corner| corner[axis] + self.middle[axis]);
            [(ends[0].min(ends[1]) - spare).floor() as i32, (ends[0].max(ends[1]) + spare).ceil() as i32]
        });
        let within = Rect::new(across[0], down[0], across[1] - across[0], down[1] - down[0]);
        self.picture.brush(within, |at| outside(from_middle(at)), |at| ink(from_middle(at)));
    }

    /// Paints something round, `reach` pixels from the middle at most.
    fn paint_round(&mut self, reach: f32, outside: impl Fn(f32) -> f32, ink: impl Fn(Point) -> Pixel) {
        self.paint([[-reach, -reach], [reach, reach]], 1.0, |at| outside(length_of(at)), ink);
    }

    /// Lays another medal of the same size over this one, but only as far as a shape reaches.
    fn lay(&mut self, other: &Medal, outside: impl Fn(Point) -> f32) {
        let [x, y] = self.middle;
        let seen = |at: Point| other.picture.at((at[0] + x) as usize, (at[1] + y) as usize);
        self.paint([[-x, -y], [x, y]], 0.0, outside, seen);
    }

    /// Paints a slender point of gold, sharp at both ends, with light on one of its two sides.
    fn paint_point(&mut self, centre: Point, way: Point, [long, broad]: [f32; 2], theme: &Theme) {
        let ends = [-long, long].map(|by| [centre[0] + way[0] * by, centre[1] + way[1] * by]);
        let off = |at: Point| [at[0] - centre[0], at[1] - centre[1]];
        let outside = |at: Point| {
            let (along, aside) = (dot(off(at), way).abs() / long, cross(way, off(at)).abs() / broad);
            (along + aside - 1.0) * long * broad / length_of([long, broad])
        };
        let [pale, plain, shaded] = theme.metal;
        self.paint(ends, broad + EDGE + 1.0, |at| outside(at) - EDGE, |_| INK);
        self.paint(ends, broad + 1.0, outside, |at| {
            // The light comes from above, and a little from the left.
            let [right, below] = off(at);
            if right * way[1].abs() + below * way[0].abs() < 0.0 { pale } else { mix(plain, shaded, 160) }
        });
    }
}

/// The left wing in its ring, and its gauge dark.
pub fn wing(theme: &Theme) -> Surface {
    let mut medal = Medal::new(WING_SIDE, WING_SIDE);
    draw_well(&mut medal, theme);
    draw_ring(&mut medal, theme);
    medal.paint_round(GAUGE + 2.0, |away| (away - GAUGE).abs() - GAUGE_HALF, |_| theme.haze);
    for way in [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]] {
        // The gauge is broken where they stand.
        medal.paint_point(way.map(|part| part * COMPASS), way, POINT, theme);
    }
    // The wing comes from behind the ring on the side where the bird is, and spreads over it on the other.
    let mut wing = Medal::new(WING_SIDE, WING_SIDE);
    wing::draw(&mut wing, &theme.feathers);
    medal.lay(&wing, |at| if at[0] < 0.0 { -1.0 } else { length_of(at) - (RING - RING_HALF - EDGE) });
    medal.picture
}

/// The dark inside the ring, a little lighter behind the wing.
fn draw_well(medal: &mut Medal, theme: &Theme) {
    medal.paint_round(
        RING,
        |away| away - RING,
        |[x, y]| {
            let near = (1.0 - length_of([x + 8.0, y - 2.0]) / RING).max(0.0);
            mix(theme.well, theme.haze, (near * 230.0) as u32)
        },
    );
}

fn draw_ring(medal: &mut Medal, theme: &Theme) {
    let [pale, plain, shaded] = theme.metal;
    let golds = [pale, plain, shaded, mix(shaded, INK, 120)];
    medal.paint_round(
        RING,
        |away| (away - RING + LINE_WITHIN).abs() - LINE_HALF,
        |[_, y]| mix(theme.well, shaded, (110.0 - 50.0 * y / RING) as u32),
    );
    let reach = RING + RING_HALF + EDGE;
    medal.paint_round(reach, |away| (away - RING).abs() - RING_HALF - EDGE, |_| INK);
    medal.paint_round(
        reach,
        |away| (away - RING).abs() - RING_HALF,
        |[x, y]| {
            let away = length_of([x, y]);
            // The outer half of the ring faces the light above, and the inner half below.
            let outer = (away - RING) / RING_HALF;
            let up = (-0.5 * x - 0.87 * y) / away;
            let grain = chance(((y.atan2(x) / TAU + 0.5) * 150.0) as u32, 3) - 0.5;
            wing::tone(&golds, 0.55 + 0.42 * outer * up + 0.2 * up + 0.14 * grain)
        },
    );
}

/// The winged point for both wings, and its word.
pub fn both(theme: &Theme) -> Surface {
    let mut half = Medal::new(BOTH_WIDTH, BOTH_HEIGHT);
    let inks = wing::inks(&theme.feathers);
    for (number, (angle, length)) in [(-12.0_f32, 20.0), (13.0, 26.0), (38.0, 31.0)].into_iter().enumerate() {
        let (up, left) = angle.to_radians().sin_cos();
        let feather = Feather {
            root: [-4.0, -10.0],
            way: [-left, -up],
            length,
            bow: 2.0,
            half: 3.6,
            shades: [-0.1, 1.05],
            grain: number as u32,
        };
        feather.draw(&mut half, &inks);
    }
    let mut medal = Medal::new(BOTH_WIDTH, BOTH_HEIGHT);
    medal.picture.stamp(&half.picture, 0, 0, Stamp::OVER);
    medal.picture.stamp(&half.picture, 0, 0, Stamp::OVER.mirrored(true));
    draw_head(&mut medal, &inks);
    medal.picture.write("BOTH", BOTH_WIDTH / 2, WORD_TOP, Align::Centre, &WORD, theme.metal[0]);
    medal.paint_point(FLOURISH, [1.0, 0.0], [38.0, 1.3], theme);
    medal.paint_point(FLOURISH, [0.0, 1.0], [5.0, 1.8], theme);
    medal.picture
}

/// The head of a lance that points up, one of its two faces in the light.
fn draw_head(medal: &mut Medal, inks: &[Pixel; 4]) {
    const TIP: Point = [0.0, -37.0];
    const NOTCH: Point = [0.0, -9.0];
    const BARB: Point = [9.0, -3.0];
    let face = |side: f32| {
        move |at: Point| {
            // Both faces are the same if one is looked at in a mirror.
            let at = [at[0] * side, at[1]];
            let corners = [TIP, BARB, NOTCH];
            (0..3).fold(f32::MIN, |most, n| {
                let (way, _) = direction(corners[n], corners[(n + 1) % 3]);
                most.max(-cross(way, [at[0] - corners[n][0], at[1] - corners[n][1]]))
            })
        }
    };
    let room = [[-BARB[0], TIP[1]], BARB];
    for side in [-1.0, 1.0] {
        medal.paint(room, 4.0, |at| face(side)(at) - EDGE, |_| INK);
    }
    for (side, lit) in [(-1.0, inks[0]), (1.0, inks[2])] {
        medal.paint(room, 2.0, face(side), |[_, y]| {
            mix(lit, inks[1], (((y - TIP[1]) / 34.0).clamp(0.0, 1.0) * 200.0) as u32)
        });
    }
}

/// A pixel of the gauge around the left wing's ring. The right wing's gauge is its mirror image.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spot {
    /// Its place, from the middle of the wing.
    pub x: i32,
    pub y: i32,
    /// How far round the ring it is, from 0 at the top, anticlockwise, to 1: it is lit while more than this share of
    /// the wing's strength is left.
    pub along: f32,
    /// How much of it the line covers, and how much of the line's light falls on it, of 255.
    pub line: u32,
    pub glow: u32,
}

/// The gauge in order round the ring: it goes dark from the far end as a wing tires.
pub fn gauge() -> Vec<Spot> {
    let reach = (GAUGE + GAUGE_GLOWS) as i32;
    let spot = |x: i32, y: i32| {
        let at = [x, y].map(|side| side as f32 + 0.5);
        let away = (length_of(at) - GAUGE).abs();
        let along = (-at[0]).atan2(-at[1]).rem_euclid(TAU) / TAU;
        // How far it is into the gap that is left for a point of the compass.
        let quarter = along * 4.0;
        let gap = GAUGE_CLEARANCE - (quarter - quarter.round()).abs() * TAU / 4.0 * GAUGE;
        let near = (1.0 - away / GAUGE_GLOWS).max(0.0) * (1.0 - gap / GAUGE_GLOWS).clamp(0.0, 1.0);
        let glow = (near * near * GAUGE_GLOW * 255.0) as u32;
        (glow > 0).then(|| Spot { x, y, along, line: covered((away - GAUGE_HALF).max(gap)), glow })
    };
    let mut gauge: Vec<Spot> = (-reach..reach).flat_map(|y| (-reach..reach).filter_map(move |x| spot(x, y))).collect();
    gauge.sort_by(|a, b| a.along.total_cmp(&b.along));
    gauge
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::surface::unpack;
    use crate::save::Plumage;

    /// Where a wing's picture has any colour, from its middle.
    fn painted(picture: &Surface) -> impl Iterator<Item = Point> {
        let places = (0..WING_SIDE).flat_map(|y| (0..WING_SIDE).map(move |x| (x, y)));
        let inked = places.filter(|(x, y)| picture.at(*x as usize, *y as usize) != 0);
        inked.map(|place| <[i32; 2]>::from(place).map(|side| (side - WING_SIDE / 2) as f32 + 0.5))
    }

    #[test]
    fn the_wing_spreads_over_its_ring_but_not_over_the_gauge() {
        let mut medal = Medal::new(WING_SIDE, WING_SIDE);
        wing::draw(&mut medal, &Theme::of(Plumage::Blue).feathers);
        let farthest = painted(&medal.picture).filter(|at| at[0] < 0.0).map(length_of).fold(0.0, f32::max);
        assert!((RING + RING_HALF..GAUGE - GAUGE_HALF).contains(&farthest), "{farthest}");
    }

    #[test]
    fn nothing_reaches_out_of_a_wings_circle() {
        let wing = wing(&Theme::of(Plumage::Blue));
        assert_eq!((wing.width() as i32, wing.height() as i32), (WING_SIDE, WING_SIDE));
        assert!(painted(&wing).all(|at| length_of(at) < WING_REACH as f32));
        assert!(gauge().iter().all(|spot| length_of([spot.x as f32, spot.y as f32]) <= WING_REACH as f32));
    }

    #[test]
    fn no_colour_is_brighter_than_it_is_there() {
        for theme in Plumage::ALL.map(Theme::of) {
            for picture in [wing(&theme), both(&theme), wing(&theme.lit(64))] {
                let possible = |pixel: &Pixel| unpack(*pixel).iter().all(|channel| *channel <= unpack(*pixel)[3]);
                assert!(picture.pixels().iter().all(possible));
            }
        }
    }

    #[test]
    fn the_gauge_runs_the_whole_way_round_from_the_top() {
        let gauge = gauge();
        assert!(gauge.is_sorted_by(|spot, next| spot.along <= next.along));
        let (first, last) = (gauge[0], gauge[gauge.len() - 1]);
        assert!(first.x < 0 && last.x >= 0 && first.y < 0 && last.y < 0, "{first:?} {last:?}");
        for sector in 0..32 {
            let within = |spot: &&Spot| (spot.along * 32.0) as i32 == sector;
            assert!(gauge.iter().filter(within).any(|spot| spot.line == 255), "{sector}");
        }
    }

    #[test]
    fn the_gauge_stops_short_of_the_points_of_the_compass() {
        let wing = wing(&Theme::of(Plumage::Moon));
        let beside = |spot: &Spot| spot.x.min(spot.y).abs().min(spot.x.max(spot.y).abs()) < 4;
        assert!(gauge().iter().filter(|spot| beside(spot)).all(|spot| spot.line == 0));
        let middle = WING_SIDE as usize / 2;
        let point = wing.at(middle, middle - COMPASS as usize - 3);
        assert!(unpack(point)[..3].iter().all(|channel| *channel > 120), "a point of silver stands there");
    }
}
