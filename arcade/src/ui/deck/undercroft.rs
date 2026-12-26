//! What lies beneath the tower: the vault under its floor, with crystal hanging from it, a city of shadows in the
//! haze, and the lake of lava that every fall ends in.
use crate::gfx::chance::chance;
use crate::gfx::colour::{BLACK, mix, rgb, scaled};
use crate::gfx::surface::{Pixel, unpack};
use crate::gfx::{Rect, Stamp, Surface};
use crate::host::FRAME_WIDTH;
use crate::ui::Layout;
use crate::ui::masonry::Masonry;
use crate::ui::palette::INK;
use crate::ui::theme::Theme;

/// Frame pixels to a pixel of the art.
const SCALE: i32 = 3;
const ACROSS: i32 = FRAME_WIDTH as i32;
/// The lake takes this much of the deck, but no more rows than this.
const LAKE_SHARE: i32 = 6;
const DEEPEST_LAKE: i32 = 66;
/// The haze over the lake begins this far down the deck, thickens by this power, and is this thick at the shore, of 255.
const HAZE_BEGINS: f32 = 0.30;
const HAZE_GATHERS: f32 = 2.8;
const HAZE: f32 = 176.0;
/// The haze is dithered between this many shades.
const HAZE_SHADES: f32 = 12.0;
const DITHER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
/// How dark it is around what a thumb presses, of 255, and how many pixels that darkness takes to lift.
const SHADE: f32 = 225.0;
const SHADE_LIFTS: f32 = 26.0;
/// How much light the vault loses down here, of 255.
const VAULT_DIMMED: u8 = 24;
const EMBERS: u32 = 26;

/// The deck's scenery in the colours of one plumage.
pub struct Undercroft {
    vaults: Surface,
    towers: Surface,
    /// The lava from its brightest light to its deepest shade.
    lava: [Pixel; 4],
    scene: Option<Scene>,
}

/// The scenery as it was painted for one layout.
struct Scene {
    layout: Layout,
    /// It is darker where the wings lie on it.
    winged: bool,
    /// Everything that stands still.
    still: Surface,
    /// The face of the lake: every ripple of it drifts by itself.
    lake: Surface,
}

impl Undercroft {
    pub fn new(masonry: &Masonry, theme: &Theme) -> Undercroft {
        Undercroft {
            vaults: masonry.vaults(&theme.crystal()),
            towers: masonry.towers().clone(),
            lava: theme.stripes,
            scene: None,
        }
    }

    /// Draws the scene on the deck, darker under the wings if there are any. `drift` says how far the lava has
    /// moved on: none if nothing may move, and then no sparks fly either.
    pub fn draw(&mut self, frame: &mut Surface, layout: &Layout, winged: bool, drift: Option<u32>) {
        if self.scene.as_ref().is_none_or(|scene| scene.layout != *layout || scene.winged != winged) {
            self.scene = Some(self.paint(layout, winged));
        }
        let Some(scene) = &self.scene else { return };
        let (deck, shore) = (layout.deck, layout.deck.bottom() - scene.lake.height() as i32);
        frame.stamp(&scene.still, deck.x, deck.y, Stamp::REPLACE);
        for ripple in 0..scene.lake.height() as i32 / SCALE {
            // The nearer a ripple the faster it goes by, and neighbours go opposite ways.
            let pace = (1 + ripple / 6) * if ripple % 2 == 0 { 1 } else { -1 };
            let shift = (i64::from(drift.unwrap_or(0)) * i64::from(pace * SCALE)).rem_euclid(ACROSS.into()) as i32;
            let part = Rect::new(0, ripple * SCALE, ACROSS, SCALE);
            for left in [shift - ACROSS, shift] {
                frame.stamp_part(&scene.lake, part, deck.x + left, shore + part.y, Stamp::REPLACE);
            }
        }
        if let Some(drift) = drift {
            self.draw_embers(frame, Rect::new(deck.x, deck.y, deck.w, shore - deck.y), drift);
        }
    }

    /// Sparks rise from the lake and go out as they climb.
    fn draw_embers(&self, frame: &mut Surface, air: Rect, drift: u32) {
        let climb = (air.h * 2 / 3).max(1) as f32;
        for ember in 0..EMBERS {
            let risen = (chance(ember, 1) * climb + drift as f32 * (1.5 + 3.0 * chance(ember, 2))) % climb;
            let sway = (drift as f32 * 0.21 + chance(ember, 3) * 6.0).sin() * 9.0;
            let place = [chance(ember, 4) * air.w as f32 + sway, air.h as f32 - risen];
            let [x, y] = place.map(|side| side as i32 / SCALE * SCALE);
            let left = 255.0 * (1.0 - risen / climb);
            frame.fill(
                Rect::new(air.x + x, air.y + y, SCALE, SCALE),
                scaled(self.lava[ember as usize % 2], left as u32),
            );
        }
    }

    fn paint(&self, layout: &Layout, winged: bool) -> Scene {
        let rows = layout.deck.h;
        let depth = (rows / LAKE_SHARE).min(DEEPEST_LAKE) / SCALE * SCALE;
        let shore = rows - depth;
        let mut still = self.haze(rows, shore);
        self.build_city(&mut still, shore);
        still.stamp(&self.vaults, 0, 0, Stamp::OVER);
        still.stamp(&self.vaults, 0, 0, Stamp::OVER.tinted(0x000000, VAULT_DIMMED));
        if winged {
            shaded(layout).into_iter().for_each(|(centre, reach)| shade(&mut still, centre, reach));
        }
        Scene { layout: *layout, winged, still, lake: self.lake(depth) }
    }

    /// Night above, and the glow of the lava below, dithered as the games of the time did it.
    fn haze(&self, rows: i32, shore: i32) -> Surface {
        let mut haze = Surface::filled(ACROSS as usize, rows as usize, BLACK);
        let glow = mix(self.lava[3], self.lava[2], 76);
        for (y, line) in (0..rows).step_by(SCALE as usize).zip(0..) {
            let down = (y as f32 / shore.max(1) as f32 - HAZE_BEGINS) / (1.0 - HAZE_BEGINS);
            let thick = down.clamp(0.0, 1.0).powf(HAZE_GATHERS) * HAZE / 255.0 * HAZE_SHADES;
            let night = mix(rgb(0x0A1026), INK, (y * 255 / rows.max(1)) as u32);
            for (x, column) in (0..ACROSS).step_by(SCALE as usize).zip(0..) {
                let grain = (f32::from(DITHER[line % 4][column % 4]) + 0.5) / 16.0;
                let shade = (thick + grain).floor() / HAZE_SHADES;
                haze.fill(Rect::new(x, y, SCALE, SCALE), mix(night, glow, (shade * 255.0) as u32));
            }
        }
        haze
    }

    /// Other towers stand on the far shore, black against the glow.
    fn build_city(&self, still: &mut Surface, shore: i32) {
        let rows = self.towers.height();
        let mut city = Surface::new(self.towers.width(), rows);
        for (y, (to, from)) in city.rows_mut().zip(self.towers.rows()).enumerate() {
            let shadow = mix(rgb(0x06040C), scaled(self.lava[3], 72) | BLACK, (y * 255 / rows) as u32);
            for (to, from) in to.iter_mut().zip(from) {
                *to = scaled(shadow, u32::from(unpack(*from)[3]));
            }
        }
        still.stamp(&city, 0, shore - rows as i32 + 2, Stamp::OVER);
    }

    /// Lava, in runs of light that are longer and further apart the nearer they are.
    fn lake(&self, depth: i32) -> Surface {
        let [hot, warm, deep, deepest] = self.lava;
        let mut lake = Surface::filled(ACROSS as usize, depth.max(1) as usize, scaled(deepest, 82) | BLACK);
        let (mut y, mut n) = (0, 0);
        while y < depth {
            let near = y as f32 / depth as f32;
            let mut x = 0;
            while x < ACROSS {
                let mut next = || {
                    n += 1;
                    chance(n, 5)
                };
                let run = ((12.0 + 48.0 * next()) * (0.6 + 2.2 * near)) as i32 / SCALE * SCALE + SCALE;
                let gap = ((6.0 + 38.0 * next()) * (0.5 + 2.0 * near)) as i32 / SCALE * SCALE + SCALE;
                let colour = [hot, warm, warm, deep, deep, deepest][(next() * 5.99) as usize];
                let dimmed = 97.0 + 97.0 * near * next();
                lake.fill(Rect::new(x, y, run, SCALE), mix(colour, rgb(0x100204), dimmed as u32));
                x += run + gap;
            }
            y += SCALE * (1 + (near * 2.2) as i32);
        }
        lake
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
