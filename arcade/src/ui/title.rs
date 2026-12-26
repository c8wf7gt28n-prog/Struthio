//! The title: the box the game came in, whole and with its lights on, over a
//! panel with the choices.
//!
//! The paint is still. What moves is light laid over it: a gleam that runs
//! across the name every few seconds, the stars on the name and between the
//! lances, and the glow of the ring.
use super::card::Card;
use super::palette::{CYAN, INK, WHITE};
use super::theme::SUNSET;
use super::trim::{self, STRIPES_ROWS};
use crate::art::decode;
use crate::gfx::colour::{BLACK, lit, scaled};
use crate::gfx::shape::glow;
use crate::gfx::surface::unpack;
use crate::gfx::{Align, Lettering, Pixel, Rect, Stamp, Surface};
use crate::host::FRAME_WIDTH;

/// Where the painted picture ends on the box, and where the box does, in frame rows: good places for the
/// panel to begin.
const PICTURE_FOOT: i32 = 1100;
pub const BOX_FOOT: i32 = 1364;
/// The fewest rows the panel has.
const SHALLOWEST_PANEL: i32 = 296;
const STRIPES_BRIGHT: u32 = 235;
/// Columns of night between the stripes and the choice they lead to.
const STRIPES_GAP: i32 = 12;
/// While the game wakes the stripes lie this far below the top of the panel, where they will lead to the first choice,
/// and the words this many hundredths of the frame above its foot, where the page had them before there was a game.
const WAKING_STRIPES: i32 = 32;
const WAKING_WORDS: i32 = 8;
const WAKING_WORDS_SCALE: i32 = 3;

/// The rows of the box the name is painted on.
const NAME: std::ops::Range<usize> = 80..292;
/// The gleam crosses the name every so many seconds, at this many frame pixels a second. It is this wide,
/// and leans a column to the left for every two rows down.
const GLEAM_EVERY: f64 = 6.0;
const GLEAM_SPEED: f64 = 760.0;
const GLEAM_REACH: i64 = 70;
const GLEAM_STRENGTH: i64 = 150;

/// A light on the box: where it is, how far it reaches, its colour, how it breathes, and what the beat adds.
struct Lamp {
    at: (i32, i32),
    reach: i32,
    colour: Pixel,
    /// Seconds from one breath to the next.
    breath: f64,
    dim: f32,
    bright: f32,
}

const LAMPS: [Lamp; 4] = [
    Lamp { at: (383, 95), reach: 54, colour: WHITE, breath: 3.7, dim: 0.05, bright: 0.55 },
    Lamp { at: (383, 232), reach: 62, colour: WHITE, breath: 2.9, dim: 0.10, bright: 0.60 },
    Lamp { at: (487, 555), reach: 70, colour: 0xFFFF_D9A0, breath: 1.3, dim: 0.15, bright: 0.80 },
    Lamp { at: (127, 705), reach: 120, colour: CYAN, breath: 4.6, dim: 0.10, bright: 0.45 },
];

/// The moment of the title being drawn.
#[derive(Clone, Copy, Debug)]
pub struct Lights {
    /// Seconds on the clock of the menus.
    pub seconds: f64,
    /// The music's beat, 1 as it lands.
    pub beat: f32,
    /// False for a player who asked for less motion: the lights burn steadily.
    pub lively: bool,
}

pub struct Title {
    /// The front of the box, as wide as the frame.
    front: Surface,
    /// Each lamp's light.
    glows: [Surface; LAMPS.len()],
}

/// The front of the box as it was painted, `width` pixels wide.
pub fn cover(width: usize) -> Surface {
    let painted = decode(include_bytes!("../../art/hero-art.webp"));
    painted.resized(width, painted.height() * width / painted.width())
}

impl Title {
    /// Takes the box out and puts its lights on. It takes a moment: do it once.
    pub fn load() -> Title {
        Title { front: cover(FRAME_WIDTH), glows: LAMPS.map(|lamp| glow(lamp.reach as usize)) }
    }

    /// The front of the box.
    pub fn front(&self) -> &Surface {
        &self.front
    }

    /// The panel on a frame of `rows`: below the box if there is room, else below its picture, else at the
    /// foot of the frame.
    pub fn panel(rows: i32) -> Rect {
        let top = [BOX_FOOT, PICTURE_FOOT]
            .into_iter()
            .find(|foot| rows - foot >= SHALLOWEST_PANEL)
            .unwrap_or(rows - SHALLOWEST_PANEL);
        Rect::new(0, top, FRAME_WIDTH as i32, rows - top)
    }

    /// Draws the box, from the top of the frame down.
    pub fn draw_box(&self, frame: &mut Surface, lights: &Lights) {
        let foot = self.front.height().min(frame.height());
        frame.stamp(&self.front, 0, 0, Stamp::REPLACE);
        frame.fill(Rect::new(0, foot as i32, FRAME_WIDTH as i32, (frame.height() - foot) as i32), BLACK);
        for (lamp, light) in LAMPS.iter().zip(&self.glows) {
            let strength = if lights.lively { lamp.strength(lights) } else { lamp.dim };
            let how = Stamp::LIGHT.tinted(lamp.colour, (strength * 255.0) as u8);
            frame.stamp(light, lamp.at.0 - lamp.reach, lamp.at.1 - lamp.reach, how);
        }
        if lights.lively {
            draw_gleam(frame, lights.seconds);
        }
    }

    /// Draws the box while the game behind it wakes: as its `progress` goes from 0 to 1 the stripes close in on the
    /// place where the first choice will be.
    pub fn draw_waking(&self, frame: &mut Surface, progress: f32) {
        self.draw_box(frame, &Lights { seconds: 0.0, beat: 0.0, lively: false });
        let panel = Title::panel(frame.height() as i32);
        trim::draw_panel(frame, panel);
        let run = (panel.w as f32 / 2.0 * progress) as i32;
        for from in [0, panel.w - run] {
            trim::draw_stripes(frame, &SUNSET, panel.y + WAKING_STRIPES, STRIPES_BRIGHT, |_| (from, run));
        }
        trim::draw_rail(frame, panel);
        let words = Lettering::plain(WAKING_WORDS_SCALE, CYAN).edged(INK);
        let middle = panel.bottom() - panel.bottom() * WAKING_WORDS / 100;
        frame.write("WAKING THE BIRDS", panel.w / 2, middle - words.height() / 2, Align::Centre, &words);
    }

    /// Draws the panel and what is on its card, with one choice lit.
    pub fn draw_panel(&self, frame: &mut Surface, card: &Card, chosen: usize, pulse: f32) {
        let panel = Title::panel(frame.height() as i32);
        trim::draw_panel(frame, panel);
        if let Some(first) = card.spots(panel).first() {
            let top = first.y + (first.h - STRIPES_ROWS) / 2;
            let across = panel.w;
            trim::draw_stripes(frame, &SUNSET, top, STRIPES_BRIGHT, |_| (0, first.x - STRIPES_GAP));
            let from = first.right() + STRIPES_GAP;
            trim::draw_stripes(frame, &SUNSET, top, STRIPES_BRIGHT, |_| (from, across - from));
        }
        trim::draw_rail(frame, panel);
        card.draw(frame, panel, chosen, pulse);
    }
}

impl Lamp {
    fn strength(&self, lights: &Lights) -> f32 {
        let breath = 0.5 - 0.5 * (lights.seconds / self.breath * std::f64::consts::TAU).cos() as f32;
        (self.dim + (self.bright - self.dim) * breath.max(lights.beat)).clamp(0.0, 1.0)
    }
}

/// The gleam on its way across the name: light on its gold and its reds, and on nothing else.
fn draw_gleam(frame: &mut Surface, seconds: f64) {
    let along = (seconds.rem_euclid(GLEAM_EVERY) * GLEAM_SPEED) as i64;
    let across = frame.width() as i64;
    for row in NAME.start..NAME.end.min(frame.height()) {
        let middle = along - (row - NAME.start) as i64 / 2;
        let reach = (middle - GLEAM_REACH).clamp(0, across)..(middle + GLEAM_REACH).clamp(0, across);
        let pixels = &mut frame.row_mut(row)[reach.start as usize..reach.end as usize];
        for (pixel, column) in pixels.iter_mut().zip(reach) {
            let [red, _, blue, _] = unpack(*pixel).map(i64::from);
            let paint = (red - blue - 60).clamp(0, 120);
            let near = GLEAM_REACH - (column - middle).abs();
            *pixel = lit(*pixel, scaled(WHITE, (GLEAM_STRENGTH * near / GLEAM_REACH * paint / 120) as u32));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::card::Choice;

    fn lights(seconds: f64) -> Lights {
        Lights { seconds, beat: 0.0, lively: true }
    }

    #[test]
    fn the_panel_never_cuts_the_box_where_it_has_words_unless_it_must() {
        assert_eq!(Title::panel(1662), Rect::new(0, BOX_FOOT, 768, 298), "a tall phone shows the whole box");
        assert_eq!(Title::panel(1480), Rect::new(0, PICTURE_FOOT, 768, 380), "in a browser, the whole picture");
        assert_eq!(Title::panel(1264).h, SHALLOWEST_PANEL, "on a desktop, as much as there is room for");
        assert_eq!(Title::load().front.height() as i32, BOX_FOOT, "the box is as tall as it is taken to be");
    }

    #[test]
    fn the_choices_fit_every_panel() {
        let choices = vec![Choice::grand("CONTINUE · ROUND 12"), Choice::small("DAILY"), Choice::small("RECORDS")];
        let card = Card { choices, ..Card::default() };
        for rows in [1264, 1480, 1662] {
            let panel = Title::panel(rows);
            assert!(card.spots(panel).iter().all(|spot| spot.intersection(panel) == *spot), "{rows} rows");
        }
    }

    #[test]
    fn the_gleam_lights_the_name_as_it_passes_and_nothing_below_it() {
        let title = Title::load();
        let drawn = |seconds| {
            let mut frame = Surface::filled(FRAME_WIDTH, 400, BLACK);
            title.draw_box(&mut frame, &Lights { lively: false, ..lights(seconds) });
            frame
        };
        let still = drawn(0.0);
        let mut passing = still.clone();
        draw_gleam(&mut passing, 0.5);
        let changed = |rows: std::ops::Range<usize>| rows.filter(|row| still.row(*row) != passing.row(*row)).count();
        assert!(changed(NAME) > 100);
        assert_eq!(changed(0..NAME.start) + changed(NAME.end..400), 0);
        let mut gone = still.clone();
        draw_gleam(&mut gone, 3.0);
        assert!(gone == still, "between two gleams the name rests");
    }

    #[test]
    fn the_stripes_close_in_on_the_first_choice_as_the_game_wakes() {
        let title = Title::load();
        let rows = 1662;
        let level = Title::panel(rows).y as usize + WAKING_STRIPES as usize + 9;
        let dark = |progress| {
            let mut frame = Surface::filled(FRAME_WIDTH, rows as usize, BLACK);
            title.draw_waking(&mut frame, progress);
            let bright = |pixel: &Pixel| unpack(*pixel)[0] > 128;
            let columns = frame.row(level).iter().position(|pixel| !bright(pixel));
            (columns.unwrap_or(FRAME_WIDTH), frame.row(level).iter().filter(|pixel| !bright(pixel)).count())
        };
        assert_eq!(dark(0.0), (0, FRAME_WIDTH), "at first there is only night");
        assert_eq!(dark(0.5), (FRAME_WIDTH / 4, FRAME_WIDTH / 2), "then they come from both sides");
        assert_eq!(dark(1.0), (FRAME_WIDTH, 0), "and at last they meet");
    }

    #[test]
    fn a_box_with_its_lights_on_can_be_drawn_on_a_frame_of_any_height() {
        for rows in [200, 1264, 1664] {
            Title::load().draw_box(&mut Surface::filled(FRAME_WIDTH, rows, BLACK), &lights(0.4));
        }
    }
}
