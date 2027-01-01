//! Plain shapes: filled and shaded rectangles, outlines, and soft lights.
use super::colour::{WHITE, lit, mix, over, scaled};
use super::{Pixel, Rect, Surface};

impl Surface {
    /// Fills a rectangle. A solid colour replaces what was there; a
    /// translucent one is laid over it.
    pub fn fill(&mut self, area: Rect, colour: Pixel) {
        self.runs_within(area).for_each(|(_, run)| paint(run, colour));
    }

    /// Fills a rectangle with a colour that runs from `top` to `bottom`.
    pub fn shade(&mut self, area: Rect, top: Pixel, bottom: Pixel) {
        let last = (area.h - 1).max(1);
        self.runs_within(area).for_each(|(y, run)| {
            paint(run, mix(top, bottom, ((y - area.y) * 255 / last) as u32))
        });
    }

    /// Lays a solid colour over a rectangle, as thickly as `cover` says for how
    /// far down it a row is: both run from 0 to 1.
    pub fn veil(
        &mut self,
        area: Rect,
        colour: Pixel,
        cover: impl Fn(f32) -> f32,
    ) {
        let last = (area.h - 1).max(1) as f32;
        self.runs_within(area).for_each(|(y, run)| {
            paint(
                run,
                scaled(
                    colour,
                    (cover((y - area.y) as f32 / last) * 255.0) as u32,
                ),
            );
        });
    }

    /// Adds light to a rectangle: what is there only ever gets brighter.
    pub fn light(&mut self, area: Rect, light: Pixel) {
        self.runs_within(area).for_each(|(_, run)| {
            run.iter_mut().for_each(|under| *under = lit(*under, light))
        });
    }

    /// Fills a rectangle whose corners are quarters of a circle of `radius`
    /// pixels. A pixel that the edge of a corner goes through holds some of the
    /// colour and some of the `ground` around it, whatever was there before:
    /// what is drawn again over itself stays as it is.
    pub fn fill_rounded(
        &mut self,
        area: Rect,
        radius: i32,
        colour: Pixel,
        ground: Pixel,
    ) {
        let radius = radius.min(area.w / 2).min(area.h / 2).max(0);
        for (row, column) in (0..radius)
            .flat_map(|row| (0..radius).map(move |column| (row, column)))
        {
            let [across, down] =
                [column, row].map(|at| (radius - at) as f32 - 0.5);
            let covered =
                radius as f32 + 0.5 - (across * across + down * down).sqrt();
            if covered <= 0.0 {
                continue;
            }
            let colour = mix(ground, colour, (covered.min(1.0) * 255.0) as u32);
            for (x, y) in [area.x + column, area.right() - 1 - column]
                .into_iter()
                .flat_map(|x| [(x, area.y + row), (x, area.bottom() - 1 - row)])
            {
                self.fill(Rect::new(x, y, 1, 1), colour);
            }
        }
        for top in [area.y, area.bottom() - radius] {
            self.fill(
                Rect::new(area.x + radius, top, area.w - 2 * radius, radius),
                colour,
            );
        }
        self.fill(
            Rect::new(area.x, area.y + radius, area.w, area.h - 2 * radius),
            colour,
        );
    }

    /// Draws the edge of a rectangle, `width` pixels thick, just inside it.
    pub fn outline(&mut self, area: Rect, width: i32, colour: Pixel) {
        let width = width.min(area.w / 2).min(area.h / 2).max(0);
        self.fill(Rect::new(area.x, area.y, area.w, width), colour);
        self.fill(
            Rect::new(area.x, area.bottom() - width, area.w, width),
            colour,
        );
        self.fill(
            Rect::new(area.x, area.y + width, width, area.h - 2 * width),
            colour,
        );
        self.fill(
            Rect::new(
                area.right() - width,
                area.y + width,
                width,
                area.h - 2 * width,
            ),
            colour,
        );
    }

    /// Fills a diamond: a square stood on its corner, `reach` pixels from its
    /// centre to each point.
    pub fn diamond(
        &mut self,
        centre_x: i32,
        centre_y: i32,
        reach: i32,
        colour: Pixel,
    ) {
        for row in -reach..=reach {
            let half = reach - row.abs();
            self.fill(
                Rect::new(centre_x - half, centre_y + row, 2 * half + 1, 1),
                colour,
            );
        }
    }

    /// The part of each row that lies inside `area`, with the row's number.
    pub(super) fn runs_within(
        &mut self,
        area: Rect,
    ) -> impl Iterator<Item = (i32, &mut [Pixel])> {
        let seen = area.intersection(Rect::of(self));
        let columns = if seen.is_empty() {
            0..0
        } else {
            seen.x as usize..seen.right() as usize
        };
        let rows = if seen.is_empty() { 0..0 } else { seen.y..seen.bottom() };
        self.rows_mut()
            .skip(rows.start as usize)
            .zip(rows)
            .map(move |(row, y)| (y, &mut row[columns.clone()]))
    }
}

fn paint(run: &mut [Pixel], colour: Pixel) {
    if colour >> 24 == 255 {
        run.fill(colour);
    } else {
        run.iter_mut().for_each(|under| *under = over(*under, colour));
    }
}

/// A soft round light, `2 * radius` pixels across: white at its centre and
/// fading to nothing at its rim. Stamp it with `Stamp::LIGHT`, tinted to
/// colour it; make it once and keep it.
pub fn glow(radius: usize) -> Surface {
    let mut glow = Surface::new(2 * radius, 2 * radius);
    let reach = radius as f32;
    for (y, row) in glow.rows_mut().enumerate() {
        for (x, pixel) in row.iter_mut().enumerate() {
            let (dx, dy) = (x as f32 + 0.5 - reach, y as f32 + 0.5 - reach);
            let nearness = (1.0 - (dx * dx + dy * dy).sqrt() / reach).max(0.0);
            // Squared, so the light gathers at the centre and its rim is faint.
            *pixel =
                scaled(WHITE, (nearness * nearness * 255.0).round() as u32);
        }
    }
    glow
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{BLACK, rgb, rgba};
    use crate::gfx::surface::unpack;

    #[test]
    fn a_fill_stays_inside_its_rectangle_and_inside_the_surface() {
        let mut frame = Surface::filled(4, 4, BLACK);
        frame.fill(Rect::new(2, 2, 9, 9), rgb(0xFF0000));
        frame.fill(Rect::new(-5, -5, 6, 6), rgb(0x00FF00));
        frame.fill(Rect::new(9, 9, 2, 2), rgb(0x0000FF));
        assert_eq!(
            [frame.at(0, 0), frame.at(1, 1), frame.at(3, 3), frame.at(2, 1)],
            [rgb(0x00FF00), BLACK, rgb(0xFF0000), BLACK]
        );
    }

    #[test]
    fn a_translucent_fill_is_laid_over() {
        let mut frame = Surface::filled(1, 1, rgb(0xFFFFFF));
        frame.fill(Rect::new(0, 0, 1, 1), rgba(0x000000, 128));
        assert_eq!(frame.at(0, 0), rgb(0x7F7F7F));
    }

    #[test]
    fn light_adds_up_and_stops_at_white() {
        let mut frame = Surface::filled(2, 1, rgb(0x20F000));
        frame.light(Rect::new(0, 0, 1, 1), rgb(0x302010));
        assert_eq!(
            [frame.at(0, 0), frame.at(1, 0)],
            [rgb(0x50FF10), rgb(0x20F000)]
        );
    }

    #[test]
    fn a_shade_starts_and_ends_on_its_two_colours() {
        let mut frame = Surface::filled(1, 5, BLACK);
        frame.shade(Rect::new(0, 0, 1, 5), rgb(0xFF0000), rgb(0x0000FF));
        assert_eq!(
            [frame.at(0, 0), frame.at(0, 4)],
            [rgb(0xFF0000), rgb(0x0000FF)]
        );
        assert_eq!(unpack(frame.at(0, 2))[0], 128);
    }

    #[test]
    fn rounded_corners_are_cut_alike_and_smoothly_and_can_be_drawn_again() {
        let mut frame = Surface::filled(34, 26, BLACK);
        let mut draw = || {
            frame.fill_rounded(Rect::new(2, 3, 30, 20), 8, WHITE, BLACK);
            frame.clone()
        };
        let (first, again) = (draw(), draw());
        assert_eq!(first, again);
        let turned: Vec<Pixel> = first.pixels().iter().rev().copied().collect();
        assert_eq!(first.pixels(), turned);
        let places = [
            first.at(2, 3),
            first.at(2, 11),
            first.at(10, 3),
            first.at(17, 12),
        ];
        assert_eq!(places, [BLACK, WHITE, WHITE, WHITE]);
        assert!(
            first.row(4).iter().any(|pixel| ![BLACK, WHITE].contains(pixel)),
            "the edge of the curve is soft"
        );
    }

    #[test]
    fn a_rectangle_too_small_for_its_corners_becomes_a_disc() {
        let mut frame = Surface::filled(12, 12, BLACK);
        frame.fill_rounded(Rect::new(1, 1, 10, 10), 50, WHITE, BLACK);
        assert_eq!([frame.at(1, 1), frame.at(6, 6)], [BLACK, WHITE]);
        assert!(
            [frame.at(6, 1), frame.at(1, 6)]
                .iter()
                .all(|pixel| unpack(*pixel)[0] > 240)
        );
        frame.fill_rounded(Rect::new(-5, -5, 0, 3), 4, WHITE, BLACK);
        frame.fill_rounded(Rect::new(8, 8, 90, 90), 4, WHITE, BLACK);
    }

    #[test]
    fn an_outline_leaves_the_middle_alone() {
        let mut frame = Surface::filled(5, 5, BLACK);
        frame.outline(Rect::new(0, 0, 5, 5), 1, rgb(0xFFFFFF));
        assert_eq!(
            [frame.at(0, 0), frame.at(4, 2), frame.at(2, 4), frame.at(2, 2)],
            [WHITE, WHITE, WHITE, BLACK]
        );
    }

    #[test]
    fn a_diamond_is_widest_at_its_middle_and_comes_to_points() {
        let mut frame = Surface::filled(9, 9, BLACK);
        frame.diamond(4, 4, 3, WHITE);
        let lit = |y: usize| {
            frame.row(y).iter().filter(|pixel| **pixel == WHITE).count()
        };
        assert_eq!(
            [lit(0), lit(1), lit(2), lit(4), lit(7), lit(8)],
            [0, 1, 3, 7, 1, 0]
        );
        frame.diamond(0, 0, 40, WHITE);
    }

    #[test]
    fn a_glow_is_brightest_in_the_middle_and_gone_at_the_rim() {
        let glow = glow(16);
        assert!(unpack(glow.at(16, 16))[3] > 220);
        assert!(unpack(glow.at(8, 16))[3] < unpack(glow.at(12, 16))[3]);
        assert_eq!([glow.at(0, 0), glow.at(31, 16) >> 24], [0, 0]);
    }
}
