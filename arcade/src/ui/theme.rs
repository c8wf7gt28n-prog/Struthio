//! The colours the controls wear, one theme for each [`Plumage`].
use crate::art::riders::PLAYERS_OWN;
use crate::gfx::Pixel;
use crate::gfx::colour::{WHITE, mix, rgb};
use crate::save::Plumage;

/// The inks of the controls. Where there are several shades they run from the
/// brightest to the darkest.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Theme {
    pub feathers: [Pixel; 4],
    /// Rings and letters.
    pub metal: [Pixel; 3],
    /// The light of the gauge, and around a wing.
    pub spark: Pixel,
    /// The night behind the wings, inside their rings and out, and the light
    /// that stands in it.
    pub well: Pixel,
    pub haze: Pixel,
    /// The stripes on either side of the wings, from the top one down.
    pub stripes: [Pixel; 4],
    /// The light of the bird's lamp, at the foot of the tower and at its
    /// summit.
    pub lamp: [Pixel; 2],
}

const GOLD: [Pixel; 3] = [rgb(0xFFF0B0), rgb(0xF7C83A), rgb(0xC98F14)];

/// The blue the bird hatched in before it hatched cream: the azure of the
/// tower's crystal.
const AZURE: [Pixel; 4] =
    [rgb(0xC4F4FF), rgb(0x62CCFF), rgb(0x18A2FC), rgb(0x0A66D6)];

/// The stripes on the box: yellow, orange, vermilion, crimson.
pub const SUNSET: [Pixel; 4] =
    [rgb(0xFAB805), rgb(0xF7770B), rgb(0xF13413), rgb(0xE4141C)];

impl Theme {
    pub const fn of(plumage: Plumage) -> Theme {
        // The cream bird flies in the tower's own light, as the azure one does:
        // only their feathers differ.
        let crystal = Theme {
            feathers: AZURE,
            metal: GOLD,
            spark: rgb(0x48B8FF),
            well: rgb(0x030A18),
            haze: rgb(0x08306C),
            stripes: SUNSET,
            lamp: [rgb(0x5A5CFF), rgb(0x2CC8FF)],
        };
        match plumage {
            Plumage::Cream => Theme { feathers: PLAYERS_OWN, ..crystal },
            Plumage::Azure => crystal,
            Plumage::Ember => Theme {
                feathers: [
                    rgb(0xFFF6C8),
                    rgb(0xFFCE52),
                    rgb(0xFF9A20),
                    rgb(0xE05A10),
                ],
                metal: GOLD,
                spark: rgb(0xFF8A3C),
                well: rgb(0x140603),
                haze: rgb(0x441206),
                stripes: SUNSET,
                lamp: [rgb(0xFF2E1A), rgb(0xFFB020)],
            },
            Plumage::Violet => Theme {
                feathers: [
                    rgb(0xF3DEFF),
                    rgb(0xCFA2FF),
                    rgb(0x9F62F2),
                    rgb(0x6A32C4),
                ],
                metal: GOLD,
                spark: rgb(0xB583FF),
                well: rgb(0x0B0618),
                haze: rgb(0x261258),
                stripes: [
                    rgb(0xFF9BE0),
                    rgb(0xD95BE0),
                    rgb(0x9440E0),
                    rgb(0x5A2CC8),
                ],
                lamp: [rgb(0x6A3CFF), rgb(0xFF6AD8)],
            },
            Plumage::Jade => Theme {
                feathers: [
                    rgb(0xDFFFEC),
                    rgb(0x86F2BE),
                    rgb(0x34CC90),
                    rgb(0x12865F),
                ],
                metal: GOLD,
                spark: rgb(0x62E8B2),
                well: rgb(0x03110C),
                haze: rgb(0x093427),
                stripes: [
                    rgb(0xF4E04A),
                    rgb(0x8CD644),
                    rgb(0x2CB46C),
                    rgb(0x0E7F78),
                ],
                lamp: [rgb(0x0E9C8C), rgb(0x9CF04A)],
            },
            Plumage::Moon => Theme {
                feathers: [
                    rgb(0xFFFFFF),
                    rgb(0xD8E4F2),
                    rgb(0xA4B6CC),
                    rgb(0x687C96),
                ],
                metal: [rgb(0xFFFFFF), rgb(0xCED8E6), rgb(0x8492A6)],
                spark: rgb(0xBFD4EE),
                well: rgb(0x060910),
                haze: rgb(0x1E2A3A),
                stripes: [
                    rgb(0xF2F6FC),
                    rgb(0xB4C6DC),
                    rgb(0x7289AC),
                    rgb(0x42567C),
                ],
                lamp: [rgb(0x5874B8), rgb(0xE8F0FF)],
            },
        }
    }

    /// The same colours with a light on them, `share` of 255 of the way to
    /// white.
    pub fn lit(&self, share: u32) -> Theme {
        fn up<const N: usize>(inks: [Pixel; N], share: u32) -> [Pixel; N] {
            inks.map(|ink| mix(ink, WHITE, share))
        }
        let Theme { feathers, metal, spark, well, haze, stripes, lamp } = *self;
        Theme {
            feathers: up(feathers, share),
            metal: up(metal, share),
            spark: mix(spark, WHITE, share),
            // The night takes a touch of its own haze, not of white: it glows,
            // and stays dark.
            well: mix(well, haze, share),
            haze: mix(haze, WHITE, share),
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
            assert!(
                themes[..n]
                    .iter()
                    .all(|other| other.feathers != theme.feathers)
            );
        }
    }

    #[test]
    fn a_light_brightens_the_feathers_and_leaves_the_well_dark() {
        let theme = Theme::of(Plumage::Azure);
        assert_eq!(theme.lit(0), theme);
        assert_eq!(theme.lit(255).feathers, [WHITE; 4]);
        assert_eq!(theme.lit(255).well, theme.haze);
    }
}
