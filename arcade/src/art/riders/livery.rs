//! The liveries: one painted bird becomes four riders.
//!
//! The sheet is painted in one set of colours: dark blue plumage, a red
//! plume and cape, a warm pale breast, yellow legs and beak. A livery is a
//! set of inks to dye those with. The reds take the livery's own ramp from
//! shadow to light, the breast and the horn (legs and beak) their own tints,
//! the plumage the livery's plume colour; steel, leather and anything else
//! the painter left neutral come through untouched, so every rider carries
//! the same lance.
//!
//! The game shows the birds in richer plumage than the old one did: each of the
//! painter's three shades of blue becomes a feather colour of its own, and the
//! player chooses theirs.
use super::sheet::Patch;
use crate::art::look::Look;
use crate::gfx::Pixel;
use crate::gfx::colour;
use crate::gfx::surface::{CLEAR, opaque};
use crate::sim::state::Class;

/// Whose colours a rider wears.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Livery {
    /// Electric-blue plumage, white breast, gold legs and a crimson cape:
    /// cool against the warm rivals.
    Player,
    /// Brown, the slowest of the rivals.
    Bounder,
    /// Red.
    Hunter,
    /// Violet and orange, the deadliest.
    Shadow,
}

/// The colours of a plumage, from its lights to its shadows.
pub type Feathers = [Pixel; 4];

/// What the player's bird wears until another plumage is chosen: the azure of the tower's crystal.
pub const PLAYERS_OWN: Feathers =
    [colour::rgb(0xC4F0FF), colour::rgb(0x62C8FF), colour::rgb(0x229CFF), colour::rgb(0x0E5EE0)];

/// The line round a bird.
const OUTLINE: Pixel = colour::rgb(0x04060F);

impl Livery {
    pub const ALL: [Livery; 4] = [Livery::Player, Livery::Bounder, Livery::Hunter, Livery::Shadow];

    /// The livery a class of rival wears.
    pub fn of(class: Class) -> Livery {
        match class {
            Class::Bounder => Livery::Bounder,
            Class::Hunter => Livery::Hunter,
            Class::Shadow => Livery::Shadow,
        }
    }

    /// What the plumage is feathered in as the game shows it.
    pub(super) fn feathers(self) -> Feathers {
        match self {
            Livery::Player => PLAYERS_OWN,
            Livery::Bounder => [0xFFE2B4, 0xF0B06A, 0xCC823E, 0x925024].map(colour::rgb),
            Livery::Hunter => [0xFFC8B4, 0xFF7A4E, 0xEC3A2C, 0xA8161E].map(colour::rgb),
            Livery::Shadow => [0xEAD0FF, 0xBC88FF, 0x8E4CE6, 0x5C28AE].map(colour::rgb),
        }
    }

    /// The pixel a patch of the sheet became in this livery in the old game.
    pub(super) fn dye(self, patch: Patch) -> Pixel {
        let ink = self.ink();
        match patch {
            Patch::Clear => CLEAR,
            Patch::Ink => OUTLINE,
            Patch::Plumage { shade } => solid(scale(ink.plume, PLUME_DARKEST + PLUME_RANGE * unit(shade))),
            Patch::Paint(paint) => solid(ink.dye(paint.map(unit))),
        }
    }

    /// The pixel it becomes as the game shows it, in plumage of these colours, before any light falls on it.
    pub(super) fn show(self, patch: Patch, feathers: &Feathers) -> Pixel {
        match patch {
            Patch::Plumage { shade } => {
                let feather = feather(shade);
                colour::mix(feathers[feather], feathers[feather - 1], LIGHTER)
            }
            _ => Look::Shown.of_pixel(self.dye(patch)),
        }
    }

    fn ink(self) -> &'static Ink {
        match self {
            Livery::Player => &PLAYER,
            Livery::Bounder => &BOUNDER,
            Livery::Hunter => &HUNTER,
            Livery::Shadow => &SHADOW,
        }
    }
}

/// A colour in parts of one: red, green, blue.
type Colour = [f32; 3];

/// A colour from the bytes a painter would write.
const fn rgb(red: u8, green: u8, blue: u8) -> Colour {
    [red as f32 / 255.0, green as f32 / 255.0, blue as f32 / 255.0]
}

/// The inks of one livery.
struct Ink {
    /// The ramp the sheet's reds are redrawn in, darkest to brightest...
    shadow: Colour,
    mid: Colour,
    light: Colour,
    /// ...and what their palest, brightest touches turn to.
    highlight: Colour,
    /// The breast, and how much of it takes the tint.
    body: Colour,
    body_mix: f32,
    /// The legs and beak, and how much of them takes the tint.
    horn: Colour,
    horn_mix: f32,
    /// The plumage at its brightest.
    plume: Colour,
    /// What the most vivid reds flash to, for a livery that glints.
    glint: Option<Colour>,
}

const PLAYER: Ink = Ink {
    shadow: rgb(70, 8, 12),
    mid: rgb(196, 30, 40),
    light: rgb(255, 96, 80),
    highlight: rgb(255, 230, 220),
    body: rgb(240, 246, 255),
    body_mix: 0.92,
    horn: rgb(247, 200, 58),
    horn_mix: 1.0,
    plume: rgb(52, 120, 255),
    glint: Some(rgb(220, 240, 255)),
};
const BOUNDER: Ink = Ink {
    shadow: rgb(28, 14, 9),
    mid: rgb(104, 62, 32),
    light: rgb(158, 96, 44),
    highlight: rgb(214, 162, 110),
    body: rgb(164, 134, 104),
    body_mix: 0.62,
    horn: rgb(192, 54, 40),
    horn_mix: 0.95,
    plume: rgb(150, 106, 66),
    glint: None,
};
const HUNTER: Ink = Ink {
    shadow: rgb(52, 12, 10),
    mid: rgb(188, 28, 28),
    light: rgb(232, 70, 44),
    highlight: rgb(252, 168, 140),
    body: rgb(154, 112, 96),
    body_mix: 0.62,
    horn: rgb(240, 142, 40),
    horn_mix: 0.95,
    plume: rgb(170, 40, 44),
    glint: None,
};
const SHADOW: Ink = Ink {
    shadow: rgb(68, 14, 10),
    mid: rgb(224, 104, 16),
    light: rgb(255, 162, 40),
    highlight: rgb(255, 220, 156),
    body: rgb(182, 144, 108),
    body_mix: 0.62,
    horn: rgb(120, 78, 44),
    horn_mix: 0.95,
    plume: rgb(112, 66, 172),
    glint: None,
};

/// Every shade of plumage is this far, of 255, on the way to the next lighter feather.
const LIGHTER: u32 = 90;

/// Which of the feather colours a shade of the painter's plumage is. He used three, and the darkest for most of the
/// bird; there are four, and the lightest is never worn unmixed.
fn feather(shade: u8) -> usize {
    match shade {
        0..=149 => 3,
        150..=234 => 2,
        235..=255 => 1,
    }
}

/// Plumage runs from this share of the plume colour in its darkest shade...
const PLUME_DARKEST: f32 = 0.40;
/// ...up by this much more in its brightest: a little over the colour itself.
const PLUME_RANGE: f32 = 0.95;

/// How bright a colour is to the eye, by its red, green and blue.
const LUMA: Colour = [0.2126, 0.7152, 0.0722];
/// The breast is tinted as if the sheet's were this bright...
const BODY_REFERENCE_LUMA: f32 = 0.80;
/// ...and the horn as if it were this bright, then dimmed a little.
const HORN_REFERENCE_LUMA: f32 = 0.55;
const HORN_DIM: f32 = 0.85;

impl Ink {
    /// A colour of the sheet in this ink. Each part of the bird is told by
    /// its hue, and a colour on the border between two parts is a blend of
    /// what each would make of it.
    fn dye(&self, paint: Colour) -> Colour {
        let [red, green, blue] = paint;
        let brightest = red.max(green).max(blue);
        let spread = brightest - red.min(green).min(blue);
        let saturation = if brightest > 0.0001 { spread / brightest } else { 0.0 };
        let hue = hue_degrees(paint, brightest, spread);
        let luma = red * LUMA[0] + green * LUMA[1] + blue * LUMA[2];

        let feather = (1.0 - smoothstep(14.0, 26.0, hue.abs())) * smoothstep(0.30, 0.55, saturation);
        let yellow = smoothstep(0.40, 0.55, red - blue).max(smoothstep(0.24, 0.34, green - blue));
        let horn = smoothstep(16.0, 24.0, hue) * (1.0 - smoothstep(58.0, 70.0, hue)) * yellow * (1.0 - feather);
        let warm = smoothstep(12.0, 20.0, hue) * (1.0 - smoothstep(62.0, 72.0, hue));
        let body = smoothstep(0.06, 0.14, saturation) * smoothstep(0.08, 0.16, brightest) * warm;
        let body = body * (1.0 - feather) * (1.0 - horn);

        let mut dyed = paint;
        dyed = mix(dyed, clamped(scale(self.body, luma / BODY_REFERENCE_LUMA)), body * self.body_mix);
        dyed = mix(dyed, clamped(scale(self.horn, luma / HORN_REFERENCE_LUMA * HORN_DIM)), horn * self.horn_mix);
        let pale = smoothstep(0.2, 0.6, 1.0 - saturation) * smoothstep(0.6, 1.0, brightest);
        dyed = mix(dyed, mix(self.ramp(brightest), self.highlight, pale), feather);
        if let Some(glint) = self.glint {
            let vivid = smoothstep(0.985, 0.998, brightest) * smoothstep(0.72, 0.80, saturation);
            dyed = mix(dyed, glint, feather * vivid);
        }
        clamped(dyed)
    }

    /// The feather ramp at a brightness: shadow to mid, then mid to light.
    fn ramp(&self, brightness: f32) -> Colour {
        if brightness < 0.5 {
            mix(self.shadow, self.mid, smoothstep(0.06, 0.5, brightness))
        } else {
            mix(self.mid, self.light, smoothstep(0.5, 0.95, brightness))
        }
    }
}

/// Where a colour sits round the colour wheel, from -180 to 180 degrees, red at 0.
fn hue_degrees([red, green, blue]: Colour, brightest: f32, spread: f32) -> f32 {
    let spread = spread.max(0.00001);
    let hue = if brightest == red {
        (green - blue) / spread * 60.0
    } else if brightest == green {
        ((blue - red) / spread + 2.0) * 60.0
    } else {
        ((red - green) / spread + 4.0) * 60.0
    };
    if hue > 180.0 { hue - 360.0 } else { hue }
}

/// 0 below `low`, 1 above `high`, and an easy curve between.
fn smoothstep(low: f32, high: f32, value: f32) -> f32 {
    let t = ((value - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(from: Colour, to: Colour, share: f32) -> Colour {
    std::array::from_fn(|channel| from[channel] + (to[channel] - from[channel]) * share)
}

fn scale(colour: Colour, by: f32) -> Colour {
    colour.map(|channel| channel * by)
}

fn clamped(colour: Colour) -> Colour {
    colour.map(|channel| channel.clamp(0.0, 1.0))
}

/// A byte of the sheet in parts of one.
fn unit(byte: u8) -> f32 {
    f32::from(byte) / 255.0
}

fn solid(colour: Colour) -> Pixel {
    let [red, green, blue] = colour.map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8);
    opaque(red, green, blue)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::surface::unpack;

    fn dyed(livery: Livery, red: u8, green: u8, blue: u8) -> [u8; 3] {
        let [red, green, blue, alpha] = unpack(livery.dye(Patch::Paint([red, green, blue])));
        assert_eq!(alpha, 255, "ink is solid");
        [red, green, blue]
    }

    #[test]
    fn every_class_of_rival_has_a_livery_of_its_own() {
        let worn: Vec<Livery> = Class::ALL.into_iter().map(Livery::of).collect();
        assert_eq!(worn, [Livery::Bounder, Livery::Hunter, Livery::Shadow]);
        assert!(!worn.contains(&Livery::Player), "nobody else wears the player's colours");
    }

    #[test]
    fn steel_and_shadow_come_through_every_livery_untouched() {
        for livery in Livery::ALL {
            for grey in [0, 17, 60, 128, 200, 255] {
                assert_eq!(dyed(livery, grey, grey, grey), [grey, grey, grey], "{livery:?}");
            }
            assert_eq!(dyed(livery, 40, 90, 60), [40, 90, 60], "{livery:?}: a green is nobody's to dye");
        }
    }

    #[test]
    fn the_reds_take_each_liverys_own_ramp() {
        let bright_red = |livery| dyed(livery, 230, 30, 30);
        assert!(bright_red(Livery::Player)[0] > 200 && bright_red(Livery::Player)[1] < 110, "a crimson cape");
        let [red, green, blue] = bright_red(Livery::Bounder);
        assert!(red < 170 && green > 60 && blue < green, "brown: {:?}", [red, green, blue]);
        let [red, green, _] = bright_red(Livery::Shadow);
        assert!(red > 220 && green > 110, "orange: {red} {green}");
        for livery in Livery::ALL {
            assert!(dyed(livery, 60, 8, 8) < dyed(livery, 230, 30, 30), "{livery:?}: a darker red stays darker");
        }
    }

    #[test]
    fn plumage_is_the_liverys_plume_colour_from_dark_to_a_little_over_bright() {
        let plumage = |livery: Livery, shade| unpack(livery.dye(Patch::Plumage { shade }));
        assert_eq!(plumage(Livery::Player, 255), [70, 162, 255, 255], "electric blue, pushed to its brightest");
        assert_eq!(plumage(Livery::Shadow, 255), [151, 89, 232, 255], "violet");
        for livery in Livery::ALL {
            let (dark, bright) = (plumage(livery, 40), plumage(livery, 255));
            assert!(dark[0] < bright[0] && dark[1] < bright[1] && dark[2] < bright[2], "{livery:?}");
        }
    }

    #[test]
    fn as_the_game_shows_it_plumage_is_the_feathers_chosen_from_dark_to_light() {
        let jade = [0xDFFFEC, 0x86F2BE, 0x34CC90, 0x12865F].map(colour::rgb);
        let worn = [98, 215, 255].map(|shade| Livery::Player.show(Patch::Plumage { shade }, &jade));
        assert_eq!(worn, [3, 2, 1].map(|n| colour::mix(jade[n], jade[n - 1], LIGHTER)));
        let cape = |feathers: &Feathers| Livery::Player.show(Patch::Paint([230, 30, 30]), feathers);
        assert_eq!(cape(&jade), cape(&Livery::Player.feathers()), "whatever the feathers, the cape is crimson");
    }

    #[test]
    fn nothing_is_dyed_where_nothing_is_painted() {
        for livery in Livery::ALL {
            assert_eq!(livery.dye(Patch::Clear), CLEAR);
            assert_eq!(livery.show(Patch::Clear, &livery.feathers()), CLEAR);
        }
    }
}
