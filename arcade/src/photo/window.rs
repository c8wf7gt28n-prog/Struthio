//! The window of the box, and what of the tower is seen through each of its three panes.
use crate::art::islands::Islands;
use crate::gfx::colour::{mix, rgb};
use crate::gfx::{Pixel, Rect, Stamp, Surface};
use crate::sim::tower::{ISLANDS, TOP_Y};
use std::ops::Range;

/// The panes, from the foot of the tower to its summit.
pub const PANES: usize = 3;

/// Where the painting was on the box, in pixels of a box 768 wide, and how round its corners are.
const AREA: Rect = Rect::new(60, 307, 650, 759);
const CORNER: f32 = 31.0;
/// The gold bars between the panes.
const BAR: i32 = 4;
const PANE_WIDTH: i32 = (AREA.w - (PANES as i32 - 1) * BAR) / PANES as i32;

/// The world is this wide, in its own pixels, and the tower ends this far down.
const WORLD_WIDTH: f32 = 256.0;
const FOOT_Y: f32 = 360.0;
/// Frame pixels to a pixel of the world, across and down.
const ACROSS: f32 = 3.0;
/// A bird never gets this far, in pixels of the world, between two places on its path: it was put there.
const CARRIED: f32 = 24.0;
/// Light is caught this often along a path, in pixels of the print.
const STRIDE: f32 = 0.7;

pub struct Window {
    pub area: Rect,
    detail: usize,
}

impl Window {
    /// The window of a box `768 * detail` pixels wide.
    pub fn of(detail: usize) -> Window {
        let by = detail as i32;
        Window { area: Rect::new(AREA.x * by, AREA.y * by, AREA.w * by, AREA.h * by), detail }
    }

    pub fn pane_columns(&self) -> usize {
        PANE_WIDTH as usize * self.detail
    }

    pub fn pane_rows(&self) -> usize {
        self.area.h as usize
    }

    /// Where a pane is on the box.
    pub fn pane(&self, number: usize) -> Rect {
        let step = (PANE_WIDTH + BAR) * self.detail as i32;
        Rect::new(self.area.x + number as i32 * step, self.area.y, self.pane_columns() as i32, self.area.h)
    }

    /// The columns of a pane's row that the round corners of the window leave to be seen.
    pub fn shown(&self, pane: usize, row: usize) -> Range<usize> {
        let corner = CORNER * self.detail as f32;
        let from_edge = (row as f32 + 0.5).min(self.area.h as f32 - row as f32 - 0.5);
        let hidden = if from_edge < corner {
            let up = corner - from_edge;
            (corner - (corner * corner - up * up).sqrt()).round() as usize
        } else {
            0
        };
        let left = if pane == 0 { hidden } else { 0 };
        let right = if pane == PANES - 1 { hidden } else { 0 };
        left..self.pane_columns() - right
    }

    /// Where a place in the world, in its own pixels, is seen: through which pane, and where on it.
    pub fn place(&self, [x, y]: [f32; 2]) -> Option<(usize, [f32; 2])> {
        let climbed = (FOOT_Y - y) / (FOOT_Y - TOP_Y as f32) * PANES as f32;
        let across = x.rem_euclid(WORLD_WIDTH) / WORLD_WIDTH * self.pane_columns() as f32;
        (0.0..PANES as f32)
            .contains(&climbed)
            .then(|| (climbed as usize, [across, (1.0 - climbed.fract()) * self.pane_rows() as f32]))
    }

    /// Follows a bird from one place on its path to the next, and gives every place its light is caught on the way.
    pub fn fly(&self, from: [f32; 2], to: [f32; 2], mut caught: impl FnMut(usize, [f32; 2])) {
        // The world wraps: the bird went the shorter way round.
        let dx = (to[0] - from[0] + WORLD_WIDTH * 1.5).rem_euclid(WORLD_WIDTH) - WORLD_WIDTH / 2.0;
        let dy = to[1] - from[1];
        if (dx, dy) == (0.0, 0.0) || dx.abs().max(dy.abs()) > CARRIED {
            return;
        }
        let scale = [
            self.pane_columns() as f32 / WORLD_WIDTH,
            (PANES * self.pane_rows()) as f32 / (FOOT_Y - TOP_Y as f32),
        ];
        let length = (dx * scale[0]).hypot(dy * scale[1]);
        let steps = (length / STRIDE).ceil().max(1.0);
        for step in 0..steps as usize {
            let share = step as f32 / steps;
            if let Some((pane, at)) = self.place([from[0] + dx * share, from[1] + dy * share]) {
                caught(pane, at);
            }
        }
    }

    /// The islands seen through a pane, at rest, on a clear ground.
    pub fn islands_of(&self, pane: usize, islands: &Islands) -> Surface {
        let mut seen = Surface::new(self.pane_columns(), self.pane_rows());
        let scale = self.pane_columns() as f32 / (WORLD_WIDTH * ACROSS);
        let rows_a_pixel = (PANES * self.pane_rows()) as f32 / (FOOT_Y - TOP_Y as f32);
        let top_of_pane = FOOT_Y - (FOOT_Y - TOP_Y as f32) * (pane + 1) as f32 / PANES as f32;
        for (number, island) in ISLANDS.iter().enumerate() {
            let art = islands.art(number);
            let [x, y, ..] = island.rect.map(|side| side as f32);
            let top = ((y - top_of_pane) * rows_a_pixel + art.offset[1] as f32 * scale).round() as i32;
            let (width, height) = (art.picture().width() as f32 * scale, art.picture().height() as f32 * scale);
            if top >= self.area.h || top + (height as i32) < 0 {
                continue;
            }
            let picture = art.picture().resized(width.round().max(1.0) as usize, height.round().max(1.0) as usize);
            let left = ((x * ACROSS + art.offset[0] as f32) * scale).round() as i32;
            let around = self.pane_columns() as i32;
            for left in [left - around, left, left + around] {
                seen.stamp(&picture, left, top, Stamp::OVER);
            }
        }
        seen
    }

    /// Draws the gold bars between the panes.
    pub fn draw_bars(&self, print: &mut Surface) {
        const SHADES: [Pixel; 4] = [rgb(0x3A2A08), rgb(0xFFD95A), rgb(0xC98F14), rgb(0x2A1C04)];
        for number in 1..PANES {
            let left = self.pane(number).x - BAR * self.detail as i32;
            for (n, shade) in SHADES.into_iter().enumerate() {
                let x = left + (n * self.detail) as i32;
                print.fill(Rect::new(x, self.area.y, self.detail as i32, self.area.h), mix(shade, shade, 0));
            }
        }
    }
}
