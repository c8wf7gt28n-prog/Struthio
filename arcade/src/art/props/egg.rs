//! The painter of the egg: a cream shell with an ink line round it, flecked
//! with the crystal and the gold of the islands. It cracks, its cracks fill
//! with light, and in the end its cap comes off and the light stands out of it.
use super::EggFrame;
use crate::gfx::colour::{WHITE, mix, rgb, scaled};
use crate::gfx::plane::{direction, dot, length_of};
use crate::gfx::{Pixel, Point, Rect, Surface, ease};

/// An egg's picture is this many pixels square.
const ACROSS: usize = 36;
/// The middle of the shell, half its width and its height, and how much
/// narrower it is at its top.
const MIDDLE: Point = [18.0, 21.4];
const HALF: [f32; 2] = [10.6, 12.6];
const NARROWER: f32 = 0.17;
/// How far it tilts as it rocks, in radians.
const TILT: f32 = 0.22;
/// The ink line round the shell, and its shadow on the ground: where, and how
/// far it reaches.
const LINE: f32 = 1.4;
const SHADOW_AT: Point = [18.0, 34.2];
const SHADOW: [f32; 2] = [11.5, 1.8];
const INK: Pixel = rgb(0x0B0A10);

/// The shell from its shade to the light on it, each with how bright it has to
/// be there.
const SHELL: [(f32, Pixel); 5] = [
    (0.0, rgb(0x5C3420)),
    (0.24, rgb(0xA87444)),
    (0.5, rgb(0xE8C88E)),
    (0.74, rgb(0xFBEBC8)),
    (0.97, WHITE),
];

/// The way to the light, for somebody who looks at it: left, up, and out of the
/// picture.
const TO_THE_LIGHT: [f32; 3] = [-0.46, -0.6, 0.65];
/// The lava below lights the foot of the shell along its edge.
const LAVALIGHT: Pixel = rgb(0xF0602C);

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

/// The crack that runs down from the top, and with it those that branch from it
/// later on.
const CRACK: &[&[Point]] =
    &[&[[-1.0, -12.6], [1.6, -7.6], [-2.0, -3.6], [2.0, 1.2]]];

const CRACKS: &[&[Point]] = &[
    &[[-1.0, -13.0], [1.6, -7.6], [-2.0, -3.4], [2.4, 1.0], [0.8, 5.2]],
    &[[2.4, 1.0], [6.0, 3.0], [11.0, 0.6]],
    &[[-2.0, -3.4], [-6.4, -0.8], [-11.0, -2.8]],
];

/// Half of a crack's ink, half of the light in it, and how far that light
/// spreads over the shell and how bright.
const CRACK_HALF: f32 = 0.9;
const LIGHT_HALF: f32 = 0.55;
const SPREAD: f32 = 2.6;
const SPREAD_LIGHT: u32 = 110;
/// The light inside an egg.
const LIGHT: Pixel = rgb(0x38C8FF);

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

const CAP_RIM: &[Point] = &[
    [-13.0, -4.0],
    [-6.0, -7.4],
    [-2.4, -4.2],
    [1.6, -7.6],
    [5.4, -4.4],
    [13.0, -6.6],
];

/// The cap has been thrown up from where it was, and turned this far.
const CAP_THROWN: Point = [1.0, -6.4];
const CAP_TURNED: f32 = 0.44;

/// A shell in its place on the picture: where its middle is, and which way it
/// is turned.
struct Shell {
    middle: Point,
    turn: Point,
}

/// An egg.
pub fn paint(frame: EggFrame) -> Surface {
    let tilt = match frame {
        EggFrame::TiltLeft | EggFrame::RockLeft => -TILT,
        EggFrame::TiltRight | EggFrame::RockRight => TILT,
        _ => 0.0,
    };
    let shell = Shell::standing(tilt);
    let mut egg = Surface::new(ACROSS, ACROSS);
    let whole = Rect::of(&egg);
    let shadow = |[x, y]: Point| {
        let away = length_of([
            (x - SHADOW_AT[0]) / SHADOW[0],
            (y - SHADOW_AT[1]) / SHADOW[1],
        ]);
        (away - 1.0) * SHADOW[1]
    };
    egg.brush(whole, shadow, |_| scaled(INK, 150));
    if frame == EggFrame::Open {
        paint_open(&mut egg, &shell);
        return egg;
    }
    paint_shell(&mut egg, &shell, |_| f32::MIN);
    match frame {
        EggFrame::FirstCrack => paint_cracks(&mut egg, &shell, CRACK, false),
        EggFrame::SecondCrack | EggFrame::RockLeft | EggFrame::RockRight => {
            paint_cracks(&mut egg, &shell, CRACKS, true);
        }
        _ => {}
    }
    egg
}

/// A shell and its flecks, as much of it as is not `gone`, which says how far a
/// point is beyond a break.
fn paint_shell(egg: &mut Surface, shell: &Shell, gone: impl Fn(Point) -> f32) {
    let whole = Rect::of(egg);
    let outside = |at: Point| {
        let at = shell.seen(at);
        outside_the_shell(at).max(gone(at))
    };
    egg.brush(whole, |at| outside(at) - LINE, |_| INK);
    egg.brush(whole, outside, |at| shell.ink(at));
    for (fleck, radius, colour) in FLECKS {
        let away = |at: Point| {
            let at = shell.seen(at);
            length_of([at[0] - fleck[0], at[1] - fleck[1]]) - radius
        };
        // The light is on a fleck as it is on the shell round it.
        egg.brush(
            whole,
            |at| away(at).max(outside(at)),
            |at| mix(colour, shell.ink(at), 70),
        );
    }
}

/// The cracks of a shell, and the light that shows through them if they have
/// gone deep enough.
fn paint_cracks(
    egg: &mut Surface,
    shell: &Shell,
    cracks: &[&[Point]],
    lit: bool,
) {
    let whole = Rect::of(egg);
    let mut paint = |reach: f32, ink: Pixel| {
        let outside = |at: Point| {
            let at = shell.seen(at);
            let away = cracks
                .iter()
                .map(|crack| from_the_line(at, crack))
                .fold(f32::MAX, f32::min);
            (away - reach).max(outside_the_shell(at))
        };
        egg.brush(whole, outside, |_| ink);
    };
    if lit {
        paint(SPREAD, scaled(LIGHT, SPREAD_LIGHT));
        paint(CRACK_HALF + 0.35, INK);
        paint(LIGHT_HALF, mix(LIGHT, WHITE, 170));
    } else {
        paint(CRACK_HALF, INK);
    }
}

/// An egg that has opened: the far rim, the light that stands out of the shell,
/// the near rim, and the cap above.
fn paint_open(egg: &mut Surface, shell: &Shell) {
    let whole = Rect::of(egg);
    let above =
        |rim: &'static [Point]| move |[x, y]: Point| height_of(rim, x) - y;
    let behind = |at: Point| {
        let at = shell.seen(at);
        outside_the_shell(at)
            .max(above(RIM)([at[0], at[1] + BEHIND]))
            .max(at[1] - HIDDEN)
    };
    egg.brush(whole, |at| behind(at) - LINE, |_| INK);
    // Dark at its sides, and full of light in the middle.
    egg.brush(whole, behind, |at| {
        let aside = (shell.seen(at)[0] / HALF[0]).abs();
        mix(
            mix(LIGHT, WHITE, 170),
            rgb(0x0A58B0),
            (ease(0.2, 1.0, aside) * 255.0) as u32,
        )
    });
    let beam = |[x, y]: Point| {
        let up = (-y / (MIDDLE[1] - 1.0)).clamp(0.0, 1.0);
        let aside = x.abs() / (7.0 + 3.0 * up);
        (2.2 * (1.0 - aside).max(0.0) * (1.0 - up)).min(1.0)
            * ease(3.0, -3.0, y)
    };
    let all_over = |_: Point| f32::MIN;
    egg.brush(whole, all_over, |at| {
        scaled(mix(LIGHT, WHITE, 130), (beam(shell.seen(at)) * 240.0) as u32)
    });
    paint_shell(egg, shell, above(RIM));
    let (sin, cos) = CAP_TURNED.sin_cos();
    let cap = Shell {
        middle: [MIDDLE[0] + CAP_THROWN[0], MIDDLE[1] + CAP_THROWN[1]],
        turn: [cos, sin],
    };
    paint_shell(egg, &cap, |at| -above(CAP_RIM)(at));
}

impl Shell {
    /// A shell that has rolled so far to the right on the ground it stands on.
    fn standing(tilt: f32) -> Shell {
        let (sin, cos) = tilt.sin_cos();
        let height = length_of([HALF[0] * sin, HALF[1] * cos]);
        Shell {
            middle: [MIDDLE[0] + HALF[1] * sin, MIDDLE[1] + HALF[1] - height],
            turn: [cos, sin],
        }
    }

    /// A place on the picture as it is seen from the middle of the upright
    /// shell.
    fn seen(&self, at: Point) -> Point {
        let [x, y] = [at[0] - self.middle[0], at[1] - self.middle[1]];
        let [cos, sin] = self.turn;
        [x * cos + y * sin, y * cos - x * sin]
    }

    /// What colour the shell has at a place on the picture. The light stays
    /// where it is as the shell rocks.
    fn ink(&self, at: Point) -> Pixel {
        let [x, y] = self.seen(at);
        let [right, down] = [x / half_at(y), y / HALF[1]];
        let edge = length_of([right, down]).min(1.0);
        let [cos, sin] = self.turn;
        let facing = [
            right * cos - down * sin,
            right * sin + down * cos,
            (1.0 - edge * edge).sqrt(),
        ];
        let light = facing
            .iter()
            .zip(TO_THE_LIGHT)
            .map(|(facing, light)| facing * light)
            .sum::<f32>();
        let warm = ease(0.7, 1.0, edge) * facing[1].max(0.0) * 200.0;
        mix(shaded(light), LAVALIGHT, warm as u32)
    }
}

/// The colour of the shell in so much light.
fn shaded(light: f32) -> Pixel {
    let upper = SHELL
        .iter()
        .position(|(needed, _)| *needed > light)
        .unwrap_or(SHELL.len() - 1)
        .max(1);
    let [(from, darker), (to, lighter)] = [SHELL[upper - 1], SHELL[upper]];
    mix(
        darker,
        lighter,
        (((light - from) / (to - from)).clamp(0.0, 1.0) * 255.0) as u32,
    )
}

/// Half the width of the shell at a height, which is less towards its top.
fn half_at(y: f32) -> f32 {
    HALF[0] * (1.0 + (y / HALF[1]).clamp(-1.0, 0.0) * NARROWER)
}

/// How far a point, seen from the middle of the shell, is outside it.
fn outside_the_shell([x, y]: Point) -> f32 {
    let half = [half_at(y), HALF[1]];
    let at = [x / half[0], y / half[1]];
    let away = length_of(at).max(0.01);
    // How much further out a pixel is than the one before it.
    let slope = length_of([at[0] / half[0], at[1] / half[1]]) / away;
    (away - 1.0) / slope.max(0.01)
}

/// How far a point is from the nearest one on a line of many pieces.
fn from_the_line(at: Point, line: &[Point]) -> f32 {
    let pieces = line.iter().zip(&line[1..]);
    pieces
        .map(|(&from, &to)| {
            let (way, length) = direction(from, to);
            let off = [at[0] - from[0], at[1] - from[1]];
            let nearest = dot(off, way).clamp(0.0, length);
            length_of([off[0] - way[0] * nearest, off[1] - way[1] * nearest])
        })
        .fold(f32::MAX, f32::min)
}

/// How high a jagged rim is at a column.
fn height_of(rim: &[Point], x: f32) -> f32 {
    let next = rim
        .iter()
        .position(|corner| corner[0] > x)
        .unwrap_or(rim.len() - 1)
        .max(1);
    let [from, to] = [rim[next - 1], rim[next]];
    from[1]
        + (to[1] - from[1])
            * ((x - from[0]) / (to[0] - from[0])).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::surface::unpack;

    /// Which pixels of an egg are as good as solid, from left to right and from
    /// the top down.
    fn solid(egg: &Surface) -> Vec<[usize; 2]> {
        let places = (0..ACROSS).flat_map(|y| (0..ACROSS).map(move |x| [x, y]));
        places.filter(|&[x, y]| unpack(egg.at(x, y))[3] > 200).collect()
    }

    #[test]
    fn every_egg_stands_on_the_same_ground_with_room_for_its_line() {
        for frame in EggFrame::ALL {
            let egg = solid(&paint(frame));
            let foot = egg.iter().map(|[_, y]| *y).max();
            assert!(foot == Some(34), "{frame:?} stands on row {foot:?}");
            assert!(
                egg.iter().all(|[x, y]| (1..ACROSS - 1).contains(x) && *y > 0),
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
