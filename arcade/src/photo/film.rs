//! The film behind one pane, and the light that has fallen on it.
//!
//! The light of the lamp is caught in three sizes: the line it draws, to the
//! pixel; a glow around the line; and what spills onto the islands nearby.
use super::soft::Soft;
use crate::gfx::{Point, Rect};
use std::ops::Range;

/// How far the line reaches from its middle, in pixels of a print as wide as
/// the frame.
const LINE: f32 = 1.5;
/// The size of a cell of the glow and of the spill, in the same pixels, and the
/// cells each reaches.
const GLOW_CELL: f32 = 2.0;
const GLOW_REACH: i32 = 7;
const SPILL_CELL: f32 = 8.0;
const SPILL_REACH: i32 = 9;
/// How strong they are beside the line. They are caught once for so many of its
/// points.
const GLOW: f32 = 0.12;
const SPILL: f32 = 0.05;
const SOFT_EVERY: usize = 4;

pub struct Film {
    columns: usize,
    line: Vec<f32>,
    /// How many pixels the line reaches from its middle.
    reach: f32,
    glow: Soft,
    spill: Soft,
    /// How many points of light were caught.
    caught: usize,
}

impl Film {
    /// Film for a pane of a print `scale` times as wide as the frame.
    pub fn new(columns: usize, rows: usize, scale: f32) -> Film {
        let soft = |cell: f32, reach| {
            Soft::new(columns, rows, (cell * scale).round() as usize, reach)
        };
        Film {
            columns,
            line: vec![0.0; columns * rows],
            reach: LINE * scale,
            glow: soft(GLOW_CELL, GLOW_REACH),
            spill: soft(SPILL_CELL, SPILL_REACH),
            caught: 0,
        }
    }

    /// Catches a point of light, and answers which rows it fell on.
    pub fn catch(&mut self, at: Point) -> Range<usize> {
        let (columns, rows) = (self.columns, self.line.len() / self.columns);
        let film = Rect::new(0, 0, columns as i32, rows as i32);
        let near = Rect::around(&[at], self.reach).intersection(film);
        for row in near.y..near.bottom() {
            for column in near.x..near.right() {
                let dx = (column as f32 + 0.5 - at[0]) / self.reach;
                let dy = (row as f32 + 0.5 - at[1]) / self.reach;
                let light = (1.0 - dx * dx - dy * dy).max(0.0);
                let pixel = row as usize * columns + column as usize;
                self.line[pixel] += light * light;
            }
        }
        if self.caught.is_multiple_of(SOFT_EVERY) {
            self.glow.catch(at);
            self.spill.catch(at);
        }
        self.caught += 1;
        let reach = self.spill.reach();
        (at[1] - reach) as usize..((at[1] + reach).ceil() as usize).min(rows)
    }

    /// The light along a row, pixel by pixel: the line with its glow, and what
    /// spills onto the islands.
    pub fn row(&self, row: usize) -> impl Iterator<Item = (f32, f32)> {
        let line = &self.line[row * self.columns..][..self.columns];
        let soft = self.glow.row(row).zip(self.spill.row(row));
        line.iter()
            .zip(soft)
            .map(|(line, (glow, spill))| (line + glow * GLOW, spill * SPILL))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn light_falls_where_it_is_caught_and_fades_around_it() {
        let mut film = Film::new(200, 300, 1.0);
        let rows = film.catch([100.0, 150.0]);
        assert!(
            rows.contains(&80) && rows.contains(&220) && !rows.contains(&40)
        );
        let along: Vec<(f32, f32)> = film.row(150).collect();
        assert_eq!(along.len(), 200);
        let [near, beside, far] = [100, 106, 130].map(|x| along[x].0);
        assert!(
            near > 0.5 && beside > 0.0 && beside < near / 2.0 && far == 0.0
        );
        assert!(
            along[130].1 > 0.0 && along[130].1 < along[100].1,
            "what spills reaches further"
        );
        assert!(
            film.row(40).all(|light| light == (0.0, 0.0)),
            "and no further than was said"
        );
    }

    #[test]
    fn light_at_the_very_edge_stays_on_the_film() {
        let mut film = Film::new(40, 40, 1.4);
        for at in [[0.0, 0.0], [40.0, 40.0], [0.0, 39.9], [39.9, 0.0]] {
            assert!(film.catch(at).end <= 40);
        }
        assert!((0..40).all(|row| film.row(row).count() == 40));
    }
}
