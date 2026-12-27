//! The stone of the tower, cut to frame the screen.
//!
//! The HUD is an island that hangs over the player and the deck is the vault beneath the tower's floor, and both
//! are cut from one painting: the ground that every run begins on. Towers and red mountains stand on its lip of
//! gold, and crystal hangs below. A frame is the same on both sides and the painting is not, so one half of it
//! serves for both.
use crate::art::islands::IslandArt;
use crate::gfx::colour::{mix, scaled};
use crate::gfx::surface::unpack;
use crate::gfx::{Pixel, Rect, Stamp, Surface};

/// The column of the painting that hangs in the middle of the frame: a pendant of crystal.
const MIDDLE: usize = 396;
/// Rows of the lip, and of the eaves: the lip and the crystal below it drawn up short.
pub const LIP_ROWS: i32 = 14;
pub const EAVES_ROWS: i32 = 54;

/// The colours of crystal, from its shadows to its lights.
pub type Crystal = [Pixel; 4];

pub struct Masonry {
    towers: Surface,
    vaults: Surface,
}

impl Masonry {
    /// Cuts the painting of the ground.
    pub fn of(ground: &IslandArt) -> Masonry {
        let (whole, lip) = (mirrored_about(&ground.picture(), MIDDLE), -ground.offset[1] as i32);
        let Rect { w, h, .. } = Rect::of(&whole);
        Masonry { towers: whole.part(Rect::new(0, 0, w, lip)), vaults: whole.part(Rect::new(0, lip, w, h - lip)) }
    }

    /// What stands on the lip.
    pub fn towers(&self) -> &Surface {
        &self.towers
    }

    /// The same from so far off that all of it has the shades of the crystal.
    pub fn skyline(&self, crystal: &Crystal) -> Surface {
        dyed(&self.towers, crystal, |_, _| true)
    }

    /// The lip and everything that hangs from it.
    pub fn vaults(&self, crystal: &Crystal) -> Surface {
        dyed(&self.vaults, crystal, is_crystal)
    }

    /// The lip and the crystal below it drawn up short, to hang over the sky.
    pub fn eaves(&self, crystal: &Crystal) -> Surface {
        let Rect { w, h, .. } = Rect::of(&self.vaults);
        let mut eaves = self.vaults.part(Rect::new(0, 0, w, EAVES_ROWS));
        let below = self.vaults.part(Rect::new(0, LIP_ROWS, w, h - LIP_ROWS));
        let short = below.resized(w as usize, (EAVES_ROWS - LIP_ROWS) as usize);
        eaves.stamp(&short, 0, LIP_ROWS, Stamp::REPLACE);
        dyed(&eaves, crystal, is_crystal)
    }
}

/// A picture as wide whose right half is what follows its column `middle`, and whose left half mirrors that. The
/// painting joins on to itself, so what would follow its last column is its first.
fn mirrored_about(picture: &Surface, middle: usize) -> Surface {
    let (width, half) = (picture.width(), picture.width() / 2);
    let mut whole = Surface::new(width, picture.height());
    for (to, from) in whole.rows_mut().zip(picture.rows()) {
        for along in 0..half {
            let pixel = from[(middle + along) % width];
            (to[half + along], to[half - 1 - along]) = (pixel, pixel);
        }
    }
    whole
}

/// Crystal is whatever is bluer than it is red. Gold is not.
fn is_crystal(red: u32, blue: u32) -> bool {
    blue >= red
}

/// The picture with other colours wherever what is so red and so blue is `chosen`.
fn dyed(picture: &Surface, crystal: &Crystal, chosen: impl Fn(u32, u32) -> bool) -> Surface {
    let mut dyed = picture.clone();
    for pixel in dyed.pixels_mut() {
        let [red, green, blue, alpha] = unpack(*pixel).map(u32::from);
        if alpha > 0 && chosen(red, blue) {
            // Light as an eye sees it, an eighth of the whole range brighter than it is.
            let light = (3 * red + 5 * green + 2 * blue) * 255 / (8 * alpha);
            *pixel = scaled(tone(crystal, light.min(255)), alpha);
        }
    }
    dyed
}

/// Crystal as bright as `light`, of 255.
fn tone(crystal: &Crystal, light: u32) -> Pixel {
    let along = light * (crystal.len() as u32 - 1);
    let step = (along / 255).min(crystal.len() as u32 - 2);
    mix(crystal[step as usize], crystal[step as usize + 1], along - step * 255)
}

#[cfg(test)]
impl Masonry {
    /// Stone to test with, cut from no painting: blocks for towers, a bar for the lip, and crystal under it.
    pub fn plain() -> Masonry {
        use crate::gfx::colour::rgb;
        let (mut towers, mut vaults) = (Surface::new(768, 101), Surface::new(768, 114));
        (0..8).for_each(|n| towers.fill(Rect::new(96 * n + 28, 40, 40, 61), rgb(0x304060)));
        vaults.fill(Rect::new(0, 0, 768, 90), rgb(0x5090F0));
        vaults.fill(Rect::new(0, 0, 768, LIP_ROWS), rgb(0xFFC83C));
        Masonry { towers, vaults }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::islands::Islands;
    use crate::gfx::colour::rgb;
    use crate::save::Plumage;
    use crate::sim::tower::GROUND;
    use crate::ui::theme::Theme;

    #[test]
    fn the_stone_is_the_same_on_both_sides() {
        let masonry = Masonry::of(Islands::load().art(GROUND));
        let crystal = Theme::of(Plumage::Blue).crystal();
        let cut = [masonry.towers().clone(), masonry.skyline(&crystal), masonry.vaults(&crystal)];
        for stone in cut.into_iter().chain([masonry.eaves(&crystal)]) {
            assert_eq!(stone.width(), 768);
            assert!(stone.rows().all(|row| row.iter().eq(row.iter().rev())));
        }
        assert_eq!(masonry.eaves(&crystal).height() as i32, EAVES_ROWS);
    }

    #[test]
    fn only_the_crystal_changes_its_colours() {
        let masonry = Masonry::plain();
        let [ember, jade] = [Plumage::Ember, Plumage::Jade].map(|plumage| masonry.eaves(&Theme::of(plumage).crystal()));
        assert_eq!((ember.at(9, 9), jade.at(9, 9)), (rgb(0xFFC83C), rgb(0xFFC83C)), "gold stays gold");
        assert_ne!(ember.at(9, 30), jade.at(9, 30));
        assert_eq!((ember.at(9, 53), jade.at(9, 53)), (0, 0), "and what is clear stays clear");
    }

    #[test]
    fn crystal_runs_from_its_shadows_to_its_lights() {
        let crystal = [0x10, 0x40, 0x90, 0xF0].map(|light| rgb(light * 0x01_01_01));
        assert_eq!([tone(&crystal, 0), tone(&crystal, 85), tone(&crystal, 255)], [crystal[0], crystal[1], crystal[3]]);
        let bright = |light| unpack(tone(&crystal, light))[0];
        assert!((0..255).all(|light| bright(light) <= bright(light + 1) + 1), "but for the rounding");
    }
}
