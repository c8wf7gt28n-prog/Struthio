//! A wing, drawn feather by feather: rows of them along an arm, each row over
//! the roots of the one before.
use super::Medal;
use crate::art::riders::Feathers;
use crate::gfx::chance::chance;
use crate::gfx::colour::{WHITE, mix};
use crate::gfx::plane::{cross, direction, dot, from_to, length_of, moved};
use crate::gfx::{Pixel, Point, ease};
use crate::ui::palette::INK;

/// The dark line around whatever is drawn, in pixels, and how much further down
/// than up it reaches: a shadow.
const EDGE: f32 = 1.2;
const SHADOW: f32 = 0.7;
/// A feather is painted in streaks along it, so many pixels across, and some of
/// them run paler further in.
const STREAK: f32 = 1.2;
const UNEVEN: f32 = 0.34;

/// One feather. It is measured in pixels from the middle of the medal.
#[derive(Clone, Copy)]
pub(super) struct Feather {
    pub root: Point,
    /// The way it points, one pixel long, and how far it reaches.
    pub way: Point,
    pub length: f32,
    /// How far the middle of its shaft bows up.
    pub bow: f32,
    /// Half its width where it is broadest.
    pub half: f32,
    /// How pale its root and its tip are: 0 is the deepest of the ink and 1 the
    /// palest.
    pub shades: [f32; 2],
    /// Which streaks it has.
    pub grain: u32,
}

/// A row of feathers. Where there are two numbers they are for its first
/// feather, at the hand, and its last.
struct Row {
    feathers: usize,
    /// How far along the arm it is rooted: 0 is the shoulder, and 1 the end of
    /// the hand.
    roots: [f32; 2],
    /// How far a feather points up from level, in degrees.
    angles: [f32; 2],
    /// The lengths of the first, of the middle one, and of the last.
    lengths: [f32; 3],
    half: f32,
    bow: f32,
    shades: [f32; 2],
}

/// The arm bows from the shoulder, which the ring hides, by a point near the
/// wrist to the end of the hand.
const ARM: [Point; 3] = [[66.0, 40.0], [44.0, -36.0], [0.0, -27.0]];
/// The bone at the front of it is so thick to each side at the shoulder, and
/// comes to a point at the end of the hand. It is drawn in so many straight
/// pieces.
const BONE: f32 = 2.4;
const PIECES: usize = 16;

const ROWS: [Row; 3] = [
    Row {
        feathers: 10,
        roots: [1.0, 0.10],
        angles: [19.0, -72.0],
        lengths: [54.0, 78.0, 36.0],
        half: 5.6,
        bow: 4.0,
        shades: [-0.35, 1.08],
    },
    Row {
        feathers: 9,
        roots: [0.92, 0.08],
        angles: [16.0, -72.0],
        lengths: [37.0, 47.0, 25.0],
        half: 5.4,
        bow: 2.5,
        shades: [-0.35, 0.98],
    },
    Row {
        feathers: 9,
        roots: [0.86, 0.06],
        angles: [12.0, -70.0],
        lengths: [21.0, 24.0, 15.0],
        half: 5.0,
        bow: 1.5,
        shades: [-0.12, 0.92],
    },
];

impl Feather {
    /// Where on the feather a point is: how far along, from 0 at the root to 1
    /// at the tip, and how far above the shaft.
    fn place(&self, at: Point) -> (f32, f32) {
        let off = from_to(self.root, at);
        let along = dot(off, self.way) / self.length;
        (along, cross(self.way, off) - self.bow * 4.0 * along * (1.0 - along))
    }

    /// Half its width so far along: narrow at the quill, and coming to a point
    /// beyond two thirds.
    fn half_at(&self, along: f32) -> f32 {
        let quill = 0.55 + 0.45 * ease(0.0, 0.5, along);
        let tip = 1.0 - ((along - 0.68) / 0.32).clamp(0.0, 1.0).powf(2.2);
        self.half * quill * tip.powf(0.75)
    }

    fn outside(&self, at: Point) -> f32 {
        let (along, aside) = self.place(at);
        let beyond = (-along).max(along - 1.0) * self.length;
        (aside.abs() - self.half_at(along)).max(beyond)
    }

    fn ink(&self, at: Point, inks: &Feathers) -> Pixel {
        let (along, aside) = self.place(at);
        let half = self.half_at(along).max(0.5);
        let streak = chance((aside / STREAK + 64.0) as u32, self.grain) - 0.5;
        let [root, tip] = self.shades;
        let pale = root
            + (tip - root) * (along + streak * UNEVEN * (1.0 - along / 2.0));
        // Light falls from above: on the upper edge and along the shaft, and
        // not on the lower side.
        let mut light = 0.08 * aside / half;
        light += if aside > half - 1.4 { 0.30 * along.min(0.8) } else { 0.0 };
        light +=
            if aside.abs() < 0.7 && along < 0.9 { 0.34 * along } else { 0.0 };
        light -= if aside < -0.4 * half { 0.26 } else { 0.0 };
        let ink = tone(inks, pale);
        let share = (light.abs().min(1.0) * 255.0) as u32;
        mix(ink, if light > 0.0 { WHITE } else { INK }, share)
    }

    pub fn draw(&self, medal: &mut Medal, inks: &Feathers) {
        let ends = [self.root, moved(self.root, self.way, self.length)];
        let spare = self.half + self.bow + EDGE + 2.0;
        medal.paint(
            ends,
            spare,
            |at| self.outside([at[0], at[1] - SHADOW]) - EDGE,
            |_| INK,
        );
        medal.paint(
            ends,
            spare,
            |at| self.outside(at),
            |at| self.ink(at, inks),
        );
    }
}

impl Row {
    fn feather(&self, number: usize, row: usize) -> Feather {
        let along = number as f32 / (self.feathers - 1) as f32;
        let between = |[first, last]: [f32; 2]| first + (last - first) * along;
        let [first, middle, last] = self.lengths;
        let length = first
            + (middle - first) * ease(0.0, 0.5, along)
            + (last - middle) * ease(0.5, 1.0, along);
        let (up, left) = between(self.angles).to_radians().sin_cos();
        Feather {
            root: on_the_arm(between(self.roots)),
            way: [-left, -up],
            length,
            bow: self.bow,
            half: self.half,
            // Deeper towards the shoulder, where the wing turns away from the
            // light.
            shades: self.shades.map(|shade| shade - 0.1 * along),
            grain: (16 * row + number) as u32,
        }
    }
}

/// Draws the left wing in feathers of these colours.
pub(super) fn draw(medal: &mut Medal, feathers: &Feathers) {
    let inks = inks(feathers);
    for (number, row) in ROWS.iter().enumerate() {
        // The first feather is at the front of the wing and lies on the next.
        (0..row.feathers).rev().for_each(|feather| {
            row.feather(feather, number).draw(medal, &inks)
        });
    }
    draw_bone(medal, &inks);
}

/// Draws the bone at the front of the wing, over the roots of the feathers.
fn draw_bone(medal: &mut Medal, inks: &Feathers) {
    let joint = |number: usize| on_the_arm(number as f32 / PIECES as f32);
    let pieces: [[Point; 2]; PIECES] =
        std::array::from_fn(|piece| [joint(piece), joint(piece + 1)]);
    let outside = |at: Point| {
        let from_piece = |(number, [from, to]): (usize, &[Point; 2])| {
            let way = direction(*from, *to);
            let length = length_of(from_to(*from, *to));
            let off = from_to(*from, at);
            let along = dot(off, way).clamp(0.0, length);
            let left = 1.0 - (number as f32 + along / length) / PIECES as f32;
            length_of([off[0] - way[0] * along, off[1] - way[1] * along])
                - BONE * left
        };
        pieces.iter().enumerate().map(from_piece).fold(f32::MAX, f32::min)
    };
    let (ends, spare) = ([ARM[0], [ARM[2][0], ARM[1][1]]], BONE + EDGE + 2.0);
    medal.paint(
        ends,
        spare,
        |at| outside([at[0], at[1] - SHADOW]) - EDGE,
        |_| INK,
    );
    medal.paint(ends, spare, outside, |_| tone(inks, 0.86));
}

/// A point of the arm: 0 is the shoulder, and 1 the end of the hand.
fn on_the_arm(along: f32) -> Point {
    let back = 1.0 - along;
    let [shoulder, wrist, hand] = ARM;
    [0, 1].map(|axis| {
        back * back * shoulder[axis]
            + 2.0 * along * back * wrist[axis]
            + along * along * hand[axis]
    })
}

/// What feathers of these colours are painted with, from the palest to the
/// deepest: a longer way than they go themselves, for the feathers of a wing
/// lie in one another's shadow.
pub(super) fn inks([palest, pale, bright, deep]: &Feathers) -> Feathers {
    [
        mix(*palest, WHITE, 90),
        *pale,
        mix(*deep, *bright, 90),
        mix(*deep, INK, 170),
    ]
}

/// One of the inks, or a colour between two: 0 is the deepest, and 1 the
/// palest.
pub(super) fn tone(inks: &Feathers, pale: f32) -> Pixel {
    let along = (1.0 - pale.clamp(0.0, 1.0)) * (inks.len() - 1) as f32;
    let first = (along as usize).min(inks.len() - 2);
    mix(inks[first], inks[first + 1], ((along - first as f32) * 255.0) as u32)
}
