//! The film behind one pane: the light that has fallen on it, and what colour
//! it comes out.
//!
//! The light of the lamp is caught in three sizes: the line it draws, to the
//! pixel; a glow around the line; and what spills onto the islands nearby. The
//! two soft ones are caught in coarse cells, and smoothed as they are read.
use crate::gfx::Pixel;
use crate::gfx::colour::{BLACK, WHITE, mix};
use crate::ui::theme::Theme;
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
/// The soft lights are caught once for so many of the line's, and the glow is
/// this strong beside it.
const SOFT_EVERY: usize = 4;
const GLOW: f32 = 0.12;

pub struct Film {
    columns: usize,
    line: Vec<f32>,
    reach: f32,
    glow: Soft,
    spill: Soft,
    caught: usize,
}

impl Film {
    /// Film for a pane of a print `scale` times as wide as the frame.
    pub fn new(columns: usize, rows: usize, scale: f32) -> Film {
        let soft = |cell: f32, reach| {
            Soft::new(
                columns,
                rows,
                (cell * scale).round().max(1.0) as usize,
                reach,
            )
        };
        Film {
            columns,
            line: vec![0.0; columns * rows],
            reach: (LINE * scale).max(1.0),
            glow: soft(GLOW_CELL, GLOW_REACH),
            spill: soft(SPILL_CELL, SPILL_REACH),
            caught: 0,
        }
    }

    /// Catches a point of light, and answers which rows it fell on.
    pub fn catch(&mut self, at: [f32; 2]) -> Range<usize> {
        let (rows, reach) = (self.line.len() / self.columns, self.reach);
        let [across, down] =
            [(at[0], self.columns), (at[1], rows)].map(|(middle, end)| {
                let first = (middle - 0.5 - reach).ceil().max(0.0) as usize;
                let last = (middle - 0.5 + reach).floor().min(end as f32 - 1.0)
                    as usize;
                (first..last + 1)
                    .map(move |n| (n, (n as f32 + 0.5 - middle) / reach))
            });
        for (row, dy) in down {
            for (column, dx) in across.clone() {
                let near = (1.0 - dx * dx - dy * dy).max(0.0);
                self.line[row * self.columns + column] += near * near;
            }
        }
        if self.caught.is_multiple_of(SOFT_EVERY) {
            self.glow.catch(at);
            self.spill.catch(at);
        }
        self.caught += 1;
        // The point goes to the nearest cell, half of one away at most, and the
        // last cell it reaches is read a cell beyond.
        let reach = (SPILL_REACH as f32 + 1.5) * self.spill.cell as f32;
        (at[1] - reach).max(0.0) as usize
            ..((at[1] + reach).ceil() as usize).min(rows)
    }

    /// The light along a row, pixel by pixel: the line with its glow, and what
    /// spills onto the islands.
    pub fn row(&self, row: usize) -> impl Iterator<Item = (f32, f32)> {
        let line = &self.line[row * self.columns..][..self.columns];
        let soft = self.glow.row(row).zip(self.spill.row(row));
        line.iter()
            .zip(soft)
            .map(|(line, (glow, spill))| (line + glow * GLOW, spill))
    }
}

/// Light caught in cells, each many pixels wide.
pub struct Soft {
    cell: usize,
    columns: usize,
    light: Vec<f32>,
    reach: i32,
    /// What a point of light adds to the cells around it, row after row.
    puff: Vec<f32>,
}

impl Soft {
    /// Cells of `cell` pixels over `columns` by `rows` pixels, on which a point
    /// of light reaches `reach` cells.
    pub fn new(columns: usize, rows: usize, cell: usize, reach: i32) -> Soft {
        let (columns, rows) = (columns / cell + 2, rows / cell + 2);
        let puff = (-reach..=reach)
            .flat_map(|y| {
                (-reach..=reach).map(move |x| {
                    (x as f32).hypot(y as f32) / (reach as f32 + 0.5)
                })
            })
            .map(|far| (1.0 - far).max(0.0).powi(2))
            .collect();
        Soft { cell, columns, light: vec![0.0; columns * rows], reach, puff }
    }

    pub fn catch(&mut self, at: [f32; 2]) {
        let [x, y] = at.map(|side| (side / self.cell as f32).round() as i32);
        let rows = (self.light.len() / self.columns) as i32;
        let around = 2 * self.reach + 1;
        for (row, puff) in
            (y - self.reach..).zip(self.puff.chunks_exact(around as usize))
        {
            if !(0..rows).contains(&row) {
                continue;
            }
            let first = row as usize * self.columns;
            for (column, light) in (x - self.reach..).zip(puff) {
                if (0..self.columns as i32).contains(&column) {
                    self.light[first + column as usize] += light;
                }
            }
        }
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

/// How bright and what colour light comes out. The colour changes with the
/// height at which it was caught.
pub struct Exposure {
    foot: Ramp,
    summit: Ramp,
    gain: f32,
}

/// The colours of light, from none to all there is.
type Ramp = [Pixel; SHADES];
const SHADES: usize = 256;

impl Exposure {
    /// For a flight of `ticks`: a long one is exposed more briefly, or its
    /// light would burn the film.
    pub fn of(ticks: usize, theme: &Theme) -> Exposure {
        let [foot, summit] = theme.lamp.map(ramp);
        Exposure {
            foot,
            summit,
            gain: 0.5 / (1.0 + ticks as f32 / 9_000.0).powf(0.7),
        }
    }

    pub fn at_height(&self, height: f32) -> Shades<'_> {
        let along = (height.clamp(0.0, 1.0) * 255.0) as u32;
        Shades {
            exposure: self,
            along,
            lamp: mix(self.foot[SHADES / 2], self.summit[SHADES / 2], along),
        }
    }
}

/// How light comes out at one height.
pub struct Shades<'a> {
    exposure: &'a Exposure,
    along: u32,
    /// The colour of the lamp itself.
    pub lamp: Pixel,
}

impl Shades<'_> {
    /// The colour of the line and its glow.
    pub fn of(&self, light: f32) -> Pixel {
        let shade = self.shown(light, 1.0) as usize;
        mix(self.exposure.foot[shade], self.exposure.summit[shade], self.along)
    }

    /// How brightly an island is lit by what spills onto it, 0 to 255.
    pub fn on_stone(&self, spill: f32) -> u32 {
        self.shown(spill, 0.05)
    }

    /// The first light shows most, and no amount of it is more than all there
    /// is.
    fn shown(&self, light: f32, share: f32) -> u32 {
        ((1.0 - (-light * share * self.exposure.gain).exp()) * 255.0) as u32
    }
}

/// From darkness through the colour of the lamp to white.
fn ramp(lamp: Pixel) -> Ramp {
    let stops = [
        (0.0, BLACK),
        (0.50, lamp),
        (0.86, mix(lamp, WHITE, 150)),
        (1.0, WHITE),
    ];
    std::array::from_fn(|shade| {
        let light = shade as f32 / (SHADES - 1) as f32;
        let next = stops
            .iter()
            .position(|(at, _)| *at > light)
            .unwrap_or(stops.len() - 1);
        let ((from, dark), (to, bright)) = (stops[next - 1], stops[next]);
        mix(dark, bright, ((light - from) / (to - from) * 255.0).round() as u32)
            & 0x00FF_FFFF
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::surface::unpack;
    use crate::save::Plumage;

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

    #[test]
    fn more_light_is_brighter_and_a_longer_flight_is_exposed_more_briefly() {
        let theme = Theme::of(Plumage::Ember);
        let (short, long) =
            (Exposure::of(1_000, &theme), Exposure::of(60_000, &theme));
        let brightness = |exposure: &Exposure, light| {
            unpack(exposure.at_height(0.5).of(light))
                .into_iter()
                .map(u32::from)
                .sum::<u32>()
        };
        let climbing: Vec<u32> = [0.0, 0.2, 1.0, 4.0, 100.0]
            .map(|light| brightness(&short, light))
            .to_vec();
        assert!(
            climbing.is_sorted() && climbing[0] == 0 && climbing[4] == 3 * 255,
            "{climbing:?}"
        );
        assert!(brightness(&long, 1.0) < brightness(&short, 1.0));
    }

    #[test]
    fn the_colour_climbs_with_the_flight() {
        let theme = Theme::of(Plumage::Azure);
        let exposure = Exposure::of(0, &theme);
        let [foot, summit] =
            [0.0, 1.0].map(|height| unpack(exposure.at_height(height).lamp));
        assert!(foot[1] < summit[1], "from violet to cyan");
    }
}
