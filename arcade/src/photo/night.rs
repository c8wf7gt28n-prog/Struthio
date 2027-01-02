//! The night behind the tower: stars drawn out into arcs by the long exposure,
//! the Milky Way, and the moon.
use super::glass::Glass;
use super::soft::Soft;
use crate::gfx::colour::{dimmed, lit, mix, of_255, rgb, scaled};
use crate::gfx::{Pixel, Point, Stamp, Surface, chance, soft_light};
use crate::sim::rules::TICKS_PER_SECOND;
use crate::sim::tower::GOLD_RING;
use std::f32::consts::TAU;

/// The sky from the top of the window to its foot.
const SKY: [(f32, Pixel); 4] = [
    (0.0, rgb(0x05061A)),
    (0.45, rgb(0x060F2A)),
    (0.82, rgb(0x0B1B38)),
    (1.0, rgb(0x201830)),
];
/// The Milky Way is so many puffs of light in this colour. They are caught in
/// cells of this size, in pixels of a print as wide as the frame, and each
/// reaches so many of them.
const PUFFS: u32 = 420;
const MILKY_WAY: Pixel = rgb(0x5A6CC8);
const PUFF_CELL: f32 = 8.0;
const PUFF_REACH: i32 = 11;

const STARS: u32 = 760;
/// The pole they turn about, in shares of the window.
const POLE: Point = [0.5, 0.31];
/// Degrees they have turned when a flight begins, those they turn in a second
/// of it, and the most they turn.
const LEAST_TURN: f32 = 7.0;
const TURN_IN_A_SECOND: f32 = 0.22;
const MOST_TURN: f32 = 78.0;
/// The moon's radius, in pixels of a print as wide as the frame.
const MOON_RADIUS: f32 = 46.0;
const MOONLIGHT: u32 = 0x8FB4FF;

/// The night of a flight that took `ticks`, as large as the window.
pub fn photographed(glass: &Glass, moon: &Surface, ticks: usize) -> Surface {
    let mut night = Surface::new(glass.area.w as usize, glass.area.h as usize);
    draw_sky(&mut night, glass.scale);
    let seconds = ticks as f32 / TICKS_PER_SECOND as f32;
    let turned = (LEAST_TURN + TURN_IN_A_SECOND * seconds).min(MOST_TURN);
    draw_stars(&mut night, turned.to_radians(), glass.scale);
    draw_moon(&mut night, glass, moon);
    night
}

fn draw_sky(night: &mut Surface, scale: f32) {
    let (columns, rows) = (night.width(), night.height());
    let milky_way = milky_way(columns, rows, scale);
    for (y, row) in night.rows_mut().enumerate() {
        let down = y as f32 / rows as f32;
        let pair = SKY
            .windows(2)
            .find(|pair| down <= pair[1].0)
            .expect("the sky goes down to the foot");
        let ((from, upper), (to, lower)) = (pair[0], pair[1]);
        let sky = mix(upper, lower, of_255((down - from) / (to - from)));
        for ((x, pixel), light) in
            row.iter_mut().enumerate().zip(milky_way.row(y))
        {
            // A little noise keeps the soft slopes of light from showing steps.
            let noise = chance((y * columns + x) as u32, 1);
            let light = (light * 7.0 + noise * 6.0).min(120.0);
            *pixel = lit(sky, scaled(MILKY_WAY, light as u32));
        }
    }
}

/// Puffs of light along a slope, from a little beyond the lower left of the
/// window to a little beyond its upper right. Three throws of the dice together
/// are seldom far from their middle, so the puffs crowd along it.
fn milky_way(columns: usize, rows: usize, scale: f32) -> Soft {
    let cell = (PUFF_CELL * scale).round() as usize;
    let mut light = Soft::new(columns, rows, cell, PUFF_REACH);
    for puff in 0..PUFFS {
        let along = chance(puff, 11) * 1.3 - 0.15;
        let dice = [12, 13, 14].map(|salt| chance(puff, salt) - 0.5);
        let astray = dice.iter().sum::<f32>() * 0.42;
        light.catch([
            (along + astray * 0.35) * columns as f32,
            (0.86 - 0.72 * along + astray) * rows as f32,
        ]);
    }
    light
}

/// Every star is an arc about the pole.
fn draw_stars(night: &mut Surface, turned: f32, scale: f32) {
    let (wide, high) = (night.width() as f32, night.height() as f32);
    let pole = [POLE[0] * wide, POLE[1] * high];
    for star in 0..STARS {
        let far = chance(star, 2).sqrt() * wide.max(high);
        let from = chance(star, 3) * TAU;
        // Most are faint, and a few are bright.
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
        let steps = (far * turned).ceil();
        for step in 0..=steps as usize {
            let angle = from + turned * step as f32 / steps;
            let at = [pole[0] + far * angle.cos(), pole[1] + far * angle.sin()];
            fall(night, at, light);
        }
    }
}

/// A point of light that falls between pixels lights all four of them.
fn fall(night: &mut Surface, [x, y]: Point, light: Pixel) {
    let (left, top) = (x.floor(), y.floor());
    for (row, down) in [(top, 1.0 - (y - top)), (top + 1.0, y - top)] {
        for (column, across) in
            [(left, 1.0 - (x - left)), (left + 1.0, x - left)]
        {
            if night.bounds().contains(column as i32, row as i32) {
                let pixel = &mut night.row_mut(row as usize)[column as usize];
                *pixel = lit(*pixel, dimmed(light, down * across));
            }
        }
    }
}

/// The moon, where the gold ring hangs.
fn draw_moon(night: &mut Surface, glass: &Glass, moon: &Surface) {
    let (pane, [across, down]) = glass
        .seen(GOLD_RING.map(|side| side as f32))
        .expect("the gold ring hangs in the tower");
    let middle = [(glass.panes[pane].x - glass.area.x) as f32 + across, down];
    let radius = MOON_RADIUS * glass.scale;
    for (reach, light) in [(3.4, 70), (1.7, 90)] {
        night.stamp_centred(
            &soft_light((radius * reach) as usize),
            (middle[0] as i32, middle[1] as i32),
            Stamp::LIGHT.tinted(MOONLIGHT, light),
        );
    }
    let moon = moon.resized((radius * 2.0) as usize, (radius * 2.0) as usize);
    let [left, top] = middle.map(|side| (side - radius) as i32);
    night.stamp(&moon, (left, top), Stamp::OVER);
}
