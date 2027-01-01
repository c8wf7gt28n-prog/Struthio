//! The plate a choice stands on. The one that is lit has the frame of the
//! picture on the box, yellow without and red within, and the box's stripes on
//! either side of its words; any other has a thin line around it.
use super::palette::{CREAM, GOLD_PALE, INK, NIGHT};
use super::theme::SUNSET;
use super::trim::Stripes;
use crate::gfx::colour::mix;
use crate::gfx::{Pixel, Rect, Surface};

/// How round the corners of a plate are.
const RADIUS: i32 = 16;
/// The width of each of the frame's two lines, and of the one around a plate
/// that is not lit.
const FRAME: i32 = 4;
const LINE: i32 = 2;
/// How much of cream there is in that line, and of light in the yellow of the
/// frame when it glows most, of 255.
const LINE_LIGHT: u32 = 72;
const GLOW: u32 = 130;
/// Clear columns between the stripes and the words, and the least a stripe may
/// be.
const BESIDE: i32 = 26;
const SHORTEST: i32 = 12;

/// Draws a plate that is not lit.
pub fn draw_dark(frame: &mut Surface, spot: Rect) {
    let line = mix(NIGHT, CREAM, LINE_LIGHT);
    frame.fill_rounded(spot, RADIUS, line, INK);
    frame.fill_rounded(spot.grown(-LINE), RADIUS - LINE, NIGHT, line);
}

/// Draws the plate that is lit. `glow`, from 0 to 1, is how brightly at this
/// moment.
pub fn draw_lit(frame: &mut Surface, spot: Rect, glow: f32) {
    let [yellow, .., red] = SUNSET;
    let yellow =
        mix(yellow, GOLD_PALE, (glow.clamp(0.0, 1.0) * GLOW as f32) as u32);
    frame.fill_rounded(spot, RADIUS, yellow, INK);
    frame.fill_rounded(spot.grown(-FRAME), RADIUS - FRAME, red, yellow);
    frame.fill_rounded(spot.grown(-2 * FRAME), RADIUS - 2 * FRAME, INK, red);
}

/// Lays the stripes on a lit plate from both of its ends as far as `words`
/// columns in its middle.
pub fn lay_stripes(frame: &mut Surface, spot: Rect, words: i32) {
    let within = spot.grown(-2 * FRAME);
    let run = (within.w - words) / 2 - BESIDE;
    if run >= SHORTEST {
        close_in(frame, within, stripes_on(spot), &SUNSET, run);
    }
}

/// Draws a lit plate that is waited for: its stripes close in from both of its
/// ends as `progress` goes from 0 to 1.
pub fn draw_filling(frame: &mut Surface, spot: Rect, progress: f32) {
    draw_lit(frame, spot, 0.0);
    let within = spot.grown(-2 * FRAME);
    close_in(
        frame,
        within,
        stripes_on(spot),
        &SUNSET,
        (within.w as f32 / 2.0 * progress) as i32,
    );
}

/// The stripes of a plate are as large as it is.
fn stripes_on(spot: Rect) -> Stripes {
    Stripes { rows: spot.h / 8, gap: 3 }
}

/// Draws stripes that come `run` columns in from both ends of an area, halfway
/// down it.
pub fn close_in(
    frame: &mut Surface,
    area: Rect,
    stripes: Stripes,
    colours: &[Pixel; 4],
    run: i32,
) {
    for left in [area.x, area.right() - run] {
        stripes.draw(
            frame,
            colours,
            area.y + (area.h - stripes.height()) / 2,
            |_| (left, run),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;

    const SPOT: Rect = Rect::new(20, 10, 300, 80);

    #[test]
    fn a_plate_keeps_to_its_spot_and_only_the_lit_one_wears_the_frame() {
        let [mut dark, mut lit] = [
            Surface::filled(340, 100, BLACK),
            Surface::filled(340, 100, BLACK),
        ];
        draw_dark(&mut dark, SPOT);
        draw_lit(&mut lit, SPOT, 0.0);
        for frame in [&dark, &lit] {
            let outside =
                |x: usize, y: usize| !SPOT.contains(x as i32, y as i32);
            assert!((0..100).all(|y| {
                (0..340).all(|x| !outside(x, y) || frame.at(x, y) == BLACK)
            }));
        }
        let [yellow, .., red] = SUNSET;
        assert_eq!(
            [lit.at(20, 50), lit.at(24, 50), lit.at(28, 50)],
            [yellow, red, INK]
        );
        assert!(!dark.pixels().contains(&yellow));
    }

    #[test]
    fn stripes_stay_clear_of_the_words_and_give_way_to_long_ones() {
        let striped = |words: i32| {
            let mut frame = Surface::filled(340, 100, BLACK);
            lay_stripes(&mut frame, SPOT, words);
            let lit = |x: &usize| (0..100).any(|y| frame.at(*x, y) != BLACK);
            (0..340).filter(lit).collect::<Vec<usize>>()
        };
        let columns = striped(100);
        assert_eq!((columns[0], columns.last()), (28, Some(&311)));
        assert!(
            columns.iter().all(|x| (*x as i32 - 170).abs() >= 50 + BESIDE - 1)
        );
        assert!(striped(260).is_empty());
    }
}
