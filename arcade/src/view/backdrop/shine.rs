//! What shines in the night: light that comes and goes over paint that stays.
//!
//! A lamp in the city, the gold of a vine, a star: what each adds to its paint
//! at its brightest is worked out once, as a pixel of colour and no cover. What
//! it adds at a moment is told as a gain: 256 is all of it, 0 none, and less
//! than nothing darkens the paint.
use super::grade::{Graded, cut_out};
use crate::gfx::colour::{PAIR, lit, pack};
use crate::gfx::{Cutout, Pixel};

/// The gain at which all of a light is seen.
pub(super) const FULL_GAIN: i32 = 256;

/// A light fainter than this in every channel, in steps of 255, cannot be seen
/// even at its brightest, and is not worth a sum every frame.
const FAINTEST: u8 = 4;

/// The light that the points of a plate add to their paint at their brightest.
pub(super) struct Shine(Cutout);

impl Shine {
    /// Finds it, when `share` says how much of its own colour a point adds on a
    /// row of the plate. A point that is only half there adds half of that.
    pub fn of(
        plate: &[Graded],
        share: impl Fn(usize, &Graded) -> f32,
    ) -> Shine {
        Shine(cut_out(plate, |row, point| {
            let solid = f32::from(point.alpha) / 255.0;
            light_of(point.colour, share(row, point) * solid)
        }))
    }

    /// Adds it to one row of the plate, at the gain that each column has.
    pub fn add(
        &self,
        row: usize,
        onto: &mut [Pixel],
        gain: impl Fn(usize) -> i32,
    ) {
        for (first, lights) in self.0.stretches(row) {
            let columns = onto.iter_mut().enumerate().skip(first);
            for ((column, pixel), &light) in columns.zip(lights) {
                *pixel = swollen(*pixel, light, gain(column));
            }
        }
    }
}

/// A `share` of a colour as a light: nothing at all if it is too faint to see.
pub(super) fn light_of(colour: [u8; 3], share: f32) -> Pixel {
    if share <= 0.0 {
        return 0;
    }
    let [red, green, blue] =
        colour.map(|channel| (f32::from(channel) * share + 0.5) as u8);
    if red.max(green).max(blue) < FAINTEST {
        0
    } else {
        pack(red, green, blue, 0)
    }
}

/// A solid pixel with a light added at a gain, each channel stopping at white.
/// What is taken away must be no more than the pixel has.
pub(super) fn swollen(pixel: Pixel, light: Pixel, gain: i32) -> Pixel {
    let share = gain.unsigned_abs();
    let red_blue = (((light & PAIR) * share) >> 8) & PAIR;
    let green = (((light >> 8) & PAIR) * share) & !PAIR;
    let part = red_blue | green;
    if gain < 0 { pixel - part } else { lit(pixel, part) }
}

#[cfg(test)]
mod tests {
    use super::super::WIDTH;
    use super::*;
    use crate::gfx::colour::opaque;

    #[test]
    fn a_gain_adds_a_share_of_a_light_and_stops_at_white() {
        let light = light_of([100, 200, 40], 1.0);
        assert_eq!(swollen(opaque(10, 20, 30), light, 0), opaque(10, 20, 30));
        assert_eq!(
            swollen(opaque(10, 20, 30), light, 128),
            opaque(60, 120, 50)
        );
        assert_eq!(
            swollen(opaque(200, 100, 250), light, FULL_GAIN),
            opaque(255, 255, 255)
        );
    }

    #[test]
    fn a_gain_below_nothing_takes_a_share_of_the_light_away() {
        let light = light_of([100, 200, 40], 1.0);
        assert_eq!(
            swollen(opaque(100, 200, 40), light, -64),
            opaque(75, 150, 30)
        );
        assert_eq!(
            swollen(opaque(100, 200, 40), light, -FULL_GAIN),
            opaque(0, 0, 0)
        );
    }

    /// The columns of a row of the plate that shine are looked at, when these
    /// are the bright ones.
    fn looked_at(rows: &[&[usize]], row: usize) -> Vec<std::ops::Range<usize>> {
        let point = |bright: bool| Graded {
            painted: [0; 3],
            colour: [if bright { 200 } else { 0 }; 3],
            alpha: 255,
        };
        let plate: Vec<Graded> = rows
            .iter()
            .flat_map(|bright| {
                (0..WIDTH).map(move |x| point(bright.contains(&x)))
            })
            .collect();
        let shine = Shine::of(&plate, |_, _| 1.0);
        shine
            .0
            .stretches(row)
            .map(|(first, lights)| first..first + lights.len())
            .collect()
    }

    #[test]
    fn a_row_with_nothing_to_do_has_no_stretches() {
        assert_eq!(looked_at(&[&[]], 0), []);
    }

    #[test]
    fn near_neighbours_share_a_stretch_and_far_ones_do_not() {
        let rows: [&[usize]; 2] = [&[10, 11, 17, 400, 767], &[5]];
        assert_eq!(looked_at(&rows, 0), [10..18, 400..401, 767..768]);
        assert_eq!(looked_at(&rows, 1).first(), Some(&(5..6)));
    }
}
