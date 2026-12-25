//! The HUD: the strip above the playfield that says how the run stands.
use super::Layout;
use super::palette::{CYAN, DIM, GOLD, GOLD_DEEP, INK, LAVA, NIGHT, WHITE};
use crate::gfx::text::grouped;
use crate::gfx::{Align, Ink, Lettering, Rect, Surface};
use crate::sim::State;
use crate::sim::rules::{MAX_LIVES, WING_MAX};

/// Fewer Joust Marks than this and the count turns the colour of lava.
const FEW_LIVES: i64 = 3;

/// Draws the HUD for a run as it stands.
pub fn draw(frame: &mut Surface, layout: &Layout, state: &State) {
    let strip = layout.hud;
    frame.shade(strip, NIGHT, INK);
    frame.fill(Rect::new(strip.x, strip.bottom() - 3, strip.w, 3), GOLD_DEEP);

    let label = Lettering::plain(2, DIM);
    let figure = |colour| Lettering::edged(4, colour);
    let score = Lettering { scale: 5, ink: Ink::Shaded(GOLD, GOLD_DEEP), edge: Some(INK), shadow: None };
    let (labels, figures) = (strip.y + 14, strip.y + 46);

    frame.write("SCORE", 24, labels, Align::Left, &label);
    frame.write(&grouped(state.score), 24, figures - 4, Align::Left, &score);

    let columns = [
        (330, "ROUND", format!("{:02}", state.climb.round), CYAN),
        (456, "RINGS", format!("{}/6", state.climb.rings_taken()), if state.climb.gold_open() { GOLD } else { WHITE }),
        (582, "RIVALS", format!("{:02}", state.climb.kills), WHITE),
        (
            708,
            "JOUSTS",
            format!("{:02}", state.lives.clamp(0, MAX_LIVES)),
            if state.lives < FEW_LIVES { LAVA } else { WHITE },
        ),
    ];
    for (x, name, value, colour) in columns {
        frame.write(name, x, labels, Align::Centre, &label);
        frame.write(&value, x, figures, Align::Centre, &figure(colour));
    }

    // The wing's stamina, along the foot of the strip.
    let stamina = state.player.wing.clamp(0, WING_MAX) as i32 * strip.w / WING_MAX as i32;
    frame.fill(Rect::new(strip.x, strip.bottom() - 9, stamina, 6), CYAN);
}
