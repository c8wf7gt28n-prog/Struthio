//! The jouster on the box, taken to pieces and put on joints.
//!
//! The bird and the knight that charge across the box of the game are one
//! painting. `jouster.webp` is that painting cut up: a wing, a neck, a lance,
//! each lying along its own bone, and each painted on to its end where another
//! piece covered it. A `Puppet` puts the pieces back on their joints in any
//! `Posture`, so that the bird on the box is the bird that flies.
//!
//! The rivals are that knight. The player's bird carries a rider of its own,
//! who was drawn for it: `rider.webp` is her, on a canvas as large as the
//! knight's and seated where he sits, and beside her on a second such canvas
//! her gloves alone.
//!
//! Everything here is measured in pixels of the painting until the very last,
//! when it is brought to the size it is played at.
use super::livery::{Dress, Livery};
use super::posture::{Leg, Posture, Wing};
use crate::art::decode;
use crate::gfx::colour::{PAIR, mix, over, rgb, scaled};
use crate::gfx::plane::{direction, length_of};
use crate::gfx::surface::CLEAR;
use crate::gfx::{Affine, Pixel, Point, Rect, Surface};
use std::f32::consts::TAU;
use std::ops::Range;

/// A pixel of the sheet is this many of the painting.
const PAINTED: f32 = 1.0 / 0.42;

/// One of the pieces.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Wing,
    Body,
    Collar,
    Neck,
    /// What of the bird's head is feathers; the crest, the brow and the beak
    /// are the `Head`.
    Face,
    Head,
    Tail,
    Thigh,
    Shank,
    Foot,
    Cape,
    Ribbons,
    /// Whoever rides: the knight of the box, or the player's own rider.
    Knight,
    Lance,
    /// The rider's hands alone, on a canvas like the rider's: laid over the
    /// lance they close around it, and lie on the rider exactly.
    Hands,
}

impl Part {
    pub const ALL: [Part; 15] = [
        Part::Wing,
        Part::Body,
        Part::Collar,
        Part::Neck,
        Part::Face,
        Part::Head,
        Part::Tail,
        Part::Thigh,
        Part::Shank,
        Part::Foot,
        Part::Cape,
        Part::Ribbons,
        Part::Knight,
        Part::Lance,
        Part::Hands,
    ];
}

/// Where a piece is, on the sheet and on the box.
struct Piece {
    on_the_sheet: Rect,
    /// Its joint, from the corner of the piece...
    joint: Point,
    /// ...and in the painting.
    painted: Point,
    /// The way it points in the painting from its joint; on the sheet it points
    /// right.
    way: Point,
}

const SHOULDER: Point = [246.0, 232.0];
const HIP: Point = [232.0, 316.0];
const KNEE: Point = [181.0, 364.0];
const ANKLE: Point = [146.0, 441.0];
const MIDDLE: Point = [262.0, 288.0];
const NAPE: Point = [336.0, 286.0];
const THROAT: Point = [379.0, 205.0];
const BROW: Point = [384.0, 196.0];
const SEAT: Point = [275.0, 226.0];
const GRIP: Point = [303.0, 164.0];
const HELMET: Point = [288.0, 127.0];
const SADDLE: Point = [196.0, 250.0];
const RUMP: Point = [186.0, 284.0];

const AHEAD: Point = [1.0, 0.0];
const BEHIND: Point = [-1.0, 0.0];

const fn piece(
    on_the_sheet: [i32; 4],
    joint: Point,
    painted: Point,
    way: Point,
) -> Piece {
    let [x, y, w, h] = on_the_sheet;
    Piece { on_the_sheet: Rect::new(x, y, w, h), joint, painted, way }
}

impl Part {
    const fn piece(self) -> Piece {
        match self {
            Part::Wing => piece(
                [0, 88, 135, 58],
                [7.0, 41.0],
                SHOULDER,
                [-0.6893, -0.7245],
            ),
            Part::Body => piece([64, 0, 76, 63], [38.0, 31.0], MIDDLE, AHEAD),
            Part::Collar => {
                piece([140, 55, 49, 48], [12.0, 21.0], MIDDLE, AHEAD)
            }
            Part::Neck => piece([140, 0, 34, 55], [5.0, 42.0], NAPE, AHEAD),
            Part::Face => piece([135, 139, 33, 36], [8.0, 29.0], THROAT, AHEAD),
            Part::Head => piece([135, 103, 40, 36], [16.0, 26.0], BROW, AHEAD),
            Part::Tail => piece([85, 175, 58, 32], [4.0, 18.0], RUMP, BEHIND),
            Part::Thigh => {
                piece([143, 175, 47, 24], [10.0, 12.0], HIP, [-0.7282, 0.6854])
            }
            Part::Shank => {
                piece([0, 232, 43, 14], [2.0, 7.0], KNEE, [-0.4138, 0.9104])
            }
            Part::Foot => {
                piece([34, 199, 31, 18], [7.0, 9.0], ANKLE, [-0.1215, 0.9926])
            }
            Part::Cape => piece([0, 146, 85, 33], [4.0, 13.0], SADDLE, BEHIND),
            Part::Ribbons => {
                piece([0, 179, 83, 20], [3.0, 14.0], HELMET, [-0.922, -0.3872])
            }
            Part::Knight => piece([0, 0, 64, 88], [34.0, 65.0], SEAT, AHEAD),
            Part::Lance => {
                piece([34, 217, 152, 15], [52.0, 7.0], GRIP, [0.9481, 0.3179])
            }
            Part::Hands => piece([0, 246, 64, 88], [34.0, 65.0], SEAT, AHEAD),
        }
    }
}

impl Piece {
    /// The move that lays the piece where `joint` is, its bone along `way` and
    /// stretched as much as that is long, and whatever is a pixel to the right
    /// of the bone, for one who looks along it, at `beside`.
    fn laid(&self, joint: Point, way: Point, beside: Point) -> Affine {
        let to_the_joint = Affine::carried(self.joint.map(|place| -place));
        to_the_joint.then(Affine {
            right: way.map(|part| part * PAINTED),
            down: beside.map(|part| part * PAINTED),
            corner: joint,
        })
    }

    /// The same without any stretching.
    fn along(&self, joint: Point, way: Point) -> Affine {
        self.stout(joint, way, 1.0)
    }

    /// The same, the piece `girth` times as thick as it was painted and no
    /// longer.
    fn stout(&self, joint: Point, way: Point, girth: f32) -> Affine {
        self.laid(joint, way, [-way[1] * girth, way[0] * girth])
    }

    /// Where the box has it.
    fn as_painted(&self) -> Affine {
        self.along(self.painted, self.way)
    }
}

/// How a piece bends as it swings: `size` is how far its loose end goes to
/// either side, `turn` how far along a swing it is.
#[derive(Clone, Copy)]
struct Swing {
    size: f32,
    turn: f32,
}

/// The pieces, in one rider's colours.
pub struct Puppet {
    pieces: [Surface; Part::ALL.len()],
}

/// The pieces as they were painted.
pub struct Sheet {
    /// The jouster on the box.
    jouster: [Surface; Part::ALL.len()],
    /// The player's own rider, and her gloves.
    rider: [Surface; 2],
}

impl Sheet {
    pub fn read() -> Sheet {
        let jouster = decode(include_bytes!("../../../art/jouster.webp"));
        let rider = decode(include_bytes!("../../../art/rider.webp"));
        let canvas = Part::Knight.piece().on_the_sheet;
        Sheet {
            jouster: Part::ALL
                .map(|part| jouster.part(part.piece().on_the_sheet)),
            rider: [0, 1].map(|nth| {
                rider.part(Rect::new(nth * canvas.w, 0, canvas.w, canvas.h))
            }),
        }
    }
}

impl Puppet {
    /// A puppet in these colours. The player's bird carries its own rider, who
    /// wears what she was drawn in whatever the bird wears.
    pub fn dressed(sheet: &Sheet, dress: &Dress) -> Puppet {
        let mut pieces = sheet.jouster.clone();
        for (part, piece) in Part::ALL.into_iter().zip(&mut pieces) {
            piece
                .pixels_mut()
                .iter_mut()
                .for_each(|pixel| *pixel = dress.dyed(part, *pixel));
        }
        if dress.livery() == Livery::Player {
            let [rider, gloves] = sheet.rider.clone();
            pieces[Part::Knight as usize] = rider;
            pieces[Part::Hands as usize] = gloves;
        }
        Puppet { pieces }
    }

    /// The puppet in a posture, a pixel of the painting being `scale` pixels.
    /// The point where the ground is beneath the middle of a standing bird is
    /// at `standing`, on a picture as large as `size`. What comes back is the
    /// part of that picture that is painted, and where its corner was.
    pub fn strike(
        &self,
        posture: &Posture,
        scale: f32,
        standing: Point,
        size: [usize; 2],
    ) -> (Surface, [i32; 2]) {
        let to_size = Affine {
            right: [scale, 0.0],
            down: [0.0, scale],
            corner: [0.0, 0.0],
        };
        let on_the_ground = Affine::carried(STANDING.map(|place| -place))
            .then(to_size)
            .then(Affine::carried(standing));
        let mut stage = Stage {
            puppet: self,
            picture: Surface::new(size[0], size[1]),
            painted: Rect::new(0, 0, 0, 0),
            to_size: on_the_ground,
            shade: 0,
        };

        let [ahead, up] = posture.body;
        let body = Affine::turned(MIDDLE, posture.tilt)
            .then(Affine::carried([ahead, -up]));
        let joined = |part: Part, turn: f32| {
            let piece = part.piece();
            piece
                .as_painted()
                .then(Affine::turned(piece.painted, turn))
                .then(body)
        };
        let swinging = |size: f32, late: f32| Swing {
            size: size * posture.wind,
            turn: posture.flutter - late,
        };

        stage.shade =
            FAR_SHADE - (FAR_SHADE as f32 / 2.0 * posture.turned) as u32;
        let far_shoulder = [0, 1].map(|axis| {
            FAR_SIDE[axis]
                + (ACROSS_ITS_BACK[axis] - FAR_SIDE[axis]) * posture.turned
        });
        stage.lay(Part::Wing, wing(posture.far_wing, far_shoulder).then(body));
        stage.lay_leg(&posture.far_leg, FAR_LEG, body);
        stage.shade = 0;
        let knight = Affine::turned(SEAT, posture.lean).then(body);
        stage.lay_swinging(
            Part::Ribbons,
            Part::Ribbons
                .piece()
                .as_painted()
                .then(Affine::turned(HELMET, posture.ribbons))
                .then(knight),
            swinging(11.0, 0.0),
        );
        stage.lay_swinging(
            Part::Cape,
            joined(Part::Cape, posture.cape),
            swinging(13.0, 0.2),
        );
        stage.lay(Part::Tail, joined(Part::Tail, posture.tail));
        stage.lay(Part::Body, joined(Part::Body, 0.0));
        let neck = Affine::turned(NAPE, posture.neck).then(body);
        stage.lay(Part::Neck, Part::Neck.piece().as_painted().then(neck));
        stage.lay(Part::Collar, joined(Part::Collar, 0.0));
        let head = Affine::turned(THROAT, posture.head).then(neck);
        stage.lay(Part::Face, Part::Face.piece().as_painted().then(head));
        stage.lay(Part::Head, Part::Head.piece().as_painted().then(head));
        stage.lay_leg(&posture.near_leg, NEAR_LEG, body);
        stage.lay(Part::Knight, Part::Knight.piece().as_painted().then(knight));
        let lance = Affine::turned(GRIP, posture.lance).then(knight);
        stage.lay(Part::Lance, Part::Lance.piece().as_painted().then(lance));
        stage.lay(Part::Hands, Part::Hands.piece().as_painted().then(knight));
        stage.lay(Part::Wing, wing(posture.near_wing, NEAR_SIDE).then(body));
        stage.outlined()
    }
}

/// The middle of a standing bird's feet, in the painting.
const STANDING: Point = [265.0, 474.0];
/// How far the joints of the far side are from those of the near side, for the
/// wing and for the leg.
const NEAR_SIDE: Point = [0.0, 0.0];
const FAR_SIDE: Point = [26.0, -10.0];
/// The far shoulder of a bird that shows its back.
const ACROSS_ITS_BACK: Point = [35.0, 34.0];
const NEAR_LEG: Point = [0.0, 0.0];
const FAR_LEG: Point = [18.0, -8.0];
/// The night lies on the far side, by this much of 255, and by half as much on
/// a bird that shows its back.
const NIGHT: Pixel = rgb(0x0A1230);
const FAR_SHADE: u32 = 118;
/// The line around a bird.
const INK: Pixel = rgb(0x04060F);

/// The wing on the sheet: from the shoulder to the end of its longest feather
/// and of its shortest, as painted.
const SPAN: f32 = 284.4;
const CHORD: Point = [-32.6, -116.6];

/// The move that spreads the wing.
fn wing(wing: Wing, side: Point) -> Affine {
    let (span, chord) = (wing.span.end(), wing.chord.end());
    let way = span.map(|part| part / SPAN);
    // The shortest feather lies both along the longest one and beside it: what
    // is beside is what is left of it.
    let beside =
        [0, 1].map(|axis| (chord[axis] - way[axis] * CHORD[0]) / CHORD[1]);
    Part::Wing.piece().laid(
        [SHOULDER[0] + side[0], SHOULDER[1] + side[1]],
        way,
        beside,
    )
}

/// A rider's picture while it is put together.
struct Stage<'a> {
    puppet: &'a Puppet,
    picture: Surface,
    /// All that has been laid lies within this.
    painted: Rect,
    to_size: Affine,
    /// How deep in the night whatever is laid next is, of 255.
    shade: u32,
}

/// Where within a pixel a piece is looked at. What is seen there is averaged:
/// eight looks, no two of them in one column or one row, tell a slanting edge
/// as well as many more on a grid.
const LOOKS: [Point; 8] = [
    [0.0625, 0.4375],
    [0.1875, 0.8125],
    [0.3125, 0.1875],
    [0.4375, 0.5625],
    [0.5625, 0.9375],
    [0.6875, 0.3125],
    [0.8125, 0.6875],
    [0.9375, 0.0625],
];

/// A place on a piece is kept in this many parts of a pixel.
const PARTS: f32 = 65536.0;

impl Stage<'_> {
    /// Lays a piece whose place in the painting this is.
    fn lay(&mut self, part: Part, place: Affine) {
        self.lay_swinging(part, place, Swing { size: 0.0, turn: 0.0 });
    }

    fn lay_swinging(&mut self, part: Part, place: Affine, swing: Swing) {
        let piece = &self.puppet.pieces[part as usize];
        let place = place.then(self.to_size);
        let bends = bends(piece.width(), part.piece().joint[0], swing);
        let (w, h, most) = (
            piece.width() as f32,
            piece.height() as f32,
            swing.size.abs() / PAINTED,
        );
        let corners =
            [[0.0, -most], [w, -most], [0.0, h + most], [w, h + most]]
                .map(|corner| place.of(corner));
        let area = around(&corners).intersection(Rect::of(&self.picture));
        self.painted = if self.painted.is_empty() {
            area
        } else {
            self.painted.joined(area)
        };
        let back = place.undone();
        let (along, looks) =
            (fixed(back.right), LOOKS.map(|look| fixed(back.way(look))));
        for y in area.y..area.bottom() {
            let start = back.of([area.x as f32, y as f32]);
            let seen =
                [(0, w, 0.0), (1, h, most)].map(|(axis, end, margin)| {
                    crossing(
                        start[axis],
                        back.right[axis],
                        -margin - 2.0,
                        end + margin + 2.0,
                    )
                });
            let from = seen[0].start.max(seen[1].start).clamp(0, area.w);
            let to = seen[0].end.min(seen[1].end).clamp(from, area.w);
            let mut at = fixed(
                [0, 1].map(|axis| start[axis] + back.right[axis] * from as f32),
            );
            for pixel in &mut self.picture.row_mut(y as usize)
                [(area.x + from) as usize..(area.x + to) as usize]
            {
                let paint = average(piece, &bends, at, &looks);
                if paint != CLEAR {
                    *pixel = over(*pixel, in_the_shade(paint, self.shade));
                }
                at = [at[0] + along[0], at[1] + along[1]];
            }
        }
    }

    /// Lays a leg bent so that its foot is where it belongs.
    fn lay_leg(&mut self, leg: &Leg, side: Point, body: Affine) {
        let beside = |point: Point| [point[0] + side[0], point[1] + side[1]];
        let hip = body.of(beside(HIP));
        let [knee, ankle] = bent(
            hip,
            beside([
                HIP[0] + leg.foot[0],
                STANDING[1] - leg.foot[1] - FOOT_HEIGHT,
            ]),
        );
        let (down, up) = leg.toes.to_radians().sin_cos();
        let [below_the_knee, above_it] = LEG_GIRTH;
        self.lay(
            Part::Foot,
            Part::Foot.piece().stout(ankle, [up, -down], below_the_knee),
        );
        self.lay(
            Part::Shank,
            Part::Shank.piece().stout(
                knee,
                direction(knee, ankle).0,
                below_the_knee,
            ),
        );
        self.lay(
            Part::Thigh,
            Part::Thigh.piece().stout(hip, direction(hip, knee).0, above_it),
        );
    }

    /// The bird with a line of ink around it, cut out of the picture, and where
    /// its corner was.
    fn outlined(self) -> (Surface, [i32; 2]) {
        let area = self.painted.grown(1).intersection(Rect::of(&self.picture));
        let bird = self.picture.part(area);
        let mut outlined = bird.clone();
        let clear = vec![CLEAR; bird.width()];
        for (y, inked) in outlined.rows_mut().enumerate() {
            let above = if y > 0 { bird.row(y - 1) } else { &clear };
            let below =
                if y + 1 < bird.height() { bird.row(y + 1) } else { &clear };
            let beside = bird.row(y);
            let sides = beside
                .iter()
                .skip(1)
                .chain([&CLEAR])
                .zip([&CLEAR].into_iter().chain(beside));
            for (pixel, ((above, below), (right, left))) in
                inked.iter_mut().zip(above.iter().zip(below).zip(sides))
            {
                let ink = [above, below, right, left]
                    .map(|pixel| pixel >> 24)
                    .into_iter()
                    .fold(0, u32::max);
                *pixel = over(scaled(INK, ink), *pixel);
            }
        }
        (outlined, [area.x, area.y])
    }
}

/// Where the knee and the ankle are of a leg that hangs from this hip and
/// reaches for this ankle: there, or as near as its bones let it come.
fn bent(hip: Point, ankle: Point) -> [Point; 2] {
    let [thigh, shank] =
        BONES.map(|[from, to]| length_of([to[0] - from[0], to[1] - from[1]]));
    let (way, far) = direction(hip, ankle);
    let far = far.clamp((thigh - shank).abs() + 1.0, thigh + shank - 0.5);
    // The two bones and the way between their ends are a triangle, and a bird's
    // leg bends backwards.
    let before = (thigh * thigh + far * far - shank * shank) / (2.0 * far);
    let out = (thigh * thigh - before * before).max(0.0).sqrt();
    let knee = [
        hip[0] + way[0] * before - way[1] * out,
        hip[1] + way[1] * before + way[0] * out,
    ];
    [knee, [hip[0] + way[0] * far, hip[1] + way[1] * far]]
}

/// The bones of a leg in the painting, from joint to joint.
const BONES: [[Point; 2]; 2] = [[HIP, KNEE], [KNEE, ANKLE]];
/// A leg is drawn stouter than it was painted, by so much below the knee and
/// above it: as small as a bird is in the tower, a leg as fine as the
/// painting's is two pixels of the frame, and is lost.
const LEG_GIRTH: [f32; 2] = [1.5, 1.2];
/// How high the ankle of a foot is that stands on the ground: as high as it was
/// painted, and as much higher as the foot is stouter.
pub(super) const FOOT_HEIGHT: f32 = 17.0 * LEG_GIRTH[0];

/// How far to its side every column of a piece is swung, in parts of its
/// pixels.
fn bends(columns: usize, joint: f32, swing: Swing) -> Vec<i32> {
    let end = columns as f32 - joint;
    let bend = |column: usize| {
        let along = ((column as f32 - joint) / end).max(0.0);
        let side = swing.size / PAINTED
            * along
            * (TAU * (0.7 * along - swing.turn)).sin();
        (side * PARTS) as i32
    };
    (0..columns).map(bend).collect()
}

/// The average of what is seen of a piece in one pixel.
#[inline]
fn average(
    piece: &Surface,
    bends: &[i32],
    at: [i32; 2],
    looks: &[[i32; 2]; LOOKS.len()],
) -> Pixel {
    let (mut low, mut high) = (0, 0);
    for look in looks {
        let column = (at[0] + look[0]) >> 16;
        let Some(bend) = bends.get(column as usize) else { continue };
        let row = (at[1] + look[1] - bend) >> 16;
        if (0..piece.height() as i32).contains(&row) {
            let pixel = piece.at(column as usize, row as usize);
            low += pixel & PAIR;
            high += pixel >> 8 & PAIR;
        }
    }
    let share = |pair: u32| ((pair + ROUNDED) / LOOKS.len() as u32) & PAIR;
    share(low) | share(high) << 8
}

/// Half of the looks, for each of a pair of channels.
const ROUNDED: u32 = LOOKS.len() as u32 / 2 * 0x0001_0001;

/// The steps from `start`, each `step` long, that lie between `low` and `high`.
fn crossing(start: f32, step: f32, low: f32, high: f32) -> Range<i32> {
    if step.abs() < 1e-6 {
        return if (low..high).contains(&start) {
            i32::MIN..i32::MAX
        } else {
            0..0
        };
    }
    let (one, other) = ((low - start) / step, (high - start) / step);
    one.min(other).floor() as i32..one.max(other).ceil() as i32
}

fn fixed(place: Point) -> [i32; 2] {
    place.map(|part| (part * PARTS) as i32)
}

/// The smallest rectangle of whole pixels around some points.
fn around(points: &[Point]) -> Rect {
    let least = |axis: usize| {
        points
            .iter()
            .map(|point| point[axis])
            .fold(f32::INFINITY, f32::min)
            .floor() as i32
    };
    let most = |axis: usize| {
        points
            .iter()
            .map(|point| point[axis])
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil() as i32
    };
    Rect::new(least(0), least(1), most(0) - least(0), most(1) - least(1))
}

/// Paint with this much of the night, of 255, lying on it. It covers as much as
/// it did.
const fn in_the_shade(paint: Pixel, strength: u32) -> Pixel {
    mix(paint, scaled(NIGHT, paint >> 24), strength)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::riders::dance::posture;
    use crate::art::riders::livery::Livery;
    use crate::art::riders::pose::Pose;
    use crate::gfx::surface::unpack;

    fn far_apart(a: Point, b: Point) -> f32 {
        length_of([a[0] - b[0], a[1] - b[1]])
    }

    #[test]
    fn the_pieces_lie_on_the_sheet_side_by_side() {
        let sheet = decode(include_bytes!("../../../art/jouster.webp"));
        let places = Part::ALL.map(|part| part.piece().on_the_sheet);
        for (n, place) in places.iter().enumerate() {
            assert_eq!(
                place.intersection(Rect::of(&sheet)),
                *place,
                "{:?}",
                Part::ALL[n]
            );
            assert!(
                places[..n]
                    .iter()
                    .all(|other| other.intersection(*place).is_empty()),
                "{:?}",
                Part::ALL[n]
            );
            assert_eq!(
                Part::ALL[n] as usize,
                n,
                "the pieces are kept in this order"
            );
        }
    }

    #[test]
    fn the_player_carries_a_rider_of_its_own_and_the_rivals_the_knight_of_the_box()
     {
        let sheet = Sheet::read();
        let dressed = |livery: Livery| {
            Puppet::dressed(&sheet, &Dress::new(livery, &livery.feathers()))
        };
        let [player, bounder, hunter] =
            [Livery::Player, Livery::Bounder, Livery::Hunter].map(dressed);
        for (part, drawn) in
            [Part::Knight, Part::Hands].into_iter().zip(&sheet.rider)
        {
            let piece = |puppet: &Puppet| {
                puppet.pieces[part as usize].pixels().to_vec()
            };
            assert!(
                piece(&player) == drawn.pixels(),
                "{part:?}: she wears what she was drawn in"
            );
            assert!(
                piece(&bounder) != piece(&player)
                    && piece(&bounder).len() == piece(&player).len(),
                "{part:?}"
            );
        }
        let steel = |puppet: &Puppet| {
            puppet.pieces[Part::Hands as usize].pixels().to_vec()
        };
        assert!(
            steel(&bounder) == steel(&hunter),
            "a knight's gauntlets are no livery's"
        );
    }

    #[test]
    fn her_gloves_are_her_own_and_nothing_else_of_her() {
        let Sheet { rider: [rider, gloves], .. } = Sheet::read();
        let pairs = || gloves.pixels().iter().zip(rider.pixels());
        assert!(
            pairs().all(|(glove, her)| *glove == CLEAR || glove == her),
            "they lie on her exactly"
        );
        let (gloved, whole) = (
            pairs().filter(|(glove, _)| **glove != CLEAR).count(),
            pairs().filter(|(_, her)| **her != CLEAR).count(),
        );
        assert!(
            gloved > 100 && gloved * 8 < whole,
            "{gloved} of {whole}: two fists, and no more"
        );
    }

    #[test]
    fn a_wing_held_as_the_box_shows_it_lies_where_it_was_painted() {
        let held = wing(Wing::new([SPAN, 133.57], [121.1, 239.2]), NEAR_SIDE);
        let painted = Part::Wing.piece().as_painted();
        for corner in [[0.0, 0.0], [135.0, 0.0], [0.0, 58.0], [135.0, 58.0]] {
            assert!(
                far_apart(held.of(corner), painted.of(corner)) < 0.5,
                "{corner:?}"
            );
        }
    }

    #[test]
    fn a_leg_reaches_as_far_as_its_bones_let_it() {
        let [thigh, shank] = BONES.map(|[from, to]| far_apart(from, to));
        for target in [
            [232.0, 440.0],
            [300.0, 430.0],
            [150.0, 400.0],
            [232.0, 330.0],
            [600.0, 316.0],
        ] {
            let [knee, ankle] = bent(HIP, target);
            assert!(
                (far_apart(HIP, knee) - thigh).abs() < 0.1,
                "the thigh keeps its length"
            );
            assert!(
                (far_apart(knee, ankle) - shank).abs() < 0.1,
                "and the shank"
            );
            let within = (thigh - shank).abs() + 1.0..thigh + shank - 0.5;
            assert_eq!(
                far_apart(ankle, target) < 0.1,
                within.contains(&far_apart(HIP, target)),
                "{target:?}"
            );
        }
        let [knee, _] = bent(HIP, [232.0, 440.0]);
        assert!(knee[0] < HIP[0], "a bird's leg bends backwards");
    }

    #[test]
    fn cloth_hangs_still_at_its_joint_and_swings_at_its_end() {
        let swung = bends(80, 4.0, Swing { size: 12.0, turn: 0.3 });
        assert!(swung[..=4].iter().all(|bend| *bend == 0));
        let most = |bends: &[i32]| bends.iter().map(|bend| bend.abs()).max();
        assert!(most(&swung[..20]) < most(&swung[60..]));
        assert_eq!(
            most(&bends(80, 4.0, Swing { size: 0.0, turn: 0.3 })),
            Some(0)
        );
    }

    #[test]
    fn a_row_is_looked_at_only_where_it_crosses_a_piece() {
        for (start, step) in [
            (-7.3, 0.9),
            (31.0, -1.7),
            (3.0, 0.02),
            (4.0, 0.0),
            (50.0, 0.0),
            (90.0, 1.0),
        ] {
            let seen = crossing(start, step, 0.0, 20.0);
            for n in 0..400 {
                let inside = (0.5..19.5).contains(&(start + step * n as f32));
                assert!(
                    !inside || seen.contains(&n),
                    "step {n} of {step} from {start}"
                );
            }
        }
        assert!(
            crossing(90.0, 1.0, 0.0, 20.0).end <= 0,
            "what lies behind is not looked for"
        );
    }

    #[test]
    fn a_bird_is_drawn_in_a_line_of_ink_and_no_larger_than_it_is() {
        let puppet = Puppet::dressed(
            &Sheet::read(),
            &Dress::new(Livery::Player, &Livery::Player.feathers()),
        );
        let (bird, corner) = puppet.strike(
            &posture(Pose::IDLE),
            0.5,
            [200.0, 300.0],
            [400, 330],
        );
        assert!(
            corner[0] > 0
                && corner[1] > 0
                && bird.width() < 400
                && bird.height() < 330
        );
        let solid = |pixel: &&Pixel| **pixel >> 24 > 200;
        let brightness = |pixels: Vec<&Pixel>| {
            let sum: u32 = pixels
                .iter()
                .flat_map(|pixel| unpack(**pixel))
                .map(u32::from)
                .sum();
            sum / pixels.len() as u32 - 255
        };
        let rim = brightness(
            bird.rows().filter_map(|row| row.iter().find(solid)).collect(),
        );
        let whole = brightness(bird.pixels().iter().filter(solid).collect());
        assert!(
            2 * rim < whole,
            "the rim, at {rim}, is far darker than the bird, at {whole}"
        );
    }
}
