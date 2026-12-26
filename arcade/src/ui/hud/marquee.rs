//! The lights that run round the frame of the score for as long as it is the record.
use super::front::gold_round;
use super::pictures::SCALE;
use crate::gfx::colour::{rgb, scaled};
use crate::gfx::{Pixel, Rect, Surface};

/// So many lights run at once, each with a tail of so many pixels of the art, and this far in a tick.
const LIGHTS: usize = 3;
const TAIL: usize = 22;
const SPEED: usize = 2;
const COLOUR: Pixel = rgb(0xFFF0B0);
/// How bright the head of a light is on the gold, and around it, of 255.
const ON_THE_GOLD: usize = 210;
const AROUND_IT: usize = 60;
/// With nothing to move all of the gold is lit, as brightly as this place in a tail.
const STANDING: usize = 6;

pub struct Marquee {
    /// The gold of the frame in the order the lights pass it, on the strip.
    gold: Vec<Rect>,
}

impl Marquee {
    pub fn around(plate: Rect) -> Marquee {
        let dot = |(x, y)| Rect::new(plate.x + x * SCALE, plate.y + y * SCALE, SCALE, SCALE);
        Marquee { gold: gold_round(plate).into_iter().map(dot).collect() }
    }

    /// Draws the lights on a strip whose top-left corner is at (`left`, `top`) as they are after `age` ticks, or
    /// standing still if there is no age.
    pub fn draw(&self, frame: &mut Surface, (left, top): (i32, i32), age: Option<u32>) {
        let round = self.gold.len();
        let mut light = |place: usize, share: usize| {
            let dot = self.gold[place % round].moved(left, top);
            frame.light(dot.grown(SCALE), scaled(COLOUR, (AROUND_IT * share / TAIL) as u32));
            frame.light(dot, scaled(COLOUR, (ON_THE_GOLD * share / TAIL) as u32));
        };
        if let Some(age) = age {
            for head in (0..LIGHTS).map(|n| age as usize * SPEED + n * round / LIGHTS) {
                (0..TAIL).for_each(|tail| light(head + tail, tail + 1));
            }
        } else {
            (0..round).for_each(|place| light(place, STANDING));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;

    const PLATE: Rect = Rect::new(6, 6, 120, 60);

    fn drawn(age: Option<u32>) -> Surface {
        let mut frame = Surface::filled(132, 72, BLACK);
        Marquee::around(PLATE).draw(&mut frame, (0, 0), age);
        frame
    }

    #[test]
    fn the_lights_run_round_the_frame_and_never_leave_it() {
        assert_ne!(drawn(Some(0)), drawn(Some(1)));
        let inside = PLATE.grown(-5 * SCALE);
        for age in 0..200 {
            let frame = drawn(Some(age));
            let lit = (0..72).flat_map(|y| (0..132).map(move |x| (x, y)));
            let mut lit = lit.filter(|(x, y)| frame.at(*x as usize, *y as usize) != BLACK);
            assert!(lit.all(|(x, y)| PLATE.contains(x, y) && !inside.contains(x, y)), "after {age} ticks");
        }
    }

    #[test]
    fn standing_still_they_light_the_whole_frame_alike() {
        let frame = drawn(None);
        let top = &frame.row(PLATE.y as usize + SCALE as usize)[40..80];
        assert!(top[0] != BLACK && top.iter().all(|pixel| *pixel == top[0]));
    }
}
