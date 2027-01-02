//! The colours the controls wear, one theme for each [`Plumage`].
use super::palette::SUNSET;
use crate::art::riders::{Feathers, PLAYERS_OWN};
use crate::gfx::Pixel;
use crate::gfx::colour::{WHITE, mix, rgb};
use crate::save::Plumage;

/// The inks of the controls. Where there are several shades they run from the
/// brightest to the darkest.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Theme {
    pub feathers: Feathers,
    /// The rings around the wings, and the line of the altimeter.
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

impl Theme {
    pub fn of(plumage: Plumage) -> Theme {
        // The tower's own light, in which the cream bird flies as well as the
        // azure one: only their feathers differ. What another plumage does not
        // say of itself it has from here too.
        let crystal = Theme {
            feathers: [0xC4F4FF, 0x62CCFF, 0x18A2FC, 0x0A66D6].map(rgb),
            metal: [0xFFF0B0, 0xF7C83A, 0xC98F14].map(rgb),
            spark: rgb(0x48B8FF),
            well: rgb(0x030A18),
            haze: rgb(0x08306C),
            stripes: SUNSET,
            lamp: [0x5A5CFF, 0x2CC8FF].map(rgb),
        };
        match plumage {
            Plumage::Cream => Theme { feathers: PLAYERS_OWN, ..crystal },
            Plumage::Azure => crystal,
            Plumage::Ember => Theme {
                feathers: [0xFFF6C8, 0xFFCE52, 0xFF9A20, 0xE05A10].map(rgb),
                spark: rgb(0xFF8A3C),
                well: rgb(0x140603),
                haze: rgb(0x441206),
                lamp: [0xFF2E1A, 0xFFB020].map(rgb),
                ..crystal
            },
            Plumage::Violet => Theme {
                feathers: [0xF3DEFF, 0xCFA2FF, 0x9F62F2, 0x6A32C4].map(rgb),
                spark: rgb(0xB583FF),
                well: rgb(0x0B0618),
                haze: rgb(0x261258),
                stripes: [0xFF9BE0, 0xD95BE0, 0x9440E0, 0x5A2CC8].map(rgb),
                lamp: [0x6A3CFF, 0xFF6AD8].map(rgb),
                ..crystal
            },
            Plumage::Jade => Theme {
                feathers: [0xDFFFEC, 0x86F2BE, 0x34CC90, 0x12865F].map(rgb),
                spark: rgb(0x62E8B2),
                well: rgb(0x03110C),
                haze: rgb(0x093427),
                stripes: [0xF4E04A, 0x8CD644, 0x2CB46C, 0x0E7F78].map(rgb),
                lamp: [0x0E9C8C, 0x9CF04A].map(rgb),
                ..crystal
            },
            Plumage::Moon => Theme {
                feathers: [0xFFFFFF, 0xD8E4F2, 0xA4B6CC, 0x687C96].map(rgb),
                metal: [0xFFFFFF, 0xCED8E6, 0x8492A6].map(rgb),
                spark: rgb(0xBFD4EE),
                well: rgb(0x060910),
                haze: rgb(0x1E2A3A),
                stripes: [0xF2F6FC, 0xB4C6DC, 0x7289AC, 0x42567C].map(rgb),
                lamp: [0x5874B8, 0xE8F0FF].map(rgb),
            },
        }
    }

    /// The same with a light on the wing: what it is painted with is `share` of
    /// 255 of the way to white.
    pub fn lit(&self, share: u32) -> Theme {
        let up = |ink: Pixel| mix(ink, WHITE, share);
        Theme {
            feathers: self.feathers.map(up),
            metal: self.metal.map(up),
            // The night takes a touch of its own haze, not of white: it glows,
            // and stays dark.
            well: mix(self.well, self.haze, share),
            haze: up(self.haze),
            ..*self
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
