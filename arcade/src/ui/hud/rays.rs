//! The rays that turn behind the medallion while the gold ring hangs at the moon: long ones, and short ones between.
use std::f32::consts::TAU;

use super::pictures::SCALE;
use crate::gfx::colour::{rgb, scaled};
use crate::gfx::{Pixel, Rect, Surface};

/// Pairs of a long ray and a short one.
const PAIRS: f32 = 8.0;
/// From the middle to where the rays come out from behind the medallion, and to where they end, in pixels of the art.
const ROOT: f32 = 20.0;
const LONG: f32 = 44.0;
const SHORT: f32 = 33.0;
/// Ticks in which every ray turns to where the next one of its kind was.
const TURN_TICKS: u32 = 150;
const COLOUR: Pixel = rgb(0xFFC04A);
/// How strong the light is where it comes out, of 255: between beats, and what a beat adds.
const LIGHT: f32 = 120.0;
const LIGHT_ON_THE_BEAT: f32 = 90.0;
/// The light falls off in so many steps, as it does in pixel art.
const SHADES: f32 = 6.0;

pub struct Rays {
    spots: Vec<Spot>,
}

/// A pixel of the art that a ray may pass over.
struct Spot {
    /// Where it is from the middle.
    x: i32,
    y: i32,
    /// How far round it lies, from the edge of one long ray to that of the next.
    turn: f32,
    /// How far it is from the middle.
    far: f32,
}

impl Rays {
    pub fn new() -> Rays {
        let reach = LONG as i32;
        let square = (-reach..=reach).flat_map(|y| (-reach..=reach).map(move |x| (x, y)));
        let spots = square.map(|(x, y)| {
            let (across, down) = (x as f32, y as f32);
            Spot { x, y, turn: (down.atan2(across) / TAU * PAIRS).rem_euclid(1.0), far: across.hypot(down) }
        });
        Rays { spots: spots.filter(|spot| (ROOT..LONG).contains(&spot.far)).collect() }
    }

    /// Draws the rays around a middle as they stand after `age` ticks.
    pub fn draw(&self, frame: &mut Surface, (x, y): (i32, i32), age: u32, beat: f32) {
        let turned = (age % TURN_TICKS) as f32 / TURN_TICKS as f32;
        let strength = LIGHT + LIGHT_ON_THE_BEAT * beat.clamp(0.0, 1.0);
        for spot in &self.spots {
            let turn = (spot.turn + turned) % 1.0;
            let end = if turn < 0.5 { LONG } else { SHORT };
            // A ray is brightest along its middle, and as wide as the dark beside it.
            let aside = (turn % 0.5 - 0.25).abs() * 8.0;
            let shade = ((1.0 - aside) * 2.0).clamp(0.0, 1.0) * (end - spot.far) / (end - ROOT);
            if shade > 0.0 {
                let light = (shade * SHADES).ceil() / SHADES * strength;
                let corner = (x + spot.x * SCALE - SCALE / 2, y + spot.y * SCALE - SCALE / 2);
                frame.light(Rect::new(corner.0, corner.1, SCALE, SCALE), scaled(COLOUR, light as u32));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;
    use crate::gfx::surface::unpack;

    fn drawn(age: u32, beat: f32) -> Surface {
        let mut frame = Surface::filled(300, 300, BLACK);
        Rays::new().draw(&mut frame, (150, 150), age, beat);
        frame
    }

    /// How many rays there are so far from the middle.
    fn rays_at(frame: &Surface, far: f32) -> usize {
        let lit = |step: i32| {
            let turn = step as f32 / 1440.0 * TAU;
            let [x, y] = [turn.cos(), turn.sin()].map(|along| (150.0 + along * far * SCALE as f32) as usize);
            frame.at(x, y) != BLACK
        };
        (0..1440).filter(|step| lit(*step) && !lit(*step + 1)).count()
    }

    #[test]
    fn long_rays_reach_out_between_short_ones() {
        let frame = drawn(0, 0.0);
        assert_eq!([rays_at(&frame, 26.0), rays_at(&frame, 38.0)], [2 * PAIRS as usize, PAIRS as usize]);
    }

    #[test]
    fn a_ray_only_ever_fades_on_its_way_out() {
        let light = |spot: &Spot| {
            let mut frame = Surface::filled(300, 300, BLACK);
            Rays { spots: vec![Spot { ..*spot }] }.draw(&mut frame, (150, 150), 0, 1.0);
            unpack(frame.at((150 + spot.x * SCALE) as usize, (150 + spot.y * SCALE) as usize))
        };
        for step in 0..64 {
            let turn = step as f32 / 64.0;
            let along = (ROOT as i32..LONG as i32).map(|far| light(&Spot { x: 0, y: 0, turn, far: far as f32 }));
            let along: Vec<_> = along.collect();
            assert!(along.is_sorted_by(|near, far| (0..3).all(|channel| near[channel] >= far[channel])), "{turn}");
            assert!(along.iter().all(|[red, green, blue, _]| red >= green && green >= blue), "it stays gold");
        }
    }

    #[test]
    fn they_turn_and_come_round_without_a_jump() {
        assert_ne!(drawn(0, 0.0), drawn(TURN_TICKS / 2, 0.0));
        assert_eq!(drawn(0, 0.0), drawn(TURN_TICKS, 0.0));
    }

    #[test]
    fn they_are_brighter_on_the_beat() {
        let light = |beat| drawn(0, beat).pixels().iter().map(|pixel| u64::from(pixel & 0xFF)).sum::<u64>();
        assert!(light(1.0) > light(0.0));
    }
}
