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
//! let whole = Rect::of(&frame);
//! frame.lay(&arrow, 10, 2, Stamp::OVER.mirrored(true), whole);
//! assert_eq!((frame.at(25, 3), frame.at(10, 3)), (rgb(0xFFC040), BLACK));
//! ```
use super::surface::CLEAR;
use super::{Blend, Pixel, Rect, Stamp, Surface, stamp};
use std::ops::Range;

/// A clear gap narrower than this is cheaper to blend across than to step over.
const NARROWEST_GAP: usize = 8;
/// A solid run shorter than this is blended with the soft edge beside it.
const SHORTEST_SOLID: usize = 16;

/// The paint of a picture, and where on each of its rows it lies.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Cutout {
    width: usize,
    /// Where each row's runs start in `runs`, and one more for the end.
    starts: Vec<u32>,
    runs: Vec<Run>,
    /// The paint of all the runs, one after the other.
    paint: Vec<Pixel>,
}

/// A stretch of one row with paint on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Run {
    /// Where its paint starts in `paint`.
    paint: u32,
    from: u16,
    to: u16,
    /// Nothing beneath it shows through.
    solid: bool,
}

impl Run {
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
    /// If the picture is wider than any frame: 65,535 pixels.
    pub fn of(picture: &Surface) -> Cutout {
        assert!(
            picture.width() <= usize::from(u16::MAX),
            "a cutout is no wider than 65535 pixels"
        );
        let mut cutout = Cutout {
            width: picture.width(),
            starts: vec![0],
            runs: Vec::new(),
            paint: Vec::new(),
        };
        for row in picture.rows() {
            let first = cutout.runs.len();
            outline(row, &mut cutout.runs);
            for run in &mut cutout.runs[first..] {
                run.paint = cutout.paint.len() as u32;
                cutout.paint.extend_from_slice(&row[run.columns()]);
            }
            cutout.starts.push(cutout.runs.len() as u32);
        }
        cutout.runs.shrink_to_fit();
        cutout.paint.shrink_to_fit();
        cutout
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.starts.len() - 1
    }

    /// The rectangle it fills with its top-left corner at (0, 0).
    pub fn bounds(&self) -> Rect {
        Rect::new(0, 0, self.width() as i32, self.height() as i32)
    }

    /// The bytes it takes in memory.
    pub fn bytes(&self) -> usize {
        size_of_val(&*self.paint)
            + size_of_val(&*self.runs)
            + size_of_val(&*self.starts)
    }

    /// The picture it was cut from.
    pub fn picture(&self) -> Surface {
        let mut picture = Surface::new(self.width(), self.height());
        for (y, row) in picture.rows_mut().enumerate() {
            for run in self.runs_of(y) {
                row[run.columns()].copy_from_slice(&self.paint[run.paint()]);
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
        for run in
            &self.runs[self.starts[row] as usize..self.starts[row + 1] as usize]
        {
            brush(
                run.columns().start,
                &model.paint[run.paint()],
                &mut self.paint[run.paint()],
            );
        }
    }

    /// Lays `columns` of one row on `onto`, which is as long as they are many.
    pub fn lay_row(
        &self,
        row: usize,
        columns: Range<usize>,
        how: Stamp,
        onto: &mut [Pixel],
    ) {
        for run in self.runs_of(row) {
            let shown = run.columns().start.max(columns.start)
                ..run.columns().end.min(columns.end);
            if shown.is_empty() {
                continue;
            }
            let from = &self.paint[run.paint()]
                [shown.start - run.columns().start..][..shown.len()];
            let across = if how.mirror {
                columns.end - shown.end
            } else {
                shown.start - columns.start
            };
            // Nothing shows through solid paint, so it may as well take the
            // place of what it is laid over.
            let hides =
                run.solid && how.blend == Blend::Over && how.tint >> 24 == 255;
            let how = if hides {
                Stamp { blend: Blend::Replace, ..how }
            } else {
                how
            };
            stamp::lay(&mut onto[across..][..shown.len()], from, how);
        }
    }

    fn runs_of(&self, row: usize) -> &[Run] {
        &self.runs[self.starts[row] as usize..self.starts[row + 1] as usize]
    }
}

impl Surface {
    /// Lays a cutout with its top-left corner at (`x`, `y`). Only what falls
    /// inside `within` is drawn. A cutout is paint and nothing else: it goes
    /// over what is there or adds its light to it, and cannot clear what lies
    /// around it.
    pub fn lay(
        &mut self,
        cutout: &Cutout,
        x: i32,
        y: i32,
        how: Stamp,
        within: Rect,
    ) {
        debug_assert!(
            how.blend != Blend::Replace,
            "a cutout is laid over what is there, or as light"
        );
        let whole = cutout.bounds().moved(x, y);
        let seen = whole.intersection(within).intersection(Rect::of(self));
        if seen.is_empty() {
            return;
        }
        // A mirrored picture shows its far columns first.
        let first =
            if how.mirror { whole.right() - seen.right() } else { seen.x - x };
        let columns = first as usize..(first + seen.w) as usize;
        for line in seen.y..seen.bottom() {
            let onto = &mut self.row_mut(line as usize)
                [seen.x as usize..seen.right() as usize];
            cutout.lay_row((line - y) as usize, columns.clone(), how, onto);
        }
    }
}

/// Finds the painted runs of one row.
fn outline(row: &[Pixel], runs: &mut Vec<Run>) {
    let first = runs.len();
    let mut from = 0;
    for run in row.chunk_by(|&left, &right| kind(left) == kind(right)) {
        let to = from + run.len();
        let solid = kind(run[0]) == Kind::Solid && run.len() >= SHORTEST_SOLID;
        if kind(run[0]) != Kind::Clear {
            match runs[first..].last_mut() {
                // Soft paint joins the soft paint before it, across a narrow
                // gap if need be.
                Some(last)
                    if !last.solid
                        && !solid
                        && from - usize::from(last.to) < NARROWEST_GAP =>
                {
                    last.to = to as u16;
                }
                _ => runs.push(Run {
                    paint: 0,
                    from: from as u16,
                    to: to as u16,
                    solid,
                }),
            }
        }
        from = to;
    }
}

#[derive(PartialEq, Eq)]
enum Kind {
    Clear,
    Soft,
    Solid,
}

fn kind(pixel: Pixel) -> Kind {
    match pixel {
        CLEAR => Kind::Clear,
        _ if pixel >> 24 == 255 => Kind::Solid,
        _ => Kind::Soft,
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
                    10..=13 => rgba(0x40D6E8, (60 + x * 4) as u8),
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
            for how in [how, how.mirrored(true)] {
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
                    let whole = Rect::of(&laid);
                    laid.lay(&cutout, x, y, how, whole);
                    stamped.stamp(&leaf(), x, y, how);
                    assert!(laid == stamped, "{how:?} at {x}, {y}");
                }
            }
        }
    }

    #[test]
    fn nothing_is_laid_outside_the_window() {
        let cutout = Cutout::of(&Surface::filled(40, 9, WHITE));
        let window = Rect::new(8, 6, 20, 5);
        for how in [
            Stamp::OVER,
            Stamp::OVER.mirrored(true),
            Stamp::LIGHT.mirrored(true),
        ] {
            let mut frame = sky();
            frame.lay(&cutout, 2, 4, how, window);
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
            assert_eq!(cutout.bounds(), Rect::of(&picture));
        }
    }

    #[test]
    fn only_paint_is_kept() {
        let mut dot = Surface::new(300, 300);
        dot.fill(Rect::new(140, 140, 20, 20), WHITE);
        let cutout = Cutout::of(&dot);
        assert_eq!((cutout.paint.len(), cutout.runs.len()), (400, 20));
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
        let runs: Vec<_> = Cutout::of(&row)
            .runs
            .iter()
            .map(|run| (run.from, run.to, run.solid))
            .collect();
        assert_eq!(
            runs,
            [(4, 6, false), (6, 26, true), (26, 31, false)],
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
