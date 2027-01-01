//! Stamping one picture onto another: a sprite, a layer, a letter, or a light
//! that has a picture.
use super::colour::{WHITE, alpha, lit, over, rgba, scaled, tinted};
use super::{Pixel, Rect, Surface};
use std::ops::Range;

/// How a picture is stamped. Start from `Stamp::REPLACE`, `Stamp::OVER` or
/// `Stamp::LIGHT` and say what differs: `Stamp::OVER.faded(128).mirrored()`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stamp {
    blend: Blend,
    /// Flipped left to right, as a rider that faces the other way.
    mirror: bool,
    /// Multiplied into every pixel: white changes nothing, a colour tints, a
    /// low alpha fades.
    tint: Pixel,
}

/// How a stamped pixel meets the pixel beneath it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Blend {
    Replace,
    Over,
    Light,
}

impl Stamp {
    /// It takes the place of what was there, clear pixels and all.
    pub const REPLACE: Stamp = Stamp::new(Blend::Replace);

    /// It is laid over what was there, which shows through where it is clear.
    pub const OVER: Stamp = Stamp::new(Blend::Over);

    /// It is added like light: what was there only ever gets brighter.
    pub const LIGHT: Stamp = Stamp::new(Blend::Light);

    const fn new(blend: Blend) -> Stamp {
        Stamp { blend, mirror: false, tint: WHITE }
    }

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
        self.inked(scaled(self.tint, opacity as u32))
    }

    /// The same stamp, flipped left to right.
    pub const fn mirrored(self) -> Stamp {
        Stamp { mirror: true, ..self }
    }
}

impl Surface {
    /// Stamps the whole of `picture` with its top-left corner at (`x`, `y`).
    /// Whatever falls outside this surface is not drawn.
    pub fn stamp(&mut self, picture: &Surface, (x, y): (i32, i32), how: Stamp) {
        self.stamp_within(picture, (x, y), how, self.bounds());
    }

    /// Stamps the whole of `picture` with its middle at (`x`, `y`).
    pub fn stamp_centred(
        &mut self,
        picture: &Surface,
        (x, y): (i32, i32),
        how: Stamp,
    ) {
        let Rect { w, h, .. } = picture.bounds();
        self.stamp(picture, (x - w / 2, y - h / 2), how);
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
        let place = picture.bounds().moved(x, y);
        for ((left, row), run) in self.runs_within(place.intersection(within)) {
            how.lay(picture.row((row - y) as usize), x - left, run);
        }
    }

    /// Stamps `picture` stretched or squeezed to fill `onto`. Each pixel is
    /// given the one of the picture that its top-left corner falls on.
    pub fn stamp_stretched(
        &mut self,
        picture: &Surface,
        onto: Rect,
        how: Stamp,
    ) {
        let Rect { w, h, .. } = picture.bounds();
        let column = |x: i32| {
            let across = (x - onto.x) * w / onto.w;
            let across = if how.mirror { w - 1 - across } else { across };
            across as usize
        };
        for ((left, y), run) in self.runs_within(onto) {
            let from = picture.row(((y - onto.y) * h / onto.h) as usize);
            how.lay_each((left..).map(|x| from[column(x)]), run);
        }
    }

    /// The part of this picture inside `area`, as a picture of its own.
    pub fn part(&self, area: Rect) -> Surface {
        let mut part = Surface::new(area.w as usize, area.h as usize);
        part.stamp(self, (-area.x, -area.y), Stamp::REPLACE);
        part
    }
}

impl Stamp {
    /// Lays a row of pixels on a run of another, beginning at column `at` of
    /// that, which may lie before it. Whatever falls outside it is not drawn.
    pub(super) fn lay(self, pixels: &[Pixel], at: i32, run: &mut [Pixel]) {
        if at >= run.len() as i32 || at + pixels.len() as i32 <= 0 {
            return;
        }
        let (hidden, from) = ((-at).max(0) as usize, at.max(0) as usize);
        let run = &mut run[from..];
        if self.mirror {
            // The last pixel comes first, so it is the last ones that are
            // hidden.
            let seen = &pixels[..pixels.len() - hidden];
            self.lay_each(seen.iter().rev().copied(), run);
        } else {
            self.lay_each(pixels[hidden..].iter().copied(), run);
        }
    }

    /// Lays some pixels on a run of a row, until the one or the other ends.
    /// Whatever is the same for all of them is asked once, out here, so that
    /// each loop does one thing and the compiler can do it to many pixels at a
    /// time.
    fn lay_each(self, pixels: impl Iterator<Item = Pixel>, run: &mut [Pixel]) {
        if self.tint == WHITE {
            self.blend.lay(pixels, run);
        } else {
            self.blend.lay(pixels.map(|pixel| tinted(pixel, self.tint)), run);
        }
    }

    /// Where some columns of a picture so `wide` begin when it is seen: in a
    /// mirror, as far from its left as they end from its right.
    pub(super) fn beginning(self, columns: Range<usize>, wide: usize) -> usize {
        if self.mirror { wide - columns.end } else { columns.start }
    }

    /// The same stamp for solid paint. Nothing shows through that, so it may as
    /// well take the place of what it is laid over, which is quicker.
    pub(super) fn of_solid_paint(self) -> Stamp {
        if self.blend == Blend::Over && alpha(self.tint) == 255 {
            Stamp { blend: Blend::Replace, ..self }
        } else {
            self
        }
    }
}

impl Blend {
    fn lay(self, pixels: impl Iterator<Item = Pixel>, run: &mut [Pixel]) {
        let pairs = run.iter_mut().zip(pixels);
        match self {
            Blend::Replace => pairs.for_each(|(under, pixel)| *under = pixel),
            Blend::Over => {
                pairs.for_each(|(under, pixel)| *under = over(*under, pixel))
            }
            Blend::Light => {
                pairs.for_each(|(under, pixel)| *under = lit(*under, pixel))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{BLACK, rgb};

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
        frame.stamp(&chart(), (x, y), how);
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
        let mirror = Stamp::REPLACE.mirrored();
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
        frame.stamp(&ghost, (0, 0), Stamp::OVER);
        assert_eq!(frame.at(1, 1), rgb(0x336699));
        frame.stamp(&ghost, (0, 0), Stamp::LIGHT);
        assert_eq!(frame.at(1, 1), rgb(0x336699));
        frame.stamp(&ghost, (0, 0), Stamp::REPLACE);
        assert_eq!(frame.at(1, 1), 0);
    }

    #[test]
    fn a_faded_stamp_lets_half_through() {
        let mut frame = Surface::filled(1, 1, BLACK);
        frame.stamp(
            &Surface::filled(1, 1, rgb(0xFFFFFF)),
            (0, 0),
            Stamp::OVER.faded(128),
        );
        assert_eq!(frame.at(0, 0), rgb(0x808080));
        assert_eq!(Stamp::OVER.faded(128).tint, scaled(WHITE, 128));
        assert_eq!(
            Stamp::OVER.inked(rgb(0xFF0000)).faded(128),
            Stamp::OVER.tinted(0xFF0000, 128),
            "a colour that fades is still that colour"
        );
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
            Stamp::REPLACE.mirrored(),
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
