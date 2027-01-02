//! What falls. Now and then a shooting star crosses the sky, and once in a long
//! while a comet, slow and gold, takes its time over it.
use super::stars::SKY_ROWS;
use super::waves::chance_at;
use crate::gfx::colour::{lit, pack};
use crate::gfx::plane::{cross, direction, dot, from_to, moved};
use crate::gfx::{Point, Surface, ease};
use std::ops::Range;

/// A kind of thing that falls across the sky.
struct Falling {
    /// Time is cut into windows this long, and at most one falls in each.
    window_ticks: f64,
    /// The share of windows in which one does.
    odds: f32,
    /// Tells this kind's chances from another's.
    salt: f32,
    /// Pixels a tick.
    speed: f32,
    /// How steeply it falls: down for each pixel across, from the first to
    /// the last by chance.
    slope: Range<f32>,
    /// The ticks over which it brightens, and over which it burns out.
    kindles: f32,
    dies: Range<f32>,
    /// How long the tail is, in pixels.
    tail: f32,
    /// Full brightness within the first distance of its line, none by the
    /// second.
    width: Range<f32>,
    /// The light at its head, a channel at a time, where 1 is white.
    light: [f32; 3],
}

/// The shooting star of the old game.
const SHOOTING_STAR: Falling = Falling {
    window_ticks: 450.0,
    odds: 0.7,
    salt: 0.0,
    speed: 14.0,
    slope: 0.42..0.72,
    kindles: 6.0,
    dies: 38.0..50.0,
    tail: 120.0,
    width: 0.6..2.4,
    light: [1.19, 1.288, 1.4],
};

const COMET: Falling = Falling {
    window_ticks: 2700.0,
    odds: 0.75,
    salt: 40.0,
    speed: 1.6,
    slope: 0.16..0.34,
    kindles: 50.0,
    dies: 250.0..380.0,
    tail: 230.0,
    width: 0.7..3.2,
    light: [1.2, 0.86, 0.42],
};

/// Adds the light of whatever is falling to a frame that holds the rear plate
/// from row `top` down.
pub(super) fn draw(frame: &mut Surface, top: usize, ticks: f64) {
    for kind in [&SHOOTING_STAR, &COMET] {
        if let Some(faller) = kind.faller(ticks) {
            faller.draw(frame, top);
        }
    }
}

/// One of them at one tick: where its head is, which way it is going and
/// how brightly it burns, 0 to 1.
struct Faller<'kind> {
    kind: &'kind Falling,
    head: Point,
    heading: Point,
    glow: f32,
}

impl Falling {
    /// This kind's faller at a tick, if one is in the sky.
    fn faller(&self, ticks: f64) -> Option<Faller<'_>> {
        let window = (ticks / self.window_ticks).floor();
        let age = (ticks - window * self.window_ticks) as f32;
        // Windows are told apart by chance, which only needs them to differ.
        let draw = |which: f32| {
            chance_at(window.rem_euclid(65536.0) as f32, which + self.salt)
        };
        let glow = ease(0.0, self.kindles, age)
            * (1.0 - ease(self.dies.start, self.dies.end, age));
        if draw(1.0) > self.odds || glow <= 0.0 {
            return None;
        }
        let (start, steepness, side) = (draw(3.0), draw(7.0), draw(11.0));
        let slope =
            self.slope.start + (self.slope.end - self.slope.start) * steepness;
        let heading =
            direction([0.0, 0.0], [if side > 0.5 { 1.0 } else { -1.0 }, slope]);
        // The steeper it falls, the lower it begins.
        let begins = [80.0 + 608.0 * start, 120.0 + 900.0 * steepness];
        let head = moved(begins, heading, self.speed * age);
        Some(Faller { kind: self, head, heading, glow })
    }
}

impl Faller<'_> {
    /// Adds its light to a frame that holds the rear plate from row `top` down.
    fn draw(&self, frame: &mut Surface, top: usize) {
        let Falling { tail, width, light, .. } = self.kind;
        let ([x, y], [across, down]) = (self.head, self.heading);
        // It falls, so its tail is above its head: only those rows can be lit.
        let (highest, lowest) = (y - tail * down - width.end, y + width.end);
        let lit_rows = highest as usize..lowest as usize;
        let reach = width.end / down + 1.0;
        let shown = (top..SKY_ROWS).zip(frame.rows_mut());
        for (row, out) in shown.filter(|(row, _)| lit_rows.contains(row)) {
            let row = row as f32 + 0.5;
            let on_the_line = x + (row - y) * across / down;
            let left = (on_the_line - reach) as usize;
            let right = (on_the_line + reach) as usize;
            let columns = out.iter_mut().enumerate().take(right).skip(left);
            for (column, pixel) in columns {
                let share = self.light_at([column as f32 + 0.5, row]);
                let [red, green, blue] =
                    light.map(|channel| (channel * share * 255.0) as u8);
                *pixel = lit(*pixel, pack(red, green, blue, 0));
            }
        }
    }

    /// The share of its light that falls on a point of the plate: brightest
    /// at the head, fading down the tail and out to either side.
    fn light_at(&self, at: Point) -> f32 {
        let off = from_to(self.head, at);
        let behind = -dot(self.heading, off);
        if behind < 0.0 {
            return 0.0;
        }
        let Falling { tail, width, .. } = self.kind;
        let fade = 1.0 - (behind / tail).min(1.0);
        let aside = cross(self.heading, off).abs();
        self.glow * fade * fade * (1.0 - ease(width.start, width.end, aside))
    }
}

#[cfg(test)]
mod tests {
    use super::super::WIDTH;
    use super::super::night::PLATE_ROWS;
    use super::*;
    use crate::gfx::colour::opaque;

    #[test]
    fn nothing_falls_outside_the_sky() {
        let mut frame = Surface::filled(WIDTH, 200, opaque(0, 0, 0));
        for tick in 0..3000 {
            draw(&mut frame, SKY_ROWS, f64::from(tick));
            draw(&mut frame, PLATE_ROWS - 200, f64::from(tick));
        }
        assert!(frame.pixels().iter().all(|&pixel| pixel == opaque(0, 0, 0)));
    }

    #[test]
    fn a_shooting_star_crosses_the_sky_in_most_windows() {
        let lit_windows = (0..40)
            .filter(|&window| {
                let mut frame =
                    Surface::filled(WIDTH, SKY_ROWS, opaque(0, 0, 0));
                if let Some(faller) =
                    SHOOTING_STAR.faller(f64::from(window) * 450.0 + 20.0)
                {
                    faller.draw(&mut frame, 0);
                }
                frame.pixels().iter().any(|&pixel| pixel != opaque(0, 0, 0))
            })
            .count();
        assert!(
            (20..=36).contains(&lit_windows),
            "{lit_windows} of 40 windows had a shooting star"
        );
    }

    #[test]
    fn whatever_falls_goes_down_and_burns_out_before_its_window_ends() {
        for kind in [&SHOOTING_STAR, &COMET] {
            let opens = (0..100)
                .map(|window| f64::from(window) * kind.window_ticks)
                .find(|opens| kind.faller(opens + 1.0).is_some())
                .expect("one falls in a hundred windows");
            let early = kind
                .faller(opens + f64::from(kind.kindles))
                .expect("it is alight once kindled");
            let late = kind
                .faller(opens + f64::from(kind.dies.start))
                .expect("it is alight until it starts to die");
            assert!(late.head[1] > early.head[1], "it falls");
            assert!(
                kind.faller(opens + f64::from(kind.dies.end)).is_none(),
                "it is gone once it has died"
            );
            assert!(f64::from(kind.dies.end) < kind.window_ticks);
        }
    }

    #[test]
    fn a_faller_is_brightest_at_its_head_and_dark_ahead_of_it() {
        let faller = Faller {
            kind: &SHOOTING_STAR,
            head: [300.0, 700.0],
            heading: [0.8, 0.6],
            glow: 1.0,
        };
        assert_eq!(faller.light_at([300.0, 700.0]), 1.0);
        assert_eq!(
            faller.light_at([308.0, 706.0]),
            0.0,
            "nothing ahead of the head"
        );
        let along_the_tail = faller.light_at([300.0 - 48.0, 700.0 - 36.0]);
        assert!(along_the_tail > 0.0 && along_the_tail < 1.0);
        assert_eq!(
            faller.light_at([300.0 - 3.0, 700.0 + 4.0]),
            0.0,
            "nothing far to the side"
        );
    }
}
