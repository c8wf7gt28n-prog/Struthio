//! The islands, and the light that moves in them.
use super::*;
use crate::art::islands::{add_light, glow_gain, heat};
use crate::gfx::colour::of_255;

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
