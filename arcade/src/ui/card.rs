//! A card: a heading, a few lines of words or a table, and some choices, laid
//! over whatever is behind it. The title's menu, the pause, the end of a run
//! and the settings are all cards; the game says what is on one, and this
//! module says how it looks and where a finger may tap it.
//!
//! A card is set as the box is: what matters in heavy cream capitals, the rest
//! in light ones, the first line of them between two rules.
pub use super::choice::{Choice, Size};
use super::palette::{CREAM, CYAN, GOLD, LAVA, NIGHT, QUIET};
use super::trim::{draw_rules, halfway_down};
use crate::gfx::colour::mix;
use crate::gfx::{Pixel, Rect, Surface, Typeface};
use std::ops::Range;

/// A heading is set in the largest of these that fits.
static HEADINGS: [Typeface; 3] =
    [Typeface::heavy(80), Typeface::heavy(62), Typeface::heavy(46)];
static LOUD: Typeface = Typeface::heavy(50);
/// The line of light words: on cards, under the chart of a climb, and in play.
pub const LINE_HEIGHT: i32 = 21;
pub static LINE: Typeface = Typeface::light(LINE_HEIGHT);
static NUMBER: Typeface = Typeface::heavy(28);
static DETAIL: Typeface = Typeface::light(19);

/// From the top of one line of words to that of the next.
const LOUD_ROWS: i32 = 76;
const LINE_ROWS: i32 = 38;
/// The gap under each part of a card but the last.
const GAP: i32 = 38;
/// Words and plain choices keep to a column this wide.
const COLUMN: i32 = 600;
/// The rules on either side of the first line of words are so far from it, and
/// so thick.
const RULE_GAP: i32 = 24;
const RULE: i32 = 3;
/// No words come nearer than this to the sides of the frame.
const MARGIN: i32 = 24;
/// The rows of a table, the line under each, and where in it its parts end or
/// begin.
const TABLE_ROWS: i32 = 48;
const TABLE_LINE: Pixel = mix(NIGHT, CREAM, 46);
const PLACE_ENDS: i32 = 34;
const NUMBER_ENDS: i32 = 252;
const DETAIL_BEGINS: i32 = 288;
/// Rows from the foot of the card up to its note, and clear rows above it.
const NOTE_MARGIN: i32 = 24;
const NOTE_GAP: i32 = 14;
/// The widest a card goes, as a table does; small choices share a row of it,
/// with so many columns between them.
pub const WIDEST: i32 = 696;
const SMALL_GAP: i32 = 12;

/// Everything one menu screen says.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Card {
    /// The large word at the top; empty for none.
    pub heading: String,
    /// The run is over: the heading is the colour of lava.
    pub grave: bool,
    /// Words under the heading, each in its own accent.
    pub lines: Vec<(String, Accent)>,
    /// The best first.
    pub table: Vec<Row>,
    /// Rows kept clear between the lines and the choices, for something to be
    /// shown there.
    pub exhibit_rows: i32,
    pub choices: Vec<Choice>,
    /// Words at the foot of the card.
    pub note: Option<(String, Accent)>,
}

/// How a line of words is said.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Accent {
    /// The one thing the player looks for: in heavy capitals.
    Loud,
    Plain,
    Quiet,
    Gold,
    Cyan,
}

/// A row of a table: a number, how it came about, and a remark.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Row {
    pub number: String,
    pub detail: String,
    pub remark: String,
}

impl Card {
    /// Draws the card in `area` with one choice lit. `pulse`, from 0 to 1,
    /// is how brightly the lit choice glows at this moment.
    pub fn draw(
        &self,
        frame: &mut Surface,
        area: Rect,
        chosen: usize,
        pulse: f32,
    ) {
        let [heading, lines, table, ..] = self.tops(area);
        let centre = area.x + area.w / 2;
        let ink = if self.grave { LAVA } else { CREAM };
        let face = self.heading_face(area);
        frame.write(&self.heading, (centre, heading), face.centred(ink));
        self.draw_lines(frame, centre, lines);
        self.draw_table(frame, centre, table);
        let plates = self.choices.iter().zip(self.spots(area));
        for (index, (choice, spot)) in plates.enumerate() {
            choice.draw(frame, spot, (index == chosen).then_some(pulse));
        }
        self.draw_note(frame, area);
    }

    /// The rows at which its parts begin: the heading, the lines, the table,
    /// what is shown on it, and the choices. They are stacked and centred in
    /// the area; the note sits at the foot of that whatever is above it.
    fn tops(&self, area: Rect) -> [i32; 5] {
        let heading = if self.heading.is_empty() {
            0
        } else {
            self.heading_face(area).height()
        };
        let lines = self.lines.last().map_or(0, |(_, last)| {
            let apart: i32 =
                self.lines.iter().map(|(_, accent)| accent.rows()).sum();
            apart - last.rows() + last.face().height()
        });
        let table = self.table.len() as i32 * TABLE_ROWS;
        // A gap follows each of these that is there.
        let parts = [heading, lines, table, self.exhibit_rows]
            .map(|rows| if rows > 0 { rows + GAP } else { 0 });
        let choices: i32 = self.rows().map(|row| row[0].size.rows().0).sum();
        let note = if self.note.is_some() {
            LINE_HEIGHT + NOTE_MARGIN + NOTE_GAP
        } else {
            0
        };
        let spare = area.h - parts.iter().sum::<i32>() - choices - note;
        let mut tops = [area.y + spare / 2; 5];
        for (part, rows) in parts.into_iter().enumerate() {
            tops[part + 1] = tops[part] + rows;
        }
        tops
    }

    /// The heading is as large as fits the width it is given.
    fn heading_face(&self, area: Rect) -> &'static Typeface {
        Typeface::that_fits(&HEADINGS, &self.heading, area.w - 2 * MARGIN)
    }

    /// The lines of words from row `top` down, the first of the light ones
    /// between two rules.
    fn draw_lines(&self, frame: &mut Surface, centre: i32, mut top: i32) {
        let light = |(_, accent): &(String, Accent)| *accent != Accent::Loud;
        let ruled = self.lines.iter().position(light);
        for (line, (words, accent)) in self.lines.iter().enumerate() {
            let ink = accent.colour();
            if ruled == Some(line) {
                draw_ruled(frame, words, centre, top, ink);
            } else {
                frame.write(words, (centre, top), accent.face().centred(ink));
            }
            top += accent.rows();
        }
    }

    /// The table from row `top` down, a thin line between every two rows of it
    /// and its best in gold.
    fn draw_table(&self, frame: &mut Surface, centre: i32, top: i32) {
        let whole = Rect::new(centre - WIDEST / 2, top, WIDEST, TABLE_ROWS);
        for (place, Row { number, detail, remark }) in (0..).zip(&self.table) {
            let row = whole.moved(0, place * TABLE_ROWS);
            if place > 0 {
                frame.fill(Rect { h: 2, ..row }, TABLE_LINE);
            }
            let at = |column: i32, face: &Typeface| {
                (row.x + column, halfway_down(row, face.height()) + 1)
            };
            let rank = (place + 1).to_string();
            let ink = if place == 0 { GOLD } else { CREAM };
            frame.write(&rank, at(PLACE_ENDS, &DETAIL), DETAIL.right(QUIET));
            frame.write(number, at(NUMBER_ENDS, &NUMBER), NUMBER.right(ink));
            frame.write(detail, at(DETAIL_BEGINS, &DETAIL), DETAIL.left(ink));
            frame.write(remark, at(WIDEST, &DETAIL), DETAIL.right(QUIET));
        }
    }

    /// Where the plate of each choice is.
    pub fn spots(&self, area: Rect) -> Vec<Rect> {
        let [.., mut top] = self.tops(area);
        let mut spots = Vec::new();
        for row in self.rows() {
            let size = row[0].size;
            // A plain choice is as wide as the table it stands under, if there
            // is one.
            let narrow = size == Size::Plain && self.table.is_empty();
            let widest = if narrow { COLUMN } else { WIDEST };
            let many = row.len() as i32;
            // From the left end of a plate to that of the next.
            let apart = (widest + SMALL_GAP) / many;
            let left = area.x + (area.w - many * apart + SMALL_GAP) / 2;
            let (rows, plate_rows) = size.rows();
            spots.extend((0..many).map(|place| {
                let x = left + place * apart;
                Rect::new(x, top, apart - SMALL_GAP, plate_rows)
            }));
            top += rows;
        }
        spots
    }

    /// The choices row by row: small ones side by side, any other in a row of
    /// its own.
    fn rows(&self) -> impl Iterator<Item = &[Choice]> {
        self.choices.chunk_by(|one, next| {
            one.size == Size::Small && next.size == Size::Small
        })
    }

    /// Draws the note alone.
    pub fn draw_note(&self, frame: &mut Surface, area: Rect) {
        if let Some((words, accent)) = &self.note {
            let top = area.bottom() - NOTE_MARGIN - LINE_HEIGHT;
            let ink = accent.colour();
            frame.write(words, (area.x + area.w / 2, top), LINE.centred(ink));
        }
    }

    /// Draws the lit choice again over the card as it was last drawn: nothing
    /// else on a card moves.
    pub fn draw_lit(
        &self,
        frame: &mut Surface,
        area: Rect,
        chosen: usize,
        pulse: f32,
    ) {
        if let Some(choice) = self.choices.get(chosen) {
            choice.draw(frame, self.spots(area)[chosen], Some(pulse));
        }
    }

    /// The rows kept clear for something to be shown.
    pub fn exhibit(&self, area: Rect) -> Rect {
        let [.., exhibit, _] = self.tops(area);
        Rect::new(area.x, exhibit, area.w, self.exhibit_rows)
    }

    /// The choice under a finger at (`x`, `y`): it may miss the plate by half of
    /// what is clear between two small ones.
    pub fn choice_at(&self, area: Rect, x: i32, y: i32) -> Option<usize> {
        self.spots(area)
            .iter()
            .position(|spot| spot.grown(SMALL_GAP / 2).contains(x, y))
    }

    /// The choice that a step `across` or `down` leads to from the one
    /// `chosen`: up and down go from row to row, left and right along one, and
    /// past the last comes the first.
    pub fn stepped(&self, chosen: usize, across: i32, down: i32) -> usize {
        // Each row of choices begins where the last one ends.
        let mut rows: Vec<Range<usize>> = Vec::new();
        for row in self.rows() {
            let first = rows.last().map_or(0, |row| row.end);
            rows.push(first..first + row.len());
        }
        let Some(here) = rows.iter().position(|row| row.contains(&chosen))
        else {
            return 0;
        };
        let step = |from: usize, by: i32, many: usize| {
            (from as i32 + by).rem_euclid(many as i32) as usize
        };
        let row = &rows[here];
        let along = chosen - row.start;
        if down == 0 {
            return row.start + step(along, across, row.len());
        }
        // The nearest in the next row, and of two as near the left one: rows are
        // centred, so it is as far along that row as this one is along its own.
        let next = &rows[step(here, down, rows.len())];
        next.start + ((2 * along + 1) * next.len() - 1) / (2 * row.len())
    }

    /// Everything it says besides its heading, line by line, for someone who
    /// cannot see it: its choices last, and which of them is `chosen`.
    pub fn words(&self, chosen: usize) -> impl Iterator<Item = String> {
        let rows = self.table.iter().map(|Row { number, detail, remark }| {
            format!("{number}, {detail}, {remark}")
        });
        let [lines, note] = [&self.lines[..], self.note.as_slice()]
            .map(|said| said.iter().map(|(words, _)| words.clone()));
        let choices =
            self.choices.iter().enumerate().map(move |(index, choice)| {
                let lit = if index == chosen { ", SELECTED" } else { "" };
                format!("{}{lit}", choice.words())
            });
        lines.chain(rows).chain(note).chain(choices)
    }
}

/// Writes a line of light words with its top at row `top`, between two rules if
/// it leaves room for them.
pub fn draw_ruled(
    frame: &mut Surface,
    words: &str,
    centre: i32,
    top: i32,
    ink: Pixel,
) {
    frame.write(words, (centre, top), LINE.centred(ink));
    let level = top + (LINE_HEIGHT - RULE) / 2;
    let column = Rect::new(centre - COLUMN / 2, level, COLUMN, RULE);
    draw_rules(frame, column, LINE.width(words), RULE_GAP, ink);
}

impl Accent {
    fn colour(self) -> Pixel {
        match self {
            Accent::Loud | Accent::Plain => CREAM,
            Accent::Quiet => QUIET,
            Accent::Gold => GOLD,
            Accent::Cyan => CYAN,
        }
    }

    fn face(self) -> &'static Typeface {
        if self == Accent::Loud { &LOUD } else { &LINE }
    }

    /// From the top of such a line to that of the next.
    fn rows(self) -> i32 {
        if self == Accent::Loud { LOUD_ROWS } else { LINE_ROWS }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{BLACK, unpack};
    use crate::ui::choice::SETTING_MARGIN;
    use crate::ui::title::WAKING;

    impl Card {
        /// The words on this card that have outgrown their places: whoever
        /// writes a card makes sure there are none.
        pub(crate) fn outgrown(&self, area: Rect) -> Vec<&str> {
            let across = area.w - 2 * MARGIN;
            let heading = self.heading_face(area).width(&self.heading);
            let heading = (self.heading.as_str(), heading <= across);
            let lines =
                self.lines.iter().chain(&self.note).map(|(words, accent)| {
                    (words.as_str(), accent.face().width(words) <= across)
                });
            let rows =
                self.table.iter().flat_map(|Row { number, detail, remark }| {
                    let figures = NUMBER.width(number) + SMALL_GAP;
                    let to_the_right =
                        DETAIL.width(detail) + SMALL_GAP + DETAIL.width(remark);
                    [
                        (number.as_str(), figures <= NUMBER_ENDS - PLACE_ENDS),
                        (
                            detail.as_str(),
                            DETAIL_BEGINS + to_the_right <= WIDEST,
                        ),
                    ]
                });
            let choices = self.choices.iter().zip(self.spots(area)).map(
                |(choice, spot)| {
                    let face = choice.face(spot);
                    let value = choice
                        .value
                        .as_ref()
                        .map_or(0, |value| face.width(value) + SETTING_MARGIN);
                    (
                        choice.label.as_str(),
                        face.width(&choice.label) + value
                            <= spot.w - 2 * choice.margin(),
                    )
                },
            );
            let all = std::iter::once(heading)
                .chain(lines)
                .chain(rows)
                .chain(choices);
            all.filter(|(_, fits)| !fits).map(|(words, _)| words).collect()
        }
    }

    fn menu() -> Card {
        Card {
            heading: "PAUSED".into(),
            lines: vec![("SCORE 1,250".into(), Accent::Plain)],
            choices: vec![
                Choice::new("RESUME"),
                Choice::set_to("SOUND", "7"),
                Choice::new("END RUN"),
            ],
            note: Some(("ESC TO RESUME".into(), Accent::Quiet)),
            ..Card::default()
        }
    }

    /// A card laid out like the title's: one grand choice over three small
    /// ones.
    fn title() -> Card {
        let choices = vec![
            Choice::grand("START"),
            Choice::small("A"),
            Choice::small("B"),
            Choice::small("C"),
        ];
        Card { choices, ..Card::default() }
    }

    #[test]
    fn the_choices_are_stacked_inside_the_area_and_a_thumb_fits_each() {
        let area = Rect::new(0, 112, 768, 1152);
        let spots = menu().spots(area);
        assert_eq!(spots.len(), 3);
        assert!(
            spots
                .iter()
                .all(|spot| spot.h >= 78 && spot.intersection(area) == *spot)
        );
        assert!(
            spots.windows(2).all(|pair| pair[0].bottom() <= pair[1].y),
            "no two overlap"
        );
    }

    #[test]
    fn small_choices_share_a_row_under_a_grand_one() {
        let area = Rect::new(0, 0, 768, 296);
        let spots = title().spots(area);
        assert!(spots[0].bottom() < spots[1].y);
        assert!(
            spots[1..]
                .windows(2)
                .all(|pair| pair[0].y == pair[1].y
                    && pair[0].right() < pair[1].x)
        );
        assert_eq!(spots[1].x, 768 - spots[3].right(), "the row is centred");
        let [x, y] =
            [spots[2].right() + SMALL_GAP / 2 - 1, spots[2].bottom() + 2];
        assert_eq!(
            title().choice_at(area, x, y),
            Some(2),
            "a finger that just misses is taken to have meant it"
        );
        assert_eq!(title().choice_at(area, 2, 2), None);
    }

    #[test]
    fn steps_go_from_row_to_row_and_along_a_row_and_round() {
        let (stacked, title) = (menu(), title());
        assert_eq!(
            [0, 1, 2].map(|from| stacked.stepped(from, 0, 1)),
            [1, 2, 0]
        );
        assert_eq!(
            [0, 1, 2].map(|from| stacked.stepped(from, 0, -1)),
            [2, 0, 1]
        );
        assert_eq!(
            stacked.stepped(1, 1, 0),
            1,
            "nothing is beside a choice with a row to itself"
        );
        assert_eq!(
            title.stepped(0, 0, 1),
            2,
            "down from the middle to the middle"
        );
        assert_eq!([1, 2, 3].map(|from| title.stepped(from, 0, 1)), [0, 0, 0]);
        assert_eq!([1, 2, 3].map(|from| title.stepped(from, 1, 0)), [2, 3, 1]);
        assert_eq!([1, 2, 3].map(|from| title.stepped(from, -1, 0)), [3, 1, 2]);
        assert_eq!(Card::default().stepped(5, 0, 1), 0);
    }

    #[test]
    fn the_lit_choice_drawn_again_is_the_card_drawn_again() {
        let area = Rect::new(0, 0, 768, 1100);
        let (mut drawn, mut again) = (
            Surface::filled(768, 1100, BLACK),
            Surface::filled(768, 1100, BLACK),
        );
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
        let touched = |spot: &Rect| {
            frame.at((spot.x + 4) as usize, (spot.y + spot.h / 2) as usize)
                != BLACK
        };
        assert!(menu().spots(area).iter().all(touched));
        assert!(
            frame
                .row(50)
                .iter()
                .chain(frame.row(1050))
                .all(|pixel| *pixel == BLACK)
        );
    }

    #[test]
    fn a_long_heading_is_set_smaller_rather_than_cut_off() {
        let area = Rect::new(0, 0, 768, 400);
        let face = |heading: &str| {
            Card { heading: heading.into(), ..Card::default() }
                .heading_face(area)
        };
        assert_eq!(face("GAME OVER").height(), 80);
        let long = "THE TOWER IS YOURS";
        assert!(face(long).height() < 80 && face(long).width(long) <= 768);
    }

    #[test]
    fn a_table_lies_between_the_heading_and_the_choices_and_is_read_out_row_by_row()
     {
        let row = |number: &str| Row {
            number: number.into(),
            detail: "ROUND 7".into(),
            remark: "25 DEC".into(),
        };
        let table = vec![row("12,450"), row("8,888,888")];
        let card = Card {
            heading: "RECORDS".into(),
            table,
            choices: vec![Choice::new("BACK")],
            ..Card::default()
        };
        let area = Rect::new(0, 0, 768, 1100);
        let mut frame = Surface::filled(768, 1100, BLACK);
        card.draw(&mut frame, area, 0, 0.0);
        let bare = Card { table: Vec::new(), ..card.clone() };
        let choice = card.spots(area)[0].y;
        assert_eq!(
            choice - bare.spots(area)[0].y,
            TABLE_ROWS + GAP / 2,
            "it makes room for itself"
        );
        let [heading, _, table, ..] = card.tops(area);
        assert!(table > heading + 80 && table + 2 * TABLE_ROWS < choice);
        assert_eq!(
            card.words(0).collect::<Vec<_>>(),
            [
                "12,450, ROUND 7, 25 DEC",
                "8,888,888, ROUND 7, 25 DEC",
                "BACK, SELECTED"
            ]
        );
    }

    #[test]
    fn words_that_outgrow_their_places_are_told_of() {
        let area = Rect::new(0, 0, 768, 1100);
        assert!(
            menu().outgrown(area).is_empty()
                && title().outgrown(area).is_empty()
        );
        let (long, short) = (
            "A LINE THAT GOES ON AND ON, AND THEN ON AND ON AGAIN".to_string(),
            "SO".to_string(),
        );
        let row = |number: &str| Row {
            number: number.into(),
            detail: short.clone(),
            remark: short.clone(),
        };
        let card = Card {
            lines: vec![
                (long.clone(), Accent::Plain),
                (short.clone(), Accent::Loud),
            ],
            table: vec![row("1,234,567,890"), row("1,234,567")],
            choices: vec![
                Choice::small("ENTIRELY TOO MUCH FOR ONE"),
                Choice::small("SETTINGS"),
                Choice::small("DAILY"),
            ],
            ..Card::default()
        };
        assert_eq!(
            card.outgrown(area),
            [long.as_str(), "1,234,567,890", "ENTIRELY TOO MUCH FOR ONE"]
        );
    }

    #[test]
    fn the_page_writes_its_first_words_where_the_game_goes_on_to_write_them() {
        let page = include_str!("../../index.html");
        let ((path, thick), [red, green, blue, _]) =
            (LINE.path(WAKING), unpack(QUIET));
        let (width, height) = (LINE.width(WAKING), LINE.height());
        for part in [
            format!(
                r#"<svg viewBox="0 0 {width} {height}" role="img" aria-label="Waking the birds"><path d="{path}"/></svg>"#
            ),
            format!("inset: auto 0 calc({NOTE_MARGIN} * var(--pixel));"),
            format!("width: calc({width} * var(--pixel));"),
            format!("stroke: #{red:02x}{green:02x}{blue:02x};"),
            format!("stroke-width: {thick};"),
        ] {
            assert!(
                page.contains(&part),
                "index.html should have this in it: {part}"
            );
        }
    }

    #[test]
    fn an_empty_card_draws_nothing_and_has_no_spots() {
        let (mut frame, area) =
            (Surface::filled(64, 64, BLACK), Rect::new(0, 0, 64, 64));
        Card::default().draw(&mut frame, area, 0, 0.0);
        assert_eq!(frame, Surface::filled(64, 64, BLACK));
        assert!(Card::default().spots(area).is_empty());
    }
}
