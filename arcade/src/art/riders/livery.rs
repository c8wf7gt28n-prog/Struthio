//! The liveries: one painting becomes four riders.
//!
//! The bird on the box is cream and brown, its knight in gold and steel with
//! red silk. A livery dyes three things: the feathers, the silk and the horn of
//! the legs. Each is dyed by how bright the painter made it, along a run of
//! colours from shadow to light, so that every barb and fold he painted stays.
//! Gold and steel belong to all of them, and the player's own rider wears what
//! she was drawn in.
use super::pieces::{PIECES, Part, Pieces, Sheet};
use crate::gfx::Pixel;
use crate::gfx::colour::{BLACK, alpha, mix, rgb, scaled, straight, unpack};
use crate::sim::state::Class;

/// Whose colours a rider wears.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
    pub const ALL: [Livery; 4] = {
        use Livery::*;
        [Player, Bounder, Hunter, Shadow]
    };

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
        use Livery::*;
        match self {
            Player => PLAYERS_OWN,
            Bounder => [0xFFCE98, 0xD27C36, 0x964A1C, 0x4E200A].map(rgb),
            Hunter => [0xFFDCCE, 0xFF7C52, 0xEC3A2C, 0xA8161E].map(rgb),
            Shadow => [0xF4E6FF, 0xBE8CFF, 0x8E4CE6, 0x5C28AE].map(rgb),
        }
    }

    /// The silk of the cape, the ribbons and the crests, from its lights to its
    /// shadows.
    fn silk(self) -> [Pixel; 4] {
        use Livery::*;
        match self {
            Player => [0xFF9A8A, 0xF0303A, 0xB8101E, 0x4A060C].map(rgb),
            Bounder => [0xE8D8B0, 0xA8843E, 0x74501C, 0x2C1A08].map(rgb),
            Hunter => [0xFFE7A0, 0xF6B02A, 0xC87410, 0x542404].map(rgb),
            Shadow => [0xFFDC9C, 0xFFA028, 0xDC6A10, 0x5A1E04].map(rgb),
        }
    }
}

/// The legs of every bird, from their lights to their shadows.
const HORN: [Pixel; 4] =
    [rgb(0xFFF2C8), rgb(0xF8C860), rgb(0xD08A28), rgb(0x6A3408)];

/// The pieces of a rider in this livery, its bird in these feathers.
pub fn dressed(sheet: &Sheet, livery: Livery, feathers: &Feathers) -> Pieces {
    let dress = Dress::new(livery, feathers);
    let mut pieces = sheet.jouster.clone();
    for (piece, paint) in PIECES.iter().zip(&mut pieces) {
        for pixel in paint.pixels_mut() {
            *pixel = dress.dyed(piece.part, *pixel);
        }
    }
    if livery == Livery::Player {
        // She wears what she was drawn in, whatever her bird wears.
        pieces[Part::Knight as usize] = sheet.rider.clone();
        pieces[Part::Hands as usize] = sheet.gloves.clone();
    }
    pieces
}

/// What a rider wears: a dye for each thing that takes one.
struct Dress {
    feathers: Dye,
    silk: Dye,
    horn: Dye,
}

impl Dress {
    fn new(livery: Livery, feathers: &Feathers) -> Dress {
        Dress {
            feathers: Dye::new(*feathers, [246, 186, 118, 70]),
            silk: Dye::new(livery.silk(), [170, 96, 58, 22]),
            horn: Dye::new(HORN, [232, 176, 116, 60]),
        }
    }

    /// A pixel of a piece in these colours.
    fn dyed(&self, part: Part, pixel: Pixel) -> Pixel {
        use Part::*;
        match part {
            Wing | Body | Neck | Face | Tail | Thigh => self.feathers.on(pixel),
            Cape | Ribbons => self.silk.on(pixel),
            Shank | Foot => self.horn.on(pixel),
            Knight | Head => mix(pixel, self.silk.on(pixel), redness(pixel)),
            Collar | Lance | Hands => pixel,
        }
    }
}

/// How red a pixel is, of 255: the silk on the knight and on the bird's brow
/// lies among gold and steel.
fn redness(pixel: Pixel) -> u32 {
    let [red, green, blue, _] = unpack(pixel).map(i32::from);
    ((red - 2 * green.max(blue)) * 4).clamp(0, 255) as u32
}

/// The colour that every shade the painter used becomes, from the darkest to
/// the brightest.
struct Dye([Pixel; 256]);

/// What is darker than all the colours of a dye sinks into ink, which has this
/// much of its shadow in it, of 255.
const INKED: u32 = 46;

impl Dye {
    /// A dye of four colours, from its lights to its shadows, for what was
    /// painted in these shades.
    fn new(colours: [Pixel; 4], shades: [usize; 4]) -> Dye {
        let [light, bright, middle, shadow] = colours;
        let ink = mix(BLACK, shadow, INKED);
        let stops = [
            (0, ink),
            (shades[3], shadow),
            (shades[2], middle),
            (shades[1], bright),
            (shades[0], light),
        ];
        // What is brighter than its light is no lighter.
        let mut dye = [light; 256];
        for pair in stops.windows(2) {
            let ((from, dark), (to, bright)) = (pair[0], pair[1]);
            for (along, dyed) in dye[from..to].iter_mut().enumerate() {
                *dyed = mix(dark, bright, (along * 255 / (to - from)) as u32);
            }
        }
        Dye(dye)
    }

    /// What a pixel becomes. It covers as much as it did.
    fn on(&self, pixel: Pixel) -> Pixel {
        scaled(self.0[shade(pixel)], alpha(pixel))
    }
}

/// How bright a colour is to the eye, from 0 to 255.
fn shade(pixel: Pixel) -> usize {
    let [red, green, blue, _] = straight(pixel).map(usize::from);
    (red * 77 + green * 133 + blue * 46) >> 8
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

    #[test]
    fn the_player_carries_a_rider_of_its_own_and_the_rivals_the_knight_of_the_box()
     {
        let sheet = Sheet::read();
        let [player, bounder, hunter] =
            [Livery::Player, Livery::Bounder, Livery::Hunter].map(|livery| {
                super::dressed(&sheet, livery, &livery.feathers())
            });
        for (part, drawn) in
            [(Part::Knight, &sheet.rider), (Part::Hands, &sheet.gloves)]
        {
            let piece =
                |pieces: &Pieces| pieces[part as usize].pixels().to_vec();
            assert!(
                piece(&player) == drawn.pixels(),
                "{part:?}: she wears what she was drawn in"
            );
            assert!(
                piece(&bounder) != piece(&player)
                    && piece(&bounder).len() == piece(&player).len(),
                "{part:?}"
            );
        }
        let steel =
            |pieces: &Pieces| pieces[Part::Hands as usize].pixels().to_vec();
        assert!(
            steel(&bounder) == steel(&hunter),
            "a knight's gauntlets are no livery's"
        );
    }
}
