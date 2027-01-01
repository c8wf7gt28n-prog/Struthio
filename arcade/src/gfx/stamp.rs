//! Stamping one picture onto another: every sprite, every layer, every light.
use super::colour::{WHITE, lit, over, rgba, tinted};
use super::{Pixel, Rect, Surface};
use std::ops::Range;

/// How a stamped pixel meets the pixel beneath it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Blend {
    /// It takes the place of what was there, clear pixels and all.
    Replace,
    /// It is laid over what was there, which shows through where it is clear.
    Over,
    /// It is added like light: what was there only ever gets brighter.
    Light,
}

/// How a picture is stamped. Start from `Stamp::OVER`, `Stamp::REPLACE` or
/// `Stamp::LIGHT` and say what differs: `Stamp { mirror: true, ..Stamp::OVER
/// }`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stamp {
    pub blend: Blend,
    /// Flipped left to right, as a rider that faces the other way.
    pub mirror: bool,
    /// Multiplied into every pixel: white changes nothing, a colour tints, a
    /// low alpha fades.
    pub tint: Pixel,
}

impl Stamp {
    pub const REPLACE: Stamp =
        Stamp { blend: Blend::Replace, mirror: false, tint: WHITE };

    pub const OVER: Stamp =
        Stamp { blend: Blend::Over, mirror: false, tint: WHITE };

    pub const LIGHT: Stamp =
        Stamp { blend: Blend::Light, mirror: false, tint: WHITE };

    /// The same stamp in a colour (`0xRRGGBB`) at an opacity of 0 to 255.
    pub const fn tinted(self, hex: u32, opacity: u8) -> Stamp {
        self.inked(rgba(hex, opacity))
    }

    /// The same stamp in the colour and at the opacity of a pixel.
    pub const fn inked(self, ink: Pixel) -> Stamp {
        Stamp { tint: ink, ..self }
    }

    /// The same stamp at an opacity of 0 to 255.
    pub const fn faded(self, opacity: u8) -> Stamp {
        self.tinted(0xFFFFFF, opacity)
    }

    /// The same stamp, flipped left to right if `mirror` is true.
    pub const fn mirrored(self, mirror: bool) -> Stamp {
        Stamp { mirror, ..self }
    }

    /// Which columns of a picture at this `place` are `seen`. A mirrored one
    /// shows its far columns first.
    pub(super) fn columns_seen(self, place: Rect, seen: Rect) -> Range<usize> {
        let first = if self.mirror {
            place.right() - seen.right()
        } else {
            seen.x - place.x
        };
        first as usize..(first + seen.w) as usize
    }
}

impl Surface {
    /// Stamps the whole of `picture` with its top-left corner at (`x`, `y`).
    /// Whatever falls outside this surface is not drawn.
    pub fn stamp(&mut self, picture: &Surface, x: i32, y: i32, how: Stamp) {
        let whole = Rect::of(self);
        self.stamp_within(picture, (x, y), how, whole);
    }

    /// Stamps the whole of `picture` with its middle at (`x`, `y`).
    pub fn stamp_centred(
        &mut self,
        picture: &Surface,
        (x, y): (i32, i32),
        how: Stamp,
    ) {
        let (across, down) = (picture.width() as i32, picture.height() as i32);
        self.stamp(picture, x - across / 2, y - down / 2, how);
    }

    /// Stamps as much of `picture` as falls `within` a rectangle, when its
    /// top-left corner is at (`x`, `y`).
    pub fn stamp_within(
        &mut self,
        picture: &Surface,
        (x, y): (i32, i32),
        how: Stamp,
        within: Rect,
    ) {
        let place = Rect::of(picture).moved(x, y);
        let seen = place.intersection(within).intersection(Rect::of(self));
        let columns = how.columns_seen(place, seen);
        for (row, onto) in self.runs_within(seen) {
            let from = &picture.row((row - y) as usize)[columns.clone()];
            lay(onto, from, how);
        }
    }

    /// The part of this picture inside `area`, as a picture of its own.
    pub fn part(&self, area: Rect) -> Surface {
        let mut part = Surface::new(area.w as usize, area.h as usize);
        part.stamp(self, -area.x, -area.y, Stamp::REPLACE);
        part
    }

    /// Stamps `picture` stretched or squeezed to fill `onto`, taking for each
    /// pixel the nearest one of the picture.
    pub fn stamp_stretched(
        &mut self,
        picture: &Surface,
        onto: Rect,
        how: Stamp,
    ) {
        let whole = Rect::of(picture);
        if whole.is_empty() {
            return;
        }
        let column = |x: i32| {
            let across = (x - onto.x) * whole.w / onto.w;
            (if how.mirror { whole.w - 1 - across } else { across }) as usize
        };
        let seen = onto.intersection(Rect::of(self));
        for (y, run) in self.runs_within(onto) {
            let from = picture.row(((y - onto.y) * whole.h / onto.h) as usize);
            let pixels = (seen.x..seen.right())
                .map(|x| tinted_if(from[column(x)], how.tint));
            meet(run, pixels, how.blend);
        }
    }
}

/// Lays a run of a picture's pixels on a run of a row.
pub(super) fn lay(onto: &mut [Pixel], from: &[Pixel], how: Stamp) {
    let (from, plain) = (from.iter().copied(), how.tint == WHITE);
    let dyed = |pixel| tinted(pixel, how.tint);
    match (how.mirror, plain) {
        (false, true) => meet(onto, from, how.blend),
        (true, true) => meet(onto, from.rev(), how.blend),
        (false, false) => meet(onto, from.map(dyed), how.blend),
        (true, false) => meet(onto, from.rev().map(dyed), how.blend),
    }
}

fn meet(onto: &mut [Pixel], from: impl Iterator<Item = Pixel>, blend: Blend) {
    let pairs = onto.iter_mut().zip(from);
    match blend {
        Blend::Replace => pairs.for_each(|(under, pixel)| *under = pixel),
        Blend::Over => {
            pairs.for_each(|(under, pixel)| *under = over(*under, pixel))
        }
        Blend::Light => {
            pairs.for_each(|(under, pixel)| *under = lit(*under, pixel))
        }
    }
}

fn tinted_if(pixel: Pixel, tint: Pixel) -> Pixel {
    if tint == WHITE { pixel } else { tinted(pixel, tint) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{BLACK, rgb, scaled};

    /// Three by two, every pixel different: its column in red, its row in
    /// green.
    fn chart() -> Surface {
        let mut chart = Surface::new(3, 2);
        for (i, pixel) in chart.pixels_mut().iter_mut().enumerate() {
            *pixel =
                rgb(((i as u32 % 3 + 1) << 20) | ((i as u32 / 3 + 1) << 12));
        }
        chart
    }

    fn stamped(x: i32, y: i32, how: Stamp) -> Surface {
        let mut frame = Surface::filled(4, 3, BLACK);
        frame.stamp(&chart(), x, y, how);
        frame
    }

    #[test]
    fn a_part_is_what_the_picture_shows_there() {
        let part = chart().part(Rect::new(1, 1, 2, 1));
        assert_eq!((part.width(), part.height()), (2, 1));
        assert_eq!(
            [part.at(0, 0), part.at(1, 0)],
            [chart().at(1, 1), chart().at(2, 1)]
        );
    }

    #[test]
    fn a_stamp_lands_where_it_is_put() {
        let frame = stamped(1, 1, Stamp::REPLACE);
        assert_eq!(frame.at(1, 1), chart().at(0, 0));
        assert_eq!(frame.at(3, 2), chart().at(2, 1));
        assert_eq!(frame.at(0, 0), BLACK);
    }

    #[test]
    fn whatever_falls_off_any_edge_is_not_drawn() {
        assert_eq!(stamped(-1, -1, Stamp::REPLACE).at(0, 0), chart().at(1, 1));
        assert_eq!(stamped(-2, 0, Stamp::REPLACE).at(0, 0), chart().at(2, 0));
        assert_eq!(stamped(3, 2, Stamp::REPLACE).at(3, 2), chart().at(0, 0));
        for (x, y) in [(-3, 0), (4, 0), (0, -2), (0, 3), (-99, -99), (99, 99)] {
            assert_eq!(
                stamped(x, y, Stamp::REPLACE),
                Surface::filled(4, 3, BLACK),
                "at {x}, {y}"
            );
        }
    }

    #[test]
    fn a_mirrored_stamp_is_flipped_left_to_right_even_when_clipped() {
        let mirror = Stamp { mirror: true, ..Stamp::REPLACE };
        let frame = stamped(0, 0, mirror);
        assert_eq!(
            [frame.at(0, 0), frame.at(1, 0), frame.at(2, 0)],
            [chart().at(2, 0), chart().at(1, 0), chart().at(0, 0)]
        );
        assert_eq!(
            stamped(-1, 0, mirror).at(0, 0),
            chart().at(1, 0),
            "its left column is off the frame"
        );
        assert_eq!(
            stamped(2, 0, mirror).at(3, 0),
            chart().at(1, 0),
            "its right column is off the frame"
        );
    }

    #[test]
    fn a_part_is_cut_from_the_picture() {
        let mut frame = Surface::filled(4, 3, BLACK);
        let part = Rect::new(0, 0, 2, 1);
        frame.stamp_within(&chart(), (-1, -1), Stamp::REPLACE, part);
        assert_eq!(
            [frame.at(0, 0), frame.at(1, 0), frame.at(2, 0)],
            [chart().at(1, 1), chart().at(2, 1), BLACK]
        );
        let part = Rect::new(0, 2, 5, 5);
        frame.stamp_within(&chart(), (-2, 2), Stamp::REPLACE, part);
        assert_eq!(
            [frame.at(0, 2), frame.at(1, 2)],
            [chart().at(2, 0), BLACK],
            "a part is no larger than its picture"
        );
    }

    #[test]
    fn clear_pixels_show_what_is_beneath_only_when_laid_over() {
        let ghost = Surface::new(2, 2);
        let mut frame = Surface::filled(2, 2, rgb(0x336699));
        frame.stamp(&ghost, 0, 0, Stamp::OVER);
        assert_eq!(frame.at(1, 1), rgb(0x336699));
        frame.stamp(&ghost, 0, 0, Stamp::LIGHT);
        assert_eq!(frame.at(1, 1), rgb(0x336699));
        frame.stamp(&ghost, 0, 0, Stamp::REPLACE);
        assert_eq!(frame.at(1, 1), 0);
    }

    #[test]
    fn a_faded_stamp_lets_half_through() {
        let mut frame = Surface::filled(1, 1, BLACK);
        frame.stamp(
            &Surface::filled(1, 1, rgb(0xFFFFFF)),
            0,
            0,
            Stamp::OVER.faded(128),
        );
        assert_eq!(frame.at(0, 0), rgb(0x808080));
        assert_eq!(Stamp::OVER.faded(128).tint, scaled(WHITE, 128));
    }

    #[test]
    fn a_stretched_stamp_fills_its_rectangle_and_clips() {
        let mut frame = Surface::filled(8, 4, BLACK);
        let onto = Rect::new(-2, 0, 12, 4);
        frame.stamp_stretched(&chart(), onto, Stamp::REPLACE);
        assert_eq!(
            frame.at(0, 0),
            chart().at(0, 0),
            "columns 0 to 3 of the stretch are the first column"
        );
        assert_eq!(frame.at(2, 0), chart().at(1, 0));
        assert_eq!(frame.at(7, 3), chart().at(2, 1));
        frame.stamp_stretched(
            &chart(),
            Rect::new(0, 0, 6, 2),
            Stamp { mirror: true, ..Stamp::REPLACE },
        );
        assert_eq!(frame.at(0, 0), chart().at(2, 0));
    }

    #[test]
    fn a_stretched_stamp_stays_inside_its_rectangle_and_inside_the_surface() {
        let mut frame = Surface::filled(8, 4, BLACK);
        frame.stamp_stretched(&chart(), Rect::new(-2, 1, 9, 2), Stamp::REPLACE);
        assert_eq!(
            [frame.at(2, 0), frame.at(2, 3), frame.at(7, 1)],
            [BLACK; 3],
            "nothing is drawn outside the bounds"
        );
        let mut smaller = Surface::filled(3, 1, BLACK);
        let moved = Rect::new(-4, 0, 9, 2);
        smaller.stamp_stretched(&chart(), moved, Stamp::REPLACE);
        assert_eq!(
            smaller,
            frame.part(Rect::new(2, 1, 3, 1)),
            "and what is within them stays where it was"
        );
    }
}
