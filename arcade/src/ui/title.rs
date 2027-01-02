//! The title: the box the game came in, whole and with its lights on, over a
//! panel with the choices.
//!
//! The paint is still. What moves is light laid over it: a gleam that runs
//! across the name every few seconds, the stars on the name and at the tip of
//! the lance, and the glow of the nearest ring.
use super::card::{Accent, Card, Choice};
use super::palette::STARLIGHT;
use super::{plate, trim};
use crate::art::decode;
use crate::gfx::colour::{BLACK, lit, of_255, scaled, unpack};
use crate::gfx::{Pixel, Rect, Stamp, Surface, soft_light};
use crate::host::FRAME_WIDTH;
use std::f64::consts::TAU;
use std::ops::Range;

/// Where the painted picture ends on the box, and where the box does, in frame
/// rows: good places for the panel to begin.
const PICTURE_FOOT: i32 = 1152;
pub const BOX_FOOT: i32 = 1364;
/// The fewest rows the panel has.
const SHALLOWEST_PANEL: i32 = 296;

/// What it says while the game behind it wakes. The page says the same before
/// there is a game: see `index.html`.
pub(super) const WAKING: &str = "WAKING THE BIRDS";

/// The rows of the box the name is painted on.
const NAME: Range<usize> = 30..232;
/// The gleam crosses the name every so many seconds, at this many frame pixels
/// a second. It reaches so far to each side, and leans a column to the left for
/// every two rows down.
const GLEAM_EVERY: f64 = 6.0;
const GLEAM_SPEED: f64 = 760.0;
const GLEAM_REACH: i32 = 70;
const GLEAM_STRENGTH: i32 = 150;
/// The paint that shines the most has so much more red than blue, and what has
/// less than half of it does not shine.
const MOST_SHINE: i32 = 120;

/// A light on the box.
struct Lamp {
    at: (i32, i32),
    reach: i32,
    /// As `0xRRGGBB`.
    colour: u32,
    /// Seconds from one breath to the next.
    breath: f64,
    /// How bright it is, of 1, between two breaths and at the height of one.
    dim: f32,
    bright: f32,
}

/// The two stars on the name, the one at the tip of the lance, and the glow in
/// the nearest ring: each has the colour of what is painted there.
const LAMPS: [Lamp; 4] = [
    lamp((383, 47), 57, 0xFFD9A0, 3.7, [0.05, 0.55]),
    lamp((383, 174), 66, 0xFFD9A0, 2.9, [0.10, 0.60]),
    lamp((742, 339), 74, 0xFFD9A0, 1.3, [0.15, 0.80]),
    lamp((213, 999), 127, 0x4DC7FF, 4.6, [0.10, 0.45]),
];

const fn lamp(
    at: (i32, i32),
    reach: i32,
    colour: u32,
    breath: f64,
    [dim, bright]: [f32; 2],
) -> Lamp {
    Lamp { at, reach, colour, breath, dim, bright }
}

/// What moves the lights on the box. For a player who asked for less motion
/// there is none of it, and they burn steadily.
#[derive(Clone, Copy, Debug)]
pub struct Glimmer {
    /// Seconds on the clock of the menus.
    pub seconds: f64,
    /// The music's beat, 1 as it lands.
    pub beat: f32,
}

pub struct Title {
    /// The front of the box, as wide as the frame.
    front: Surface,
    /// Each lamp's light.
    glows: [Surface; LAMPS.len()],
}

impl Title {
    /// Takes the box out and puts its lights on. It takes a moment: do it once.
    pub fn load() -> Title {
        let painted = decode(include_bytes!("../../art/hero-art.webp"));
        let rows = painted.height() * FRAME_WIDTH / painted.width();
        Title {
            front: painted.resized(FRAME_WIDTH, rows),
            glows: LAMPS.map(|lamp| soft_light(lamp.reach as usize)),
        }
    }

    /// The panel on a frame of `rows`: below the box if there is room, else
    /// below its picture, else at the foot of the frame.
    pub fn panel(rows: i32) -> Rect {
        let top = [BOX_FOOT, PICTURE_FOOT]
            .into_iter()
            .find(|foot| rows - foot >= SHALLOWEST_PANEL)
            .unwrap_or(rows - SHALLOWEST_PANEL);
        Rect::new(0, top, FRAME_WIDTH as i32, rows - top)
    }

    /// Draws the box, from the top of the frame down.
    pub fn draw_box(&self, frame: &mut Surface, glimmer: Option<Glimmer>) {
        frame.stamp(&self.front, (0, 0), Stamp::REPLACE);
        frame.fill(frame.bounds().moved(0, BOX_FOOT), BLACK);
        for (lamp, light) in LAMPS.iter().zip(&self.glows) {
            let strength = of_255(lamp.strength(glimmer));
            let how = Stamp::LIGHT.tinted(lamp.colour, strength);
            frame.stamp_centred(light, lamp.at, how);
        }
        if let Some(Glimmer { seconds, .. }) = glimmer {
            draw_gleam(frame, seconds);
        }
    }

    /// Draws the box while the game behind it wakes.
    pub fn draw_waking(&self, frame: &mut Surface, progress: f32) {
        self.draw_box(frame, None);
        self.draw_wait(frame, WAKING, progress);
    }

    /// Draws the panel for a player who has to wait, with `words` of what for:
    /// as the `progress` goes from 0 to 1 the stripes close in on the plate
    /// where the first choice will be.
    pub fn draw_wait(&self, frame: &mut Surface, words: &str, progress: f32) {
        let panel = Title::panel(frame.height() as i32);
        trim::draw_panel(frame, panel);
        // Laid out like the title's own card, so that nothing moves when that
        // takes its place.
        let choices = vec![Choice::grand(""), Choice::small("")];
        let note = Some((words.into(), Accent::Quiet));
        let card = Card { choices, note, ..Card::default() };
        card.draw_note(frame, panel);
        plate::draw_filling(frame, card.spots(panel)[0], progress);
    }

    /// Draws the panel and what is on its card, with one choice lit.
    pub fn draw_panel(
        &self,
        frame: &mut Surface,
        card: &Card,
        chosen: usize,
        pulse: f32,
    ) {
        let panel = Title::panel(frame.height() as i32);
        trim::draw_panel(frame, panel);
        card.draw(frame, panel, chosen, pulse);
    }
}

impl Lamp {
    /// How brightly it burns, of 1.
    fn strength(&self, glimmer: Option<Glimmer>) -> f32 {
        let Some(Glimmer { seconds, beat }) = glimmer else { return self.dim };
        let breath = 0.5 - 0.5 * (seconds / self.breath * TAU).cos() as f32;
        self.dim + (self.bright - self.dim) * breath.max(beat)
    }
}

/// The gleam on its way across the name.
fn draw_gleam(frame: &mut Surface, seconds: f64) {
    let along = (seconds.rem_euclid(GLEAM_EVERY) * GLEAM_SPEED) as i32;
    let rows = frame.rows_mut().skip(NAME.start).take(NAME.len());
    for (down, row) in (0..).zip(rows) {
        let middle = along - down / 2;
        let [from, to] = [middle - GLEAM_REACH, middle + GLEAM_REACH]
            .map(|column| column.clamp(0, row.len() as i32));
        let pixels = &mut row[from as usize..to as usize];
        for (column, pixel) in (from..).zip(pixels) {
            let near = GLEAM_REACH - (column - middle).abs();
            let light = GLEAM_STRENGTH * near / GLEAM_REACH * shine(*pixel)
                / MOST_SHINE;
            *pixel = lit(*pixel, scaled(STARLIGHT, light as u32));
        }
    }
}

/// How much the paint of a pixel shines: the gold and the reds of the name do,
/// and nothing else.
fn shine(pixel: Pixel) -> i32 {
    let [red, _, blue, _] = unpack(pixel).map(i32::from);
    (red - blue - MOST_SHINE / 2).clamp(0, MOST_SHINE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::rgb;
    use crate::ui::card::Choice;

    fn glimmer(seconds: f64) -> Option<Glimmer> {
        Some(Glimmer { seconds, beat: 0.0 })
    }

    #[test]
    fn a_lamp_is_as_warm_or_as_cold_as_what_is_painted_there() {
        let front = Title::load().front;
        for Lamp { at: (x, y), reach, colour, .. } in LAMPS {
            let near = Rect::new(x - reach / 2, y - reach / 2, reach, reach)
                .intersection(front.bounds());
            let (from, to) = (near.x as usize, near.right() as usize);
            let painted = (near.y..near.bottom())
                .flat_map(|y| &front.row(y as usize)[from..to]);
            let warmer = |pixel: Pixel| {
                let [red, _, blue, _] = unpack(pixel).map(i32::from);
                red - blue
            };
            let paint: i32 = painted.map(|pixel| warmer(*pixel)).sum();
            assert_eq!(paint > 0, warmer(rgb(colour)) > 0, "at {x}, {y}");
        }
    }

    #[test]
    fn the_panel_never_cuts_the_box_where_it_has_words_unless_it_must() {
        assert_eq!(
            Title::panel(1662),
            Rect::new(0, BOX_FOOT, 768, 298),
            "a tall phone shows the whole box"
        );
        assert_eq!(
            Title::panel(1480),
            Rect::new(0, PICTURE_FOOT, 768, 328),
            "in a browser, the whole picture"
        );
        assert_eq!(
            Title::panel(1264).h,
            SHALLOWEST_PANEL,
            "on a desktop, as much as there is room for"
        );
        assert_eq!(
            Title::load().front.height() as i32,
            BOX_FOOT,
            "the box is as tall as it is taken to be"
        );
    }

    #[test]
    fn the_choices_fit_every_panel() {
        let choices = vec![
            Choice::grand("CONTINUE · ROUND 12"),
            Choice::small("DAILY"),
            Choice::small("RECORDS"),
        ];
        let card = Card { choices, ..Card::default() };
        for rows in [1264, 1480, 1662] {
            let panel = Title::panel(rows);
            assert!(
                card.spots(panel)
                    .iter()
                    .all(|spot| spot.intersection(panel) == *spot),
                "{rows} rows"
            );
        }
    }

    #[test]
    fn the_gleam_lights_the_name_as_it_passes_and_nothing_below_it() {
        let title = Title::load();
        let mut still = Surface::filled(FRAME_WIDTH, 400, BLACK);
        title.draw_box(&mut still, None);
        let mut passing = still.clone();
        draw_gleam(&mut passing, 0.5);
        let changed = |rows: std::ops::Range<usize>| {
            rows.filter(|row| still.row(*row) != passing.row(*row)).count()
        };
        assert!(changed(NAME) > 100);
        assert_eq!(changed(0..NAME.start) + changed(NAME.end..400), 0);
        let mut gone = still.clone();
        draw_gleam(&mut gone, 3.0);
        assert!(gone == still, "between two gleams the name rests");
    }

    #[test]
    fn the_stripes_close_in_on_the_first_choice_as_the_game_wakes() {
        let title = Title::load();
        // Just below the middle of the plate, where its third stripe is.
        let level = Title::panel(1662).y as usize + 80;
        let lit = |progress| {
            let mut frame = Surface::filled(FRAME_WIDTH, 1662, BLACK);
            title.draw_waking(&mut frame, progress);
            frame
                .row(level)
                .iter()
                .filter(|pixel| unpack(**pixel)[0] > 128)
                .count()
        };
        let [none, half, whole] = [0.0, 0.5, 1.0].map(lit);
        assert!(none < 20, "at first there is only the plate: {none}");
        assert!(
            half.abs_diff(none + (whole - none) / 2) < 3,
            "then they come from both sides: {half}"
        );
        assert!(whole > 650, "and at last they meet: {whole}");
    }

    #[test]
    fn a_box_with_its_lights_on_can_be_drawn_on_a_frame_of_any_height() {
        for rows in [200, 1264, 1664] {
            Title::load().draw_box(
                &mut Surface::filled(FRAME_WIDTH, rows, BLACK),
                glimmer(0.4),
            );
        }
    }
}
