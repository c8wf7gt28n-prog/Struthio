//! Baking: an island's painting brought, once, to the size the island is drawn
//! at, and given the colours the islands wear in the game.
//!
//! The painting is fitted to its island by the lip, which comes out exactly as
//! wide as the island and on the row that is walked on. Everything else keeps
//! its proportion to that.
//!
//! Every pixel of a bake is the average of the paint under it, so a painting
//! drawn a little smaller or larger than it was painted stays smooth.
use super::IslandArt;
use super::colours::{LIP_GOLD, Rock};
use super::glow::{runs, shining};
use super::sheet::{CAP_ROWS, GROUND_LOOK, PAINTINGS, Painting};
use crate::gfx::colour::CLEAR;
use crate::gfx::{Cutout, Share, Surface, shares};
use crate::sim::tower::Island;
use crate::view::camera::ACROSS;
use std::ops::Range;

/// The art of an island, from its painting on the sheet.
pub fn bake(sheet: &Surface, island: &Island) -> IslandArt {
    let painting = &PAINTINGS[island.look];
    let (across, lip) = fitted_across(painting, island);
    let (down, lip_row) = fitted_down(painting, island);
    let paint = sheet.part(painting.area).fitted(&across, &down);

    let mut picture = Surface::new(paint.width(), paint.height());
    let (mut cores, mut lava) = (picture.clone(), picture.clone());
    for (at, pixel) in paint.pixels().iter().enumerate() {
        let rock = Rock::of(*pixel);
        picture.pixels_mut()[at] = rock.paint;
        cores.pixels_mut()[at] = rock.core;
        lava.pixels_mut()[at] = rock.lava;
    }
    picture.row_mut(lip_row)[lip.clone()].fill(LIP_GOLD);
    for light in [&mut cores, &mut lava] {
        light.row_mut(lip_row)[lip.clone()].fill(CLEAR);
    }
    IslandArt {
        cutout: Cutout::of(&picture),
        offset: [-(lip.start as i64), -(lip_row as i64)],
        glow: runs(&cores),
        lava: runs(&shining(&lava)),
    }
}

/// How wide an island is, in frame pixels.
fn width(island: &Island) -> usize {
    (island.rect[2] * ACROSS) as usize
}

/// So many pixels of an island's painting go to one of its picture.
fn step(painting: &Painting, island: &Island) -> f64 {
    painting.lip.len() as f64 / width(island) as f64
}

/// For every column of an island's picture the columns of its painting that lie
/// under it, and in which of them the lip is.
fn fitted_across(
    painting: &Painting,
    island: &Island,
) -> (Vec<Vec<Share>>, Range<usize>) {
    let (lip, end) = (&painting.lip, painting.area.w as usize);
    let (width, step) = (width(island), step(painting, island));
    // What overhangs the lip on either side, in whole pixels.
    let [left, right] = [lip.start, end - lip.end]
        .map(|overhang| (overhang as f64 / step).ceil() as usize);
    let start = lip.start as f64 - left as f64 * step;
    let mut columns = shares(start, step, left + width + right, end);
    if island.mirror {
        columns.reverse();
        return (columns, right..right + width);
    }
    (columns, left..left + width)
}

/// An island's cap is this many frame pixels thick, however large the island
/// is.
const CAP: usize = 21;
/// The ground hangs this many frame pixels down into the lava, which is a
/// little less than it is painted.
const GROUND_DEPTH: usize = 114;

/// The same for every row, and which of them is walked on.
fn fitted_down(
    painting: &Painting,
    island: &Island,
) -> (Vec<Vec<Share>>, usize) {
    let (lip_row, end) = (painting.lip_row, painting.area.h as usize);
    let step = step(painting, island);
    let fitted = |rows: usize| (rows as f64 / step).round() as usize;
    let above = fitted(lip_row);
    let depth = if island.look == GROUND_LOOK {
        GROUND_DEPTH
    } else {
        fitted(end - lip_row)
    };
    let body = lip_row + CAP_ROWS;
    let bands =
        [(0..lip_row, above), (lip_row..body, CAP), (body..end, depth - CAP)];
    let rows = bands.into_iter().flat_map(|(painted, rows)| {
        let step = painted.len() as f64 / rows as f64;
        shares(painted.start as f64, step, rows, painted.end)
    });
    (rows.collect(), above)
}
