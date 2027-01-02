//! The player's bird in its light: what shields it when it has just come back,
//! and what a dive leaves behind it.
use super::*;
use crate::gfx::Hoop;
use crate::sim::rules::SHIMMER;

/// How far the light around the bird reaches, in frame pixels, and how bright
/// it is, of 255.
pub(super) const HALO_REACH: usize = 48;
const HALO_LIGHT: u32 = 90;

/// The light that shields a bird just come back, and how bright it is, of 255,
/// when it is whole and just before it is gone.
const SHIELD: Hoop = Hoop { radius: 45.0, reach: 6.0, squash: 1.0 };
const SHIELD_LIGHT: [i64; 2] = [190, 110];
/// For its last ticks it blinks: so many of them on, and as many off.
const SHIELD_BLINKS: i64 = 48;
const SHIELD_BLINK_TICKS: i64 = 4;

/// A dive leaves the light of the bird behind for so many ticks, at every so
/// many of them...
const DIVE_TICKS: f64 = 18.0;
const TRAIL_EVERY: f64 = 2.0;
/// ...and that is so bright at first, of 255, and gone after so many.
const TRAIL_LIGHT: f64 = 130.0;
const TRAIL_TICKS: f64 = 12.0;

/// Where the player's bird was, and when.
pub(super) struct Passed {
    at: Position,
    then: f64,
}

impl World {
    /// A bird that dives leaves its light behind it.
    pub(super) fn leave_light_behind(&mut self, state: &State) {
        let now = self.age;
        let (trail, player) = (&mut self.past.trail, &state.player);
        trail.retain(|passed| now - passed.then < TRAIL_TICKS);
        let airborne = player.active() && player.grounded.is_none();
        let dived = self.past.dived.is_some_and(|then| now - then < DIVE_TICKS);
        let due =
            trail.last().is_none_or(|last| now - last.then >= TRAIL_EVERY);
        if airborne && dived && due {
            trail.push(Passed { at: steady::player(state), then: now });
        }
    }

    pub(super) fn draw_player(
        &self,
        frame: &mut Surface,
        state: &State,
        shot: &Shot,
    ) {
        let Some(pose) = self.past.gait.pose(PLAYER) else { return };
        let (at, facing) = (shot.places.player, state.player.facing);
        let [_, pale, deep, _] = self.plumage;
        let halo = Stamp::LIGHT.inked(scaled(deep, HALO_LIGHT));
        let shield = shield_light(state.player.invulnerable);
        for cell in shot.cells(at) {
            let (x, y) = cell.middle();
            frame.stamp_centred(&self.halo, (x, y), halo);
            if shield > 0 {
                let light = scaled(pale, shield);
                frame.hoop([x as f32, y as f32], SHIELD, light);
            }
        }
        let livery = Livery::Player;
        let bird = Mount { livery, pose, at, facing, ink: Stamp::OVER };
        for passed in &self.past.trail {
            let left = 1.0 - (self.age - passed.then) / TRAIL_TICKS;
            let light = scaled(pale, (TRAIL_LIGHT * left) as u32);
            let ink = Stamp::LIGHT.inked(light);
            self.draw_rider(frame, Mount { at: passed.at, ink, ..bird }, shot);
        }
        self.draw_rider(frame, bird, shot);
    }
}

/// How bright the shield is around a bird that cannot be harmed for so many
/// ticks more, of 255.
fn shield_light(ticks: i64) -> u32 {
    if ticks < SHIELD_BLINKS && ticks / SHIELD_BLINK_TICKS % 2 == 0 {
        return 0;
    }
    let [whole, last] = SHIELD_LIGHT;
    (last + (whole - last) * ticks / SHIMMER) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shield_fades_as_it_runs_out_blinks_at_the_end_and_is_gone() {
        let lights: Vec<u32> = (0..=SHIMMER).rev().map(shield_light).collect();
        let (steady, blinking) =
            lights.split_at((SHIMMER - SHIELD_BLINKS + 1) as usize);
        assert!(steady.iter().all(|light| *light > 0));
        assert!(steady.is_sorted_by(|a, b| a >= b));
        let blinks = blinking.chunks(SHIELD_BLINK_TICKS as usize);
        for (n, blink) in blinks.enumerate() {
            let dark = n % 2 == 1;
            assert!(
                blink.iter().all(|light| (*light == 0) == dark),
                "{blink:?}, the one after {n} others"
            );
        }
        assert_eq!(lights.last(), Some(&0));
    }
}
