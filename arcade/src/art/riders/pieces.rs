//! The pieces: the painting of a jouster, cut up.
//!
//! The bird and the knight that charge across the box of the game are one
//! painting. `jouster.webp` is that painting taken to pieces: a wing, a neck, a
//! lance, each painted on to its end where another piece covered it, and every
//! long one laid along its own bone.
//!
//! The rivals are that knight. The player's bird carries a rider of its own,
//! who was drawn for it: `rider.webp` is her, on a canvas as large as the
//! knight's and seated where he sits, and beside her on a second such canvas
//! her gloves alone.
use crate::art::decode;
use crate::gfx::{Affine, Point, Rect, Surface};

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

/// Where a piece is, on the sheet and on the box.
pub struct Piece {
    pub part: Part,
    on_the_sheet: Rect,
    /// Its joint, from the corner of the piece...
    pub joint: Point,
    /// ...and in the painting.
    painted: Point,
    /// The way it points in the painting from its joint; on the sheet it points
    /// right.
    way: Point,
}

/// The joints of the jouster on the box, in pixels of the painting.
pub const SHOULDER: Point = [246.0, 232.0];
pub const HIP: Point = [232.0, 316.0];
pub const KNEE: Point = [181.0, 364.0];
pub const ANKLE: Point = [146.0, 441.0];
pub const MIDDLE: Point = [262.0, 288.0];
pub const NAPE: Point = [336.0, 286.0];
pub const THROAT: Point = [379.0, 205.0];
const BROW: Point = [384.0, 196.0];
pub const SEAT: Point = [275.0, 226.0];
pub const GRIP: Point = [303.0, 164.0];
const HELMET: Point = [288.0, 127.0];
const SADDLE: Point = [196.0, 250.0];
const RUMP: Point = [186.0, 284.0];
/// Where the middle of its feet is if it stands.
pub const GROUND: Point = [265.0, 474.0];

const AHEAD: Point = [1.0, 0.0];
const BEHIND: Point = [-1.0, 0.0];

/// Every piece: where it lies on the sheet, its joint there and in the
/// painting, and the way it points from it.
pub static PIECES: [Piece; 15] = {
    use Part::*;
    [
        piece(Wing, [0, 88, 135, 58], [7, 41], SHOULDER, [-0.6893, -0.7245]),
        piece(Body, [64, 0, 76, 63], [38, 31], MIDDLE, AHEAD),
        piece(Collar, [140, 55, 49, 48], [12, 21], MIDDLE, AHEAD),
        piece(Neck, [140, 0, 34, 55], [5, 42], NAPE, AHEAD),
        piece(Face, [135, 139, 33, 36], [8, 29], THROAT, AHEAD),
        piece(Head, [135, 103, 40, 36], [16, 26], BROW, AHEAD),
        piece(Tail, [85, 175, 58, 32], [4, 18], RUMP, BEHIND),
        piece(Thigh, [143, 175, 47, 24], [10, 12], HIP, [-0.7282, 0.6854]),
        piece(Shank, [0, 232, 43, 14], [2, 7], KNEE, [-0.4138, 0.9104]),
        piece(Foot, [34, 199, 31, 18], [7, 9], ANKLE, [-0.1215, 0.9926]),
        piece(Cape, [0, 146, 85, 33], [4, 13], SADDLE, BEHIND),
        piece(Ribbons, [0, 179, 83, 20], [3, 14], HELMET, [-0.922, -0.3872]),
        piece(Knight, [0, 0, 64, 88], [34, 65], SEAT, AHEAD),
        piece(Lance, [34, 217, 152, 15], [52, 7], GRIP, [0.9481, 0.3179]),
        piece(Hands, [0, 246, 64, 88], [34, 65], SEAT, AHEAD),
    ]
};

const fn piece(
    part: Part,
    [x, y, w, h]: [i32; 4],
    [across, down]: [i32; 2],
    painted: Point,
    way: Point,
) -> Piece {
    Piece {
        part,
        on_the_sheet: Rect::new(x, y, w, h),
        joint: [across as f32, down as f32],
        painted,
        way,
    }
}

impl Part {
    pub fn piece(self) -> &'static Piece {
        &PIECES[self as usize]
    }
}

/// A pixel of the sheet is this many of the painting.
pub const PAINTED: f32 = 1.0 / 0.42;

impl Piece {
    /// The move that lays the piece down with its joint at `joint`. A pixel of
    /// the painting along its bone becomes `way`, and one beside it, on the
    /// right for whoever looks along the bone, becomes `beside`.
    pub fn laid(&self, joint: Point, way: Point, beside: Point) -> Affine {
        let to_the_joint = Affine::carried(self.joint.map(|place| -place));
        to_the_joint.then(Affine {
            right: way.map(|part| part * PAINTED),
            down: beside.map(|part| part * PAINTED),
            corner: joint,
        })
    }

    /// The same for a bone that is as long as it was painted and points along
    /// `way`, but is `girth` times as thick.
    pub fn stout(&self, joint: Point, way: Point, girth: f32) -> Affine {
        self.laid(joint, way, [-way[1] * girth, way[0] * girth])
    }

    /// Where the box has it, but turned so far about its joint.
    pub fn turned(&self, by: f32) -> Affine {
        self.stout(self.painted, self.way, 1.0)
            .then(Affine::turned(self.painted, by))
    }
}

/// The paint of every piece, in the order of `PIECES`.
pub type Pieces = [Surface; PIECES.len()];

/// The pieces as they were painted.
pub struct Sheet {
    /// The jouster on the box.
    pub jouster: Pieces,
    /// The player's own rider, and her gloves.
    pub rider: Surface,
    pub gloves: Surface,
}

impl Sheet {
    pub fn read() -> Sheet {
        let jouster = decode(include_bytes!("../../../art/jouster.webp"));
        let rider = decode(include_bytes!("../../../art/rider.webp"));
        let canvas = Part::Knight.piece().on_the_sheet;
        Sheet {
            jouster: PIECES
                .each_ref()
                .map(|piece| jouster.part(piece.on_the_sheet)),
            rider: rider.part(canvas),
            gloves: rider.part(canvas.moved(canvas.w, 0)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::CLEAR;

    #[test]
    fn the_pieces_lie_on_the_sheet_side_by_side() {
        let sheet = decode(include_bytes!("../../../art/jouster.webp"));
        for (n, Piece { part, on_the_sheet: place, .. }) in
            PIECES.iter().enumerate()
        {
            assert_eq!(place.intersection(sheet.bounds()), *place, "{part:?}");
            assert!(
                PIECES[..n].iter().all(|other| other
                    .on_the_sheet
                    .intersection(*place)
                    .is_empty()),
                "{part:?}"
            );
            assert_eq!(*part as usize, n, "the pieces are kept in this order");
        }
    }

    #[test]
    fn her_gloves_are_her_own_and_nothing_else_of_her() {
        let Sheet { rider, gloves, .. } = Sheet::read();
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
}
