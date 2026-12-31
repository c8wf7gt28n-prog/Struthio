//! Where the camera stands: it climbs a room after the pilot, and frames a
//! duel whole.
use super::*;

const CYCLE: f32 = 336.;

// The short-phone viewport must contain a full duel, including a 46-unit
// pilot at the ceiling. Compress only the distance between landmarks and
// leave the bird artwork and the 14-unit curb at native size.
pub(super) fn vertical_frame(h: f32, climb: bool, camera: f32) -> (f32, f32) {
    if climb {
        (2., h - 350. - camera)
    } else {
        let scale = ((h - 36.) / 336.).clamp(0.5, 1.);
        (scale, h - 14. - 336. * scale)
    }
}

#[derive(Default)]
pub(super) struct Follow {
    step: i64,
    stage: usize,
    room: String,
    top: f32,
    old: f32,
    lift: f32,
    pan: f32,
    look: f32,
    lead: f32,
}
impl Follow {
    pub(super) fn resolve(
        &mut self,
        s: &State,
        c: &sim::Arena,
        stage: usize,
        a: f32,
        still: bool,
    ) -> (f32, f32, f32) {
        let tick = s.sim.tick;
        let room = &s.world.content_id;
        // Reconstruct directly on a seek or checkpoint restore. Live frames
        // advance at most six ticks, so a larger gap isn't camera motion.
        let cut =
            self.room != *room || !(0..=6).contains(&(tick - self.step)) || self.stage != stage;
        let pilot = &s.player;
        let climbs = c.as_room().is_some();
        // A stage is painted two rooms tall. Its second room and its boss
        // are met in the upper one.
        let upper = !climbs || c.level() > [1, 6, 12, 18, 24, 29][stage];
        let base = if upper { -CYCLE } else { 0. };
        let vx = pilot.body.vx as f32;
        let vy = if still {
            0.
        } else {
            pilot.body.vy as f32 / 256.
        };
        let pan = if still {
            0.
        } else {
            vx.signum() * 8.5 * smooth((vx.abs() - 24.) / 330.)
        };
        let target = if climbs {
            // This is the same two-step grace shown by the room's next Spark.
            let steps = if pilot.flies() {
                c.headway(&s.objectives)
            } else {
                0
            };
            let anchor = pilot.body.y as f32 / 128. + 25.;
            let high = 58. + (-vy * 4.).clamp(0., 10.);
            let low = 230. - (vy * 3.).clamp(0., 12.);
            base + (CYCLE - 56. * steps as f32)
                .clamp(anchor - low, anchor - high)
                .clamp(0., CYCLE)
        } else {
            base
        };
        if cut {
            self.room.clone_from(room);
            self.stage = stage;
            self.top = target;
            self.old = target;
            self.lift = target;
            self.pan = 0.;
            self.lead = 0.;
            self.look = 0.;
        } else {
            for _ in 0..(tick - self.step) {
                self.old = self.top;
                self.pan = self.look;
                self.lead += (pan - self.lead) * 0.16;
                self.look += (self.lead - self.look) * 0.18;
                let falling = target > self.top;
                self.lift += (target - self.lift) * if falling { 0.34 } else { 0.21 };
                self.top +=
                    ((self.lift - self.top) * if falling { 0.37 } else { 0.24 }).clamp(-8., 11.);
            }
        }
        self.step = tick;
        let y = interp(self.old, self.top, a);
        let climb = ((CYCLE - y) / (2. * CYCLE)).clamp(0., 1.);
        (
            y - base,
            if still {
                0.
            } else {
                interp(self.pan, self.look, a)
            },
            climb,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duel_footing_and_ceiling_fit_short_and_tall_viewports() {
        for height in [508., 510., 600., 657., 730.] {
            let h = height / K;
            let (scale, offset) = vertical_frame(h, false, 0.);
            let top = offset + (6. + 25.) * scale - 46. * 29. / 32.;
            let floor = offset + 336. * scale;
            assert!(top >= 0., "cropped bird at height {height}");
            assert!((h - floor - 14.).abs() < 0.001);
        }
    }
}
