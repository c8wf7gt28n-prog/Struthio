//! A picture knocked off its place for a moment: the jolt of a hit.
use super::Surface;
use std::ops::Range;

impl Surface {
    /// Moves the picture in `rows` by (`dx`, `dy`) pixels. What is pushed off
    /// one side comes back on the other, as the tower itself wraps; what is
    /// pushed off the top or the foot is lost, and the rows left bare repeat
    /// their neighbour.
    pub fn nudge(&mut self, rows: Range<usize>, dx: i32, dy: i32) {
        let rows = rows.start.min(self.height())..rows.end.min(self.height());
        let width = self.width();
        if rows.is_empty() || width == 0 {
            return;
        }
        let across = dx.rem_euclid(width as i32) as usize;
        if across != 0 {
            rows.clone().for_each(|y| self.row_mut(y).rotate_right(across));
        }
        let most = rows.len() as i32 - 1;
        let down = dy.clamp(-most, most);
        let moved = down.unsigned_abs() as usize * width;
        let band = &mut self.pixels_mut()[rows.start * width..rows.end * width];
        let kept = band.len() - moved;
        if down > 0 {
            band.copy_within(..kept, moved);
            (0..moved).step_by(width).for_each(|bare| band.copy_within(moved..moved + width, bare));
        } else if down < 0 {
            band.copy_within(moved.., 0);
            (kept..kept + moved).step_by(width).for_each(|bare| band.copy_within(kept - width..kept, bare));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture three wide whose pixel at (x, y) is 10 y + x.
    fn numbered(rows: usize) -> Surface {
        let mut picture = Surface::new(3, rows);
        for (y, row) in picture.rows_mut().enumerate() {
            row.iter_mut().enumerate().for_each(|(x, pixel)| *pixel = (10 * y + x) as u32);
        }
        picture
    }

    #[test]
    fn a_nudge_across_wraps_round() {
        let mut picture = numbered(2);
        picture.nudge(0..2, 1, 0);
        assert_eq!(picture.pixels(), [2, 0, 1, 12, 10, 11]);
        picture.nudge(0..2, -1, 0);
        assert_eq!(picture, numbered(2));
    }

    #[test]
    fn a_nudge_down_or_up_repeats_the_row_at_the_edge() {
        let mut picture = numbered(4);
        picture.nudge(1..4, 0, 1);
        assert_eq!(
            picture.pixels(),
            [0, 1, 2, 10, 11, 12, 10, 11, 12, 20, 21, 22],
            "the row above the band is untouched"
        );
        let mut picture = numbered(4);
        picture.nudge(0..3, 0, -2);
        assert_eq!(picture.pixels(), [20, 21, 22, 20, 21, 22, 20, 21, 22, 30, 31, 32]);
    }

    #[test]
    fn a_nudge_further_than_the_band_or_off_the_picture_does_no_harm() {
        let mut picture = numbered(3);
        picture.nudge(0..3, 7, 99);
        assert_eq!(picture.row(2), [2, 0, 1], "every row is the first one, moved across");
        picture.nudge(2..40, 0, -99);
        picture.nudge(9..12, 5, 5);
        Surface::new(0, 0).nudge(0..4, 1, 1);
    }
}
