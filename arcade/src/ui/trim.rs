//! The trim of the cabinet: panels and the gold rail along their edge, plates
//! with cut corners, and the four stripes of the game's box.
use super::palette::{GOLD, GOLD_DEEP, GOLD_PALE, INK, NIGHT};
use crate::gfx::colour::{BLACK, mix};
use crate::gfx::{Pixel, Rect, Surface};

/// Rows of the rail.
const RAIL_ROWS: i32 = 6;
/// The corners of a plate are cut this deep.
const PLATE_CUT: i32 = 7;
/// Rows of a stripe, and of the gap below it.
const STRIPE_ROWS: i32 = 18;
const STRIPE_GAP: i32 = 4;
/// Rows from the top of the first stripe to the foot of the last.
pub const STRIPES_ROWS: i32 = 4 * STRIPE_ROWS + 3 * STRIPE_GAP;
/// How far into shade a stripe falls from its top to its foot, of 255.
const STRIPE_SHADE: i32 = 60;

/// Paints a panel: night, darker towards its foot.
pub fn draw_panel(frame: &mut Surface, area: Rect) {
    frame.shade(area, NIGHT, INK);
}

/// Lays the rail along the top edge of a panel.
pub fn draw_rail(frame: &mut Surface, area: Rect) {
    let half = Rect::new(area.x, area.y, area.w, RAIL_ROWS / 2);
    frame.shade(half, GOLD_PALE, GOLD);
    frame.shade(half.moved(0, half.h), GOLD, GOLD_DEEP);
}

/// Draws a plate with its corners cut, shaded from its top to its foot.
pub fn draw_plate(frame: &mut Surface, spot: Rect, top: Pixel, foot: Pixel) {
    for row in 0..spot.h {
        let inset = (PLATE_CUT - row.min(spot.h - 1 - row)).max(0);
        let colour = mix(top, foot, (row * 255 / spot.h.max(1)) as u32);
        frame.fill(Rect::new(spot.x + inset, spot.y + row, spot.w - 2 * inset, 1), colour);
    }
}

/// Draws the four stripes with the first one's top at row `top`, as bright as `bright` of 255. `run` says
/// which columns of a row of the frame they cover: where they start, and how many.
pub fn draw_stripes(frame: &mut Surface, colours: &[Pixel; 4], top: i32, bright: u32, run: impl Fn(i32) -> (i32, i32)) {
    for (stripe, colour) in (0..).zip(colours) {
        for row in 0..STRIPE_ROWS {
            let level = top + stripe * (STRIPE_ROWS + STRIPE_GAP) + row;
            let colour = mix(*colour, BLACK, (row * STRIPE_SHADE / STRIPE_ROWS) as u32);
            let (left, columns) = run(level);
            frame.fill(Rect::new(left, level, columns, 1), mix(BLACK, colour, bright));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_stripes_take_the_rows_they_say_they_do() {
        let mut frame = Surface::filled(40, 200, BLACK);
        let colours = [1, 2, 3, 4].map(|shade| 0xFF00_0000 | (shade * 0x30));
        draw_stripes(&mut frame, &colours, 20, 255, |_| (10, 20));
        let painted: Vec<usize> = (0..200).filter(|y| frame.at(15, *y) != BLACK).collect();
        assert_eq!((painted.len() as i32, painted[0]), (4 * STRIPE_ROWS, 20));
        assert_eq!(painted.last(), Some(&(20 + STRIPES_ROWS as usize - 1)));
        assert!((0..200).all(|y| frame.at(9, y) == BLACK && frame.at(30, y) == BLACK));
    }

    #[test]
    fn a_rail_keeps_to_the_top_of_its_panel() {
        let mut frame = Surface::filled(8, 40, BLACK);
        draw_rail(&mut frame, Rect::new(0, 10, 8, 20));
        assert!((0..40).all(|y| (frame.at(3, y) != BLACK) == (10..16).contains(&y)));
    }
}
