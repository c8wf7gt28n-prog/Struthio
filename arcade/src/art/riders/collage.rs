//! The collage: pieces laid one over another, small and smooth.
//!
//! One pixel of the picture covers two and a half of a piece each way, so every
//! pixel looks at a piece in several places and shows the average of what it
//! sees. Only then does the line of ink go round it all.
use super::pieces::{GROUND, PAINTED, Part, Pieces};
use super::{Picture, REACH};
use crate::gfx::colour::{CLEAR, alpha, mix, over, pack, rgb, scaled, unpack};
use crate::gfx::plane::moved;
use crate::gfx::{Affine, Cutout, Pixel, Rect, Surface};
use std::f32::consts::TAU;
use std::ops::Range;

/// A rider's picture while it is put together.
pub struct Collage<'a> {
    pieces: &'a Pieces,
    picture: Surface,
    /// Where in the picture the middle of a standing bird's feet is.
    feet: (i32, i32),
    /// From the painting to the picture.
    to_size: Affine,
}

/// The night that lies on the far side of a bird.
const NIGHT: Pixel = rgb(0x0A1230);
/// The line around it.
const INK: Pixel = rgb(0x04060F);

/// Where within a pixel a piece is looked at, in sixteenths. No two of these
/// looks are in one column or one row, so that the eight of them smooth an edge
/// that is nearly level or upright better than sixteen on a grid.
const LOOKS: [[u8; 2]; 8] =
    [[1, 7], [3, 13], [5, 3], [7, 9], [9, 15], [11, 5], [13, 11], [15, 1]];

impl Collage<'_> {
    /// A picture with room for a bird in any posture, with `scale` of its
    /// pixels to one of the painting.
    pub fn new(pieces: &Pieces, scale: f32) -> Collage<'_> {
        let [side, up, down] = REACH.map(|far| (far * scale).ceil());
        Collage {
            pieces,
            picture: Surface::new(2 * side as usize, (up + down) as usize),
            feet: (side as i32, up as i32),
            to_size: Affine {
                right: [scale, 0.0],
                down: [0.0, scale],
                corner: moved([side, up], GROUND, -scale),
            },
        }
    }

    /// Lays a piece over the others, where its move takes it in the painting,
    /// with so much of the night on it, of 255.
    pub fn lay(&mut self, piece: (Part, Affine), shade: u32) {
        let stiff = vec![0; self.pieces[piece.0 as usize].width()];
        self.lay_bent(piece, shade, &stiff, 0.0);
    }

    /// Lays a piece of cloth whose loose end swings so many pixels of the
    /// painting to either side, and is so many turns along that swing.
    pub fn lay_cloth(&mut self, cloth: (Part, Affine), size: f32, turn: f32) {
        let columns = self.pieces[cloth.0 as usize].width();
        let most = size / PAINTED;
        let bends = bends(columns, cloth.0.piece().joint[0], most, turn);
        self.lay_bent(cloth, 0, &bends, most);
    }

    /// Lays a piece each of whose columns is moved down by its `bend`, none of
    /// them by more than `most` pixels.
    fn lay_bent(
        &mut self,
        (part, place): (Part, Affine),
        shade: u32,
        bends: &[i64],
        most: f32,
    ) {
        let piece = &self.pieces[part as usize];
        let place = place.then(self.to_size);
        let (w, h) = (piece.width() as f32, piece.height() as f32);
        let corners =
            [[0.0, -most], [w, -most], [0.0, h + most], [w, h + most]];
        let area = Rect::around(&corners.map(|corner| place.of(corner)), 0.0)
            .intersection(self.picture.bounds());
        // Every pixel of the picture is looked for on the piece. A piece seen
        // from its very edge has nothing to show.
        let Some(back) = place.undone() else { return };
        let step = back.right.map(fixed);
        let looks = LOOKS.map(|look| {
            back.way(look.map(|at| f32::from(at) / 16.0)).map(fixed)
        });
        // A row of pixels is followed as far past the edges of the piece as a
        // pixel looks from its corner.
        let reach =
            |axis: usize| back.right[axis].abs() + back.down[axis].abs();
        let (past, below) = (reach(0), reach(1) + most);
        for y in area.y..area.bottom() {
            let start = back.of([area.x as f32, y as f32]);
            let across = crossing(start[0], back.right[0], -past, w + past);
            let down = crossing(start[1], back.right[1], -below, h + below);
            let from = across.start.max(down.start).clamp(0, area.w);
            let to = across.end.min(down.end).clamp(from, area.w);
            let mut at = moved(start, back.right, from as f32).map(fixed);
            let stretch = (area.x + from) as usize..(area.x + to) as usize;
            for pixel in &mut self.picture.row_mut(y as usize)[stretch] {
                let paint = average(piece, bends, at, &looks);
                // More than half of what is looked at is nothing.
                if paint != CLEAR {
                    // The night covers no more than the paint does.
                    let night = scaled(NIGHT, alpha(paint));
                    *pixel = over(*pixel, mix(paint, night, shade));
                }
                at = [at[0] + step[0], at[1] + step[1]];
            }
        }
    }

    /// The picture, with a line of ink around the bird.
    pub fn finished(self) -> Picture {
        let bird = self.picture;
        let mut inked = bird.clone();
        // No bird reaches as far as the edge.
        for y in 1..bird.height() - 1 {
            let [above, beside, below] = [y - 1, y, y + 1].map(|y| bird.row(y));
            let row = inked.row_mut(y);
            for x in 1..bird.width() - 1 {
                let around = [above[x], below[x], beside[x - 1], beside[x + 1]];
                let ink = around.into_iter().map(alpha).max().unwrap_or(0);
                row[x] = over(scaled(INK, ink), row[x]);
            }
        }
        Picture { cutout: Cutout::of(&inked), feet: self.feet }
    }
}

/// A place on a piece is kept in whole numbers, the last so many bits of which
/// are the part of a pixel. They are wide: on a wing that is seen from its very
/// edge, two neighbours in the picture are millions of pixels apart.
const FRACTION: i32 = 16;

fn fixed(place: f32) -> i64 {
    (place * (1 << FRACTION) as f32) as i64
}

/// How far down every column of a cloth is moved, in parts of its pixels. It
/// hangs still at its joint, and the further from it the more it swings, and the
/// later.
fn bends(columns: usize, joint: f32, most: f32, turn: f32) -> Vec<i64> {
    let end = columns as f32 - joint;
    let bend = |column: usize| {
        let along = ((column as f32 - joint) / end).max(0.0);
        let down = most * along * (TAU * (0.7 * along - turn)).sin();
        fixed(down)
    };
    (0..columns).map(bend).collect()
}

/// The average of what these looks see of a piece, in the pixel whose corner is
/// at this place on it.
fn average(
    piece: &Surface,
    bends: &[i64],
    at: [i64; 2],
    looks: &[[i64; 2]],
) -> Pixel {
    let (width, height) = (bends.len() as i64, piece.height() as i64);
    let mut sums = [0; 4];
    for look in looks {
        let column = (at[0] + look[0]) >> FRACTION;
        if !(0..width).contains(&column) {
            continue;
        }
        let bend = bends[column as usize];
        let row = (at[1] + look[1] - bend) >> FRACTION;
        if (0..height).contains(&row) {
            let seen = unpack(piece.at(column as usize, row as usize));
            for (sum, channel) in sums.iter_mut().zip(seen) {
                *sum += u32::from(channel);
            }
        }
    }
    let looks = looks.len() as u32;
    let [red, green, blue, alpha] =
        sums.map(|sum| ((sum + looks / 2) / looks) as u8);
    pack(red, green, blue, alpha)
}

/// The steps from `start`, each `step` long, that lie between `low` and `high`:
/// all there are or none at all, if they are nothing long.
fn crossing(start: f32, step: f32, low: f32, high: f32) -> Range<i32> {
    let (one, other) = ((low - start) / step, (high - start) / step);
    one.min(other).floor() as i32..one.max(other).ceil() as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::riders::{Livery, Pose, Rider};

    #[test]
    fn cloth_hangs_still_at_its_joint_and_swings_at_its_end() {
        let swung = bends(80, 4.0, 5.0, 0.3);
        assert!(swung[..=4].iter().all(|bend| *bend == 0));
        let most = |bends: &[i64]| bends.iter().map(|bend| bend.abs()).max();
        assert!(most(&swung[..20]) < most(&swung[60..]));
        assert_eq!(most(&bends(80, 4.0, 0.0, 0.3)), Some(0));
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
    fn a_piece_seen_from_its_very_edge_keeps_its_paint() {
        const WIDE: usize = 40;
        let board = || Surface::filled(WIDE, WIDE, rgb(0xFFFFFF));
        let pieces: Pieces = std::array::from_fn(|_| board());
        let (flat, painted) = (0.05, (WIDE * WIDE) as f32 * 0.05);
        for degrees in 0..180 {
            let on_edge =
                Affine { right: [1.0, 0.0], down: [0.0, flat], corner: GROUND };
            let turned = on_edge.then(Affine::turned(GROUND, degrees as f32));
            let mut collage = Collage::new(&pieces, 1.0);
            collage.lay((Part::Wing, turned), 0);
            let paint = collage.picture.pixels().iter().map(|at| alpha(*at));
            let seen = paint.sum::<u32>() as f32 / 255.0;
            // Eight looks are a little wrong about an edge that slants.
            assert!(
                (seen - painted).abs() < 0.12 * painted,
                "{seen} pixels of {painted} at {degrees} degrees"
            );
        }
    }

    #[test]
    fn a_piece_pressed_as_flat_as_a_line_leaves_nothing_in_the_picture() {
        let pieces: Pieces =
            std::array::from_fn(|_| Surface::filled(40, 40, rgb(0xFFFFFF)));
        for degrees in 0..180 {
            let line =
                Affine { right: [1.0, 0.0], down: [0.0, 1e-8], corner: GROUND };
            let turned = line.then(Affine::turned(GROUND, degrees as f32));
            let mut collage = Collage::new(&pieces, 1.0);
            collage.lay((Part::Wing, turned), 0);
            let paint = collage.picture.pixels().iter();
            let seen = paint.filter(|pixel| **pixel != CLEAR).count();
            assert_eq!(seen, 0, "pixels of a line at {degrees} degrees");
        }
    }

    #[test]
    fn a_bird_is_drawn_in_a_line_of_ink_and_no_larger_than_it_is() {
        let rider = Rider::of_the_player(&Livery::Player.feathers(), 3.0);
        let bird = rider.picture(Pose::IDLE).cutout.picture();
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
