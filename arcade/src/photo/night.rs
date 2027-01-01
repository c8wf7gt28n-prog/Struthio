//! The night behind the tower: stars drawn out into arcs by the long exposure,
//! the Milky Way, and the moon.
use super::film::Soft;
use super::glass::Glass;
use crate::gfx::chance::chance;
use crate::gfx::colour::{BLACK, lit, mix, rgb, scaled};
use crate::gfx::shape::glow;
use crate::gfx::{Pixel, Stamp, Surface};
use crate::sim::tower::GOLD_RING;

/// The sky from the top of the window to its foot.
const SKY: [(f32, Pixel); 4] = [
    (0.0, rgb(0x05061A)),
    (0.45, rgb(0x060F2A)),
    (0.82, rgb(0x0B1B38)),
    (1.0, rgb(0x201830)),
];

const STARS: u32 = 760;
/// The pole they turn about, in shares of the window.
const POLE: [f32; 2] = [0.5, 0.31];
/// Degrees they turn in a second of the flight, those they have turned at its
/// start, and the most they turn.
const TURN: f32 = 0.22;
const TURNED: f32 = 7.0;
const MOST_TURNED: f32 = 78.0;
const TICKS_A_SECOND: f32 = 60.0;
/// The moon's radius, in pixels of a print as wide as the frame.
const MOON: f32 = 46.0;

/// The night of a flight that took `ticks`, as large as the window.
pub fn photographed(glass: &Glass, moon: &Surface, ticks: usize) -> Surface {
    let mut night = Surface::filled(
        glass.area().w as usize,
        glass.area().h as usize,
        BLACK,
    );
    draw_sky(&mut night, glass.scale());
    let turned = (TURNED + TURN * ticks as f32 / TICKS_A_SECOND)
        .min(MOST_TURNED)
        .to_radians();
    draw_stars(&mut night, turned, glass.scale());
    draw_moon(&mut night, glass, moon);
    night
}

fn draw_sky(night: &mut Surface, scale: f32) {
    let (columns, rows) = (night.width(), night.height());
    // The Milky Way: puffs of light scattered along a slope across the window.
    let mut clouds =
        Soft::new(columns, rows, (8.0 * scale).round() as usize, 11);
    for n in 0..420 {
        let along = chance(n, 11) * 1.3 - 0.15;
        let astray =
            (chance(n, 12) + chance(n, 13) + chance(n, 14) - 1.5) * 0.42;
        clouds.catch([
            (along + astray * 0.35) * columns as f32,
            (0.86 - 0.72 * along + astray) * rows as f32,
        ]);
    }
    for (y, row) in night.rows_mut().enumerate() {
        let down = y as f32 / rows as f32;
        let next = SKY
            .iter()
            .position(|(from, _)| *from > down)
            .unwrap_or(SKY.len() - 1);
        let ((from, upper), (to, lower)) = (SKY[next - 1], SKY[next]);
        let sky =
            mix(upper, lower, ((down - from) / (to - from) * 255.0) as u32);
        for ((x, pixel), cloud) in row.iter_mut().enumerate().zip(clouds.row(y))
        {
            // A little noise keeps the soft slopes of light from showing steps.
            let cloud = cloud * 7.0 + chance((y * columns + x) as u32, 1) * 6.0;
            *pixel = lit(sky, scaled(rgb(0x5A6CC8), cloud.min(120.0) as u32));
        }
    }
}

/// Every star is an arc about the pole.
fn draw_stars(night: &mut Surface, turned: f32, scale: f32) {
    let pole =
        [POLE[0] * night.width() as f32, POLE[1] * night.height() as f32];
    let reach = night.width().max(night.height()) as f32;
    for star in 0..STARS {
        let far = chance(star, 2).sqrt() * reach;
        let from = chance(star, 3) * std::f32::consts::TAU;
        let bright =
            26.0 + 40.0 * chance(star, 4) + 190.0 * chance(star, 5).powi(7);
        let colour = match (chance(star, 6) * 10.0) as u32 {
            0 => rgb(0xFFD9A0),
            1 => rgb(0xFFB49A),
            2..=5 => rgb(0xF4F6FF),
            _ => rgb(0xA4CCFF),
        };
        let light =
            scaled(colour, (bright * 0.8 / scale.max(1.0).sqrt()) as u32);
        let steps = (far * turned).ceil().max(1.0);
        for step in 0..=steps as usize {
            let angle = from + turned * step as f32 / steps;
            fall(
                night,
                [pole[0] + far * angle.cos(), pole[1] + far * angle.sin()],
                light,
            );
        }
    }
}

/// The moon, where the gold ring hangs.
fn draw_moon(night: &mut Surface, glass: &Glass, moon: &Surface) {
    let Some((pane, [across, down])) =
        glass.seen(GOLD_RING.map(|side| side as f32))
    else {
        return;
    };
    let middle = [(glass.pane(pane).x - glass.area().x) as f32 + across, down];
    let radius = MOON * glass.scale();
    for (reach, light) in [(3.4, 70), (1.7, 90)] {
        let halo = glow((radius * reach) as usize);
        let [left, top] =
            middle.map(|side| side as i32 - halo.width() as i32 / 2);
        night.stamp(&halo, left, top, Stamp::LIGHT.tinted(0x8FB4FF, light));
    }
    let moon = moon.resized((radius * 2.0) as usize, (radius * 2.0) as usize);
    let [left, top] = middle.map(|side| (side - radius) as i32);
    night.stamp(&moon, left, top, Stamp::OVER);
}

/// A point of light that falls between pixels lights all four of them.
fn fall(night: &mut Surface, [x, y]: [f32; 2], light: Pixel) {
    let (left, top) = (x.floor(), y.floor());
    for (row, down) in [(top, 1.0 - (y - top)), (top + 1.0, y - top)] {
        for (column, across) in
            [(left, 1.0 - (x - left)), (left + 1.0, x - left)]
        {
            if (0.0..night.width() as f32).contains(&column)
                && (0.0..night.height() as f32).contains(&row)
            {
                let pixel = &mut night.row_mut(row as usize)[column as usize];
                *pixel =
                    lit(*pixel, scaled(light, (down * across * 255.0) as u32));
            }
        }
    }
}
