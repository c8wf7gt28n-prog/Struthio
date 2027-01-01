//! What a lens makes of the bright things of a night: the rings that were
//! taken, and the places where the bird fell.
use crate::flight::Mark;
use crate::gfx::colour::{WHITE, lit, mix, scaled};
use crate::gfx::{Pixel, Stamp, Surface};
use crate::ui::palette::{CYAN, GOLD, LAVA};
use crate::ui::theme::Theme;
use std::ops::Range;

pub struct Lens {
    ring: Surface,
    gold: Surface,
    fall: Surface,
    lamp: Surface,
}

impl Lens {
    /// A lens for a print `scale` times as wide as the frame, and for a lamp in
    /// the colours of `theme`.
    pub fn new(scale: f32, theme: &Theme) -> Lens {
        let ring = Flare {
            reach: 20.0,
            body: 14.0,
            hoop: Some([5.5, 8.0]),
            spikes: 0.45,
            colour: CYAN,
        };
        let gold = Flare {
            reach: 44.0,
            body: 30.0,
            hoop: Some([8.0, 11.5]),
            spikes: 0.95,
            colour: GOLD,
        };
        let fall = Flare {
            reach: 15.0,
            body: 13.0,
            hoop: None,
            spikes: 0.55,
            colour: LAVA,
        };
        let lamp = Flare {
            reach: 46.0,
            body: 40.0,
            hoop: None,
            spikes: 1.0,
            colour: theme.lamp[1],
        };
        Lens {
            ring: ring.seen(scale),
            gold: gold.seen(scale),
            fall: fall.seen(scale),
            lamp: lamp.seen(scale),
        }
    }

    /// The light of the lamp itself.
    pub fn lamp(&self) -> &Surface {
        &self.lamp
    }

    /// Adds the flare of a mark at a place on a pane, and answers which rows it
    /// fell on.
    pub fn flare(
        &self,
        pane: &mut Surface,
        at: [f32; 2],
        mark: Mark,
    ) -> Range<usize> {
        let flare = match mark {
            Mark::Ring => &self.ring,
            Mark::Gold => &self.gold,
            Mark::Fall => &self.fall,
        };
        let [left, top] = at.map(|side| side as i32 - flare.width() as i32 / 2);
        pane.stamp(flare, left, top, Stamp::LIGHT);
        top.max(0) as usize
            ..((top + flare.height() as i32).max(0) as usize).min(pane.height())
    }
}

/// A light and how it is seen. Sizes are in pixels of a print as wide as the
/// frame.
struct Flare {
    /// How far its four spikes reach.
    reach: f32,
    /// The soft light around it.
    body: f32,
    /// The hoop it is, if it is one: half its width and half its height.
    hoop: Option<[f32; 2]>,
    /// How bright the spikes are, 0 to 1.
    spikes: f32,
    colour: Pixel,
}

impl Flare {
    fn seen(&self, scale: f32) -> Surface {
        let reach = (self.reach * scale).round();
        let side = 2 * reach as usize + 1;
        let mut flare = Surface::new(side, side);
        for (y, row) in flare.rows_mut().enumerate() {
            for (x, pixel) in row.iter_mut().enumerate() {
                *pixel =
                    self.at([x, y].map(|side| (side as f32 - reach) / scale));
            }
        }
        flare
    }

    /// The light this far from its middle.
    fn at(&self, [dx, dy]: [f32; 2]) -> Pixel {
        let body = 0.55 * (1.0 - dx.hypot(dy) / self.body).max(0.0).powi(2);
        let hoop = self.hoop.map_or(0.0, |[across, down]| {
            let off =
                ((dx / across).hypot(dy / down) - 1.0).abs() * across.min(down);
            (1.0 - off / 1.5).max(0.0)
        });
        let spike = |along: f32, off: f32| {
            let left = (1.0 - along.abs() / self.reach).max(0.0).powi(2);
            left * (1.0 - off.abs() / (0.35 + 1.1 * left)).max(0.0)
        };
        let hot = hoop.max(self.spikes * spike(dx, dy).max(spike(dy, dx)));
        let [body, hot] = [body, hot].map(|light| (light * 255.0) as u32);
        lit(
            scaled(self.colour, body),
            scaled(mix(self.colour, WHITE, hot * 3 / 4), hot),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::Plumage;

    fn lens() -> Lens {
        Lens::new(1.0, &Theme::of(Plumage::Azure))
    }

    #[test]
    fn a_ring_is_a_hoop_of_light_and_a_fall_is_a_spark() {
        let lens = lens();
        let brightness = |flare: &Surface, dx: usize| {
            let middle = flare.width() / 2;
            flare.at(middle + dx, middle).to_le_bytes()[..3]
                .iter()
                .map(|channel| u32::from(*channel))
                .sum::<u32>()
        };
        assert!(
            brightness(&lens.ring, 5) > brightness(&lens.ring, 2),
            "brighter at its rim than inside it"
        );
        assert!(brightness(&lens.fall, 0) > brightness(&lens.fall, 5));
        assert!(lens.gold.width() > 2 * lens.ring.width());
    }

    #[test]
    fn a_flare_says_which_rows_it_fell_on() {
        let lens = lens();
        let mut pane = Surface::new(60, 100);
        let rows = lens.flare(&mut pane, [30.0, 5.0], Mark::Ring);
        assert_eq!(rows, 0..26);
        assert!(
            pane.rows().enumerate().all(|(y, row)| rows.contains(&y)
                || row.iter().all(|pixel| *pixel == 0))
        );
        assert!(lens.flare(&mut pane, [30.0, 99.0], Mark::Gold).end <= 100);
    }
}
