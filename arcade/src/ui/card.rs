//! A card: a heading, a few lines of words and some choices, laid over
//! whatever is behind it. The title's menu, the pause, the end of a run and
//! the settings are all cards; the session says what is on one, and this
//! module says how it looks and where a finger may tap it.
use super::palette::{CYAN, DIM, GOLD, GOLD_DEEP, GOLD_PALE, INK, LAVA, LAVA_DEEP, LAVA_PALE, NIGHT, WHITE};
use super::trim::draw_plate;
use crate::gfx::colour::mix;
use crate::gfx::{Align, Lettering, Pixel, Rect, Surface};

const HEADING_SCALE: i32 = 10;
const LINE_SCALE: i32 = 3;
const LINE_ROWS: i32 = 36;
const NOTE_SCALE: i32 = 2;
/// Rows from the foot of the card up to its note, and clear rows above it.
const NOTE_MARGIN: i32 = 24;
const NOTE_GAP: i32 = 14;
/// The gap under the heading, and between the lines and the choices.
const GAP: i32 = 40;
/// Small choices share a row of this many columns, with this many between them.
const SMALL_ROW_WIDTH: i32 = 696;
const SMALL_GAP: i32 = 12;
/// The rim of a choice's plate is this wide.
const RIM: i32 = 3;
/// The least columns between the letters on a plate and its edge, and between a setting's words and it.
const LABEL_MARGIN: i32 = 10;
const SETTING_MARGIN: i32 = 28;

/// Everything one menu screen says.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Card {
    /// The large word at the top; empty for none.
    pub heading: String,
    pub mood: Mood,
    /// Words under the heading, each in its own tone.
    pub lines: Vec<(String, Tone)>,
    /// Rows kept clear between the lines and the choices, for something to be shown there.
    pub exhibit_rows: i32,
    pub choices: Vec<Choice>,
    /// Words at the foot of the card: small print if they are quiet.
    pub note: Option<(String, Tone)>,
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
    pub size: Size,
}

/// How large a choice is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Size {
    /// The one thing most players came to do.
    Grand,
    Plain,
    /// Shares a row with the small choices beside it.
    Small,
}

impl Size {
    /// Rows the choice takes, with the gap below it, and rows of its plate: tall enough for a thumb.
    fn rows(self) -> (i32, i32) {
        match self {
            Size::Grand => (110, 94),
            Size::Plain => (88, 80),
            Size::Small => (78, 66),
        }
    }

    fn lettering_scale(self) -> i32 {
        match self {
            Size::Grand => 7,
            Size::Plain => 4,
            Size::Small => 3,
        }
    }
}

impl Choice {
    pub fn new(label: impl Into<String>) -> Choice {
        Choice { label: label.into(), value: None, size: Size::Plain }
    }

    pub fn grand(label: impl Into<String>) -> Choice {
        Choice { size: Size::Grand, ..Choice::new(label) }
    }

    pub fn small(label: impl Into<String>) -> Choice {
        Choice { size: Size::Small, ..Choice::new(label) }
    }

    pub fn set_to(label: impl Into<String>, value: impl Into<String>) -> Choice {
        Choice { value: Some(value.into()), ..Choice::new(label) }
    }
}

/// Where the parts of a card fall within the area it is given.
struct Placed {
    heading: i32,
    lines: i32,
    exhibit: i32,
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
            let lettering = Lettering::plain(LINE_SCALE, tone.colour()).edged(INK);
            frame.write(words, centre, placed.lines + row * LINE_ROWS, Align::Centre, &lettering);
        }
        for ((choice, spot), index) in self.choices.iter().zip(&placed.choices).zip(0..) {
            draw_choice(frame, choice, *spot, index == chosen, pulse);
        }
        if let Some((words, tone)) = &self.note {
            let lettering = Lettering::plain(note_scale(*tone), tone.colour()).edged(INK);
            frame.write(words, centre, placed.note, Align::Centre, &lettering);
        }
    }

    /// Draws the lit choice again over the card as it was last drawn: nothing else on a card moves.
    pub fn draw_lit(&self, frame: &mut Surface, area: Rect, chosen: usize, pulse: f32) {
        if let (Some(choice), Some(spot)) = (self.choices.get(chosen), self.spots(area).get(chosen)) {
            draw_choice(frame, choice, *spot, true, pulse);
        }
    }

    /// The rows kept clear for something to be shown.
    pub fn exhibit(&self, area: Rect) -> Rect {
        Rect::new(area.x, self.place(area).exhibit, area.w, self.exhibit_rows)
    }

    /// Where the plate of each choice is.
    pub fn spots(&self, area: Rect) -> Vec<Rect> {
        self.place(area).choices
    }

    /// The choice under a finger at (`x`, `y`): it may miss the plate by as much as is clear around it.
    pub fn choice_at(&self, area: Rect, x: i32, y: i32) -> Option<usize> {
        self.spots(area).iter().position(|spot| spot.grown(SMALL_GAP / 2).contains(x, y))
    }

    /// The choice that a step `across` or `down` leads to from the one `chosen`: up and down go from row to
    /// row, left and right along one, and past the last comes the first.
    pub fn stepped(&self, chosen: usize, across: i32, down: i32) -> usize {
        let mut first = 0;
        let rows: Vec<(usize, usize)> = self
            .rows()
            .map(|row| {
                first += row.len();
                (first - row.len(), row.len())
            })
            .collect();
        let Some(row) = rows.iter().position(|(first, choices)| (*first..first + choices).contains(&chosen)) else {
            return 0;
        };
        let step = |from: usize, by: i32, many: usize| (from as i32 + by).rem_euclid(many as i32) as usize;
        let (first, choices) = rows[row];
        if down == 0 {
            return first + step(chosen - first, across, choices);
        }
        // The nearest in the next row: rows are centred, so as far along it as in this one.
        let (next_first, next_choices) = rows[step(row, down, rows.len())];
        next_first + ((2 * (chosen - first) + 1) * next_choices - 1) / (2 * choices)
    }

    /// The choices row by row: small ones side by side, any other in a row of its own.
    fn rows(&self) -> impl Iterator<Item = &[Choice]> {
        self.choices.chunk_by(|one, next| one.size == Size::Small && next.size == Size::Small)
    }

    /// The heading is as large as fits the width it is given.
    fn heading_scale(&self, area: Rect) -> i32 {
        largest_that_fits(&self.heading, area.w - 48, HEADING_SCALE)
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
        let choice_rows: i32 = self.rows().map(|row| row[0].size.rows().0).sum();
        let note_rows = self.note.as_ref().map_or(0, |(_, tone)| note_scale(*tone) * 7 + NOTE_MARGIN + NOTE_GAP);
        let exhibit_rows = if self.exhibit_rows == 0 { 0 } else { self.exhibit_rows + GAP };
        let spare = area.h - note_rows - heading_rows - line_rows - exhibit_rows - choice_rows;
        let top = area.y + spare.max(0) / 2;
        let exhibit = top + heading_rows + line_rows;
        let mut choices = Vec::with_capacity(self.choices.len());
        let mut down = exhibit + exhibit_rows;
        for row in self.rows() {
            let (rows, plate_rows) = row[0].size.rows();
            let many = row.len() as i32;
            let (width, gap) = match row[0].size {
                Size::Grand => (520, 0),
                Size::Plain => (600, 0),
                Size::Small => ((SMALL_ROW_WIDTH - SMALL_GAP * (many - 1)) / many, SMALL_GAP),
            };
            let left = area.x + (area.w - many * width - (many - 1) * gap) / 2;
            choices.extend((0..many).map(|place| Rect::new(left + place * (width + gap), down, width, plate_rows)));
            down += rows;
        }
        let note = area.bottom() - NOTE_MARGIN - self.note.as_ref().map_or(0, |(_, tone)| note_scale(*tone) * 7);
        Placed { heading: top, lines: top + heading_rows, exhibit, choices, note }
    }
}

impl Tone {
    fn colour(self) -> Pixel {
        match self {
            Tone::Plain => WHITE,
            Tone::Quiet => DIM,
            Tone::Gold => GOLD,
            Tone::Cyan => CYAN,
        }
    }
}

fn note_scale(tone: Tone) -> i32 {
    if tone == Tone::Quiet { NOTE_SCALE } else { LINE_SCALE }
}

/// The largest scale, up to `most`, at which the words are no wider than `width`.
fn largest_that_fits(words: &str, width: i32, most: i32) -> i32 {
    let narrowest = Lettering::plain(1, WHITE).width(words).max(1);
    most.min(width / narrowest).max(NOTE_SCALE)
}

/// Draws a choice on its plate: of gold leaf that breathes if it is lit, of night if it is not.
fn draw_choice(frame: &mut Surface, choice: &Choice, spot: Rect, lit: bool, pulse: f32) {
    let glow = (pulse.clamp(0.0, 1.0) * 255.0) as u32;
    let (label_ink, value_ink) = if lit { (INK, INK) } else { (mix(DIM, WHITE, 120), GOLD) };
    if lit {
        draw_plate(frame, spot, GOLD_PALE, mix(GOLD_DEEP, INK, 110));
        draw_plate(frame, spot.grown(-RIM), mix(GOLD, GOLD_PALE, glow * 2 / 3), mix(GOLD_DEEP, GOLD, glow / 2));
    } else {
        draw_plate(frame, spot, mix(NIGHT, DIM, 130), mix(NIGHT, DIM, 60));
        draw_plate(frame, spot.grown(-RIM), mix(NIGHT, DIM, 26), INK);
    }
    let margin = if choice.value.is_some() { SETTING_MARGIN } else { LABEL_MARGIN };
    let scale = largest_that_fits(&choice.label, spot.w - 2 * margin, choice.size.lettering_scale());
    let letters = |ink| {
        let lettering = Lettering::plain(scale, ink);
        if choice.size == Size::Grand { lettering.chiselled() } else { lettering }
    };
    let baseline = spot.y + (spot.h - letters(label_ink).height()) / 2;
    match &choice.value {
        None => frame.write(&choice.label, spot.x + spot.w / 2, baseline, Align::Centre, &letters(label_ink)),
        Some(value) => {
            frame.write(&choice.label, spot.x + margin, baseline, Align::Left, &letters(label_ink));
            frame.write(value, spot.right() - margin, baseline, Align::Right, &letters(value_ink));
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
            note: Some(("ESC TO RESUME".into(), Tone::Quiet)),
            ..Card::default()
        }
    }

    /// A card laid out like the title's: one grand choice over three small ones.
    fn title() -> Card {
        let choices = vec![Choice::grand("START"), Choice::small("A"), Choice::small("B"), Choice::small("C")];
        Card { choices, ..Card::default() }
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
    fn small_choices_share_a_row_under_a_grand_one() {
        let area = Rect::new(0, 0, 768, 296);
        let spots = title().spots(area);
        assert!(spots[0].bottom() < spots[1].y);
        assert!(spots[1..].windows(2).all(|pair| pair[0].y == pair[1].y && pair[0].right() < pair[1].x));
        assert_eq!(spots[1].x, 768 - spots[3].right(), "the row is centred");
        let [x, y] = [spots[2].right() + SMALL_GAP / 2 - 1, spots[2].bottom() + 2];
        assert_eq!(title().choice_at(area, x, y), Some(2), "a finger that just misses is taken to have meant it");
        assert_eq!(title().choice_at(area, 2, 2), None);
    }

    #[test]
    fn steps_go_from_row_to_row_and_along_a_row_and_round() {
        let (stacked, title) = (menu(), title());
        assert_eq!([0, 1, 2].map(|from| stacked.stepped(from, 0, 1)), [1, 2, 0]);
        assert_eq!([0, 1, 2].map(|from| stacked.stepped(from, 0, -1)), [2, 0, 1]);
        assert_eq!(stacked.stepped(1, 1, 0), 1, "nothing is beside a choice with a row to itself");
        assert_eq!(title.stepped(0, 0, 1), 2, "down from the middle to the middle");
        assert_eq!([1, 2, 3].map(|from| title.stepped(from, 0, 1)), [0, 0, 0]);
        assert_eq!([1, 2, 3].map(|from| title.stepped(from, 1, 0)), [2, 3, 1]);
        assert_eq!([1, 2, 3].map(|from| title.stepped(from, -1, 0)), [3, 1, 2]);
        assert_eq!(Card::default().stepped(5, 0, 1), 0);
    }

    #[test]
    fn the_lit_choice_drawn_again_is_the_card_drawn_again() {
        let area = Rect::new(0, 0, 768, 1100);
        let (mut drawn, mut again) = (Surface::filled(768, 1100, BLACK), Surface::filled(768, 1100, BLACK));
        menu().draw(&mut drawn, area, 1, 0.2);
        menu().draw(&mut again, area, 1, 0.9);
        assert_ne!(drawn, again, "it glows");
        menu().draw_lit(&mut drawn, area, 1, 0.9);
        assert_eq!(drawn, again);
        menu().draw_lit(&mut drawn, area, 9, 0.9);
        assert_eq!(drawn, again, "no such choice, nothing drawn");
    }

    #[test]
    fn a_card_draws_where_its_spots_are_and_only_inside_its_area() {
        let area = Rect::new(40, 100, 688, 900);
        let mut frame = Surface::filled(768, 1100, BLACK);
        menu().draw(&mut frame, area, 1, 0.5);
        let touched = |spot: &Rect| frame.at((spot.x + 4) as usize, (spot.y + spot.h / 2) as usize) != BLACK;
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
