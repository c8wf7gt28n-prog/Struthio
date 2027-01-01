//! The liveries: one painting becomes four riders.
//!
//! The bird on the box is cream and brown, its knight in gold and steel with
//! red silk. A livery dyes three things: the feathers, the silk and the horn of
//! the legs. Each is dyed by how bright the painter made it, along a run of
//! colours from shadow to light, so that every barb and fold he painted stays.
//! Gold and steel belong to all of them, and the player's own rider wears what
//! she was drawn in.
use super::puppet::Part;
use crate::gfx::Pixel;
use crate::gfx::colour::{mix, rgb, scaled};
use crate::gfx::surface::{straight, unpack};
use crate::sim::state::Class;

/// Whose colours a rider wears.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Livery {
    /// The plumage the player chose, cream to begin with as on the box, and
    /// crimson silk: the one pale bird in the tower.
    Player,
    /// Copper, the slowest of the rivals.
    Bounder,
    /// Red.
    Hunter,
    /// Violet and orange, the deadliest.
    Shadow,
}

/// The colours of a plumage, from its lights to its shadows.
pub type Feathers = [Pixel; 4];

/// What the player's bird wears until another plumage is chosen: the cream of
/// the bird on the box, which nothing else in the tower is as pale as.
pub const PLAYERS_OWN: Feathers =
    [rgb(0xFFFFFF), rgb(0xF8EBD2), rgb(0xD9B98C), rgb(0x8A6242)];

impl Livery {
    pub const ALL: [Livery; 4] =
        [Livery::Player, Livery::Bounder, Livery::Hunter, Livery::Shadow];

    /// The livery a class of rival wears.
    pub fn of(class: Class) -> Livery {
        match class {
            Class::Bounder => Livery::Bounder,
            Class::Hunter => Livery::Hunter,
            Class::Shadow => Livery::Shadow,
        }
    }

    /// What the bird is feathered in.
    pub fn feathers(self) -> Feathers {
        match self {
            Livery::Player => PLAYERS_OWN,
            Livery::Bounder => {
                [0xFFCE98, 0xD27C36, 0x964A1C, 0x4E200A].map(rgb)
            }
            Livery::Hunter => [0xFFDCCE, 0xFF7C52, 0xEC3A2C, 0xA8161E].map(rgb),
            Livery::Shadow => [0xF4E6FF, 0xBE8CFF, 0x8E4CE6, 0x5C28AE].map(rgb),
        }
    }

    /// The silk of the cape, the ribbons and the crests, from its lights to its
    /// shadows.
    fn silk(self) -> [Pixel; 4] {
        match self {
            Livery::Player => [0xFF9A8A, 0xF0303A, 0xB8101E, 0x4A060C].map(rgb),
            Livery::Bounder => {
                [0xE8D8B0, 0xA8843E, 0x74501C, 0x2C1A08].map(rgb)
            }
            Livery::Hunter => [0xFFE7A0, 0xF6B02A, 0xC87410, 0x542404].map(rgb),
            Livery::Shadow => [0xFFDC9C, 0xFFA028, 0xDC6A10, 0x5A1E04].map(rgb),
        }
    }
}

/// The legs of every bird, from their lights to their shadows.
const HORN: [Pixel; 4] =
    [rgb(0xFFF2C8), rgb(0xF8C860), rgb(0xD08A28), rgb(0x6A3408)];

/// What a rider wears: a dye for each thing that takes one.
pub struct Dress {
    livery: Livery,
    feathers: Dye,
    silk: Dye,
    horn: Dye,
}

/// The colour that every shade the painter used becomes.
struct Dye([Pixel; 256]);

/// The shades of a dye lie this bright, in parts of 255, from its shadows to
/// its lights; darker still it sinks into ink, and brighter it stays as it is.
const FEATHER_SHADES: [u32; 4] = [70, 118, 186, 246];
const SILK_SHADES: [u32; 4] = [22, 58, 96, 170];
const HORN_SHADES: [u32; 4] = [60, 116, 176, 232];
/// The ink that is in the darkest shade of all: this much of the shadow's own
/// colour, of 255.
const INKED: u32 = 46;

impl Dye {
    fn new(colours: &[Pixel; 4], shades: [u32; 4]) -> Dye {
        let [light, bright, middle, shadow] = *colours;
        let ink = 255 << 24 | scaled(shadow, INKED);
        let stops = [
            (0, ink),
            (shades[0], shadow),
            (shades[1], middle),
            (shades[2], bright),
            (shades[3], light),
        ];
        Dye(std::array::from_fn(|shade| {
            let shade = shade as u32;
            let after = stops.iter().position(|(level, _)| *level > shade);
            let Some(after) = after else { return light };
            let ((from, dark), (to, bright)) = (stops[after - 1], stops[after]);
            mix(dark, bright, (shade - from) * 255 / (to - from))
        }))
    }

    /// What a pixel becomes. It covers as much as it did.
    fn on(&self, pixel: Pixel) -> Pixel {
        scaled(self.0[shade(pixel)], pixel >> 24)
    }
}

/// How bright a colour is to the eye, from 0 to 255.
fn shade(pixel: Pixel) -> usize {
    let [red, green, blue, _] = straight(pixel).map(usize::from);
    (red * 77 + green * 133 + blue * 46) >> 8
}

/// How red a pixel is, of 255: the silk on the knight and on the bird's brow
/// lies among gold and steel.
fn redness(pixel: Pixel) -> u32 {
    let [red, green, blue, _] = unpack(pixel).map(i32::from);
    ((red - 2 * green.max(blue)) * 4).clamp(0, 255) as u32
}

impl Dress {
    /// A livery, with these feathers.
    pub fn new(livery: Livery, feathers: &Feathers) -> Dress {
        Dress {
            livery,
            feathers: Dye::new(feathers, FEATHER_SHADES),
            silk: Dye::new(&livery.silk(), SILK_SHADES),
            horn: Dye::new(&HORN, HORN_SHADES),
        }
    }

    /// Whose colours these are.
    pub(super) fn livery(&self) -> Livery {
        self.livery
    }

    /// A pixel of a piece in these colours.
    pub(super) fn dyed(&self, part: Part, pixel: Pixel) -> Pixel {
        match part {
            Part::Wing
            | Part::Body
            | Part::Neck
            | Part::Face
            | Part::Tail
            | Part::Thigh => self.feathers.on(pixel),
            Part::Cape | Part::Ribbons => self.silk.on(pixel),
            Part::Shank | Part::Foot => self.horn.on(pixel),
            Part::Knight | Part::Head => {
                mix(pixel, self.silk.on(pixel), redness(pixel))
            }
            Part::Collar | Part::Lance | Part::Hands => pixel,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::rgba;

    fn dressed(livery: Livery) -> Dress {
        Dress::new(livery, &livery.feathers())
    }

    #[test]
    fn each_livery_has_plumage_of_its_own_colour() {
        let feather =
            |livery| unpack(dressed(livery).dyed(Part::Wing, rgb(0xB0A898)));
        let [red, green, blue, _] = feather(Livery::Player);
        assert!(red >= green && green > blue && blue > 150, "cream");
        let [red, green, blue, _] = feather(Livery::Bounder);
        assert!(
            red > green && green > blue && blue < 90,
            "copper, and far from cream"
        );
        let [red, green, blue, _] = feather(Livery::Hunter);
        assert!(red > 2 * green && red > 2 * blue, "red");
        let [red, green, blue, _] = feather(Livery::Shadow);
        assert!(blue > red && red > green, "violet");
    }

    #[test]
    fn the_players_own_feathers_are_the_palest_in_the_tower() {
        // Pale is what is bright in every colour at once: so the player's bird
        // is found at a glance among the rivals.
        let pale = |feathers: Feathers| -> u32 {
            let dimmest = |shade: &Pixel| {
                unpack(*shade)[..3].iter().copied().min().map_or(0, u32::from)
            };
            feathers[1..3].iter().map(dimmest).sum()
        };
        let own = pale(PLAYERS_OWN);
        for rival in [Livery::Bounder, Livery::Hunter, Livery::Shadow] {
            assert!(
                2 * own > 3 * pale(rival.feathers()),
                "{rival:?}: {} beside {own}",
                pale(rival.feathers())
            );
        }
    }

    #[test]
    fn what_the_painter_made_brighter_stays_brighter_and_covers_as_much() {
        for livery in Livery::ALL {
            let dress = dressed(livery);
            for part in [Part::Wing, Part::Cape, Part::Foot] {
                let shades: Vec<Pixel> = (0..=255)
                    .map(|grey| dress.dyed(part, rgb(grey * 0x010101)))
                    .collect();
                assert!(
                    shades
                        .windows(2)
                        .all(|pair| shade(pair[0]) <= shade(pair[1]) + 1),
                    "{livery:?} {part:?}"
                );
                assert!(
                    shade(shades[0]) < 40 && shade(shades[255]) > 130,
                    "from ink to light"
                );
            }
            let soft = unpack(dress.dyed(Part::Wing, rgba(0xC0B8A0, 90)));
            assert!(
                soft[3] == 90 && soft[..3].iter().all(|channel| *channel <= 90),
                "{soft:?}"
            );
        }
    }

    #[test]
    fn silk_is_dyed_wherever_it_lies_and_gold_and_steel_never_are() {
        let (red, gold, steel) = (rgb(0xB01420), rgb(0xC98F14), rgb(0x9098A4));
        let dress = dressed(Livery::Bounder);
        for part in [Part::Knight, Part::Head] {
            assert_ne!(dress.dyed(part, red), red, "{part:?}");
            assert_eq!(
                [gold, steel].map(|metal| dress.dyed(part, metal)),
                [gold, steel],
                "{part:?}"
            );
        }
        for part in [Part::Collar, Part::Lance, Part::Hands] {
            assert_eq!(dress.dyed(part, red), red, "{part:?}");
        }
    }
}
