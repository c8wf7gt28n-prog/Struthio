//! The HUD: the strip above the playfield that says how the run stands.
use super::Layout;
use super::palette::{CYAN, DIM, GOLD, GOLD_DEEP, GOLD_PALE, INK, LAVA, NIGHT, WHITE};
use crate::gfx::colour::{mix, scaled};
use crate::gfx::text::grouped;
use crate::gfx::{Align, Lettering, Pixel, Rect, Surface};
use crate::sim::State;
use crate::sim::rules::{MAX_LIVES, WING_MAX};

/// Fewer Joust Marks than this and the count turns the colour of lava.
const FEW_LIVES: i64 = 3;
const RINGS_IN_A_ROUND: i64 = 6;
/// From the centre of one ring's pip to the next.
const PIP_STEP: i32 = 26;
const PIP_REACH: i32 = 9;
/// The side of the square a finger presses to pause.
const PAUSE_SIDE: i32 = 80;

/// What the HUD shows besides the run itself.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Notes {
    /// The music's beat, 1 as it lands: the gold ring's pip throbs on it.
    pub beat: f32,
    /// A finger plays: the place of the rivals' count is where to press to pause.
    pub touch: bool,
    /// The bird is in the air: there is something to pause.
    pub pausable: bool,
    /// The name over the score: SCORE, or the kind of flight this is.
    pub flight: &'static str,
}

/// Where a finger presses to pause, when the HUD shows it.
pub fn pause_spot(layout: &Layout) -> Rect {
    Rect::new(layout.hud.right() - PAUSE_SIDE - 8, layout.hud.y + 12, PAUSE_SIDE, PAUSE_SIDE)
}

/// Draws the HUD for a run as it stands.
pub fn draw(frame: &mut Surface, layout: &Layout, state: &State, notes: &Notes) {
    let strip = layout.hud;
    frame.shade(strip, NIGHT, INK);
    let label = Lettering::plain(2, DIM);
    let (labels, figures) = (strip.y + 16, strip.y + 46);

    frame.write(notes.flight, 24, labels, Align::Left, &label);
    let score = Lettering::plain(5, GOLD).shaded(GOLD_PALE, GOLD_DEEP).edged(INK).chiselled();
    frame.write(&grouped(state.score), 24, figures - 4, Align::Left, &score);

    let figure = |colour| Lettering::plain(4, colour).edged(INK);
    let lives_colour = if state.lives < FEW_LIVES { LAVA } else { WHITE };
    let columns = [
        (330, "ROUND", format!("{:02}", state.climb.round), CYAN),
        (590, "JOUSTS", format!("{:02}", state.lives.clamp(0, MAX_LIVES)), lives_colour),
    ];
    for (x, name, value, colour) in columns {
        frame.write(name, x, labels, Align::Centre, &label);
        frame.write(&value, x, figures, Align::Centre, &figure(colour));
    }
    frame.write("RINGS", 460, labels, Align::Centre, &label);
    draw_rings(frame, 460, figures + 14, state, notes.beat);

    if notes.touch {
        if notes.pausable {
            draw_pause(frame, pause_spot(layout));
        }
    } else {
        frame.write("RIVALS", 706, labels, Align::Centre, &label);
        frame.write(&format!("{:02}", state.climb.kills), 706, figures, Align::Centre, &figure(WHITE));
    }
    draw_wing(frame, strip, state);
}

/// Six pips, lit as the rings are taken, and a seventh for the gold ring,
/// which throbs once it hangs at the moon.
fn draw_rings(frame: &mut Surface, centre: i32, y: i32, state: &State, beat: f32) {
    let first = centre - PIP_STEP * 3;
    for ring in 0..RINGS_IN_A_ROUND {
        let taken = state.climb.ring_mask >> ring & 1 == 1;
        pip(frame, first + ring as i32 * PIP_STEP, y, if taken { CYAN } else { scaled(DIM, 110) }, taken);
    }
    let throb = (beat.clamp(0.0, 1.0) * 255.0) as u32;
    let gold = if state.climb.gold_open() { mix(GOLD_DEEP, GOLD_PALE, throb) } else { scaled(DIM, 110) };
    pip(frame, first + RINGS_IN_A_ROUND as i32 * PIP_STEP + 6, y, gold, state.climb.gold_open());
}

/// A ring's pip: a diamond, solid once the ring is taken and hollow until then.
fn pip(frame: &mut Surface, x: i32, y: i32, colour: Pixel, solid: bool) {
    frame.diamond(x, y, PIP_REACH, colour);
    if !solid {
        frame.diamond(x, y, PIP_REACH - 3, INK);
    }
}

fn draw_pause(frame: &mut Surface, spot: Rect) {
    frame.outline(spot.grown(-8), 3, scaled(DIM, 160));
    let (bar, height) = (10, 30);
    for left in [spot.x + spot.w / 2 - 15, spot.x + spot.w / 2 + 5] {
        frame.fill(Rect::new(left, spot.y + (spot.h - height) / 2, bar, height), WHITE);
    }
}

/// The wing's strength, along the foot of the strip: it drains with every
/// flap and fills again on the ground.
fn draw_wing(frame: &mut Surface, strip: Rect, state: &State) {
    let foot = Rect::new(strip.x, strip.bottom() - 8, strip.w, 8);
    frame.fill(foot, scaled(DIM, 60));
    let strength = state.player.wing.clamp(0, WING_MAX) as i32 * strip.w / WING_MAX as i32;
    let tired = state.player.wing * 4 < WING_MAX;
    frame.shade(
        Rect::new(foot.x, foot.y, strength, foot.h),
        if tired { LAVA } else { CYAN },
        if tired { GOLD_DEEP } else { scaled(CYAN, 150) },
    );
    frame.fill(Rect::new(strip.x, strip.bottom() - 2, strip.w, 2), GOLD_DEEP);
}
