//! The arena's two sheets of pictures, and where each picture is on them.
use crate::texture;
use macroquad::prelude::{Rect, Texture2D};
use serde::Deserialize;
use std::collections::HashMap;

/// A perch as it is painted: its top face above its front, at three pixels
/// to one of the room's. Places along it are in hundredths of its width.
#[derive(Deserialize)]
pub struct Deck {
    /// Left, top, width and height on the sheet.
    rect: [f32; 4],
    /// How much of that height is the top face.
    pub cap: f32,
    #[serde(rename = "type")]
    pub make: Make,
    /// The height of the front, in the measure of the places along it.
    pub foot: f32,
    /// What sets its moving parts apart from the next perch's.
    pub seed: f32,
    /// Where roof fans stand along it.
    pub fans: Vec<f32>,
    /// How far up the top face the fans sit, from nought to one.
    pub back: f32,
    /// The place along it that the top face draws back towards.
    pub rear: f32,
    /// The mills on its front: the place along, the place down, the radius.
    pub rotors: Vec<[f32; 3]>,
    /// Where belts begin along it.
    pub rollers: Vec<f32>,
}
impl Deck {
    pub fn plate(&self) -> Rect {
        let [x, y, w, h] = self.rect;
        Rect::new(x, y, w, h)
    }
}

/// What a perch is made as.
#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Make {
    Arch,
    Cart,
    Duel,
    Enamel,
    Fan,
    Glass,
    Kraft,
    Lamp,
    Road,
    Stripe,
    Timber,
}
impl Make {
    /// Whether a sheen passes over its top face.
    pub fn shines(self) -> bool {
        !matches!(self, Make::Stripe | Make::Timber | Make::Kraft | Make::Fan)
    }
}

/// The perches of every room, each under its room's name and its own.
pub struct Decks {
    pub sheet: Texture2D,
    painted: HashMap<String, Deck>,
}
impl Decks {
    pub fn load() -> Self {
        Self {
            sheet: texture(include_bytes!("../../assets/art/arena/decks.webp")),
            painted: painted(),
        }
    }
    /// A perch's painting. A save from an older version can name a room
    /// that is off the route now, and its perches are shown as this one.
    pub fn of(&self, room: &str, perch: &str) -> &Deck {
        let named = self.painted.get(&format!("{room}/{perch}"));
        named.unwrap_or_else(|| &self.painted["L01/L01_P3"])
    }
}
fn painted() -> HashMap<String, Deck> {
    serde_json::from_slice(include_bytes!("../../assets/art/arena/decks.json")).expect("decks")
}

/// Everything else in a room, each picture under its name.
pub struct Effects {
    pub sheet: Texture2D,
    places: HashMap<String, [f32; 4]>,
}
impl Effects {
    pub fn load() -> Self {
        Self {
            sheet: texture(include_bytes!("../../assets/art/arena/fx.webp")),
            places: serde_json::from_slice(include_bytes!("../../assets/art/arena/fx.json"))
                .expect("effects"),
        }
    }
    /// Where a picture is on the sheet. One the sheet does not have is
    /// nowhere, and draws as nothing.
    pub fn at(&self, name: &str) -> Rect {
        let place = self.places.get(name);
        debug_assert!(place.is_some(), "no picture is named {name}");
        let [x, y, w, h] = place.copied().unwrap_or_default();
        Rect::new(x, y, w, h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Campaign, Part, ROUTE};

    #[test]
    fn every_perch_of_the_climb_is_painted_at_its_own_width() {
        let (painted, game) = (painted(), Campaign::authored());
        let mut count = 0;
        for level in ROUTE {
            let (room, perches) = match &game.level(level).part {
                Part::Normal(room) => (format!("L{level:02}"), &room.platforms),
                Part::Boss(lair) => (format!("BOSS_{level:02}"), &lair.platforms_ring_trial),
            };
            for perch in perches.iter().filter(|perch| perch.id != "GROUND") {
                let name = format!("{room}/{}", perch.id);
                let deck = painted.get(&name).unwrap_or_else(|| panic!("{name}"));
                let plate = deck.plate();
                assert_eq!(plate.w, 3. * perch.rect[2] as f32, "{name}");
                assert!((1.0..plate.h).contains(&deck.cap), "{name}");
                assert!(plate.right() <= 2048. && plate.bottom() <= 1572., "{name}");
                count += 1;
            }
        }
        assert_eq!((count, painted.len()), (75, 75));
    }
}
