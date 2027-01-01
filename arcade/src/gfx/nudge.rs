//! Moving a picture by a few pixels: the jolt of a blow.
use super::Surface;
use std::cmp::Ordering;

impl Surface {
    /// Moves the whole picture by (`dx`, `dy`) pixels. What is pushed off one
    /// side comes back on the other, as the tower itself wraps; what is pushed
    /// off the top or the foot is lost, and the rows left bare repeat their
    /// neighbour.
    pub fn nudge(&mut self, dx: i32, dy: i32) {
        if self.pixels().is_empty() {
            return;
        }
        let (width, height) = (self.width(), self.height());
        let across = dx.rem_euclid(width as i32) as usize;
        for row in self.rows_mut() {
            row.rotate_right(across);
        }
        // A row becomes the one so far above it, or the nearest there is.
        let last = height as i32 - 1;
        let renew = |row: usize| {
            let from = (row as i32).saturating_sub(dy).clamp(0, last) as usize;
            let pixels = self.pixels_mut();
            pixels.copy_within(from * width..(from + 1) * width, row * width);
        };
        // In this order none is lost before it has been copied.
        match dy.cmp(&0) {
            Ordering::Less => (0..height).for_each(renew),
            Ordering::Equal => {}
            Ordering::Greater => (0..height).rev().for_each(renew),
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
            row.iter_mut()
                .enumerate()
                .for_each(|(x, pixel)| *pixel = (10 * y + x) as u32);
        }
        picture
    }

    #[test]
    fn a_nudge_across_wraps_round() {
        let mut picture = numbered(2);
        picture.nudge(1, 0);
        assert_eq!(picture.pixels(), [2, 0, 1, 12, 10, 11]);
        picture.nudge(-1, 0);
        assert_eq!(picture, numbered(2));
    }

    #[test]
    fn a_nudge_down_or_up_repeats_the_row_at_the_edge() {
        let mut picture = numbered(3);
        picture.nudge(0, 1);
        assert_eq!(picture.pixels(), [0, 1, 2, 0, 1, 2, 10, 11, 12]);
        let mut picture = numbered(3);
        picture.nudge(0, -2);
        assert_eq!(picture.pixels(), [20, 21, 22, 20, 21, 22, 20, 21, 22]);
    }

    #[test]
    fn a_nudge_further_than_the_picture_does_no_harm() {
        let mut picture = numbered(3);
        picture.nudge(7, 99);
        assert_eq!(
            picture.row(2),
            [2, 0, 1],
            "every row is the first one, moved across"
        );
        Surface::new(0, 0).nudge(1, 1);
    }
}
