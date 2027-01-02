//! Soft light: caught in coarse cells, each many pixels wide, and smoothed from
//! cell to cell as it is read.
use crate::gfx::plane::length_of;
use crate::gfx::{Point, Rect};

pub struct Soft {
    /// How many pixels wide and high a cell is.
    cell: usize,
    columns: usize,
    light: Vec<f32>,
    /// How many cells a point of light reaches, and what it adds to those
    /// around it, row after row.
    reach: i32,
    puff: Vec<f32>,
}

impl Soft {
    /// Cells of `cell` pixels over `columns` by `rows` pixels, on which a point
    /// of light reaches `reach` cells.
    pub fn new(columns: usize, rows: usize, cell: usize, reach: i32) -> Soft {
        let (columns, rows) = (columns / cell + 2, rows / cell + 2);
        let puff = (-reach..=reach)
            .flat_map(|y| (-reach..=reach).map(move |x| [x as f32, y as f32]))
            .map(|away| length_of(away) / (reach as f32 + 0.5))
            .map(|far| (1.0 - far).max(0.0).powi(2))
            .collect();
        Soft { cell, columns, light: vec![0.0; columns * rows], reach, puff }
    }

    /// Catches a point of light in the cells around the nearest one.
    pub fn catch(&mut self, at: Point) {
        let [x, y] = at.map(|side| (side / self.cell as f32).round() as i32);
        let (columns, rows) = (self.columns, self.light.len() / self.columns);
        let cells = Rect::new(0, 0, columns as i32, rows as i32);
        let side = 2 * self.reach as usize + 1;
        for (row, puff) in (y - self.reach..).zip(self.puff.chunks_exact(side))
        {
            for (column, light) in (x - self.reach..).zip(puff) {
                if cells.contains(column, row) {
                    let cell = row as usize * columns + column as usize;
                    self.light[cell] += light;
                }
            }
        }
    }

    /// How many pixels away from a point there may be some of its light. It is
    /// caught up to half a cell beside itself, and read up to a cell further.
    pub fn reach(&self) -> f32 {
        (self.reach as f32 + 1.5) * self.cell as f32
    }

    /// The light along a row of pixels, smoothed from cell to cell.
    pub fn row(&self, row: usize) -> impl Iterator<Item = f32> {
        let down = (row as f32 + 0.5) / self.cell as f32;
        let (upper, lower) =
            self.light[down as usize * self.columns..].split_at(self.columns);
        let at = move |column: usize| {
            upper[column] + (lower[column] - upper[column]) * down.fract()
        };
        (0..(self.columns - 1) * self.cell).map(move |x| {
            let across = (x as f32 + 0.5) / self.cell as f32;
            let left = at(across as usize);
            left + (at(across as usize + 1) - left) * across.fract()
        })
    }
}
