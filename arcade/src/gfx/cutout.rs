//! Cutouts: pictures cut out along their outline.
//!
//! Most of a sprite is either solid paint or not there at all, and only its
//! edges are soft. A cutout notes which is which, row by row, once, and keeps
//! nothing but the paint: laying it down then copies what is solid, blends the
//! soft edges and never looks at the rest. It comes out pixel for pixel as if
//! the whole picture were stamped.
//!
//! ```
//! use struthio::gfx::colour::{BLACK, rgb};
//! use struthio::gfx::{Cutout, Rect, Stamp, Surface};
//!
//! let mut arrow = Surface::new(16, 4);
//! arrow.fill(Rect::new(0, 1, 9, 2), rgb(0xFFC040));
//! let arrow = Cutout::of(&arrow);
//!
//! let mut frame = Surface::filled(32, 8, BLACK);
//! frame.lay(&arrow, (10, 2), Stamp::OVER.mirrored());
//! assert_eq!((frame.at(25, 3), frame.at(10, 3)), (rgb(0xFFC040), BLACK));
//! ```
use super::colour::{CLEAR, alpha};
use super::{Pixel, Rect, Stamp, Surface};
use std::ops::Range;

/// The paint of a picture, and where on each of its rows it lies.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Cutout {
    width: usize,
    /// Where each row's stretches start in `stretches`, and one more for the
    /// end.
    starts: Vec<u32>,
    stretches: Vec<Stretch>,
    /// The paint of all the stretches, one after the other.
    paint: Vec<Pixel>,
}

/// A stretch of one row with paint on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Stretch {
    /// Where its paint starts in `paint`.
    paint: u32,
    from: u16,
    to: u16,
    cover: Cover,
}

/// How paint covers what lies beneath it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cover {
    Soft,
    Solid,
}

impl Stretch {
    fn columns(self) -> Range<usize> {
        usize::from(self.from)..usize::from(self.to)
    }

    fn paint(self) -> Range<usize> {
        self.paint as usize..self.paint as usize + self.columns().len()
    }
}

impl Cutout {
    /// Cuts a picture out along its outline.
    ///
    /// # Panics
    /// If the picture is more than 65,535 pixels wide.
    pub fn of(picture: &Surface) -> Cutout {
        assert!(
            picture.width() <= usize::from(u16::MAX),
            "a cutout is no wider than 65535 pixels"
        );
        let mut cutout = Cutout {
            width: picture.width(),
            starts: vec![0],
            stretches: Vec::new(),
            paint: Vec::new(),
        };
        for row in picture.rows() {
            for (columns, cover) in cut(row) {
                cutout.stretches.push(Stretch {
                    paint: cutout.paint.len() as u32,
                    from: columns.start as u16,
                    to: columns.end as u16,
                    cover,
                });
                cutout.paint.extend_from_slice(&row[columns]);
            }
            cutout.starts.push(cutout.stretches.len() as u32);
        }
        cutout.stretches.shrink_to_fit();
        cutout.paint.shrink_to_fit();
        cutout
    }
}

/// A clear gap narrower than this is cheaper to blend across than to step over.
const NARROWEST_GAP: usize = 8;
/// A solid stretch shorter than this is blended with the soft edge beside it.
const SHORTEST_SOLID: usize = 16;

/// Cuts one row: the columns of each stretch of it that has paint on it, and
/// how that covers them.
fn cut(row: &[Pixel]) -> Vec<(Range<usize>, Cover)> {
    let mut stretches: Vec<(Range<usize>, Cover)> = Vec::new();
    let mut from = 0;
    for alike in row.chunk_by(|a, b| cover_of(*a) == cover_of(*b)) {
        let columns = from..from + alike.len();
        from = columns.end;
        let cover = match cover_of(alike[0]) {
            None => continue,
            Some(Cover::Solid) if alike.len() >= SHORTEST_SOLID => Cover::Solid,
            Some(_) => Cover::Soft,
        };
        // Soft paint joins the soft paint before it, across a narrow gap if
        // need be.
        if cover == Cover::Soft
            && let Some((last, Cover::Soft)) = stretches.last_mut()
            && columns.start - last.end < NARROWEST_GAP
        {
            last.end = columns.end;
        } else {
            stretches.push((columns, cover));
        }
    }
    stretches
}

/// How a pixel covers what lies beneath it, if there is any paint in it.
fn cover_of(pixel: Pixel) -> Option<Cover> {
    match pixel {
        CLEAR => None,
        _ if alpha(pixel) == 255 => Some(Cover::Solid),
        _ => Some(Cover::Soft),
    }
}

impl Cutout {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.starts.len() - 1
    }

    /// The whole of it, as a rectangle with its top-left corner at (0, 0).
    pub fn bounds(&self) -> Rect {
        Rect::new(0, 0, self.width() as i32, self.height() as i32)
    }

    /// The bytes it takes in memory.
    pub fn bytes(&self) -> usize {
        size_of_val(&*self.paint)
            + size_of_val(&*self.stretches)
            + size_of_val(&*self.starts)
    }

    /// The picture it was cut from.
    pub fn picture(&self) -> Surface {
        let mut picture = Surface::new(self.width(), self.height());
        for (y, row) in picture.rows_mut().enumerate() {
            for stretch in self.stretches_of(y) {
                row[stretch.columns()]
                    .copy_from_slice(&self.paint[stretch.paint()]);
            }
        }
        picture
    }

    /// Paints one row anew after the same row of `model`, the cutout this one
    /// is a copy of. The brush is given each painted stretch: the column it
    /// starts in, its paint on the model, and its paint here, of which it may
    /// change any colour but no alpha, for the outline stays as it was found.
    pub fn repaint(
        &mut self,
        row: usize,
        model: &Cutout,
        mut brush: impl FnMut(usize, &[Pixel], &mut [Pixel]),
    ) {
        for stretch in model.stretches_of(row) {
            brush(
                stretch.columns().start,
                &model.paint[stretch.paint()],
                &mut self.paint[stretch.paint()],
            );
        }
    }

    /// The stretches of one of its rows that have paint on them: the column
    /// each begins in, and its paint.
    pub fn stretches(
        &self,
        row: usize,
    ) -> impl Iterator<Item = (usize, &[Pixel])> {
        self.stretches_of(row).iter().map(|stretch| {
            (stretch.columns().start, &self.paint[stretch.paint()])
        })
    }

    /// Lays one of its rows over another, as far as that goes.
    pub fn lay_row(&self, row: usize, onto: &mut [Pixel]) {
        self.lay_row_at(row, 0, Stamp::OVER, onto);
    }

    /// Lays one of its rows on a run of another, beginning at column `at` of
    /// that.
    fn lay_row_at(&self, row: usize, at: i32, how: Stamp, run: &mut [Pixel]) {
        for stretch in self.stretches_of(row) {
            let columns = stretch.columns();
            let from = if how.mirror {
                // As far from the left as it ends from the right.
                self.width - columns.end
            } else {
                columns.start
            };
            let how = match stretch.cover {
                Cover::Solid => how.of_solid_paint(),
                Cover::Soft => how,
            };
            how.lay(&self.paint[stretch.paint()], at + from as i32, run);
        }
    }

    fn stretches_of(&self, row: usize) -> &[Stretch] {
        let [start, end] = [self.starts[row], self.starts[row + 1]];
        &self.stretches[start as usize..end as usize]
    }
}

impl Surface {
    /// Lays a cutout with its top-left corner at (`x`, `y`). Whatever falls
    /// outside this surface is not drawn. A cutout is paint and nothing else:
    /// it may go over what is there or add its light to it, but it clears
    /// nothing around itself.
    pub fn lay(&mut self, cutout: &Cutout, (x, y): (i32, i32), how: Stamp) {
        let place = cutout.bounds().moved(x, y);
        for ((left, row), run) in self.runs_within(place) {
            cutout.lay_row_at((row - y) as usize, x - left, how, run);
        }
    }

    /// Lays a cutout with its middle at (`x`, `y`).
    pub fn lay_centred(
        &mut self,
        cutout: &Cutout,
        (x, y): (i32, i32),
        how: Stamp,
    ) {
        let (right, down) = cutout.bounds().middle();
        self.lay(cutout, (x - right, y - down), how);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{WHITE, rgb, rgba};

    /// A picture with every kind of run in it: bare rows, thin and thick paint,
    /// soft edges, narrow gaps.
    fn leaf() -> Surface {
        let mut leaf = Surface::new(40, 9);
        for (y, row) in leaf.rows_mut().enumerate().skip(1) {
            for (x, pixel) in row.iter_mut().enumerate() {
                *pixel = match (x * 7 + y * 13) % 40 {
                    0..=9 => CLEAR,
                    10..=13 => rgba(0x40D6E8, (60 + x * 4) as u32),
                    14..=16 => rgb(0xE4141C),
                    _ if (x / 5 + y) % 3 == 0 => CLEAR,
                    _ => rgb((x * 5) as u32 | (y as u32) << 12),
                };
            }
        }
        leaf.fill(Rect::new(4, 7, 30, 1), rgb(0xFFC040));
        leaf
    }

    fn sky() -> Surface {
        let mut sky = Surface::new(64, 20);
        sky.shade(Rect::new(0, 0, 64, 20), rgb(0x102040), rgb(0xA06030));
        sky
    }

    #[test]
    fn a_cutout_is_laid_exactly_as_its_picture_is_stamped() {
        let cutout = Cutout::of(&leaf());
        let dyed = Stamp::OVER.tinted(0xFFC040, 255);
        for how in [
            Stamp::OVER,
            dyed,
            Stamp::OVER.faded(90),
            Stamp::LIGHT.tinted(0x9FE8FF, 190),
        ] {
            for how in [how, how.mirrored()] {
                for (x, y) in [
                    (3, 5),
                    (-13, -4),
                    (50, 14),
                    (0, 0),
                    (-39, 3),
                    (63, 19),
                    (-90, 0),
                    (0, 99),
                ] {
                    let (mut laid, mut stamped) = (sky(), sky());
                    laid.lay(&cutout, (x, y), how);
                    stamped.stamp(&leaf(), (x, y), how);
                    assert!(laid == stamped, "{how:?} at {x}, {y}");
                }
            }
        }
    }

    #[test]
    fn nothing_is_laid_outside_its_place() {
        let cutout = Cutout::of(&Surface::filled(20, 5, WHITE));
        let window = Rect::new(8, 6, 20, 5);
        for how in
            [Stamp::OVER, Stamp::OVER.mirrored(), Stamp::LIGHT.mirrored()]
        {
            let mut frame = sky();
            frame.lay(&cutout, (8, 6), how);
            for (y, row) in frame.rows().enumerate() {
                for (x, pixel) in row.iter().enumerate() {
                    assert_eq!(
                        *pixel == WHITE,
                        window.contains(x as i32, y as i32),
                        "{how:?} at {x}, {y}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_picture_is_there_again_whenever_it_is_wanted() {
        for picture in [leaf(), sky(), Surface::new(12, 3), Surface::new(0, 0)]
        {
            let cutout = Cutout::of(&picture);
            assert_eq!(cutout.picture(), picture);
            assert_eq!(cutout.bounds(), picture.bounds());
        }
    }

    #[test]
    fn only_paint_is_kept() {
        let mut dot = Surface::new(300, 300);
        dot.fill(Rect::new(140, 140, 20, 20), WHITE);
        let cutout = Cutout::of(&dot);
        assert_eq!((cutout.paint.len(), cutout.stretches.len()), (400, 20));
        assert!(cutout.bytes() < 4000, "{} bytes", cutout.bytes());
        assert_eq!(Cutout::of(&Surface::new(300, 300)).paint, []);
    }

    #[test]
    fn solid_paint_is_kept_apart_from_its_soft_edges() {
        let mut row = Surface::new(40, 1);
        row.fill(Rect::new(4, 0, 2, 1), rgba(0xFFFFFF, 90));
        row.fill(Rect::new(6, 0, 20, 1), rgb(0xFFFFFF));
        row.fill(Rect::new(26, 0, 2, 1), rgba(0xFFFFFF, 90));
        row.fill(Rect::new(30, 0, 1, 1), rgb(0xFFFFFF));
        let stretches: Vec<_> = Cutout::of(&row)
            .stretches
            .iter()
            .map(|stretch| (stretch.from, stretch.to, stretch.cover))
            .collect();
        assert_eq!(
            stretches,
            [(4, 6, Cover::Soft), (6, 26, Cover::Solid), (26, 31, Cover::Soft)],
            "a speck of solid joins the edge beside it"
        );
    }

    #[test]
    fn repainting_a_row_reaches_all_of_its_paint_and_nothing_else() {
        const FRESH: Pixel = rgb(0x40D6E8);
        let model = Cutout::of(&leaf());
        let mut cutout = model.clone();
        cutout.repaint(4, &model, |from, before, paint| {
            for (at, (pixel, before)) in
                paint.iter_mut().zip(before).enumerate()
            {
                assert_eq!(
                    *before,
                    leaf().at(from + at, 4),
                    "the brush is told where it is"
                );
                if *before >> 24 == 255 {
                    *pixel = FRESH;
                }
            }
        });
        for (y, (row, before)) in
            cutout.picture().rows().zip(leaf().rows()).enumerate()
        {
            let painted = |pixel: Pixel| {
                if y == 4 && pixel >> 24 == 255 { FRESH } else { pixel }
            };
            assert!(
                row.iter()
                    .zip(before)
                    .all(|(now, before)| *now == painted(*before)),
                "row {y}"
            );
        }
    }
}
