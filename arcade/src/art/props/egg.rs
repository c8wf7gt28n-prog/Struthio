//! The painter of the egg: a cream shell with an ink line round it, flecked
//! with the crystal and the gold of the islands. It cracks, its cracks fill
//! with light, and in the end its cap comes off and the light stands out of it.
use super::{EggFrame, outside_an_ellipse};
use crate::gfx::colour::{WHITE, mix, of_255, rgb, scaled};
use crate::gfx::plane::{cross, distance_to_line, dot, from_to, length_of};
use crate::gfx::{Pixel, Point, Surface, ease};

/// An egg's picture is a square with this many pixels to a side.
const SIDE: usize = 36;
const INK: Pixel = rgb(0x0B0A10);
/// The light inside an egg, and how it looks where there is much of it.
const LIGHT: Pixel = rgb(0x38C8FF);
const BRIGHT_LIGHT: Pixel = mix(LIGHT, WHITE, 170);

/// How far an egg tilts as it rocks, in radians.
const TILT: f32 = 0.22;
/// Its shadow on the ground: where, and how far it reaches across and down.
const SHADOW_AT: Point = [18.0, 34.2];
const SHADOW_REACH: [f32; 2] = [11.5, 1.8];

/// An egg.
pub fn paint(frame: EggFrame) -> Surface {
    let mut egg = Surface::new(SIDE, SIDE);
    // How far a point is outside the shadow is measured as if it reached no
    // farther across than down: its belly is crisp and its two ends are soft.
    let shadow = |at: Point| {
        let [x, y] = from_to(SHADOW_AT, at);
        let away = length_of([x / SHADOW_REACH[0], y / SHADOW_REACH[1]]);
        (away - 1.0) * SHADOW_REACH[1]
    };
    egg.brush(egg.bounds(), shadow, |_| scaled(INK, 150));

    let shell = Eggshell::standing(match frame {
        EggFrame::TiltLeft | EggFrame::RockLeft => -TILT,
        EggFrame::TiltRight | EggFrame::RockRight => TILT,
        _ => 0.0,
    });
    if frame == EggFrame::Open {
        paint_open(&mut egg, &shell);
        return egg;
    }
    paint_shell(&mut egg, &shell, |_| f32::MIN);
    match frame {
        EggFrame::FirstCrack => {
            paint_cracks(&mut egg, &shell, &[CRACK], 0.9, INK);
        }
        EggFrame::SecondCrack | EggFrame::RockLeft | EggFrame::RockRight => {
            // They have gone deep enough for the light to show through them,
            // and it spreads over the shell on either side.
            paint_cracks(&mut egg, &shell, CRACKS, 2.6, scaled(LIGHT, 110));
            paint_cracks(&mut egg, &shell, CRACKS, 1.25, INK);
            paint_cracks(&mut egg, &shell, CRACKS, 0.55, BRIGHT_LIGHT);
        }
        _ => {}
    }
    egg
}

/// The middle of the shell, how far it reaches across and down, and how much
/// narrower it is at its top.
const MIDDLE: Point = [18.0, 21.4];
const REACH: [f32; 2] = [10.6, 12.6];
const NARROWER: f32 = 0.17;

/// How far the shell reaches across at a height.
fn reach_at(y: f32) -> f32 {
    REACH[0] * (1.0 + (y / REACH[1]).clamp(-1.0, 0.0) * NARROWER)
}

/// How far a point, seen from the middle of the shell, is outside it.
fn outside_the_shell([x, y]: Point) -> f32 {
    outside_an_ellipse([x, y], [reach_at(y), REACH[1]])
}

/// A shell in its place on the picture: where its middle is, and which way is
/// to the right of it.
struct Eggshell {
    middle: Point,
    right: Point,
}

impl Eggshell {
    /// A shell turned clockwise by so many radians.
    fn turned(middle: Point, by: f32) -> Eggshell {
        Eggshell { middle, right: [by.cos(), by.sin()] }
    }

    /// A shell that has rolled so far to the right on the ground it stands on.
    fn standing(tilt: f32) -> Eggshell {
        let height = length_of([REACH[0] * tilt.sin(), REACH[1] * tilt.cos()]);
        let middle =
            [MIDDLE[0] + REACH[1] * tilt.sin(), MIDDLE[1] + REACH[1] - height];
        Eggshell::turned(middle, tilt)
    }

    /// Paints a shape as `Surface::brush` does, but one that is told as it lies
    /// on an upright shell, from its middle.
    fn brush(
        &self,
        egg: &mut Surface,
        outside: impl Fn(Point) -> f32,
        ink: impl Fn(Point) -> Pixel,
    ) {
        let seen = |at: Point| {
            let at = from_to(self.middle, at);
            [dot(self.right, at), cross(self.right, at)]
        };
        egg.brush(egg.bounds(), |at| outside(seen(at)), |at| ink(seen(at)));
    }

    /// The colour of the shell at a point of it. The light stays where it is
    /// as the shell rocks.
    fn colour(&self, [x, y]: Point) -> Pixel {
        let [right, down] = [x / reach_at(y), y / REACH[1]];
        let edge = length_of([right, down]).min(1.0);
        let [cos, sin] = self.right;
        let facing = [
            right * cos - down * sin,
            right * sin + down * cos,
            (1.0 - edge * edge).sqrt(),
        ];
        let light = facing
            .iter()
            .zip(TO_THE_LIGHT)
            .map(|(facing, light)| facing * light)
            .sum();
        let warm = ease(0.7, 1.0, edge) * facing[1].max(0.0) * 200.0;
        mix(shaded(light), LAVALIGHT, warm as u32)
    }
}

/// The way to the light, for somebody who looks at it: left, up, and out of the
/// picture.
const TO_THE_LIGHT: [f32; 3] = [-0.46, -0.6, 0.65];
/// The lava below lights the foot of the shell along its edge.
const LAVALIGHT: Pixel = rgb(0xF0602C);

/// The shell from its shade to the light on it, each with how bright it has to
/// be there.
const SHADES: [(f32, Pixel); 5] = [
    (0.0, rgb(0x5C3420)),
    (0.24, rgb(0xA87444)),
    (0.5, rgb(0xE8C88E)),
    (0.74, rgb(0xFBEBC8)),
    (0.97, WHITE),
];

/// The colour of the shell in so much light.
fn shaded(light: f32) -> Pixel {
    let [(from, dark), (to, bright)] =
        either_side(&SHADES, |(needed, _)| *needed <= light);
    mix(dark, bright, of_255((light - from) / (to - from)))
}

/// The two of a row that a place in it lies between: the last that comes
/// `before` it, and the next. A place beyond an end of the row is counted to the
/// two that stand there.
fn either_side<T: Copy>(row: &[T], before: impl Fn(&T) -> bool) -> [T; 2] {
    let next = row.partition_point(before).clamp(1, row.len() - 1);
    [row[next - 1], row[next]]
}

/// The ink line round the shell is this thick.
const LINE: f32 = 1.4;

/// The flecks: where each is from the middle, its radius and its colour.
const CRYSTAL: Pixel = rgb(0x18B4F0);
const PALE_CRYSTAL: Pixel = rgb(0x6CE0FF);
const GOLD: Pixel = rgb(0xF0A41C);

const FLECKS: [(Point, f32, Pixel); 6] = [
    ([-4.8, 2.6], 1.9, CRYSTAL),
    ([3.6, -3.9], 1.6, GOLD),
    ([1.2, 7.0], 1.6, PALE_CRYSTAL),
    ([-1.8, -8.0], 1.3, CRYSTAL),
    ([6.3, 2.7], 1.3, CRYSTAL),
    ([-6.4, -2.6], 1.1, GOLD),
];

/// A shell and its flecks, as much of it as is not `gone`, which says how far a
/// point is beyond a break; of a whole shell no point is anywhere near one.
fn paint_shell(
    egg: &mut Surface,
    shell: &Eggshell,
    gone: impl Fn(Point) -> f32,
) {
    let outside = |at: Point| outside_the_shell(at).max(gone(at));
    shell.brush(egg, |at| outside(at) - LINE, |_| INK);
    shell.brush(egg, outside, |at| shell.colour(at));
    for (middle, radius, colour) in FLECKS {
        let fleck = |at: Point| length_of(from_to(middle, at)) - radius;
        // The light is on a fleck as it is on the shell round it.
        shell.brush(
            egg,
            |at| fleck(at).max(outside(at)),
            |at| mix(colour, shell.colour(at), 70),
        );
    }
}

/// The crack that runs down from the top, and with it those that branch from it
/// later on.
const CRACK: &[Point] = &[[-1.0, -12.6], [1.6, -7.6], [-2.0, -3.6], [2.0, 1.2]];

const CRACKS: &[&[Point]] = &[
    &[[-1.0, -13.0], [1.6, -7.6], [-2.0, -3.4], [2.4, 1.0], [0.8, 5.2]],
    &[[2.4, 1.0], [6.0, 3.0], [11.0, 0.6]],
    &[[-2.0, -3.4], [-6.4, -0.8], [-11.0, -2.8]],
];

/// Cracks in a shell, painted so far to either side of their lines.
fn paint_cracks(
    egg: &mut Surface,
    shell: &Eggshell,
    cracks: &[&[Point]],
    aside: f32,
    ink: Pixel,
) {
    let outside = |at: Point| {
        let away = cracks
            .iter()
            .flat_map(|crack| crack.windows(2))
            .map(|ends| distance_to_line(at, [ends[0], ends[1]]))
            .fold(f32::MAX, f32::min);
        (away - aside).max(outside_the_shell(at))
    };
    shell.brush(egg, outside, |_| ink);
}

/// Where an open egg is broken: the teeth of its rim in front, how much higher
/// it is behind, and the teeth of the cap.
const RIM: &[Point] = &[
    [-13.0, 1.0],
    [-7.6, -2.6],
    [-4.6, 1.6],
    [-0.6, -2.4],
    [3.0, 1.8],
    [7.0, -2.0],
    [13.0, 1.6],
];

const BEHIND: f32 = 4.6;
/// What lies further down than this inside an open egg is hidden by its near
/// side.
const HIDDEN: f32 = 2.0;
/// The inside of the shell is as dark as this at its sides.
const DEEP_LIGHT: Pixel = rgb(0x0A58B0);

const CAP_RIM: &[Point] = &[
    [-13.0, -4.0],
    [-6.0, -7.4],
    [-2.4, -4.2],
    [1.6, -7.6],
    [5.4, -4.4],
    [13.0, -6.6],
];

/// The cap has been thrown up: the middle of the shell it was a part of is here
/// now, and it is turned so far, in radians.
const CAP_AT: Point = [19.0, 15.0];
const CAP_TURNED: f32 = 0.44;

/// How far above a jagged rim a point is, or less than nothing if it is below.
fn above(rim: &[Point], [x, y]: Point) -> f32 {
    let [[left, from], [right, to]] = either_side(rim, |corner| corner[0] <= x);
    from + (to - from) * ((x - left) / (right - left)) - y
}

/// An egg that has opened: the far rim, the light that stands out of the shell,
/// the near rim, and the cap above.
fn paint_open(egg: &mut Surface, shell: &Eggshell) {
    let inside = |[x, y]: Point| {
        outside_the_shell([x, y])
            .max(above(RIM, [x, y + BEHIND]))
            .max(y - HIDDEN)
    };
    shell.brush(egg, |at| inside(at) - LINE, |_| INK);
    // Dark at its sides, and full of light in the middle.
    shell.brush(egg, inside, |[x, _]| {
        let dark = ease(0.2, 1.0, x.abs() / REACH[0]);
        mix(BRIGHT_LIGHT, DEEP_LIGHT, of_255(dark))
    });
    shell.brush(egg, |_| f32::MIN, beam);
    paint_shell(egg, shell, |at| above(RIM, at));

    let cap = Eggshell::turned(CAP_AT, CAP_TURNED);
    paint_shell(egg, &cap, |at| -above(CAP_RIM, at));
}

/// How far the light that stands out of an open egg reaches to either side,
/// where it leaves it and at the top of the picture.
const BEAM: [f32; 2] = [7.0, 10.0];

/// That light at a point. It is full along its middle, and fades to its sides
/// and as it rises.
fn beam([x, y]: Point) -> Pixel {
    let up = (-y / (MIDDLE[1] - 1.0)).clamp(0.0, 1.0);
    let aside = x.abs() / (BEAM[0] + (BEAM[1] - BEAM[0]) * up);
    let light = (2.2 * (1.0 - aside).max(0.0) * (1.0 - up)).min(1.0);
    scaled(mix(LIGHT, WHITE, 130), (light * ease(3.0, -3.0, y) * 240.0) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::unpack;

    /// Which pixels of an egg are as good as solid, from left to right and from
    /// the top down.
    fn solid(egg: &Surface) -> Vec<[usize; 2]> {
        let places = (0..SIDE).flat_map(|y| (0..SIDE).map(move |x| [x, y]));
        places.filter(|&[x, y]| unpack(egg.at(x, y))[3] > 200).collect()
    }

    #[test]
    fn every_egg_stands_on_the_same_ground_with_room_for_its_line() {
        for frame in EggFrame::ALL {
            let egg = solid(&paint(frame));
            let foot = egg.iter().map(|[_, y]| *y).max();
            assert!(foot == Some(34), "{frame:?} stands on row {foot:?}");
            assert!(
                egg.iter().all(|[x, y]| (1..SIDE - 1).contains(x) && *y > 0),
                "{frame:?} is cut off"
            );
        }
    }

    #[test]
    fn a_crack_changes_the_shell_and_not_its_shape() {
        let changed = |cracked: EggFrame, whole: EggFrame| {
            let (cracked, whole) = (paint(cracked), paint(whole));
            let covers = |egg: &Surface| {
                egg.pixels().iter().map(|pixel| pixel >> 24).collect::<Vec<_>>()
            };
            assert!(
                covers(&cracked)
                    .iter()
                    .zip(covers(&whole))
                    .all(|(now, then)| now.abs_diff(then) <= 2)
            );
            cracked
                .pixels()
                .iter()
                .zip(whole.pixels())
                .filter(|(now, then)| now != then)
                .count()
        };
        let first = changed(EggFrame::FirstCrack, EggFrame::Whole);
        let second = changed(EggFrame::SecondCrack, EggFrame::Whole);
        assert!(
            (20..90).contains(&first) && second > 2 * first,
            "{first} and {second} pixels"
        );
        assert!(
            changed(EggFrame::RockLeft, EggFrame::TiltLeft) > 2 * first,
            "it keeps its cracks as it rocks"
        );
        assert!(changed(EggFrame::RockRight, EggFrame::TiltRight) > 2 * first);
    }

    #[test]
    fn an_egg_leans_to_the_side_it_is_told_to() {
        let top = |frame: EggFrame| solid(&paint(frame))[0][0];
        assert!(
            top(EggFrame::TiltLeft) < top(EggFrame::Whole)
                && top(EggFrame::Whole) < top(EggFrame::TiltRight)
        );
    }

    #[test]
    fn light_stands_out_of_an_open_egg_and_its_cap_is_off() {
        let (open, whole) = (paint(EggFrame::Open), paint(EggFrame::Whole));
        let [red, _, blue, alpha] = unpack(open.at(16, 16)).map(u32::from);
        assert!(
            alpha > 200 && blue > 220 && blue > red + 40,
            "it is full of light: {red} {blue}"
        );
        assert!(
            solid(&open)[0][1] + 3 < solid(&whole)[0][1],
            "the cap flies above where it was"
        );
    }

    #[test]
    fn a_shell_is_lit_from_the_upper_left_and_warm_at_its_foot() {
        let egg = paint(EggFrame::Whole);
        let at = |x: usize, y: usize| unpack(egg.at(x, y)).map(u32::from);
        assert!(
            at(14, 14)[1] > at(20, 25)[1] + 30,
            "{:?} {:?}",
            at(14, 14),
            at(20, 25)
        );
        let [red, _, blue, _] = at(18, 32);
        assert!(red > blue + 60);
    }

    #[test]
    fn no_colour_is_brighter_than_it_is_there() {
        let possible = |pixel: &Pixel| {
            unpack(*pixel).iter().all(|channel| *channel <= unpack(*pixel)[3])
        };
        assert!(
            EggFrame::ALL
                .into_iter()
                .all(|frame| paint(frame).pixels().iter().all(possible))
        );
    }
}
