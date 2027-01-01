//! A card: a heading, a few lines of words or a table, and some choices, laid
//! over whatever is behind it. The title's menu, the pause, the end of a run
//! and the settings are all cards; the session says what is on one, and this
//! module says how it looks and where a finger may tap it.
//!
//! A card is set as the box is: what matters in heavy cream capitals, the rest
//! in light ones, the first line of them between two rules.
use super::palette::{CREAM, CYAN, GOLD, LAVA, NIGHT, QUIET};
use super::{plate, trim};
use crate::gfx::colour::mix;
use crate::gfx::{Align, Pixel, Rect, Surface, Typeface};

/// A heading is set in the largest of these that fits.
static HEADINGS: [Typeface; 3] =
    [Typeface::heavy(80), Typeface::heavy(62), Typeface::heavy(46)];
static LOUD: Typeface = Typeface::heavy(50);
static LINE: Typeface = Typeface::light(21);
static NUMBER: Typeface = Typeface::heavy(28);
static DETAIL: Typeface = Typeface::light(19);

/// What is written on a grand choice, a plain and a small one: again the
/// largest that fits.
static LABELS: [Typeface; 5] = [
    Typeface::heavy(42),
    Typeface::heavy(34),
    Typeface::heavy(30),
    Typeface::heavy(24),
    Typeface::heavy(20),
];

/// From the top of one line of words to that of the next.
const LOUD_ROWS: i32 = 76;
const LINE_ROWS: i32 = 38;
/// The gap under the heading, and between the lines and what follows them.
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
/// The least columns between the words on a small plate and its ends, between a
/// setting's words and those, and between the words of any other choice and
/// those, where the stripes need them.
const SMALL_MARGIN: i32 = 12;
const SETTING_MARGIN: i32 = 30;
const STRIPED_MARGIN: i32 = 94;
/// The words on a plate that is not lit.
const UNLIT: Pixel = mix(NIGHT, CREAM, 196);

/// Everything one menu screen says.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Card {
    /// The large word at the top; empty for none.
    pub heading: String,
    pub mood: Mood,
    /// Words under the heading, each in its own tone.
    pub lines: Vec<(String, Tone)>,
    /// The best first.
    pub table: Vec<Row>,
    /// Rows kept clear between the lines and the choices, for something to be
    /// shown there.
    pub exhibit_rows: i32,
    pub choices: Vec<Choice>,
    /// Words at the foot of the card.
    pub note: Option<(String, Tone)>,
}

/// The colour of a card's heading.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mood {
    #[default]
    Bright,
    /// The colour of lava: the run is over.
    Grave,
}

/// How a line of words is said.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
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
    /// Rows the choice takes, with the gap below it, and rows of its plate:
    /// tall enough for a thumb.
    fn rows(self) -> (i32, i32) {
        match self {
            Size::Grand => (108, 94),
            Size::Plain => (88, 78),
            Size::Small => (78, 66),
        }
    }

    /// The typefaces its label may be set in.
    fn labels(self) -> &'static [Typeface] {
        match self {
            Size::Grand => &LABELS,
            Size::Plain => &LABELS[2..],
            Size::Small => &LABELS[4..],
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

    pub fn set_to(
        label: impl Into<String>,
        value: impl Into<String>,
    ) -> Choice {
        Choice { value: Some(value.into()), ..Choice::new(label) }
    }

    /// The least columns between its words and the ends of its plate.
    fn margin(&self) -> i32 {
        match (self.size, &self.value) {
            (_, Some(_)) => SETTING_MARGIN,
            (Size::Small, None) => SMALL_MARGIN,
            (Size::Grand | Size::Plain, None) => STRIPED_MARGIN,
        }
    }

    /// Its label is set as large as fits its plate.
    fn face(&self, spot: Rect) -> &'static Typeface {
        Typeface::that_fits(
            self.size.labels(),
            &self.label,
            spot.w - 2 * self.margin(),
        )
    }
}

/// Where the parts of a card fall within the area it is given.
struct Placed {
    heading: i32,
    lines: i32,
    table: i32,
    exhibit: i32,
    choices: Vec<Rect>,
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
        let placed = self.place(area);
        let centre = area.x + area.w / 2;
        let ink = if self.mood == Mood::Grave { LAVA } else { CREAM };
        frame.write(
            &self.heading,
            centre,
            placed.heading,
            Align::Centre,
            self.heading_face(area),
            ink,
        );
        self.draw_lines(frame, centre, placed.lines);
        self.draw_table(frame, centre, placed.table);
        for ((choice, spot), index) in
            self.choices.iter().zip(&placed.choices).zip(0..)
        {
            draw_choice(
                frame,
                choice,
                *spot,
                (index == chosen).then_some(pulse),
            );
        }
        self.draw_note(frame, area);
    }

    /// Draws the note alone.
    pub fn draw_note(&self, frame: &mut Surface, area: Rect) {
        if let Some((words, tone)) = &self.note {
            let level = area.bottom() - NOTE_MARGIN - LINE.height();
            frame.write(
                words,
                area.x + area.w / 2,
                level,
                Align::Centre,
                &LINE,
                tone.colour(),
            );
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
        if let (Some(choice), Some(spot)) =
            (self.choices.get(chosen), self.spots(area).get(chosen))
        {
            draw_choice(frame, choice, *spot, Some(pulse));
        }
    }

    /// Everything it says besides its heading and its choices, line by line.
    pub fn words(&self) -> impl Iterator<Item = String> + '_ {
        let rows = self.table.iter().map(|Row { number, detail, remark }| {
            format!("{number}, {detail}, {remark}")
        });
        let [lines, note] = [&self.lines[..], self.note.as_slice()]
            .map(|said| said.iter().map(|(words, _)| words.clone()));
        lines.chain(rows).chain(note)
    }

    /// The rows kept clear for something to be shown.
    pub fn exhibit(&self, area: Rect) -> Rect {
        Rect::new(area.x, self.place(area).exhibit, area.w, self.exhibit_rows)
    }

    /// Where the plate of each choice is.
    pub fn spots(&self, area: Rect) -> Vec<Rect> {
        self.place(area).choices
    }

    /// The choice under a finger at (`x`, `y`): it may miss the plate by as
    /// much as is clear around it.
    pub fn choice_at(&self, area: Rect, x: i32, y: i32) -> Option<usize> {
        self.spots(area)
            .iter()
            .position(|spot| spot.grown(SMALL_GAP / 2).contains(x, y))
    }

    /// The choice that a step `across` or `down` leads to from the one
    /// `chosen`: up and down go from row to row, left and right along one, and
    /// past the last comes the first.
    pub fn stepped(&self, chosen: usize, across: i32, down: i32) -> usize {
        let mut first = 0;
        let rows: Vec<(usize, usize)> = self
            .rows()
            .map(|row| {
                first += row.len();
                (first - row.len(), row.len())
            })
            .collect();
        let Some(row) = rows.iter().position(|(first, choices)| {
            (*first..first + choices).contains(&chosen)
        }) else {
            return 0;
        };
        let step = |from: usize, by: i32, many: usize| {
            (from as i32 + by).rem_euclid(many as i32) as usize
        };
        let (first, choices) = rows[row];
        if down == 0 {
            return first + step(chosen - first, across, choices);
        }
        // The nearest in the next row: rows are centred, so as far along it as
        // in this one.
        let (next_first, next_choices) = rows[step(row, down, rows.len())];
        next_first
            + ((2 * (chosen - first) + 1) * next_choices - 1) / (2 * choices)
    }

    /// The choices row by row: small ones side by side, any other in a row of
    /// its own.
    fn rows(&self) -> impl Iterator<Item = &[Choice]> {
        self.choices.chunk_by(|one, next| {
            one.size == Size::Small && next.size == Size::Small
        })
    }

    /// The heading is as large as fits the width it is given.
    fn heading_face(&self, area: Rect) -> &'static Typeface {
        Typeface::that_fits(&HEADINGS, &self.heading, area.w - 2 * MARGIN)
    }

    /// The words on this card that have outgrown their places: whoever writes a
    /// card makes sure there are none.
    #[cfg(test)]
    pub(crate) fn outgrown(&self, area: Rect) -> Vec<&str> {
        let across = area.w - 2 * MARGIN;
        let heading = (
            self.heading.as_str(),
            self.heading_face(area).width(&self.heading) <= across,
        );
        let lines = self.lines.iter().chain(&self.note);
        let lines = lines.map(|(words, tone)| {
            (words.as_str(), tone.face().width(words) <= across)
        });
        let rows =
            self.table.iter().flat_map(|Row { number, detail, remark }| {
                let to_the_right =
                    DETAIL.width(detail) + SMALL_GAP + DETAIL.width(remark);
                [
                    (
                        number.as_str(),
                        NUMBER.width(number) + SMALL_GAP
                            <= NUMBER_ENDS - PLACE_ENDS,
                    ),
                    (detail.as_str(), DETAIL_BEGINS + to_the_right <= WIDEST),
                ]
            });
        let choices =
            self.choices.iter().zip(self.spots(area)).map(|(choice, spot)| {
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
            });
        let all =
            std::iter::once(heading).chain(lines).chain(rows).chain(choices);
        all.filter(|(_, fits)| !fits).map(|(words, _)| words).collect()
    }

    /// The card is stacked from its heading down and centred in its area;
    /// the note sits at the foot of the area whatever is above it.
    fn place(&self, area: Rect) -> Placed {
        let gap_after = |rows: i32| if rows == 0 { 0 } else { rows + GAP };
        let heading_rows = gap_after(if self.heading.is_empty() {
            0
        } else {
            self.heading_face(area).height()
        });
        let line_rows = match self.lines.last() {
            None => 0,
            Some((_, last)) => {
                let rows: i32 =
                    self.lines.iter().map(|(_, tone)| tone.rows()).sum();
                gap_after(rows - last.rows() + last.face().height())
            }
        };
        let table_rows = gap_after(self.table.len() as i32 * TABLE_ROWS);
        let exhibit_rows = gap_after(self.exhibit_rows);
        let choice_rows: i32 =
            self.rows().map(|row| row[0].size.rows().0).sum();
        let note_rows = if self.note.is_some() {
            LINE.height() + NOTE_MARGIN + NOTE_GAP
        } else {
            0
        };
        let spare = area.h
            - note_rows
            - heading_rows
            - line_rows
            - table_rows
            - exhibit_rows
            - choice_rows;
        let heading = area.y + spare.max(0) / 2;
        let lines = heading + heading_rows;
        let table = lines + line_rows;
        let exhibit = table + table_rows;
        let mut choices = Vec::with_capacity(self.choices.len());
        let mut down = exhibit + exhibit_rows;
        for row in self.rows() {
            let (rows, plate_rows) = row[0].size.rows();
            let many = row.len() as i32;
            let width = match row[0].size {
                // As wide as the table it stands under, if there is one.
                Size::Plain if self.table.is_empty() => COLUMN,
                Size::Plain => WIDEST,
                Size::Grand | Size::Small => {
                    (WIDEST - SMALL_GAP * (many - 1)) / many
                }
            };
            let left =
                area.x + (area.w - many * width - (many - 1) * SMALL_GAP) / 2;
            choices.extend((0..many).map(|place| {
                Rect::new(
                    left + place * (width + SMALL_GAP),
                    down,
                    width,
                    plate_rows,
                )
            }));
            down += rows;
        }
        Placed { heading, lines, table, exhibit, choices }
    }

    /// The lines of words from row `top` down, the first of the light ones
    /// between two rules.
    fn draw_lines(&self, frame: &mut Surface, centre: i32, mut top: i32) {
        let ruled = self.lines.iter().position(|(_, tone)| *tone != Tone::Loud);
        for ((words, tone), line) in self.lines.iter().zip(0..) {
            if ruled == Some(line) {
                draw_ruled(frame, words, centre, top, tone.colour());
            } else {
                frame.write(
                    words,
                    centre,
                    top,
                    Align::Centre,
                    tone.face(),
                    tone.colour(),
                );
            }
            top += tone.rows();
        }
    }

    /// The table from row `top` down, a thin line between every two rows of it
    /// and its best in gold.
    fn draw_table(&self, frame: &mut Surface, centre: i32, top: i32) {
        let (left, right) = (centre - WIDEST / 2, centre + WIDEST / 2);
        for (Row { number, detail, remark }, place) in
            self.table.iter().zip(0..)
        {
            let row =
                Rect::new(left, top + place * TABLE_ROWS, WIDEST, TABLE_ROWS);
            if place > 0 {
                frame.fill(Rect { h: 2, ..row }, TABLE_LINE);
            }
            let level =
                |face: &Typeface| row.y + (row.h - face.height()) / 2 + 1;
            let ink = if place == 0 { GOLD } else { CREAM };
            let rank = (place + 1).to_string();
            frame.write(
                &rank,
                left + PLACE_ENDS,
                level(&DETAIL),
                Align::Right,
                &DETAIL,
                QUIET,
            );
            frame.write(
                number,
                left + NUMBER_ENDS,
                level(&NUMBER),
                Align::Right,
                &NUMBER,
                ink,
            );
            frame.write(
                detail,
                left + DETAIL_BEGINS,
                level(&DETAIL),
                Align::Left,
                &DETAIL,
                ink,
            );
            frame.write(
                remark,
                right,
                level(&DETAIL),
                Align::Right,
                &DETAIL,
                QUIET,
            );
        }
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
    frame.write(words, centre, top, Align::Centre, &LINE, ink);
    let column = Rect::new(
        centre - COLUMN / 2,
        top + (LINE.height() - RULE) / 2,
        COLUMN,
        RULE,
    );
    trim::draw_rules(frame, column, LINE.width(words), RULE_GAP, ink);
}

impl Tone {
    fn colour(self) -> Pixel {
        match self {
            Tone::Loud | Tone::Plain => CREAM,
            Tone::Quiet => QUIET,
            Tone::Gold => GOLD,
            Tone::Cyan => CYAN,
        }
    }

    fn face(self) -> &'static Typeface {
        if self == Tone::Loud { &LOUD } else { &LINE }
    }

    /// From the top of such a line to that of the next.
    fn rows(self) -> i32 {
        if self == Tone::Loud { LOUD_ROWS } else { LINE_ROWS }
    }
}

/// Draws a choice on its plate, which glows by so much if it is the one that is
/// lit.
fn draw_choice(
    frame: &mut Surface,
    choice: &Choice,
    spot: Rect,
    glow: Option<f32>,
) {
    let ink = match glow {
        Some(glow) => {
            plate::draw_lit(frame, spot, glow);
            CREAM
        }
        None => {
            plate::draw_dark(frame, spot);
            UNLIT
        }
    };
    let (label, margin, face) =
        (&choice.label, choice.margin(), choice.face(spot));
    let level = spot.y + (spot.h - face.height()) / 2;
    if let Some(value) = &choice.value {
        frame.write(label, spot.x + margin, level, Align::Left, face, ink);
        frame.write(
            value,
            spot.right() - margin,
            level,
            Align::Right,
            face,
            GOLD,
        );
        return;
    }
    if glow.is_some() && choice.size != Size::Small {
        plate::lay_stripes(frame, spot, face.width(label));
    }
    frame.write(label, spot.x + spot.w / 2, level, Align::Centre, face, ink);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;
    use crate::gfx::surface::unpack;
    use crate::ui::title::WAKING;

    fn menu() -> Card {
        Card {
            heading: "PAUSED".into(),
            lines: vec![("SCORE 1,250".into(), Tone::Plain)],
            choices: vec![
                Choice::new("RESUME"),
                Choice::set_to("SOUND", "7"),
                Choice::new("END RUN"),
            ],
            note: Some(("ESC TO RESUME".into(), Tone::Quiet)),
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
        let (placed, bare) =
            (card.place(area), Card { table: Vec::new(), ..card.clone() });
        assert_eq!(
            placed.choices[0].y - bare.place(area).choices[0].y,
            TABLE_ROWS + GAP / 2,
            "it makes room for itself"
        );
        assert!(
            placed.table > placed.heading + 80
                && placed.table + 2 * TABLE_ROWS < placed.choices[0].y
        );
        assert_eq!(
            card.words().collect::<Vec<_>>(),
            ["12,450, ROUND 7, 25 DEC", "8,888,888, ROUND 7, 25 DEC"]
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
                (long.clone(), Tone::Plain),
                (short.clone(), Tone::Loud),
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
