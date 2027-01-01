//! What is printed on the box: the score, what it was scored with, and in the
//! corner of the picture the date.
use super::glass::Glass;
use crate::gfx::colour::rgb;
use crate::gfx::text::grouped;
use crate::gfx::{Align, Pixel, Rect, Surface, Typeface};
use crate::ui::palette::{CREAM, GOLD};
use crate::ui::trim;

/// Where on a box as wide as the frame the words are that the caption takes the
/// place of. There is bare card around them.
const WORDS: Rect = Rect::new(122, 1162, 526, 102);
/// The score is as high as the words it takes the place of, and the rest of the
/// caption as the small words under those.
const SCORE: i32 = 56;
const SMALL: i32 = 18;
/// Cameras of that age burnt the date into the film with a lamp of their own.
const AMBER: Pixel = rgb(0xFFA03A);

pub struct Caption {
    pub score: i64,
    /// A line of facts about the run, such as its round and how long it took.
    pub facts: String,
    /// What there is to be proud of; empty if there is nothing.
    pub honour: String,
    /// The day it was flown, as a camera writes it.
    pub date: String,
}

impl Caption {
    /// Prints the caption on a box `scale` times as wide as the frame.
    pub fn print_on(&self, cover: &mut Surface, scale: f32) {
        let sized = |size: i32| (size as f32 * scale).round() as i32;
        let words = Rect::new(
            sized(WORDS.x),
            sized(WORDS.y),
            sized(WORDS.w),
            sized(WORDS.h),
        );
        cover.fill(words, cover.at(words.x as usize, words.y as usize));

        let middle = words.x + words.w / 2;
        let (large, small) =
            (Typeface::heavy(sized(SCORE)), Typeface::light(sized(SMALL)));
        cover.write(
            &grouped(self.score),
            middle,
            words.y + sized(6),
            Align::Centre,
            &large,
            CREAM,
        );
        let level = words.y + sized(82);
        cover.write(&self.facts, middle, level, Align::Centre, &small, CREAM);
        let thick = sized(2).max(1);
        let column = Rect::new(
            words.x,
            level + (small.height() - thick) / 2,
            words.w,
            thick,
        );
        trim::draw_rules(
            cover,
            column,
            small.width(&self.facts),
            9 * thick,
            CREAM,
        );
        cover.write(
            &self.honour,
            middle,
            words.bottom() + sized(22),
            Align::Centre,
            &small,
            GOLD,
        );
    }

    /// The date as it is burnt into the lower right corner of the window, and
    /// where on the box that is.
    pub fn date_on(&self, glass: &Glass) -> (Surface, [i32; 2]) {
        let sized = |size: f32| (size * glass.scale()).round() as i32;
        let figures = Typeface::light(sized(17.0));
        let margin = figures.height() / 2;
        let (width, height) = (
            figures.width(&self.date) + 2 * margin,
            figures.height() + 2 * margin,
        );
        let mut date = Surface::new(width as usize, height as usize);
        date.write(&self.date, margin, margin, Align::Left, &figures, AMBER);
        let corner = [
            glass.area().right() - width - sized(18.0),
            glass.area().bottom() - height - sized(16.0),
        ];
        (date, corner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{BLACK, WHITE};

    fn caption(facts: &str) -> Caption {
        Caption {
            score: 90_750,
            facts: facts.into(),
            honour: String::new(),
            date: "'26 12 25".into(),
        }
    }

    #[test]
    fn the_caption_takes_the_place_of_the_words_and_touches_nothing_else() {
        let mut cover = Surface::filled(768, 1364, BLACK);
        cover.fill(WORDS.grown(-4), WHITE);
        cover.fill(Rect::new(0, 0, 768, 1000), WHITE);
        let before = cover.clone();
        caption("ROUND 4").print_on(&mut cover, 1.0);
        let whites = |cover: &Surface| {
            let words = &cover.pixels()
                [WORDS.y as usize * 768..WORDS.bottom() as usize * 768];
            words.iter().filter(|pixel| **pixel == WHITE).count()
        };
        assert!(
            whites(&before) == 518 * 94 && whites(&cover) == 0,
            "the old words are gone"
        );
        assert!(
            cover
                .rows()
                .zip(before.rows())
                .take(WORDS.y as usize)
                .all(|(now, then)| now == then)
        );
        assert!(
            cover
                .row(WORDS.y as usize + 35)
                .iter()
                .any(|pixel| *pixel != BLACK),
            "and there is a score"
        );
    }

    #[test]
    fn long_facts_have_no_room_for_rules() {
        let ruled = |facts: &str| {
            let mut cover = Surface::filled(768, 1364, BLACK);
            caption(facts).print_on(&mut cover, 1.0);
            cover.row(WORDS.y as usize + 90)[WORDS.x as usize..][..12]
                .iter()
                .all(|pixel| *pixel == CREAM)
        };
        assert!(ruled("ROUND 4 · 21 RINGS · 5:34"));
        assert!(!ruled("DAILY TOWER · ROUND 14 · 121 RINGS · 25:34"));
    }

    #[test]
    fn the_date_lies_inside_the_window() {
        for width in [650, 768, 1080] {
            let glass = Glass::of(width);
            let (date, [x, y]) = caption("").date_on(&glass);
            assert!(glass.area().contains(x, y));
            assert!(
                x + (date.width() as i32) < glass.area().right()
                    && y + (date.height() as i32) < glass.area().bottom()
            );
        }
    }
}
