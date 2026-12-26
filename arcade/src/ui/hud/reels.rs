//! The reels of the score, as in an old pinball cabinet: a drum of figures for each place, and each drum rolls
//! to its new figure at its own pace.
use super::pictures::GOLDS;
use crate::gfx::colour::{rgb, rgba};
use crate::gfx::{Align, Lettering, Pixel, Rect, Stamp, Surface};
use crate::ui::palette::{GOLD_DEEP, GOLD_PALE, INK};

/// The places of the score, and the highest score there is room for.
const PLACES: usize = 7;
const HIGHEST: i64 = 9_999_999;
/// The window over a drum, and the columns from one window to the next.
const WINDOW: Rect = Rect::new(0, 0, 36, 44);
const STEP: i32 = 38;
/// The width of all the windows.
pub const WIDTH: i32 = PLACES as i32 * STEP - (STEP - WINDOW.w);
pub const HEIGHT: i32 = WINDOW.h;
/// Frame pixels to a pixel of a figure.
const FIGURE_SCALE: i32 = 5;
/// How far a drum turns in a tick, in figures.
const TURN: f32 = 0.34;
/// The enamel of a drum, and the figures on it that are not lit.
const ENAMEL: Pixel = rgb(0x22366E);
const UNLIT: Pixel = rgb(0x3A5496);
/// How dark a drum is where it curves out of sight, of 255, and the light that falls along it: the row where it is
/// brightest, how bright, and how many rows above and below it takes to fade.
const CURVED_AWAY: f32 = 235.0;
const SHEEN: i32 = 11;
const SHEEN_LIGHT: i32 = 46;
const SHEEN_FADES: i32 = 5;

pub struct Reels {
    /// The faces of a drum rolled out flat, nought to nine and nought again: unlit, and lit.
    faces: [Surface; 2],
    /// The light and the dark on a drum, to lay over its window.
    roundness: Surface,
    /// What each drum shows, from the last place of the score to the first: between two figures as it turns.
    drums: [f32; PLACES],
    score: i64,
}

impl Reels {
    pub fn new() -> Reels {
        let unlit = Lettering::plain(FIGURE_SCALE, UNLIT).chiselled();
        let lit = unlit.shaded(GOLD_PALE, GOLD_DEEP).shadowed(INK);
        let faces = [unlit, lit].map(|figures| face(&figures));
        Reels { faces, roundness: roundness(), drums: [0.0; PLACES], score: 0 }
    }

    /// Shows a score at once.
    pub fn set(&mut self, score: i64) {
        self.score = score.clamp(0, HIGHEST);
        self.drums = figures(self.score).map(|figure| figure as f32);
    }

    /// Turns the drums for a tick on their way to `score`.
    pub fn roll(&mut self, score: i64) {
        self.score = score.clamp(0, HIGHEST);
        for (drum, figure) in self.drums.iter_mut().zip(figures(self.score)) {
            let to_go = (figure as f32 - *drum).rem_euclid(10.0);
            *drum = if to_go <= TURN { figure as f32 } else { (*drum + TURN) % 10.0 };
        }
    }

    /// Draws the reels with their top-left corner at (`left`, `top`), `flash` of 255 brighter than they are.
    pub fn draw(&self, frame: &mut Surface, left: i32, top: i32, flash: u8) {
        let written = self.score.max(1).ilog10() as usize + 1;
        for (place, drum) in self.drums.iter().enumerate() {
            let x = left + (PLACES - 1 - place) as i32 * STEP;
            let lit = place < written;
            let face = &self.faces[usize::from(lit)];
            let window = WINDOW.moved(0, (drum * WINDOW.h as f32) as i32);
            frame.stamp_part(face, window, x, top, Stamp::REPLACE);
            if lit && flash > 0 {
                frame.stamp_part(face, window, x, top, Stamp::LIGHT.faded(flash));
            }
            frame.stamp(&self.roundness, x, top, Stamp::OVER);
            // A rim of gold between one drum and the next.
            if place > 0 {
                let rim = Rect::new(x + WINDOW.w, top, STEP - WINDOW.w, WINDOW.h / 2);
                frame.shade(rim, GOLDS[4], GOLDS[1]);
                frame.shade(rim.moved(0, rim.h), GOLDS[1], GOLDS[4]);
            }
        }
    }
}

/// The figures of a score, from its last place to its first.
fn figures(score: i64) -> [i64; PLACES] {
    std::array::from_fn(|place| score / 10_i64.pow(place as u32) % 10)
}

/// The face of a drum rolled out flat: the ten figures one below the other, and the first of them again.
fn face(figures: &Lettering) -> Surface {
    let mut face = Surface::filled(WINDOW.w as usize, 11 * WINDOW.h as usize, ENAMEL);
    for row in 0..11 {
        let top = row * WINDOW.h + (WINDOW.h - figures.height()) / 2;
        face.write(&(row % 10).to_string(), WINDOW.w / 2, top, Align::Centre, figures);
    }
    face
}

/// What makes a flat face look round: it is darker the further it curves away, and light runs along it.
fn roundness() -> Surface {
    let mut round = Surface::new(WINDOW.w as usize, WINDOW.h as usize);
    for row in 0..WINDOW.h {
        let aside = (2 * row + 1 - WINDOW.h) as f32 / WINDOW.h as f32;
        let dark = (1.0 - (1.0 - aside * aside).sqrt()) * CURVED_AWAY;
        let light = SHEEN_LIGHT * (SHEEN_FADES - (row - SHEEN).abs()).max(0) / SHEEN_FADES;
        round.fill(Rect::new(0, row, WINDOW.w, 1), rgba(0x000000, dark as u8));
        round.fill(Rect::new(0, row, WINDOW.w, 1), rgba(0xFFFFFF, light as u8));
    }
    round
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;

    fn drawn(reels: &Reels) -> Surface {
        let mut frame = Surface::filled(WIDTH as usize, HEIGHT as usize, BLACK);
        reels.draw(&mut frame, 0, 0, 0);
        frame
    }

    #[test]
    fn the_drums_roll_to_a_score_within_half_a_second() {
        let (mut rolled, mut set) = (Reels::new(), Reels::new());
        rolled.set(9_850);
        rolled.roll(1_204_730);
        assert_ne!(rolled.drums, figures(1_204_730).map(|figure| figure as f32), "a drum takes its time");
        (0..29).for_each(|_| rolled.roll(1_204_730));
        set.set(1_204_730);
        assert_eq!(drawn(&rolled), drawn(&set));
    }

    #[test]
    fn a_drum_only_ever_turns_one_way() {
        let mut reels = Reels::new();
        reels.set(9);
        reels.roll(10);
        assert_eq!(reels.drums[0], 9.0 + TURN, "on past nine, not back through eight");
        assert_eq!(reels.drums[1], TURN);
    }

    #[test]
    fn a_score_beyond_the_last_place_stays_at_the_highest() {
        let mut reels = Reels::new();
        reels.set(i64::MAX);
        assert_eq!(reels.drums, [9.0; PLACES]);
    }

    #[test]
    fn only_the_figures_of_the_score_are_lit() {
        let (mut nothing, mut fifty) = (Reels::new(), Reels::new());
        nothing.set(0);
        fifty.set(50);
        let (nothing, fifty) = (drawn(&nothing), drawn(&fifty));
        let differ = (0..WIDTH as usize).filter(|x| (0..HEIGHT as usize).any(|y| nothing.at(*x, y) != fifty.at(*x, y)));
        let spot = (WIDTH - 2 * STEP) as usize..(WIDTH - STEP) as usize;
        assert!(differ.clone().count() > 0 && differ.clone().all(|x| spot.contains(&x)));
    }
}
