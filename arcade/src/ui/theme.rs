//! The colours the controls wear, one theme for each [`Plumage`].
use super::masonry::Crystal;
use crate::art::riders::PLAYERS_OWN;
use crate::gfx::Pixel;
use crate::gfx::colour::{WHITE, mix, rgb};
use crate::save::Plumage;

/// The inks of the controls. Where there are several shades they run from the brightest to the darkest.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Theme {
    pub feathers: [Pixel; 4],
    /// Rings and letters.
    pub metal: [Pixel; 3],
    /// The dashes of the gauge, and the ticks across the ring.
    pub sparks: [Pixel; 2],
    /// The dark inside the ring, and what falls through it.
    pub well: Pixel,
    pub rain: [Pixel; 2],
    /// The stripes on either side of the wings, from the top one down.
    pub stripes: [Pixel; 4],
    /// The light of the bird's lamp, at the foot of the tower and at its summit.
    pub lamp: [Pixel; 2],
}

const GOLD: [Pixel; 3] = [rgb(0xFFF0B0), rgb(0xF7C83A), rgb(0xC98F14)];
/// The stripes on the box: yellow, orange, vermilion, crimson.
pub const SUNSET: [Pixel; 4] = [rgb(0xFAB805), rgb(0xF7770B), rgb(0xF13413), rgb(0xE4141C)];

impl Theme {
    pub const fn of(plumage: Plumage) -> Theme {
        match plumage {
            Plumage::Blue => Theme {
                feathers: PLAYERS_OWN,
                metal: GOLD,
                sparks: [rgb(0x48B8FF), rgb(0x1E74E4)],
                well: rgb(0x030A18),
                rain: [rgb(0x1058C4), rgb(0x08306C)],
                stripes: SUNSET,
                lamp: [rgb(0x5A5CFF), rgb(0x2CC8FF)],
            },
            Plumage::Ember => Theme {
                feathers: [rgb(0xFFF6C8), rgb(0xFFCE52), rgb(0xFF9A20), rgb(0xE05A10)],
                metal: GOLD,
                sparks: [rgb(0xFF8A3C), rgb(0xB8401A)],
                well: rgb(0x140603),
                rain: [rgb(0x7A2408), rgb(0x441206)],
                stripes: SUNSET,
                lamp: [rgb(0xFF2E1A), rgb(0xFFB020)],
            },
            Plumage::Violet => Theme {
                feathers: [rgb(0xF3DEFF), rgb(0xCFA2FF), rgb(0x9F62F2), rgb(0x6A32C4)],
                metal: GOLD,
                sparks: [rgb(0xB583FF), rgb(0x6C40D4)],
                well: rgb(0x0B0618),
                rain: [rgb(0x4522A0), rgb(0x261258)],
                stripes: [rgb(0xFF9BE0), rgb(0xD95BE0), rgb(0x9440E0), rgb(0x5A2CC8)],
                lamp: [rgb(0x6A3CFF), rgb(0xFF6AD8)],
            },
            Plumage::Jade => Theme {
                feathers: [rgb(0xDFFFEC), rgb(0x86F2BE), rgb(0x34CC90), rgb(0x12865F)],
                metal: GOLD,
                sparks: [rgb(0x62E8B2), rgb(0x1F9A72)],
                well: rgb(0x03110C),
                rain: [rgb(0x0F5C46), rgb(0x093427)],
                stripes: [rgb(0xF4E04A), rgb(0x8CD644), rgb(0x2CB46C), rgb(0x0E7F78)],
                lamp: [rgb(0x0E9C8C), rgb(0x9CF04A)],
            },
            Plumage::Moon => Theme {
                feathers: [rgb(0xFFFFFF), rgb(0xD8E4F2), rgb(0xA4B6CC), rgb(0x687C96)],
                metal: [rgb(0xFFFFFF), rgb(0xCED8E6), rgb(0x8492A6)],
                sparks: [rgb(0xBFD4EE), rgb(0x6A7F9C)],
                well: rgb(0x060910),
                rain: [rgb(0x36485E), rgb(0x1E2A3A)],
                stripes: [rgb(0xF2F6FC), rgb(0xB4C6DC), rgb(0x7289AC), rgb(0x42567C)],
                lamp: [rgb(0x5874B8), rgb(0xE8F0FF)],
            },
        }
    }

    /// Crystal in these colours, from its shadows to its lights, with the depth of the crystal under the islands.
    pub const fn crystal(&self) -> Crystal {
        let [palest, _, bright, deep] = self.feathers;
        [self.well, mix(self.well, deep, 150), bright, palest]
    }

    /// The same colours with a light on them, `share` of 255 of the way to white.
    pub fn lit(&self, share: u32) -> Theme {
        fn up<const N: usize>(inks: [Pixel; N], share: u32) -> [Pixel; N] {
            inks.map(|ink| mix(ink, WHITE, share))
        }
        let Theme { feathers, metal, sparks, well, rain, stripes, lamp } = *self;
        Theme {
            feathers: up(feathers, share),
            metal: up(metal, share),
            sparks: up(sparks, share),
            // The dark inside the ring takes a touch of its rain, not of white: it glows, and stays dark.
            well: mix(well, rain[0], share),
            rain: up(rain, share),
            stripes: up(stripes, share),
            lamp: up(lamp, share),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_plumages_look_alike() {
        let themes = Plumage::ALL.map(Theme::of);
        for (n, theme) in themes.iter().enumerate() {
            assert!(themes[..n].iter().all(|other| other.feathers != theme.feathers));
        }
    }

    #[test]
    fn a_light_brightens_the_feathers_and_leaves_the_well_dark() {
        let theme = Theme::of(Plumage::Blue);
        assert_eq!(theme.lit(0), theme);
        assert_eq!(theme.lit(255).feathers, [WHITE; 4]);
        assert_eq!(theme.lit(255).well, theme.rain[0]);
    }
}
