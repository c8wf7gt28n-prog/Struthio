//! Cutouts: pictures that know their own outline.
//!
//! Most of a sprite is either solid paint or not there at all, and only its
//! edges are soft. A cutout notes which is which, row by row, once: laying it
//! down then copies the solid paint, blends the soft edges and never looks at
//! the rest. It comes out pixel for pixel as `Stamp::OVER` would.
//!
//! ```
//! use struthio::gfx::colour::{BLACK, rgb};
//! use struthio::gfx::{Cutout, Rect, Stamp, Surface};
//!
//! let mut arrow = Surface::new(16, 4);
//! arrow.fill(Rect::new(0, 1, 9, 2), rgb(0xFFC040));
//! let arrow = Cutout::of(arrow);
//!
//! let mut frame = Surface::filled(32, 8, BLACK);
//! let whole = Rect::of(&frame);
//! frame.lay(&arrow, 10, 2, Stamp::OVER.mirrored(true), whole);
//! assert_eq!((frame.at(25, 3), frame.at(10, 3)), (rgb(0xFFC040), BLACK));
//! ```
use super::colour::{WHITE, over};
use super::surface::CLEAR;
use super::{Blend, Pixel, Rect, Stamp, Surface};
use std::ops::Range;

/// A clear gap narrower than this is cheaper to blend across than to step over.
const NARROWEST_GAP: usize = 8;
/// A solid run shorter than this is blended with the soft edge beside it.
const SHORTEST_SOLID: usize = 16;

/// A picture, and where on each of its rows there is paint.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Cutout {
    picture: Surface,
    /// Where each row's runs start in `runs`, and one more for the end.
    starts: Vec<u32>,
    runs: Vec<Run>,
}

/// A stretch of one row with paint on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Run {
    from: u16,
    to: u16,
    /// Nothing beneath it shows through.
    solid: bool,
}

impl Cutout {
    /// Finds the outline of a picture.
    ///
    /// # Panics
    /// If the picture is wider than any frame: 65,535 pixels.
    pub fn of(picture: Surface) -> Cutout {
        assert!(picture.width() <= usize::from(u16::MAX), "a cutout is no wider than 65535 pixels");
        let mut cutout = Cutout { starts: vec![0], runs: Vec::new(), picture: Surface::new(0, 0) };
        for row in picture.rows() {
            outline(row, &mut cutout.runs);
            cutout.starts.push(cutout.runs.len() as u32);
        }
        cutout.picture = picture;
        cutout
    }

    pub fn picture(&self) -> &Surface {
        &self.picture
    }

    /// Paints one row anew where there is paint on it. The brush is given each painted stretch, and the column it
    /// starts in. It may change any colour but no alpha: the outline stays as it was found.
    pub fn repaint(&mut self, row: usize, mut brush: impl FnMut(usize, &mut [Pixel])) {
        let paint = self.picture.row_mut(row);
        for run in &self.runs[self.starts[row] as usize..self.starts[row + 1] as usize] {
            brush(usize::from(run.from), &mut paint[usize::from(run.from)..usize::from(run.to)]);
        }
    }

    /// Lays `columns` of one row over `onto`, which is as long as they are many.
    pub fn lay_row(&self, row: usize, columns: Range<usize>, mirrored: bool, onto: &mut [Pixel]) {
        let paint = self.picture.row(row);
        for run in &self.runs[self.starts[row] as usize..self.starts[row + 1] as usize] {
            let shown = usize::from(run.from).max(columns.start)..usize::from(run.to).min(columns.end);
            if shown.is_empty() {
                continue;
            }
            let from = &paint[shown.clone()];
            let across = if mirrored { columns.end - shown.end } else { shown.start - columns.start };
            let onto = &mut onto[across..][..shown.len()];
            match (run.solid, mirrored) {
                (true, false) => onto.copy_from_slice(from),
                (true, true) => onto.iter_mut().zip(from.iter().rev()).for_each(|(under, paint)| *under = *paint),
                (false, false) => blend(onto, from.iter()),
                (false, true) => blend(onto, from.iter().rev()),
            }
        }
    }
}

impl Surface {
    /// Stamps a cutout with its top-left corner at (`x`, `y`). Only what falls inside `within` is drawn.
    pub fn lay(&mut self, cutout: &Cutout, x: i32, y: i32, how: Stamp, within: Rect) {
        let whole = Rect::of(&cutout.picture).moved(x, y);
        let seen = whole.intersection(within).intersection(Rect::of(self));
        if seen.is_empty() {
            return;
        }
        // A mirrored picture shows its far columns first.
        let first = if how.mirror { whole.right() - seen.right() } else { seen.x - x };
        if (how.blend, how.tint) != (Blend::Over, WHITE) {
            let part = Rect::new(first, seen.y - y, seen.w, seen.h);
            return self.stamp_part(&cutout.picture, part, seen.x, seen.y, how);
        }
        let columns = first as usize..(first + seen.w) as usize;
        for line in seen.y..seen.bottom() {
            let onto = &mut self.row_mut(line as usize)[seen.x as usize..seen.right() as usize];
            cutout.lay_row((line - y) as usize, columns.clone(), how.mirror, onto);
        }
    }
}

fn blend<'a>(onto: &mut [Pixel], from: impl Iterator<Item = &'a Pixel>) {
    onto.iter_mut().zip(from).for_each(|(under, paint)| *under = over(*under, *paint));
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
                // Soft paint joins the soft paint before it, across a narrow gap if need be.
                Some(last) if !last.solid && !solid && from - usize::from(last.to) < NARROWEST_GAP => {
                    last.to = to as u16;
                }
                _ => runs.push(Run { from: from as u16, to: to as u16, solid }),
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
    use crate::gfx::Stamp;
    use crate::gfx::colour::{rgb, rgba};

    /// A picture with every kind of run in it: bare rows, thin and thick paint, soft edges, narrow gaps.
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
        let cutout = Cutout::of(leaf());
        for how in [Stamp::OVER, Stamp::OVER.faded(90), Stamp::LIGHT.tinted(0x9FE8FF, 190), Stamp::REPLACE] {
            for how in [how, how.mirrored(true)] {
                for (x, y) in [(3, 5), (-13, -4), (50, 14), (0, 0), (-39, 3), (63, 19), (-90, 0), (0, 99)] {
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
        let cutout = Cutout::of(Surface::filled(40, 9, WHITE));
        let window = Rect::new(8, 6, 20, 5);
        for how in [Stamp::OVER, Stamp::OVER.mirrored(true), Stamp::LIGHT.mirrored(true)] {
            let mut frame = sky();
            frame.lay(&cutout, 2, 4, how, window);
            for (y, row) in frame.rows().enumerate() {
                for (x, pixel) in row.iter().enumerate() {
                    assert_eq!(*pixel == WHITE, window.contains(x as i32, y as i32), "{how:?} at {x}, {y}");
                }
            }
        }
    }

    #[test]
    fn a_picture_with_nothing_on_it_has_no_runs() {
        let empty = Cutout::of(Surface::new(12, 3));
        assert!(empty.runs.is_empty() && empty.starts == [0; 4]);
        assert!(Cutout::of(Surface::new(0, 0)).runs.is_empty());
    }

    #[test]
    fn solid_paint_is_kept_apart_from_its_soft_edges() {
        let mut row = Surface::new(40, 1);
        row.fill(Rect::new(4, 0, 2, 1), rgba(0xFFFFFF, 90));
        row.fill(Rect::new(6, 0, 20, 1), rgb(0xFFFFFF));
        row.fill(Rect::new(26, 0, 2, 1), rgba(0xFFFFFF, 90));
        row.fill(Rect::new(30, 0, 1, 1), rgb(0xFFFFFF));
        let runs: Vec<_> = Cutout::of(row).runs.iter().map(|run| (run.from, run.to, run.solid)).collect();
        assert_eq!(runs, [(4, 6, false), (6, 26, true), (26, 31, false)], "a speck of solid joins the edge beside it");
    }

    #[test]
    fn repainting_a_row_reaches_all_of_its_paint_and_nothing_else() {
        const FRESH: Pixel = rgb(0x40D6E8);
        let mut cutout = Cutout::of(leaf());
        cutout.repaint(4, |from, paint| {
            for (at, pixel) in paint.iter_mut().enumerate() {
                assert_eq!(*pixel, leaf().at(from + at, 4), "the brush is told where it is");
                if *pixel >> 24 == 255 {
                    *pixel = FRESH;
                }
            }
        });
        for (y, (row, before)) in cutout.picture().rows().zip(leaf().rows()).enumerate() {
            let painted = |pixel: Pixel| if y == 4 && pixel >> 24 == 255 { FRESH } else { pixel };
            assert!(row.iter().zip(before).all(|(now, before)| *now == painted(*before)), "row {y}");
        }
    }
}
