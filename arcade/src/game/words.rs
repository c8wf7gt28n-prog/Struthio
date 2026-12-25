//! The words that appear over the playfield while the bird flies: how a
//! round begins and what to do in it.
use crate::gfx::{Align, Lettering, Rect, Surface};
use crate::sim::State;
use crate::ui::palette::{CYAN, GOLD, GOLD_DEEP, GOLD_PALE, INK, WHITE};

/// Draws the words that the moment of the run calls for, if any.
pub fn draw(frame: &mut Surface, playfield: Rect, state: &State) {
    let centre = playfield.x + playfield.w / 2;
    let middle = playfield.y + playfield.h / 2;
    let line = |colour| Lettering::plain(3, colour).edged(INK);
    if !state.climb.go {
        let round = format!("ROUND {}", state.climb.round);
        let title = Lettering::plain(10, GOLD).shaded(GOLD_PALE, GOLD_DEEP).edged(INK).chiselled();
        frame.write(&round, centre, middle - 130, Align::Centre, &title);
        frame.write("FIND 6 RINGS", centre, middle - 28, Align::Centre, &line(WHITE));
        frame.write("THEN THE GOLD RING AT THE MOON", centre, middle + 8, Align::Centre, &line(CYAN));
    }
}
