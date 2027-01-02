//! Baking: an island's painting brought, once, to the size the island is drawn
//! at, and given the colours the islands wear in the game.
//!
//! The painting is fitted to its island by the lip, which comes out exactly as
//! wide as the island and on the row that is walked on. Everything else keeps
//! its proportion to that.
//!
//! Every pixel of a bake is the average of the paint under it, so a painting
//! drawn a little smaller or larger than it was painted stays smooth; and the
//! averaging is done on colour multiplied by its alpha, so nothing from the
//! empty sheet around a painting leaks into its edges.
use super::IslandArt;
use super::colours::{LIP_GOLD, Rock};
use super::glow::{runs, shining};
use super::sheet::{CAP_ROWS, GROUND_LOOK, PAINTINGS, Painting};
use crate::gfx::colour::{CLEAR, straight};
use crate::gfx::{Cutout, Pixel, Share, Surface, blend};
use crate::sim::tower::Island;
use crate::view::camera::ACROSS;
use std::ops::Range;

/// The art of an island, from its painting on the sheet.
pub fn bake(sheet: &Surface, island: &Island) -> IslandArt {
    let painting = &PAINTINGS[island.look];
    let paint = sheet.part(painting.area);
    let (across, lip) = fitted_across(painting, island);
    let (down, lip_row) = fitted_down(painting, island);

    let mut picture = Surface::new(across.len(), down.len());
    let (mut cores, mut lava) = (picture.clone(), picture.clone());
    for (y, rows) in down.iter().enumerate() {
        for (x, columns) in across.iter().enumerate() {
            let rock = Rock::of(blend(rows, |row| {
                blend(columns, |column| weighed(paint.at(column, row)))
            }));
            picture.row_mut(y)[x] = rock.paint;
            cores.row_mut(y)[x] = rock.core;
            lava.row_mut(y)[x] = rock.lava;
        }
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

/// What lies under each of `count` pixels in a row, the first starting at
/// `start` and each `step` long, on a line of paint that ends at `end`.
/// Whatever part of a pixel lies off the line has nothing under it.
fn shares(start: f64, step: f64, count: usize, end: usize) -> Vec<Vec<Share>> {
    let under = |pixel: usize| {
        let first = (start + pixel as f64 * step).max(0.0);
        let last = (start + (pixel + 1) as f64 * step).min(end as f64);
        let share = |from: usize| {
            let covered = last.min((from + 1) as f64) - first.max(from as f64);
            Share { from, part: (covered / step) as f32 }
        };
        (first as usize..last.ceil() as usize).map(share).collect()
    };
    (0..count).map(under).collect()
}

/// A pixel of the sheet ready to be averaged: its colour divided back out of
/// its alpha, to the nearest byte, then weighed by it. The old game read the
/// sheet back from a canvas, which rounds the same way, before it baked;
/// reading it so keeps every island the exact colour it was.
fn weighed(pixel: Pixel) -> [f32; 4] {
    let [red, green, blue, alpha] = straight(pixel).map(f32::from);
    [red * alpha, green * alpha, blue * alpha, alpha]
}
