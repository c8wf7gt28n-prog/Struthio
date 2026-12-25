//! The night behind the tower: stars turned into arcs by the long exposure, and the moon.
use super::window::Window;
use crate::gfx::colour::{BLACK, lit, mix, rgb, scaled};
use crate::gfx::shape::glow;
use crate::gfx::{Pixel, Stamp, Surface};
use crate::sim::tower::GOLD_RING;

pub struct Sky {
    picture: Surface,
}

/// The sky from the top of the window to its foot.
const SKY: [(f32, Pixel); 4] =
    [(0.0, rgb(0x0A0B22)), (0.45, rgb(0x081433)), (0.8, rgb(0x0C1E3E)), (1.0, rgb(0x1C1A34))];
const STARS: u32 = 620;
/// Where the pole is, about which they turn, in shares of the window.
const POLE: [f32; 2] = [0.5, 0.30];
const TICKS_PER_SECOND: f32 = 60.0;

impl Sky {
    pub fn over(window: &Window, moon: &Surface, ticks: usize) -> Sky {
        let (columns, rows) = (window.area.w as usize, window.area.h as usize);
        let mut picture = Surface::filled(columns, rows, BLACK);
        for (y, row) in picture.rows_mut().enumerate() {
            let at = y as f32 / rows as f32;
            let next = SKY.iter().position(|(from, _)| *from > at).unwrap_or(SKY.len() - 1);
            let ((from, upper), (to, lower)) = (SKY[next - 1], SKY[next]);
            row.fill(mix(upper, lower, ((at - from) / (to - from) * 255.0) as u32));
        }
        let seconds = ticks as f32 / TICKS_PER_SECOND;
        let turned = (seconds * 0.25 + 6.0).min(80.0).to_radians();
        let pole = [POLE[0] * columns as f32, POLE[1] * rows as f32];
        let reach = columns.max(rows) as f32;
        let detail = columns as f32 / 650.0;
        for n in 0..STARS {
            let chance = |salt: u32| scattered(n * 7 + salt);
            let far = chance(0).sqrt() * reach;
            let from = chance(1) * std::f32::consts::TAU;
            let bright = 40.0 + 190.0 * chance(2).powi(5) + 40.0 * chance(5);
            let tint = match (chance(3) * 10.0) as u32 {
                0 => rgb(0xFFD9A0),
                1 => rgb(0xFFB0A0),
                2..=5 => rgb(0xFFFFFF),
                _ => rgb(0xA8D0FF),
            };
            let steps = (far * turned).max(1.0) as usize;
            for step in 0..=steps {
                let angle = from + turned * step as f32 / steps as f32;
                let place = [pole[0] + far * angle.cos(), pole[1] + far * angle.sin()];
                splash(&mut picture, place, scaled(tint, (bright * 0.55) as u32));
                if detail > 1.0 {
                    splash(&mut picture, [place[0], place[1] + 1.0], scaled(tint, (bright * 0.35) as u32));
                }
            }
        }
        if let Some((pane, at)) = window.place(GOLD_RING.map(|side| side as f32)) {
            let left = (window.pane(pane).x - window.area.x) as f32 + at[0];
            let radius = 46.0 * detail;
            let halo = glow((radius * 2.6) as usize);
            let half = halo.width() as i32 / 2;
            picture.stamp(&halo, left as i32 - half, at[1] as i32 - half, Stamp::LIGHT.tinted(0x9FC4FF, 110));
            let moon = moon.resized((radius * 2.0) as usize, (radius * 2.0) as usize);
            picture.stamp(&moon, (left - radius) as i32, (at[1] - radius) as i32, Stamp::OVER);
        }
        Sky { picture }
    }

    pub fn picture(&self) -> &Surface {
        &self.picture
    }
}

/// A point of light that falls between pixels.
fn splash(picture: &mut Surface, [x, y]: [f32; 2], light: Pixel) {
    let (left, top) = (x.floor(), y.floor());
    let (across, down) = (x - left, y - top);
    for (dy, share_down) in [(0.0, 1.0 - down), (1.0, down)] {
        for (dx, share_across) in [(0.0, 1.0 - across), (1.0, across)] {
            let (column, row) = (left + dx, top + dy);
            if (0.0..picture.width() as f32).contains(&column) && (0.0..picture.height() as f32).contains(&row) {
                let pixel = &mut picture.row_mut(row as usize)[column as usize];
                *pixel = lit(*pixel, scaled(light, (share_down * share_across * 255.0) as u32));
            }
        }
    }
}

/// The same numbers between 0 and 1 for the same `n`, scattered without a pattern.
fn scattered(n: u32) -> f32 {
    let mut hash = n.wrapping_mul(0x9E37_79B1) ^ 0x5BD1_E995;
    hash = (hash ^ (hash >> 15)).wrapping_mul(0x85EB_CA77);
    hash = (hash ^ (hash >> 13)).wrapping_mul(0xC2B2_AE3D);
    (hash ^ (hash >> 16)) as f32 / u32::MAX as f32
}
