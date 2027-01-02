//! How light comes out of the bath: how bright, and in what colour. The colour
//! changes with the height at which it was caught.
use crate::gfx::Pixel;
use crate::gfx::colour::{BLACK, WHITE, mix, of_255};
use crate::ui::theme::Theme;
use std::array::from_fn;

/// The colours of light, from none of it to all there is.
type Ramp = [Pixel; 256];
/// The shade at which light has the colour of the lamp itself.
pub const LAMP_SHADE: usize = 128;

pub struct Exposure {
    foot: Ramp,
    summit: Ramp,
    gain: f32,
}

impl Exposure {
    /// For a flight of `ticks`: a long one is exposed more briefly, or its
    /// light would burn the film.
    pub fn of(ticks: usize, theme: &Theme) -> Exposure {
        let [foot, summit] = theme.lamp.map(ramp);
        let gain = 0.5 / (1.0 + ticks as f32 / 9_000.0).powf(0.7);
        Exposure { foot, summit, gain }
    }

    /// The colours of light at a height in the tower, 0 to 1.
    pub fn colours_at(&self, height: f32) -> Ramp {
        let along = of_255(height);
        from_fn(|shade| mix(self.foot[shade], self.summit[shade], along))
    }

    /// How much comes out where so much light has fallen, of 255: the first of
    /// it shows most, and no amount of it is more than all there is.
    pub fn shown(&self, light: f32) -> u32 {
        of_255(1.0 - (-light * self.gain).exp())
    }
}

/// From darkness through the colour of the lamp to white.
fn ramp(lamp: Pixel) -> Ramp {
    let stops = [
        (0.0, BLACK),
        (0.50, lamp),
        (0.86, mix(lamp, WHITE, 150)),
        (1.0, WHITE),
    ];
    from_fn(|shade| {
        let light = shade as f32 / 255.0;
        let pair = stops
            .windows(2)
            .find(|pair| light <= pair[1].0)
            .expect("nothing is brighter than white");
        let ((from, dark), (to, bright)) = (pair[0], pair[1]);
        mix(dark, bright, ((light - from) / (to - from) * 255.0).round() as u32)
            & 0x00FF_FFFF
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::unpack;
    use crate::save::Plumage;

    #[test]
    fn more_light_is_brighter_and_a_longer_flight_is_exposed_more_briefly() {
        let theme = Theme::of(Plumage::Ember);
        let (short, long) =
            (Exposure::of(1_000, &theme), Exposure::of(60_000, &theme));
        let brightness = |exposure: &Exposure, light| {
            unpack(exposure.colours_at(0.5)[exposure.shown(light) as usize])
                .into_iter()
                .map(u32::from)
                .sum::<u32>()
        };
        let climbing: Vec<u32> = [0.0, 0.2, 1.0, 4.0, 100.0]
            .map(|light| brightness(&short, light))
            .to_vec();
        assert!(
            climbing.is_sorted() && climbing[0] == 0 && climbing[4] == 3 * 255,
            "{climbing:?}"
        );
        assert!(brightness(&long, 1.0) < brightness(&short, 1.0));
    }

    #[test]
    fn the_colour_climbs_with_the_flight() {
        let theme = Theme::of(Plumage::Azure);
        let exposure = Exposure::of(0, &theme);
        let [foot, summit] = [0.0, 1.0]
            .map(|height| unpack(exposure.colours_at(height)[LAMP_SHADE]));
        assert!(foot[1] < summit[1], "from violet to cyan");
    }
}
