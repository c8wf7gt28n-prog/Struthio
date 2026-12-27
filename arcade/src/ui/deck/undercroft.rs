//! What lies beneath the tower: the vault under its floor, with crystal hanging from it, and other towers far off in a
//! clear night.
use crate::gfx::colour::{mix, scaled};
use crate::gfx::surface::{pack, unpack};
use crate::gfx::{Pixel, Stamp, Surface, ease};
use crate::host::FRAME_WIDTH;
use crate::ui::Layout;
use crate::ui::masonry::Masonry;
use crate::ui::palette::INK;
use crate::ui::theme::Theme;

const ACROSS: i32 = FRAME_WIDTH as i32;
/// The night grows light towards the far towers: from so far down the deck, and by so much of 255 of a feather's light.
const LIGHT_BEGINS: f32 = 0.45;
const LIGHT: u32 = 30;
/// The towers stand so deep in the haze, of 255: their tops, and their feet, which are lost in it.
const HAZE: [u32; 2] = [96, 236];
/// Shades that differ by less than one step would show as bands. Each pixel is rounded by a grain of its own instead.
const GRAIN: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
/// How dark it is around what a thumb presses, of 255, and how many pixels that darkness takes to lift.
const SHADE: f32 = 225.0;
const SHADE_LIFTS: f32 = 26.0;
/// How much light the vault loses down here, of 255.
const VAULT_DIMMED: u8 = 24;

/// The deck's scenery in the colours of one plumage.
pub struct Undercroft {
    vaults: Surface,
    skyline: Surface,
    /// The night at the top of the deck and where it is lightest.
    night: [Pixel; 2],
    scene: Option<Scene>,
}

/// The scenery as it was painted for one layout.
struct Scene {
    layout: Layout,
    /// It is darker where the wings lie on it.
    winged: bool,
    picture: Surface,
}

impl Undercroft {
    pub fn new(masonry: &Masonry, theme: &Theme) -> Undercroft {
        Undercroft {
            vaults: masonry.vaults(&theme.crystal()),
            skyline: masonry.skyline(&theme.crystal()),
            night: [theme.well, mix(theme.well, theme.feathers[2], LIGHT)],
            scene: None,
        }
    }

    /// Draws the scene on the deck, darker under the wings if there are any.
    pub fn draw(&mut self, frame: &mut Surface, layout: &Layout, winged: bool) {
        if self.scene.as_ref().is_none_or(|scene| scene.layout != *layout || scene.winged != winged) {
            self.scene = Some(Scene { layout: *layout, winged, picture: self.paint(layout, winged) });
        }
        if let Some(scene) = &self.scene {
            frame.stamp(&scene.picture, layout.deck.x, layout.deck.y, Stamp::REPLACE);
        }
    }

    fn paint(&self, layout: &Layout, winged: bool) -> Surface {
        let mut picture = self.sky(layout.deck.h);
        self.build_city(&mut picture);
        picture.stamp(&self.vaults, 0, 0, Stamp::OVER);
        picture.stamp(&self.vaults, 0, 0, Stamp::OVER.tinted(0x000000, VAULT_DIMMED));
        if winged {
            shaded(layout).into_iter().for_each(|(centre, reach)| shade(&mut picture, centre, reach));
        }
        picture
    }

    fn sky(&self, rows: i32) -> Surface {
        let mut sky = Surface::new(ACROSS as usize, rows as usize);
        let [above, below] = self.night.map(|colour| unpack(colour).map(f32::from));
        for (y, row) in sky.rows_mut().enumerate() {
            let light = ease(LIGHT_BEGINS, 1.0, y as f32 / rows as f32);
            for (x, pixel) in row.iter_mut().enumerate() {
                let grain = (f32::from(GRAIN[y % 4][x % 4]) + 0.5) / 16.0;
                let shade = |channel: usize| (above[channel] + (below[channel] - above[channel]) * light + grain) as u8;
                *pixel = pack(shade(0), shade(1), shade(2), 255);
            }
        }
        sky
    }

    /// Other towers stand far off, their feet lost in the haze.
    fn build_city(&self, sky: &mut Surface) {
        let rows = self.skyline.height();
        // On a low deck the towers begin above it, and only their feet are seen.
        let top = sky.height() as i32 - rows as i32;
        let haze = self.night[1];
        let mut city = self.skyline.clone();
        for (y, row) in city.rows_mut().enumerate() {
            let deep = HAZE[0] + (HAZE[1] - HAZE[0]) * y as u32 / rows as u32;
            for pixel in row {
                let alpha = *pixel >> 24;
                *pixel = scaled(*pixel, 255 - deep) + scaled(scaled(haze, alpha), deep);
            }
        }
        sky.stamp(&city, 0, top, Stamp::OVER);
    }
}

/// Where it must be dark for a thumb to find its place: the middles, and how far around them.
fn shaded(layout: &Layout) -> [((i32, i32), f32); 3] {
    let [left, right] = layout.wing_centres().map(|(x, y)| (x - layout.deck.x, y - layout.deck.y));
    [(left, 100.0), (right, 100.0), (((left.0 + right.0) / 2, left.1), 62.0)]
}

/// Darkens a round place, `reach` pixels to where the dark ends.
fn shade(picture: &mut Surface, (across, down): (i32, i32), reach: f32) {
    for (y, row) in picture.rows_mut().enumerate() {
        for (x, pixel) in row.iter_mut().enumerate() {
            let away = ((x as i32 - across) as f32).hypot((y as i32 - down) as f32);
            let dark = ((reach - away) / SHADE_LIFTS).clamp(0.0, 1.0) * SHADE;
            *pixel = mix(*pixel, INK, dark as u32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::Plumage;

    fn scene(plumage: Plumage, layout: &Layout) -> Surface {
        Undercroft::new(&Masonry::plain(), &Theme::of(plumage)).paint(layout, true)
    }

    #[test]
    fn it_is_a_clear_night_with_no_fire_in_it() {
        let scene = scene(Plumage::Blue, &Layout::fit(390.0, 844.0, true));
        for pixel in scene.rows().skip(114).flatten() {
            let [red, _, blue, alpha] = unpack(*pixel);
            assert!(red <= blue && red < 64 && alpha == 255, "{pixel:08X}");
        }
    }

    #[test]
    fn however_low_the_deck_is_its_scenery_fills_it() {
        let undercroft = Undercroft::new(&Masonry::plain(), &Theme::of(Plumage::Blue));
        let mut heights = Vec::new();
        for height in (640..=844).step_by(6) {
            let layout = Layout::fit(390.0, height as f32, false);
            let scene = undercroft.paint(&layout, false);
            assert_eq!(scene.height() as i32, layout.deck.h);
            assert!(scene.pixels().iter().all(|pixel| *pixel >> 24 == 255));
            heights.push(scene.height());
        }
        assert!(heights.contains(&0) && heights.iter().any(|height| (1..undercroft.skyline.height()).contains(height)));
    }

    #[test]
    fn it_is_darkest_under_a_thumb() {
        let layout = Layout::fit(390.0, 844.0, true);
        let scene = scene(Plumage::Moon, &layout);
        let light = |x: i32, y: i32| unpack(scene.at(x as usize, (y - layout.deck.y) as usize))[2];
        let [(left, row), _] = layout.wing_centres();
        assert!(light(left, row + 40) < light(4, row + 40));
    }

    #[test]
    fn the_night_grows_light_without_a_step() {
        let sky = Undercroft::new(&Masonry::plain(), &Theme::of(Plumage::Blue)).sky(400);
        let light = |row: &[Pixel]| row.iter().map(|pixel| u32::from(unpack(*pixel)[2])).sum::<u32>() as f32 / 768.0;
        let rows: Vec<f32> = sky.rows().map(light).collect();
        assert!(rows.windows(2).all(|pair| (pair[1] - pair[0]).abs() < 1.0));
        assert!(rows[399] > rows[0] + 10.0);
    }
}
