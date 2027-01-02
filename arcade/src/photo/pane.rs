//! One third of the tower: what stands there, and the light that has fallen on
//! it.
use super::exposure::{Exposure, LAMP_SHADE};
use super::film::Film;
use super::lens::Lens;
use crate::flight::Mark;
use crate::gfx::colour::{lit, mix, over, pack, scaled, tinted, unpack};
use crate::gfx::{Pixel, Point, Surface};
use std::ops::Range;

/// How much of an island is seen by the light of the night alone, of 255.
const BY_NIGHT: u32 = 84;
/// How much of the lamp's own colour is in the light it throws on an island, of
/// 255.
const LAMPLIGHT: u32 = 96;

pub struct Pane {
    islands: Surface,
    film: Film,
    /// The rings and the falls.
    flares: Surface,
    /// The rows on which light has fallen since they were printed.
    pub fresh: Range<usize>,
}

impl Pane {
    /// A pane with these `islands` behind it, of a print `scale` times as wide
    /// as the frame. All of it is still to be printed.
    pub fn new(islands: Surface, scale: f32) -> Pane {
        let (columns, rows) = (islands.width(), islands.height());
        Pane {
            islands,
            film: Film::new(columns, rows, scale),
            flares: Surface::new(columns, rows),
            fresh: 0..rows,
        }
    }

    /// Catches a point of the lamp's light.
    pub fn catch(&mut self, at: Point) {
        let rows = self.film.catch(at);
        self.light_fell_on(rows);
    }

    /// Catches what `lens` makes of a mark.
    pub fn burn(&mut self, at: Point, mark: Mark, lens: &Lens) {
        let rows = lens.flare(&mut self.flares, at, mark);
        self.light_fell_on(rows);
    }

    fn light_fell_on(&mut self, rows: Range<usize>) {
        self.fresh = if self.fresh.is_empty() {
            rows
        } else {
            self.fresh.start.min(rows.start)..self.fresh.end.max(rows.end)
        };
    }

    /// What is seen along a row of it, which is so high in the tower: the
    /// `night`, the islands by the light that fell on them, and the light
    /// itself.
    pub fn seen(
        &self,
        row: usize,
        height: f32,
        night: &[Pixel],
        exposure: &Exposure,
    ) -> impl Iterator<Item = Pixel> {
        let colours = exposure.colours_at(height);
        let (islands, flares) = (self.islands.row(row), self.flares.row(row));
        self.film.row(row).enumerate().map(move |(x, (line, spill))| {
            let mut pixel = night[x];
            if islands[x] != 0 {
                let light = exposure.shown(spill);
                let stone = by_light(islands[x], light, colours[LAMP_SHADE]);
                pixel = over(pixel, stone);
            }
            let light = colours[exposure.shown(line) as usize];
            lit(lit(pixel, light), flares[x])
        })
    }
}

/// A pixel of an island by night, and by as much of a coloured light, 0 to 255,
/// as falls on it.
fn by_light(stone: Pixel, light: u32, colour: Pixel) -> Pixel {
    let bright = mix(stone, tinted(stone, colour), LAMPLIGHT);
    let [.., cover] = unpack(stone);
    // An edge that is half there is never brighter than half of white, however
    // much light falls on it.
    let [red, green, blue, _] =
        unpack(lit(scaled(stone, BY_NIGHT), scaled(bright, light)))
            .map(|ink| ink.min(cover));
    pack(red, green, blue, cover)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{rgb, rgba};

    #[test]
    fn a_soft_edge_in_full_light_is_no_brighter_than_it_is_there() {
        for cover in [1, 90, 128, 254, 255] {
            let lit_up =
                by_light(rgba(0xE0F8FF, cover.into()), 255, rgb(0xFFFFFF));
            assert!(
                unpack(lit_up).iter().all(|ink| *ink <= cover)
                    && unpack(lit_up)[3] == cover,
                "{cover}"
            );
        }
    }
}
