//! A card: a heading, a few lines of words and some choices, laid over
//! whatever is behind it. The title's menu, the pause, the end of a run and
//! the settings are all cards; the session says what is on one, and this
//! module says how it looks and where a finger may tap it.
use super::palette::{CYAN, DIM, GOLD, GOLD_DEEP, GOLD_PALE, INK, LAVA, LAVA_DEEP, LAVA_PALE, WHITE};
use crate::gfx::colour::{mix, scaled};
use crate::gfx::{Align, Lettering, Pixel, Rect, Surface};

/// Rows of frame pixels a choice takes: tall enough for a thumb.
const CHOICE_ROWS: i32 = 88;
const CHOICE_WIDTH: i32 = 600;
const CHOICE_SCALE: i32 = 4;
const HEADING_SCALE: i32 = 10;
const LINE_SCALE: i32 = 3;
const LINE_ROWS: i32 = 36;
const NOTE_SCALE: i32 = 2;
/// The gap under the heading, and between the lines and the choices.
const GAP: i32 = 40;

/// Everything one menu screen says.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Card {
    /// The large word at the top; empty for none.
    pub heading: String,
    pub mood: Mood,
    /// Words under the heading, each in its own tone.
    pub lines: Vec<(String, Tone)>,
    pub choices: Vec<Choice>,
    /// Small print at the foot of the card.
    pub note: String,
}

/// The colour of a card's heading.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mood {
    /// Gold: all is well.
    #[default]
    Bright,
    /// The colour of lava: the run is over.
    Grave,
}

/// The colour of a line of words.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Plain,
    Quiet,
    Gold,
    Cyan,
}

/// One thing to pick, and what it is set to if it is a setting.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Choice {
    pub label: String,
    pub value: Option<String>,
}

impl Choice {
    pub fn new(label: impl Into<String>) -> Choice {
        Choice { label: label.into(), value: None }
    }

    pub fn set_to(label: impl Into<String>, value: impl Into<String>) -> Choice {
        Choice { label: label.into(), value: Some(value.into()) }
    }
}

/// Where the parts of a card fall within the area it is given.
struct Placed {
    heading: i32,
    lines: i32,
    choices: Vec<Rect>,
    note: i32,
}

impl Card {
    /// Draws the card in `area` with one choice lit. `pulse`, from 0 to 1,
    /// is how brightly the lit choice glows at this moment.
    pub fn draw(&self, frame: &mut Surface, area: Rect, chosen: usize, pulse: f32) {
        let placed = self.place(area);
        let centre = area.x + area.w / 2;
        let (pale, bright, deep) = match self.mood {
            Mood::Bright => (GOLD_PALE, GOLD, GOLD_DEEP),
            Mood::Grave => (LAVA_PALE, LAVA, LAVA_DEEP),
        };
        let heading = Lettering::plain(self.heading_scale(area), bright).shaded(pale, deep).edged(INK).chiselled();
        frame.write(&self.heading, centre, placed.heading, Align::Centre, &heading);
        for ((words, tone), row) in self.lines.iter().zip(0..) {
            let colour = match tone {
                Tone::Plain => WHITE,
                Tone::Quiet => DIM,
                Tone::Gold => GOLD,
                Tone::Cyan => CYAN,
            };
            frame.write(
                words,
                centre,
                placed.lines + row * LINE_ROWS,
                Align::Centre,
                &Lettering::plain(LINE_SCALE, colour).edged(INK),
            );
        }
        for ((choice, spot), index) in self.choices.iter().zip(&placed.choices).zip(0..) {
            draw_choice(frame, choice, *spot, index == chosen, pulse);
        }
        frame.write(&self.note, centre, placed.note, Align::Centre, &Lettering::plain(NOTE_SCALE, DIM).edged(INK));
    }

    /// Where each choice is, for a finger: the same places `draw` uses.
    pub fn spots(&self, area: Rect) -> Vec<Rect> {
        self.place(area).choices
    }

    /// The heading is as large as fits the width it is given.
    fn heading_scale(&self, area: Rect) -> i32 {
        let widest = Lettering::plain(1, WHITE).width(&self.heading).max(1);
        HEADING_SCALE.min((area.w - 48) / widest).max(LINE_SCALE)
    }

    /// The card is stacked from its heading down and centred in its area;
    /// the note sits at the foot of the area whatever is above it.
    fn place(&self, area: Rect) -> Placed {
        let heading_rows = if self.heading.is_empty() { 0 } else { self.heading_scale(area) * 7 + GAP };
        let line_rows = if self.lines.is_empty() {
            0
        } else {
            self.lines.len() as i32 * LINE_ROWS + GAP - (LINE_ROWS - LINE_SCALE * 7)
        };
        let choice_rows = self.choices.len() as i32 * CHOICE_ROWS;
        let top = area.y + (area.h - heading_rows - line_rows - choice_rows).max(0) / 2;
        let left = area.x + (area.w - CHOICE_WIDTH) / 2;
        let first = top + heading_rows + line_rows;
        Placed {
            heading: top,
            lines: top + heading_rows,
            choices: (0..self.choices.len() as i32)
                .map(|row| Rect::new(left, first + row * CHOICE_ROWS, CHOICE_WIDTH, CHOICE_ROWS - 8))
                .collect(),
            note: area.bottom() - NOTE_SCALE * 7 - 24,
        }
    }
}

fn draw_choice(frame: &mut Surface, choice: &Choice, spot: Rect, lit: bool, pulse: f32) {
    let glow = (pulse.clamp(0.0, 1.0) * 255.0) as u32;
    let (bar, rule, ink): (Pixel, Pixel, Pixel) = if lit {
        (scaled(GOLD, 44 + glow / 6), mix(GOLD_DEEP, GOLD, glow), WHITE)
    } else {
        (scaled(INK, 150), scaled(DIM, 90), DIM)
    };
    frame.fill(spot, bar);
    frame.fill(Rect::new(spot.x, spot.y, spot.w, 3), rule);
    frame.fill(Rect::new(spot.x, spot.bottom() - 3, spot.w, 3), rule);
    let lettering = Lettering::plain(CHOICE_SCALE, ink).edged(INK);
    let baseline = spot.y + (spot.h - lettering.height()) / 2;
    match &choice.value {
        None => frame.write(&choice.label, spot.x + spot.w / 2, baseline, Align::Centre, &lettering),
        Some(value) => {
            frame.write(&choice.label, spot.x + 28, baseline, Align::Left, &lettering);
            let value_ink = if lit { GOLD } else { DIM };
            frame.write(
                value,
                spot.right() - 28,
                baseline,
                Align::Right,
                &Lettering::plain(CHOICE_SCALE, value_ink).edged(INK),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;

    fn menu() -> Card {
        Card {
            heading: "PAUSED".into(),
            lines: vec![("SCORE 1,250".into(), Tone::Plain)],
            choices: vec![Choice::new("RESUME"), Choice::set_to("SOUND", "7"), Choice::new("END RUN")],
            note: "ESC TO RESUME".into(),
            ..Card::default()
        }
    }

    #[test]
    fn the_choices_are_stacked_inside_the_area_and_a_thumb_fits_each() {
        let area = Rect::new(0, 112, 768, 1152);
        let spots = menu().spots(area);
        assert_eq!(spots.len(), 3);
        assert!(spots.iter().all(|spot| spot.h >= 80 && spot.intersection(area) == *spot));
        assert!(spots.windows(2).all(|pair| pair[0].bottom() <= pair[1].y), "no two overlap");
    }

    #[test]
    fn a_card_draws_where_its_spots_are_and_only_inside_its_area() {
        let area = Rect::new(40, 100, 688, 900);
        let mut frame = Surface::filled(768, 1100, BLACK);
        menu().draw(&mut frame, area, 1, 0.5);
        let touched =
            |spot: &Rect| (spot.y..spot.bottom()).any(|y| frame.at((spot.x + 4) as usize, y as usize) != BLACK);
        assert!(menu().spots(area).iter().all(touched));
        assert!(frame.row(50).iter().chain(frame.row(1050)).all(|pixel| *pixel == BLACK));
    }

    #[test]
    fn a_long_heading_is_set_smaller_rather_than_cut_off() {
        let card = Card { heading: "EVERY RIVAL DESTROYED".into(), ..Card::default() };
        let area = Rect::new(0, 0, 768, 400);
        let scale = card.heading_scale(area);
        assert!(scale < HEADING_SCALE && Lettering::plain(scale, WHITE).width(&card.heading) <= 768);
    }

    #[test]
    fn an_empty_card_draws_nothing_and_has_no_spots() {
        let (mut frame, area) = (Surface::filled(64, 64, BLACK), Rect::new(0, 0, 64, 64));
        Card::default().draw(&mut frame, area, 0, 0.0);
        assert_eq!(frame, Surface::filled(64, 64, BLACK));
        assert!(Card::default().spots(area).is_empty());
    }
}
