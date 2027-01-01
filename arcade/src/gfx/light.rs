//! Lights without a picture: a round glow, a hoop, a four-pointed star and a
//! streak, each of any size and wherever it is wanted. A light is added to
//! what is already drawn, which only ever gets brighter.
//!
//! A light has a colour, whose opacity says how bright it is at its
//! brightest, and stands on a [`Point`], which may lie between two pixels: a
//! light that moves slowly moves smoothly.
use super::colour::{lit, scaled};
use super::plane::{from_to, moved};
use super::{Pixel, Point, Rect, Surface};
use std::ops::Range;

/// A light at some share of its strength, 0 to 1.
pub fn dimmed(light: Pixel, share: f32) -> Pixel {
    scaled(light, (share.clamp(0.0, 1.0) * 255.0) as u32)
}

/// A circle of light, or an ellipse of it.
#[derive(Clone, Copy, Debug)]
pub struct Hoop {
    /// How far the middle of its line is from its centre, across.
    pub radius: f32,
    /// How far the light reaches to each side of that line.
    pub reach: f32,
    /// How high it is for its width: 1 is a circle, less one seen from the
    /// side.
    pub squash: f32,
}

/// How steeply a glow falls off: at its rim less than half a 255th of it is
/// left, which is nothing.
const FALL_OFF: f32 = 6.3;

impl Surface {
    /// Adds a soft round light: brightest at its centre and nothing at its rim,
    /// `reach` pixels away.
    pub fn glow(&mut self, centre: Point, reach: f32, light: Pixel) {
        let [x, y] = centre;
        let left =
            |away: f32| (-FALL_OFF * (away / reach) * (away / reach)).exp();
        // Light that falls off like this is as bright as what is left of it
        // across times what is left of it down: one line of it, dimmed for each
        // row, is all of it. That matters, because a glow may fill the frame.
        let columns = middles_between(x - reach, x + reach, self.width());
        let line: Vec<Pixel> = columns
            .clone()
            .map(|column| dimmed(light, left(column as f32 + 0.5 - x)))
            .collect();
        for (row, down) in rows_about(y, reach, self.height()) {
            let half = across_at(reach, down);
            let lit_up = middles_between(x - half, x + half, self.width());
            let from = &line[lit_up.start - columns.start..][..lit_up.len()];
            let share = (left(down) * 255.0) as u32;
            for (under, light) in self.row_mut(row)[lit_up].iter_mut().zip(from)
            {
                *under = lit(*under, scaled(*light, share));
            }
        }
    }

    /// Adds a circle of light, brightest along its line.
    pub fn hoop(&mut self, centre: Point, hoop: Hoop, light: Pixel) {
        let [x, y] = centre;
        let Hoop { radius, reach, squash } = hoop;
        let high = (radius + reach) * squash;
        for (row, down) in rows_about(y, high, self.height()) {
            let down = down / squash;
            let near = |across: f32| {
                let away = (across * across + down * down).sqrt();
                1.0 - (away - radius).abs() / reach
            };
            let rim = across_at(radius + reach, down);
            // Where it has no hole its two sides meet in the middle, and no
            // pixel is in both.
            let hole = across_at((radius - reach).max(0.0), down);
            self.shine(row, x - rim..x - hole, x, light, near);
            self.shine(row, x + hole..x + rim, x, light, near);
        }
    }

    /// Adds a star with four points, each `arm` pixels from its centre: the
    /// gleam on the box.
    pub fn star(&mut self, centre: Point, arm: f32, light: Pixel) {
        let [x, y] = centre;
        // An arm is as broad as this at the heart of the star, to each side,
        // and comes to a point, which is half a pixel broad to be seen.
        let (broad, point) = (1.2 + arm / 26.0, 0.5);
        let ray = |along: f32, aside: f32| {
            let left = (1.0 - along / arm).max(0.0);
            left.sqrt() * (1.0 - aside / (broad * left + point)).max(0.0)
        };
        for (row, down) in rows_about(y, arm, self.height()) {
            let down = down.abs();
            // The level arms are in the rows by the middle, and in every other
            // row there is no more than the upright ones.
            let half = if down < broad + point { arm } else { broad + point };
            self.shine(row, x - half..x + half, x, light, |across| {
                let across = across.abs();
                ray(across, down).max(ray(down, across))
            });
        }
        // The heart shines over the inner third of its arms.
        self.glow(centre, arm * 0.3, light);
    }

    /// Adds a line of light `width` pixels across, from nothing at its `tail`
    /// to its bright `head`.
    pub fn streak(
        &mut self,
        tail: Point,
        head: Point,
        width: i32,
        light: Pixel,
    ) {
        let way = from_to(tail, head);
        let longer = way[0].abs().max(way[1].abs());
        let steps = longer.ceil().max(1.0) as i32;
        for step in 1..=steps {
            let along = step as f32 / steps as f32;
            let [x, y] =
                moved(tail, way, along).map(|at| at.floor() as i32 - width / 2);
            // Each dot falls on most of the last one, so that a pixel gets the
            // light of about `width` of them.
            let dot = scaled(light, (along * 255.0) as u32 / width as u32);
            self.light(Rect::new(x, y, width, width), dot);
        }
    }

    /// Adds as much light to every pixel of a rectangle.
    fn light(&mut self, area: Rect, light: Pixel) {
        for (_, run) in self.runs_within(area) {
            run.iter_mut().for_each(|under| *under = lit(*under, light));
        }
    }

    /// Adds light to a stretch of a row: the square of what `near` says, 0 to
    /// 1, for a pixel so far across from `middle`. Squared, light gathers where
    /// it is brightest and fades out softly.
    #[inline(always)]
    fn shine(
        &mut self,
        row: usize,
        across: Range<f32>,
        middle: f32,
        light: Pixel,
        near: impl Fn(f32) -> f32,
    ) {
        let columns = middles_between(across.start, across.end, self.width());
        let first = columns.start as f32 + 0.5 - middle;
        for (under, step) in self.row_mut(row)[columns].iter_mut().zip(0_i32..)
        {
            let near = near(first + step as f32).max(0.0);
            *under = lit(*under, scaled(light, (near * near * 255.0) as u32));
        }
    }
}

/// How far a circle of this `radius` reaches to each side, so far `down` from
/// its centre.
fn across_at(radius: f32, down: f32) -> f32 {
    (radius * radius - down * down).max(0.0).sqrt()
}

/// Those of so many `rows` whose middles are within `reach` of a height, each
/// with how far below it that is.
fn rows_about(
    height: f32,
    reach: f32,
    rows: usize,
) -> impl Iterator<Item = (usize, f32)> {
    middles_between(height - reach, height + reach, rows)
        .map(move |row| (row, row as f32 + 0.5 - height))
}

/// Those of so many pixels in a line whose middles lie from `from` on and
/// before `to`.
fn middles_between(from: f32, to: f32, pixels: usize) -> Range<usize> {
    // What lies before the first pixel becomes 0 when it is made whole.
    let [start, end] =
        [from, to].map(|at| ((at - 0.5).ceil() as usize).min(pixels));
    start..end.max(start)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{BLACK, WHITE, rgb, unpack};

    const MIDDLE: Point = [50.5, 50.5];

    fn dark() -> Surface {
        Surface::filled(101, 101, BLACK)
    }

    /// How bright the frame is at a pixel.
    fn at(frame: &Surface, x: usize, y: usize) -> u8 {
        unpack(frame.at(x, y))[1]
    }

    /// The same picture seen in a mirror, and upside down.
    fn turned(frame: &Surface) -> [Surface; 2] {
        let mut turned = [dark(), dark()];
        for (x, y) in (0..101).flat_map(|y| (0..101).map(move |x| (x, y))) {
            turned[0].row_mut(y)[100 - x] = frame.at(x, y);
            turned[1].row_mut(100 - y)[x] = frame.at(x, y);
        }
        turned
    }

    #[test]
    fn a_glow_is_brightest_in_the_middle_and_gone_at_the_rim() {
        let mut frame = dark();
        frame.glow(MIDDLE, 30.0, WHITE);
        assert!(at(&frame, 50, 50) > 250);
        assert!(
            at(&frame, 60, 50) > at(&frame, 70, 50) && at(&frame, 70, 50) > 0
        );
        assert_eq!(
            [at(&frame, 81, 50), at(&frame, 50, 19), at(&frame, 73, 73)],
            [0; 3]
        );
        assert!(at(&frame, 79, 50) <= 1, "nothing is seen to end at the rim");
        assert!(
            at(&frame, 62, 50).abs_diff(at(&frame, 58, 59)) < 8,
            "it is as bright as far away aslant"
        );
        assert!(
            turned(&frame).iter().all(|turned| *turned == frame),
            "it is round"
        );
    }

    #[test]
    fn a_hoop_is_bright_along_its_line_and_dark_within() {
        let mut frame = dark();
        frame.hoop(
            MIDDLE,
            Hoop { radius: 30.0, reach: 4.0, squash: 1.0 },
            WHITE,
        );
        assert!(
            [(80, 50), (20, 50), (50, 80), (50, 20), (71, 71)]
                .iter()
                .all(|&(x, y)| at(&frame, x, y) > 180)
        );
        assert_eq!(
            [at(&frame, 50, 50), at(&frame, 75, 50), at(&frame, 85, 50)],
            [0; 3]
        );
        assert!(
            turned(&frame).iter().all(|turned| *turned == frame),
            "it is round"
        );
    }

    #[test]
    fn a_squashed_hoop_is_as_wide_and_not_as_high() {
        let mut frame = dark();
        frame.hoop(
            MIDDLE,
            Hoop { radius: 40.0, reach: 5.0, squash: 0.25 },
            WHITE,
        );
        assert!(at(&frame, 90, 50) > 180 && at(&frame, 50, 60) > 120);
        assert!(frame.rows().take(38).flatten().all(|pixel| *pixel == BLACK));
    }

    #[test]
    fn a_small_hoop_is_lit_through_and_lights_no_pixel_twice() {
        let mut frame = dark();
        frame.hoop(
            MIDDLE,
            Hoop { radius: 3.0, reach: 6.0, squash: 1.0 },
            rgb(0x404040),
        );
        let brightest =
            frame.pixels().iter().map(|pixel| unpack(*pixel)[1]).max();
        assert!(at(&frame, 50, 50) > 0 && brightest <= Some(0x40));
    }

    #[test]
    fn a_star_has_four_equal_arms_and_nothing_between_them() {
        let mut frame = dark();
        frame.star(MIDDLE, 48.0, WHITE);
        assert_eq!(at(&frame, 50, 50), 255);
        assert!(
            [(80, 50), (20, 50), (50, 80), (50, 20)]
                .iter()
                .all(|&(x, y)| at(&frame, x, y) > 20)
        );
        assert_eq!(
            [at(&frame, 70, 70), at(&frame, 30, 72), at(&frame, 99, 50)],
            [0; 3]
        );
        assert!(turned(&frame).iter().all(|turned| *turned == frame));
    }

    #[test]
    fn a_streak_brightens_from_its_tail_to_its_head() {
        let mut frame = dark();
        frame.streak([20.0, 80.0], [60.0, 40.0], 2, WHITE);
        let along: Vec<u8> = [25, 40, 55].map(|x| at(&frame, x, 99 - x)).into();
        assert!(along.is_sorted() && along[0] > 0, "{along:?}");
        frame.streak(MIDDLE, MIDDLE, 3, WHITE);
        assert!(at(&frame, 50, 50) > 0, "a thing that stands still is a dot");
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
    fn a_small_frame_shows_its_part_of_a_light_wherever_that_stands() {
        let field = Rect::new(20, 30, 50, 40);
        let (mut small, mut whole) = (Surface::filled(50, 40, BLACK), dark());
        for centre in [
            [0.0, 0.0],
            [20.0, 30.0],
            [69.5, 69.5],
            [-400.0, 50.0],
            [45.0, 900.0],
            [45.0, 50.0],
        ] {
            for (frame, [left, top]) in
                [(&mut small, [20.0, 30.0]), (&mut whole, [0.0, 0.0])]
            {
                let at = [centre[0] - left, centre[1] - top];
                frame.glow(at, 70.0, WHITE);
                frame.hoop(
                    at,
                    Hoop { radius: 25.0, reach: 9.0, squash: 0.5 },
                    WHITE,
                );
                frame.star(at, 60.0, WHITE);
                frame.streak(at, [90.0 - left, 90.0 - top], 3, WHITE);
            }
            assert_eq!(small.pixels(), whole.part(field).pixels());
        }
        assert!(small.pixels().iter().any(|pixel| *pixel != BLACK));
    }
}
