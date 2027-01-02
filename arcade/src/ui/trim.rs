//! The trim of the game's box: its four stripes, the panel under the picture with
//! its rail of gold, and the rules beside the small print.
use super::palette::{GOLD, GOLD_DEEP, GOLD_PALE, INK, NIGHT};
use crate::gfx::colour::{rgb, tinted};
use crate::gfx::{Pixel, Rect, Surface};

/// Rows of the rail.
const RAIL_ROWS: i32 = 6;

/// How large the four stripes are: the rows of each, and the clear rows between
/// two.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stripes {
    pub rows: i32,
    pub gap: i32,
}

/// Paints a panel: night, darker towards its foot, with the rail along its top
/// edge.
pub fn draw_panel(frame: &mut Surface, area: Rect) {
    frame.shade(area, NIGHT, INK);
    let half = Rect { h: RAIL_ROWS / 2, ..area };
    frame.shade(half, GOLD_PALE, GOLD);
    frame.shade(half.moved(0, half.h), GOLD, GOLD_DEEP);
}

/// Lays a level rule on either side of some words, as the box has beside its
/// small print: from both ends of a `column`, which is as many rows as they are
/// thick, to within `gap` columns of the `words` in the middle of it. Words
/// that leave room for no more than a stub get none.
pub fn draw_rules(
    frame: &mut Surface,
    column: Rect,
    words: i32,
    gap: i32,
    ink: Pixel,
) {
    let run = (column.w - words) / 2 - gap;
    if run >= 8 * column.h {
        for left in [column.x, column.right() - run] {
            frame.fill(Rect { x: left, w: run, ..column }, ink);
        }
    }
}

/// The row at which something so many `rows` high begins if it is to stand
/// halfway down an area.
pub fn halfway_down(area: Rect, rows: i32) -> i32 {
    area.y + (area.h - rows) / 2
}

impl Stripes {
    /// Clear columns between the stripes and the words they run up to.
    pub const BESIDE_WORDS: i32 = 26;
    /// How far into shade a stripe falls from its top to its foot, of 255.
    const SHADE: i32 = 34;

    /// Rows from the top of the first stripe to the foot of the last.
    pub const fn height(self) -> i32 {
        4 * self.rows + 3 * self.gap
    }

    /// Draws them halfway down an area, `run` columns in from both of its ends.
    pub fn close_in(
        self,
        frame: &mut Surface,
        area: Rect,
        colours: &[Pixel; 4],
        run: i32,
    ) {
        let top = halfway_down(area, self.height());
        for left in [area.x, area.right() - run] {
            self.draw(frame, colours, top, |_| (left, run));
        }
    }

    /// Draws them with the first one's top at row `top`. `run` says which
    /// columns of a row of the frame they cover: where they start, and how
    /// many.
    pub fn draw(
        self,
        frame: &mut Surface,
        colours: &[Pixel; 4],
        top: i32,
        run: impl Fn(i32) -> (i32, i32),
    ) {
        for (stripe, colour) in (0..).zip(colours) {
            for row in 0..self.rows {
                let level = top + stripe * (self.rows + self.gap) + row;
                let light = 255 - (row * Stripes::SHADE / self.rows) as u32;
                let (left, columns) = run(level);
                frame.fill(
                    Rect::new(left, level, columns, 1),
                    tinted(*colour, rgb(light * 0x01_0101)),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{BLACK, rgba, unpack};

    const STRIPES: Stripes = Stripes { rows: 18, gap: 4 };

    #[test]
    fn four_stripes_take_the_rows_they_say_they_do() {
        let mut frame = Surface::filled(40, 200, BLACK);
        let colours = [1, 2, 3, 4].map(|shade| rgb(shade * 0x30));
        STRIPES.draw(&mut frame, &colours, 20, |_| (10, 20));
        let painted: Vec<usize> =
            (0..200).filter(|y| frame.at(15, *y) != BLACK).collect();
        assert_eq!((painted.len(), painted[0]), (4 * 18, 20));
        assert_eq!(painted.last(), Some(&(20 + STRIPES.height() as usize - 1)));
        assert!(
            (0..200)
                .all(|y| frame.at(9, y) == BLACK && frame.at(30, y) == BLACK)
        );
    }

    #[test]
    fn stripes_that_can_be_seen_through_are_so_alike_in_every_row() {
        let mut frame = Surface::new(1, 100);
        STRIPES.draw(&mut frame, &[rgba(0xFFC040, 100); 4], 0, |_| (0, 1));
        assert!(
            frame
                .pixels()
                .iter()
                .all(|pixel| [0, 100].contains(&(pixel >> 24)))
        );
    }

    #[test]
    fn rules_run_from_the_ends_of_their_column_to_the_words_or_not_at_all() {
        let ruled = |words: i32| {
            let mut frame = Surface::filled(100, 4, BLACK);
            draw_rules(&mut frame, Rect::new(10, 1, 80, 1), words, 5, GOLD);
            assert!(
                frame
                    .row(0)
                    .iter()
                    .chain(frame.row(2))
                    .all(|pixel| *pixel == BLACK)
            );
            (0..100).filter(|x| frame.at(*x, 1) == GOLD).collect::<Vec<usize>>()
        };
        assert_eq!(ruled(40), Vec::from_iter((10..25).chain(75..90)));
        assert_eq!((ruled(54).len(), ruled(56).len()), (16, 0));
    }

    #[test]
    fn a_rail_keeps_to_the_top_of_its_panel() {
        let mut frame = Surface::filled(8, 40, BLACK);
        draw_panel(&mut frame, Rect::new(0, 10, 8, 20));
        let golden = |y| unpack(frame.at(3, y))[0] > 128;
        assert!((0..40).all(|y| golden(y) == (10..16).contains(&y)));
    }
}
