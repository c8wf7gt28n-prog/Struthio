//! What is printed on the box: the score, what it was scored with, and in the corner of the picture the date.
use super::glass::Glass;
use crate::gfx::colour::rgb;
use crate::gfx::text::grouped;
use crate::gfx::{Align, Lettering, Pixel, Rect, Stamp, Surface};
use crate::ui::palette::{GOLD, GOLD_DEEP, GOLD_PALE, INK};

/// The words on the box that the caption takes the place of, on a box as wide as the frame, and how far below them
/// the card is bare.
const WORDS: Rect = Rect::new(130, 1125, 510, 102);
const BARE_BELOW: i32 = 108;
/// The colour of the other print on the box.
const CREAM: Pixel = rgb(0xF6E6CF);
/// The card below the words is a little paler than the card around them.
const PALER_BELOW: u32 = 0xE0E0E0;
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
        let words = Rect::new(sized(WORDS.x), sized(WORDS.y), sized(WORDS.w), sized(WORDS.h));
        let mut bare = Surface::new(words.w as usize, words.h as usize);
        bare.stamp_part(cover, words.moved(0, sized(BARE_BELOW)), 0, 0, Stamp::REPLACE);
        cover.stamp(&bare, words.x, words.y, Stamp::REPLACE.tinted(PALER_BELOW, 255));

        let middle = words.x + words.w / 2;
        let large = Lettering::plain(sized(9), GOLD).shaded(GOLD_PALE, GOLD_DEEP).edged(INK).chiselled();
        cover.write(&grouped(self.score), middle, words.y + sized(6), Align::Centre, &large);

        let small = Lettering::plain(sized(2).max(2), CREAM);
        let level = words.y + sized(82);
        cover.write(&self.facts, middle, level, Align::Centre, &small);
        self.draw_rules(cover, words.grown(-sized(12)), level + small.height() / 2, small.width(&self.facts), sized(2));

        let honour = Lettering::plain(sized(2).max(2), GOLD);
        cover.write(&self.honour, middle, words.bottom() + sized(22), Align::Centre, &honour);
    }

    /// A rule on either side of the facts, as the box has beside its own small words.
    fn draw_rules(&self, cover: &mut Surface, within: Rect, level: i32, facts: i32, thick: i32) {
        let gap = 9 * thick;
        let rule = (within.w - facts) / 2 - gap;
        if rule > gap / 2 {
            for left in [within.x, within.right() - rule] {
                cover.fill(Rect::new(left, level - thick / 2, rule, thick.max(1)), CREAM);
            }
        }
    }

    /// The date as it is burnt into the lower right corner of the window, and where on the box that is.
    pub fn date_on(&self, glass: &Glass) -> (Surface, [i32; 2]) {
        let sized = |size: f32| (size * glass.scale()).round() as i32;
        let figures = Lettering::plain(sized(2.0).max(2), AMBER).edged(INK);
        let margin = figures.height() / 2;
        let (width, height) = (figures.width(&self.date) + 2 * margin, figures.height() + 2 * margin);
        let mut date = Surface::new(width as usize, height as usize);
        date.write(&self.date, margin, margin, Align::Left, &figures);
        let corner = [glass.area().right() - width - sized(18.0), glass.area().bottom() - height - sized(16.0)];
        (date, corner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{BLACK, WHITE};

    fn caption(facts: &str) -> Caption {
        Caption { score: 90_750, facts: facts.into(), honour: String::new(), date: "'26 12 25".into() }
    }

    #[test]
    fn the_caption_takes_the_place_of_the_words_and_touches_nothing_else() {
        let mut cover = Surface::filled(768, 1364, BLACK);
        cover.fill(WORDS, WHITE);
        cover.fill(Rect::new(0, 0, 768, 1000), WHITE);
        let before = cover.clone();
        caption("ROUND 4").print_on(&mut cover, 1.0);
        let whites = |cover: &Surface| {
            let words = &cover.pixels()[1125 * 768..1227 * 768];
            words.iter().filter(|pixel| **pixel == WHITE).count()
        };
        assert!(whites(&before) == 510 * 102 && whites(&cover) == 0, "the old words are gone");
        assert!(cover.rows().zip(before.rows()).take(1125).all(|(now, then)| now == then));
        assert!(cover.row(1160).iter().any(|pixel| *pixel != BLACK), "and there is a score");
    }

    #[test]
    fn long_facts_have_no_room_for_rules() {
        let ruled = |facts: &str| {
            let mut cover = Surface::filled(768, 1364, BLACK);
            caption(facts).print_on(&mut cover, 1.0);
            cover.row(1214)[WORDS.x as usize + 12..][..12].iter().all(|pixel| *pixel == CREAM)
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
                x + (date.width() as i32) < glass.area().right() && y + (date.height() as i32) < glass.area().bottom()
            );
        }
    }
}
