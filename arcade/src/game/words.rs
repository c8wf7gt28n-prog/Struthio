//! The words that appear over the playfield while a bird is in the air: how
//! a round begins, the news of the run, the frame of LAST FLIGHT, and what
//! the demonstration has to say.
use crate::gfx::colour::{BLACK, rgba};
use crate::gfx::{Align, Lettering, Rect, Surface};
use crate::sim::State;
use crate::sim::event::Event;
use crate::sim::state::Shell;
use crate::ui::banner::Banner;
use crate::ui::hud::OVERHANG;
use crate::ui::palette::{CYAN, DIM, GOLD, GOLD_DEEP, GOLD_PALE, INK, LAVA, WHITE};

/// How long the news of a round stays, and the news of one more life.
const ROUND_NEWS_TICKS: u16 = 150;
const LIFE_NEWS_TICKS: u16 = 100;
/// The dusk behind words: its rows above and below its middle, and how dark it is there.
const DUSK_ROWS: i32 = 150;
const DUSK: u8 = 190;
/// Rows of the two bars that frame LAST FLIGHT: the one at the top is as much taller as the HUD hangs into it.
const FILM_BAR_ROWS: i32 = 72;
const FILM_FOOT_ROWS: i32 = 96;
/// Rows of the line at the foot of the top bar that shows how far the film has run.
const FILM_LINE_ROWS: i32 = 4;
/// Words that blink are shown for the first part of every such stretch of ticks.
const BLINK_TICKS: u64 = 48;
const BLINK_SHOWN_TICKS: u64 = 32;

/// The news an event brings, if it is news.
pub fn banner_for(event: &Event) -> Option<Banner> {
    match *event {
        Event::ExtraLife { .. } => Some(Banner::new("EXTRA JOUST MARK", LIFE_NEWS_TICKS)),
        Event::GoldRingOpen { .. } => Some(Banner::new("6/6 · THE GOLD RING IS AT THE MOON", ROUND_NEWS_TICKS)),
        Event::RoundClear { round, clean, .. } => {
            let unbeaten = if clean { " · NO LOSSES" } else { "" };
            Some(Banner::new(format!("ROUND {round} CLEAR{unbeaten}"), ROUND_NEWS_TICKS))
        }
        _ => None,
    }
}

/// The news of a second chance taken.
pub fn second_chance() -> Banner {
    Banner::new("YOUR WINGS · SECOND CHANCE", ROUND_NEWS_TICKS)
}

/// Draws what the moment of a run calls for: how the round begins, or that the rider is on the way back.
pub fn draw_for_run(frame: &mut Surface, playfield: Rect, state: &State) {
    let centre = playfield.x + playfield.w / 2;
    let middle = playfield.y + playfield.h / 2;
    let line = |colour| Lettering::plain(3, colour).edged(INK);
    if !state.climb.go {
        draw_dusk(frame, playfield, middle - 50);
        let title = Lettering::plain(10, GOLD).shaded(GOLD_PALE, GOLD_DEEP).edged(INK).chiselled();
        frame.write(&format!("ROUND {}", state.climb.round), centre, middle - 130, Align::Centre, &title);
        frame.write("FIND 6 RINGS", centre, middle - 28, Align::Centre, &line(CYAN));
        frame.write("THEN THE GOLD RING AT THE MOON", centre, middle + 8, Align::Centre, &line(GOLD));
    } else if state.shell == Shell::Play && !state.player.active() {
        frame.write("READY", centre, middle - 40, Align::Centre, &Lettering::plain(6, CYAN).edged(INK).chiselled());
    }
}

/// What the words around LAST FLIGHT depend on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FilmNotes {
    /// How far through the replay is, 0 to 1.
    pub progress: f32,
    /// The wings can be taken back now.
    pub open: bool,
    /// Ticks on the cabinet's clock, for what blinks.
    pub age: u64,
    /// Keys are in use: say which one skips.
    pub keys: bool,
}

/// Frames the playfield as a film of the run's end: two bars, how far it has run, and what a flap will do.
pub fn draw_for_last_flight(frame: &mut Surface, playfield: Rect, film: &FilmNotes) {
    let top = Rect::new(playfield.x, playfield.y, playfield.w, OVERHANG + FILM_BAR_ROWS);
    let foot = Rect::new(playfield.x, playfield.bottom() - FILM_FOOT_ROWS, playfield.w, FILM_FOOT_ROWS);
    frame.fill(top, BLACK);
    frame.fill(foot, BLACK);
    let level = top.y + OVERHANG + (FILM_BAR_ROWS - FILM_LINE_ROWS) / 2;
    let blinking = blinks(film.age);
    if blinking {
        frame.diamond(top.x + 40, level, 9, LAVA);
    }
    let name = Lettering::plain(5, GOLD).shaded(GOLD_PALE, GOLD_DEEP).chiselled();
    frame.write("LAST FLIGHT", top.x + 64, level - name.height() / 2, Align::Left, &name);
    let run = (film.progress.clamp(0.0, 1.0) * top.w as f32) as i32;
    let line = Rect::new(top.x, top.bottom() - FILM_LINE_ROWS, top.w, FILM_LINE_ROWS);
    frame.fill(line, rgba(0x7C8AA8, 90));
    frame.fill(Rect { w: run, ..line }, GOLD);
    let centre = foot.x + foot.w / 2;
    if film.open && blinking {
        let call = Lettering::plain(4, CYAN).chiselled();
        frame.write("FLAP TO TAKE OVER", centre, foot.y + 18, Align::Centre, &call);
    }
    let skip = if film.keys { "ESC SKIPS" } else { "PAUSE SKIPS" };
    frame.write(skip, centre, foot.bottom() - 30, Align::Centre, &Lettering::plain(2, DIM));
}

/// Draws the words of the demonstration over the foot of the playfield: a `tip`, and the `call` to play, which
/// blinks by the cabinet's clock.
pub fn draw_for_demo(frame: &mut Surface, playfield: Rect, tip: &str, call: &str, age: u64) {
    let (centre, level) = (playfield.x + playfield.w / 2, playfield.bottom() - 240);
    draw_dusk(frame, playfield, level + 30);
    frame.write(tip, centre, level - 14, Align::Centre, &Lettering::plain(3, WHITE).edged(INK));
    if blinks(age) {
        let lettering = Lettering::plain(8, GOLD).shaded(GOLD_PALE, GOLD_DEEP).edged(INK).chiselled();
        frame.write(call, centre, level + 32, Align::Centre, &lettering);
    }
}

/// Whether words that blink are to be seen now.
fn blinks(age: u64) -> bool {
    age % BLINK_TICKS < BLINK_SHOWN_TICKS
}

/// Dusk behind words, darkest at row `level`, so that they read over any scenery.
fn draw_dusk(frame: &mut Surface, playfield: Rect, level: i32) {
    let above = Rect::new(playfield.x, level - DUSK_ROWS, playfield.w, DUSK_ROWS);
    frame.shade(above, rgba(0x000000, 0), rgba(0x000000, DUSK));
    frame.shade(above.moved(0, DUSK_ROWS), rgba(0x000000, DUSK), rgba(0x000000, 0));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::state::Class;

    #[test]
    fn a_round_cleared_without_a_loss_says_so() {
        let news = |clean| {
            banner_for(&Event::RoundClear { round: 3, blasted: 4, clean }).map(|banner| banner.words().to_string())
        };
        assert_eq!(news(false).as_deref(), Some("ROUND 3 CLEAR"));
        assert_eq!(news(true).as_deref(), Some("ROUND 3 CLEAR · NO LOSSES"));
        assert!(banner_for(&Event::JoustWin { rival: 1, class: Class::Hunter }).is_none());
    }

    #[test]
    fn the_words_fit_a_playfield_of_any_height() {
        let film = FilmNotes { progress: 0.4, open: true, age: 3, keys: true };
        for rows in [60, 400, 1152] {
            let mut frame = Surface::new(768, rows as usize);
            let playfield = Rect::new(0, 0, 768, rows);
            draw_for_run(&mut frame, playfield, &State::new(7));
            draw_for_last_flight(&mut frame, playfield, &film);
            draw_for_demo(&mut frame, playfield, "FIND THE SIX RINGS", "TAP TO PLAY", 0);
        }
    }
}
