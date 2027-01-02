//! The islands, and the light that moves in them.
use super::*;
use crate::art::islands::{GlowRun, glow_gain, heat};
use crate::gfx::colour::{lit, of_255};

impl World {
    pub(super) fn draw_islands(
        &self,
        frame: &mut Surface,
        state: &State,
        shot: &Shot,
    ) {
        let gain = of_255(glow_gain(state.tick, shot.beat));
        for (number, at) in shot.places.islands.into_iter().enumerate() {
            let art = self.islands.art(number);
            for [left, top] in art.places(at, shot.places.view) {
                let corner = (left as i32, top as i32 + shot.playfield.y);
                let area = art.cutout.bounds().moved(corner.0, corner.1);
                if area.intersection(frame.bounds()).is_empty() {
                    continue;
                }
                frame.lay(&art.cutout, corner, Stamp::OVER);
                if shot.lively {
                    let heat = heat(number, state.tick, art.cutout.width());
                    add_light(frame, &art.glow, corner, |_| gain);
                    add_light(frame, &art.lava, corner, |x| heat[x]);
                }
            }
        }
    }
}

/// Adds the light of a picture whose corner is at a place on the frame: of each
/// of its columns the `share` that it is to have, of 255.
fn add_light(
    frame: &mut Surface,
    glow: &[GlowRun],
    (left, top): (i32, i32),
    share: impl Fn(usize) -> u32,
) {
    for run in glow {
        let (x, y) = (left + run.x as i32, top + run.y as i32);
        let area = Rect::new(x, y, run.light.len() as i32, 1);
        let seen = area.intersection(frame.bounds());
        if seen.is_empty() {
            continue;
        }
        // What is beyond the left edge is passed over; at the right edge the
        // row comes to its end.
        let hidden = (seen.x - x) as usize;
        let row = &mut frame.row_mut(y as usize)[seen.x as usize..];
        let lights = row.iter_mut().zip(&run.light[hidden..]);
        for ((under, light), column) in lights.zip(run.x + hidden..) {
            *under = lit(*under, scaled(*light, share(column)));
        }
    }
}
