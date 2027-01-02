//! The pillars: the near plate. Two walls of arches and vines either side of
//! the tower, with the night showing between and through them. Gold glints
//! run up the vines, and a shimmer climbs the pillars' cyan edges.
use super::grade::{Graded, cut_out};
use super::shine::{FULL_GAIN, Shine};
use super::tide::Lit;
use super::waves::{hump, phase};
use super::{MOST_ROWS_BELOW, Now, PILLAR_ROWS};
use crate::gfx::Surface;
use std::array::from_fn;

/// How many rows the plate has: those that were painted, and the dark beneath.
const PLATE_ROWS: usize = PILLAR_ROWS + MOST_ROWS_BELOW;

/// A glint takes this many ticks to run its course up the vines.
const GLINT_TICKS: f32 = 300.0;
/// How far a glint's cycle moves on from one plate row to the next, and from
/// one column to the next: together they tilt the glint across the pillar.
const GLINT_CYCLES_PER_ROW: f32 = 0.0006;
const GLINT_CYCLES_PER_COLUMN: f64 = 0.0004;
/// The near plate lay to the right of the rear one in the old game's texture,
/// and a glint's cycle counted columns from the left of both.
const GLINT_FIRST_COLUMN: f32 = 768.5;
/// At its brightest a glint nearly doubles the gold under it.
const GLINT_LIGHT: f32 = 0.9;
/// The shimmer climbs the cyan edges once in this many ticks and plate rows.
const SHIMMER_TICKS: f32 = 480.0;
const SHIMMER_ROWS: f32 = 1350.0;
const SHIMMER_LIGHT: f32 = 0.22;
/// How much of a glint all of the gold shows as the music's beat lands, in
/// 256ths.
const GLINT_ON_THE_BEAT: f32 = 100.0;

/// A glint counts a whole cycle in as many parts as a `u32` has values, so that
/// a sum past the end of the cycle wraps round to its beginning by itself.
const CYCLE: f64 = (1_u64 << u32::BITS) as f64;
/// The glint's brightness is kept for two to this power points of its cycle.
const GLINT_STEP_BITS: u32 = 10;
const GLINT_STEPS: usize = 1 << GLINT_STEP_BITS;

/// The near plate, and what on it catches the light.
pub(super) struct Pillars {
    plate: Lit,
    gold: Shine,
    cyan: Shine,
    /// The gain of a glint at each point of its cycle.
    glint: [i32; GLINT_STEPS],
}

impl Pillars {
    pub fn new(plate: &[Graded]) -> Pillars {
        Pillars {
            plate: Lit::new(cut_out(plate, |_, point| point.paint())),
            gold: Shine::of(plate, |_, point| GLINT_LIGHT * goldness(point)),
            cyan: Shine::of(plate, |_, point| SHIMMER_LIGHT * cyanness(point)),
            glint: from_fn(|step| {
                let along = (step as f32 + 0.5) / GLINT_STEPS as f32;
                (hump(along).powi(12) * FULL_GAIN as f32).round() as i32
            }),
        }
    }

    /// Lays the pillars over a frame that already holds the night, showing the
    /// plate from row `top` down, alive at a moment, or for a calm player as it
    /// is painted.
    pub fn draw(&mut self, frame: &mut Surface, top: usize, now: Option<Now>) {
        for (row, out) in (top..PLATE_ROWS).zip(frame.rows_mut()) {
            self.plate.lay_row(row, now.map(|now| now.ticks), out);
            if let Some(now) = now {
                self.gold.add(row, out, self.glint(row, now));
                let gain = shimmer(row, now.ticks);
                self.cyan.add(row, out, |_| gain);
            }
        }
    }

    /// The gain of the gold at every column of a row.
    fn glint(&self, row: usize, now: Now) -> impl Fn(usize) -> i32 {
        let cycles_in = (row as f32 + 0.5) * GLINT_CYCLES_PER_ROW
            + GLINT_FIRST_COLUMN * GLINT_CYCLES_PER_COLUMN as f32;
        let at_left = (f64::from(phase(now.ticks, GLINT_TICKS, cycles_in))
            * CYCLE) as u32;
        let per_column = (GLINT_CYCLES_PER_COLUMN * CYCLE) as u32;
        let on_the_beat = (GLINT_ON_THE_BEAT * now.beat) as i32;
        move |column| {
            let along = at_left.wrapping_add(column as u32 * per_column);
            let step = along >> (u32::BITS - GLINT_STEP_BITS);
            on_the_beat + self.glint[step as usize]
        }
    }
}

/// The gain of the cyan edges on a row.
fn shimmer(row: usize, ticks: f64) -> i32 {
    let along = phase(ticks, SHIMMER_TICKS, (row as f32 + 0.5) / SHIMMER_ROWS);
    (hump(along).powi(10) * FULL_GAIN as f32).round() as i32
}

/// How much a point is the gold of a vine, 0 to 1.
fn goldness(point: &Graded) -> f32 {
    let [red, green, blue] = point.as_painted();
    if green >= blue && point.peak() >= 0.43 {
        ((red - blue - 0.28) * 1.6).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// How much a point is the cyan of a pillar's edge, 0 to 1.
fn cyanness(point: &Graded) -> f32 {
    let [red, green, blue] = point.as_painted();
    ((green.min(blue) - red - 0.20) * 1.8).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::super::WIDTH;
    use super::*;
    use crate::gfx::Pixel;

    #[test]
    fn gold_is_warm_and_bright_and_cyan_is_cold() {
        let point = |painted| Graded { painted, colour: [0; 3], alpha: 255 };
        assert!(goldness(&point([250, 200, 20])) > 0.9);
        assert_eq!(goldness(&point([60, 30, 10])), 0.0, "too dim to glint");
        assert_eq!(goldness(&point([20, 210, 240])), 0.0);
        assert!(cyanness(&point([20, 210, 240])) > 0.9);
        assert_eq!(cyanness(&point([250, 200, 20])), 0.0);
    }

    /// Pillars of gold in the first hundred columns and of stone in the rest.
    fn gilded() -> Pillars {
        let gold = Graded {
            painted: [230, 180, 60],
            colour: [200, 160, 50],
            alpha: 255,
        };
        let stone =
            Graded { painted: [40, 40, 44], colour: [40, 40, 44], alpha: 255 };
        let columns = (0..WIDTH * PLATE_ROWS).map(|index| index % WIDTH);
        Pillars::new(
            &columns
                .map(|column| if column < 100 { gold } else { stone })
                .collect::<Vec<_>>(),
        )
    }

    /// The same 300 rows as they are drawn, and as the tide alone would light
    /// them.
    fn drawn_and_lit(
        pillars: &mut Pillars,
        ticks: f64,
        beat: f32,
    ) -> [Vec<Pixel>; 2] {
        const TOP: usize = 900;
        let mut frame = Surface::filled(WIDTH, 300, 0xff00_0000);
        pillars.draw(&mut frame, TOP, Some(Now { ticks, beat }));
        let drawn = frame.pixels().to_vec();
        let mut lit = drawn.clone();
        for (out, row) in lit.as_chunks_mut::<WIDTH>().0.iter_mut().zip(TOP..) {
            out.copy_from_slice(&pillars.plate.row(row, ticks));
        }
        [drawn, lit]
    }

    #[test]
    fn a_glint_brightens_the_gold_it_crosses_and_nothing_else() {
        let mut pillars = gilded();
        let mut glinted = false;
        for tick in (0..GLINT_TICKS as u32).step_by(20) {
            let [drawn, lit] = drawn_and_lit(&mut pillars, tick.into(), 0.0);
            assert!(
                drawn.iter().zip(&lit).all(|(drawn, lit)| drawn >= lit),
                "a glint only adds light"
            );
            let stone = |rows: &[Pixel]| -> Vec<Pixel> {
                rows.chunks(WIDTH).flat_map(|row| row[100..].to_vec()).collect()
            };
            assert_eq!(stone(&drawn), stone(&lit));
            glinted |= drawn != lit;
        }
        assert!(glinted, "at some time in its cycle a glint is on these rows");
    }

    #[test]
    fn all_of_the_gold_shines_on_the_beat() {
        let mut pillars = gilded();
        let [drawn, lit] = drawn_and_lit(&mut pillars, 40.0, 1.0);
        assert!(
            drawn
                .chunks(WIDTH)
                .zip(lit.chunks(WIDTH))
                .all(|(drawn, lit)| (0..100).all(|x| drawn[x] > lit[x]))
        );
    }

    #[test]
    fn with_nothing_alive_the_pillars_are_their_paint() {
        let mut pillars = gilded();
        let mut frame = Surface::new(WIDTH, 300);
        pillars.draw(&mut frame, 900, None);
        assert!(
            frame
                .rows()
                .all(|row| row[0] == 0xff32_a0c8 && row[100] == 0xff2c_2828)
        );
    }
}
