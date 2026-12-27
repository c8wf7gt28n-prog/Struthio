//! The pillars: the near plate. Two walls of arches and vines either side of
//! the tower, with the night showing between and through them. Gold glints
//! run up the vines, and a shimmer climbs the pillars' cyan edges.
use super::grade::Graded;
use super::light::{FULL_GAIN, glow_of, lift};
use super::tide::Lit;
use super::waves::{hump, phase};
use super::{PLAYFIELD_ROWS, WIDTH};
use crate::gfx::surface::premultiply;
use crate::gfx::{Cutout, Pixel, Stamp, Surface};

/// Paint this solid, of 255, is stone: the night does not show through it.
const STONE: u8 = 240;

/// How many plate rows the playfield shows: each is drawn one and a half times.
pub(super) const WINDOW_ROWS: usize = 768;

/// A glint takes this many ticks to run its course up the vines.
const GLINT_TICKS: f32 = 300.0;
/// How far a glint's cycle moves on from one plate row to the next, and from
/// one column to the next: together they tilt the glint across the pillar.
const GLINT_CYCLES_PER_ROW: f32 = 0.0009;
const GLINT_CYCLES_PER_COLUMN: f64 = 0.0004;
/// The near plate lay to the right of the rear one in the old game's texture,
/// and a glint's cycle counted columns from the left of both.
const GLINT_FIRST_COLUMN: f32 = 768.5;
/// At its brightest a glint nearly doubles the gold under it.
const GLINT_LIGHT: f32 = 0.9;
/// The shimmer climbs the cyan edges once in this many ticks and plate rows.
const SHIMMER_TICKS: f32 = 480.0;
const SHIMMER_ROWS: f32 = 900.0;
const SHIMMER_LIGHT: f32 = 0.22;
/// How much of a glint all of the gold shows as the music's beat lands, in 256ths.
const GLINT_ON_THE_BEAT: f32 = 100.0;

/// One whole cycle, as the glints count along a row: the sum wraps by itself.
const CYCLE: f64 = 4_294_967_296.0;
/// The glint's brightness is kept for two to this power points of its cycle.
const GLINT_STEP_BITS: u32 = 10;
const GLINT_STEPS: usize = 1 << GLINT_STEP_BITS;

/// The near plate, where it is painted, and what on it catches the light.
pub(super) struct Pillars {
    plate: Lit,
    gold: Sparks,
    cyan: Sparks,
    /// How bright a glint is at each point of its cycle, in 256ths.
    glint: Vec<u16>,
}

/// The points of a plate that catch one kind of light, row by row.
struct Sparks {
    /// Where each row's sparks start, and one more for the end.
    starts: Vec<u32>,
    sparks: Vec<Spark>,
}

struct Spark {
    x: u16,
    /// The light this point adds when its kind is at its brightest.
    glow: Pixel,
}

impl Pillars {
    pub fn new(graded: &[Graded]) -> Pillars {
        let mut plate = Surface::new(WIDTH, graded.len() / WIDTH);
        for (pixel, point) in plate.pixels_mut().iter_mut().zip(graded) {
            let [red, green, blue] = point.colour;
            *pixel = premultiply(red, green, blue, if point.alpha >= STONE { 255 } else { point.alpha });
        }
        let glint = (0..GLINT_STEPS)
            .map(|step| (hump((step as f32 + 0.5) / GLINT_STEPS as f32).powi(12) * FULL_GAIN as f32).round() as u16)
            .collect();
        Pillars {
            plate: Lit::new(Cutout::of(&plate)),
            gold: Sparks::find(graded, |point| GLINT_LIGHT * goldness(point)),
            cyan: Sparks::find(graded, |point| SHIMMER_LIGHT * cyanness(point)),
            glint,
        }
    }

    /// Lays the pillars over `rows`, which already hold the night, showing
    /// the plate from row `top` down. With `alive` false nothing glints.
    pub fn draw(&mut self, rows: &mut [Pixel], top: usize, ticks: f64, beat: f32, alive: bool) {
        for (out, line) in rows.as_chunks_mut::<WIDTH>().0.iter_mut().zip(0..) {
            let row = top + plate_row(line);
            if alive {
                self.plate.at(row, ticks).lay_row(row, 0..WIDTH, Stamp::OVER, out);
                self.glint(out, row, ticks, beat);
                self.shimmer(out, row, ticks);
            } else {
                self.plate.still().lay_row(row, 0..WIDTH, Stamp::OVER, out);
            }
        }
    }

    /// Adds the gold glints to one drawn row.
    fn glint(&self, out: &mut [Pixel], row: usize, ticks: f64, beat: f32) {
        let cycles_in = (row as f32 + 0.5) * GLINT_CYCLES_PER_ROW + GLINT_FIRST_COLUMN * GLINT_CYCLES_PER_COLUMN as f32;
        let at_left = (f64::from(phase(ticks, GLINT_TICKS, cycles_in)) * CYCLE) as u32;
        let per_column = (GLINT_CYCLES_PER_COLUMN * CYCLE) as u32;
        let on_the_beat = (GLINT_ON_THE_BEAT * beat.clamp(0.0, 1.0)) as u32;
        for spark in self.gold.of(row) {
            let along = at_left.wrapping_add(u32::from(spark.x) * per_column);
            let gain = on_the_beat + u32::from(self.glint[(along >> (u32::BITS - GLINT_STEP_BITS)) as usize]);
            if gain > 0 {
                let pixel = &mut out[spark.x as usize];
                *pixel = lift(*pixel, spark.glow, gain);
            }
        }
    }

    /// Adds the cyan shimmer to one drawn row.
    fn shimmer(&self, out: &mut [Pixel], row: usize, ticks: f64) {
        let along = phase(ticks, SHIMMER_TICKS, (row as f32 + 0.5) / SHIMMER_ROWS);
        let gain = (hump(along).powi(10) * FULL_GAIN as f32).round() as u32;
        if gain > 0 {
            for spark in self.cyan.of(row) {
                let pixel = &mut out[spark.x as usize];
                *pixel = lift(*pixel, spark.glow, gain);
            }
        }
    }
}

/// The row of the plate's window that a playfield row shows: the window
/// stretched to the playfield, each point taking the nearest row, as the old
/// game's sampler did.
fn plate_row(line: usize) -> usize {
    ((2 * line + 1) * (WINDOW_ROWS - 1) + PLAYFIELD_ROWS) / (2 * PLAYFIELD_ROWS)
}

/// How much a point is the gold of a vine, 0 to 1.
fn goldness(point: &Graded) -> f32 {
    let [red, green, blue] = point.old_unit();
    if green >= blue && point.peak() >= 0.35 { ((red - blue - 0.20) * 3.0).clamp(0.0, 1.0) } else { 0.0 }
}

/// How much a point is the cyan of a pillar's edge, 0 to 1.
fn cyanness(point: &Graded) -> f32 {
    let [red, green, blue] = point.old_unit();
    ((green.min(blue) - red - 0.12) * 3.333).clamp(0.0, 1.0)
}

impl Sparks {
    /// Finds the points of a plate that catch a light, from how much of the
    /// plate's own colour each adds at the light's brightest.
    fn find(graded: &[Graded], share: impl Fn(&Graded) -> f32) -> Sparks {
        let mut found = Sparks { starts: vec![0], sparks: Vec::new() };
        for row in graded.as_chunks::<WIDTH>().0 {
            for (x, point) in row.iter().enumerate().filter(|(_, point)| point.alpha > 0) {
                let glow = glow_of(point.colour, share(point) * f32::from(point.alpha) / 255.0);
                if glow != 0 {
                    found.sparks.push(Spark { x: x as u16, glow });
                }
            }
            found.starts.push(found.sparks.len() as u32);
        }
        found
    }

    fn of(&self, row: usize) -> &[Spark] {
        &self.sparks[self.starts[row] as usize..self.starts[row + 1] as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::backdrop::PLATE_ROWS;

    #[test]
    fn the_window_is_stretched_over_the_whole_playfield() {
        assert_eq!(plate_row(0), 0);
        assert_eq!(plate_row(PLAYFIELD_ROWS - 1), WINDOW_ROWS - 1);
        let rows: Vec<usize> = (0..PLAYFIELD_ROWS).map(plate_row).collect();
        assert!(rows.windows(2).all(|pair| pair[1] == pair[0] || pair[1] == pair[0] + 1), "no row is skipped");
    }

    #[test]
    fn the_stretch_takes_the_rows_the_old_sampler_took() {
        // floor(top + (line + 0.5) / 1152 * 767 + 0.5), from the old vertex shader.
        for line in [0, 1, 2, 3, 100, 575, 576, 1000, 1151] {
            let sampled = ((line as f64 + 0.5) / 1152.0 * 767.0 + 0.5).floor() as usize;
            assert_eq!(plate_row(line), sampled, "line {line}");
        }
    }

    #[test]
    fn gold_is_warm_and_bright_and_cyan_is_cold() {
        let point = |old: [u8; 3]| Graded { old, colour: old, alpha: 255 };
        assert!(goldness(&point([230, 180, 60])) > 0.9);
        assert_eq!(goldness(&point([60, 30, 10])), 0.0, "too dim to glint");
        assert_eq!(goldness(&point([40, 200, 230])), 0.0);
        assert!(cyanness(&point([40, 200, 230])) > 0.9);
        assert_eq!(cyanness(&point([230, 180, 60])), 0.0);
    }

    /// Pillars of gold in the first hundred columns and of stone in the rest.
    fn gilded() -> Pillars {
        let gold = Graded { old: [230, 180, 60], colour: [200, 160, 50], alpha: 255 };
        let stone = Graded { old: [40, 40, 44], colour: [40, 40, 44], alpha: 255 };
        let columns = (0..WIDTH * PLATE_ROWS).map(|index| index % WIDTH);
        Pillars::new(&columns.map(|column| if column < 100 { gold } else { stone }).collect::<Vec<_>>())
    }

    /// The same 300 rows as they are drawn, and as the tide alone would light them.
    fn drawn_and_lit(pillars: &mut Pillars, ticks: f64, beat: f32) -> [Vec<Pixel>; 2] {
        const TOP: usize = 900;
        let mut drawn = vec![0xff00_0000; WIDTH * 300];
        pillars.draw(&mut drawn, TOP, ticks, beat, true);
        let mut lit = drawn.clone();
        for (out, line) in lit.as_chunks_mut::<WIDTH>().0.iter_mut().zip(0..) {
            let row = TOP + plate_row(line);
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
            assert!(drawn.iter().zip(&lit).all(|(drawn, lit)| drawn >= lit), "a glint only adds light");
            let stone =
                |rows: &[Pixel]| -> Vec<Pixel> { rows.chunks(WIDTH).flat_map(|row| row[100..].to_vec()).collect() };
            assert_eq!(stone(&drawn), stone(&lit));
            glinted |= drawn != lit;
        }
        assert!(glinted, "at some time in its cycle a glint is on these rows");
    }

    #[test]
    fn all_of_the_gold_shines_on_the_beat() {
        let mut pillars = gilded();
        let [drawn, lit] = drawn_and_lit(&mut pillars, 40.0, 1.0);
        assert!(drawn.chunks(WIDTH).zip(lit.chunks(WIDTH)).all(|(drawn, lit)| (0..100).all(|x| drawn[x] > lit[x])));
    }

    #[test]
    fn with_nothing_alive_the_pillars_are_their_paint() {
        let mut pillars = gilded();
        let mut rows = vec![0; WIDTH * 300];
        pillars.draw(&mut rows, 900, 40.0, 1.0, false);
        assert!(rows.chunks(WIDTH).all(|row| row[0] == 0xff32_a0c8 && row[100] == 0xff2c_2828));
    }
}
