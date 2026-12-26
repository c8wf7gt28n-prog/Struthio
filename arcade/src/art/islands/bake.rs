//! Baking: a master from the sheet resampled, once, to the size its island is
//! drawn at, and given the colours the islands wear in the game.
//!
//! Every pixel of a bake is the average of the paint under it, so a master
//! drawn a little smaller or larger than it was painted stays smooth, and the
//! averaging is done on colour already multiplied by its alpha, so nothing
//! from the empty sheet around a master leaks into its edges.
use super::glow::Glow;
use super::sheet::{CAP_ROWS, Master};
use crate::art::look::Look;
use crate::gfx::surface::{CLEAR, opaque, pack, unpack};
use crate::gfx::{Pixel, Surface};
use std::ops::Range;

/// The thin bright line along the lip of every standing island.
pub(super) const LIP_GOLD: Pixel = opaque(0xf5, 0xe5, 0xc1);

/// A pixel fainter than this is left out: it would be a ghost at the edge.
const FAINTEST_ALPHA: f32 = 2.0;
/// A pixel at least this solid is made wholly solid. The sheet is squeezed
/// hard and its solid paint comes back a few steps short of solid; the old
/// game let a hundredth of the sky show through its islands. Rock is rock,
/// and a solid pixel is the quickest kind to draw.
const SOLID_ALPHA: f32 = 240.0;

/// How an island's picture is cut, in frame pixels: `width` across the lip,
/// and from the top down the rows of decoration, of cap and of body.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Cut {
    pub width: usize,
    pub decoration: usize,
    pub cap: usize,
    pub body: usize,
}

/// A master baked for one island.
pub(super) struct Bake {
    pub picture: Surface,
    pub glow: Glow,
    /// Columns of the picture to the left of the lip: paint that overhangs.
    pub overhang: usize,
}

/// Sums of red, green and blue, each weighed by its alpha, and of alpha.
type Colour = [f32; 4];

/// The sheet pixels (or rows) under one pixel (or row) of a picture, each with
/// the share of it that it covers.
type Footprint = Vec<(usize, f32)>;

/// Bakes `master` so that its lip, the columns `lip`, is `cut.width` frame
/// pixels wide. The whole master is kept: what is painted outside the lip
/// becomes the picture's overhang.
pub(super) fn bake(sheet: &Surface, master: &Master, lip: Range<usize>, cut: Cut, mirror: bool, look: Look) -> Bake {
    let step = lip.len() as f64 / cut.width as f64;
    let before = (lip.start as f64 / step).ceil() as usize;
    let after = ((master.width - lip.end) as f64 / step).ceil() as usize;
    let width = before + cut.width + after;
    let columns = footprints(lip.start as f64 - before as f64 * step, step, width, master.width);
    let rows = [
        (0..master.cap_top, cut.decoration),
        (master.cap_top..master.cap_top + CAP_ROWS, cut.cap),
        (master.cap_top + CAP_ROWS..master.height, cut.body),
    ]
    .map(|(band, count)| footprints(band.start as f64, band.len() as f64 / count as f64, count, band.end))
    .concat();

    let narrowed = narrow(sheet, master, &columns);
    let mut picture = Surface::new(width, rows.len());
    let mut light = Surface::new(width, rows.len());
    let mut colours = vec![[0.0; 4]; width];
    for (y, row) in rows.iter().enumerate() {
        colours.fill([0.0; 4]);
        for &(source, share) in row {
            colours.iter_mut().zip(&narrowed[source * width..]).for_each(|(sum, colour)| add(sum, *colour, share));
        }
        for (x, &colour) in colours.iter().enumerate() {
            let (painted, lit) = finish(colour, look);
            let x = if mirror { width - 1 - x } else { x };
            picture.row_mut(y)[x] = painted;
            light.row_mut(y)[x] = lit;
        }
    }
    let overhang = if mirror { after } else { before };
    let lip = overhang..overhang + cut.width;
    picture.row_mut(cut.decoration)[lip.clone()].fill(LIP_GOLD);
    light.row_mut(cut.decoration)[lip].fill(CLEAR);
    Bake { picture, glow: Glow::of(&light), overhang }
}

/// The footprints of `count` pixels in a row, the first starting at `start`
/// and each `step` long, on a line of source pixels that ends at `limit`.
/// Whatever part of a footprint lies off the line is counted as empty.
fn footprints(start: f64, step: f64, count: usize, limit: usize) -> Vec<Footprint> {
    /// A sliver thinner than this is rounding, not paint.
    const SLIVER: f64 = 1e-6;
    (0..count)
        .map(|pixel| {
            let from = (start + pixel as f64 * step).max(0.0);
            let to = (start + (pixel + 1) as f64 * step).min(limit as f64);
            (from.floor() as usize..to.ceil().max(0.0) as usize)
                .map(|source| (source, (to.min(source as f64 + 1.0) - from.max(source as f64)) / step))
                .filter(|&(_, share)| share > SLIVER)
                .map(|(source, share)| (source, share as f32))
                .collect()
        })
        .collect()
}

/// Every row of the master brought to the picture's width.
fn narrow(sheet: &Surface, master: &Master, columns: &[Footprint]) -> Vec<Colour> {
    let mut narrowed = Vec::with_capacity(master.height * columns.len());
    for y in 0..master.height {
        let row = &sheet.row(master.top + y)[master.left..master.left + master.width];
        narrowed.extend(columns.iter().map(|column| {
            let mut colour = [0.0; 4];
            for &(source, share) in column.iter().filter(|(source, _)| row[*source] != CLEAR) {
                add(&mut colour, weighed(row[source]), share);
            }
            colour
        }));
    }
    narrowed
}

/// A sheet pixel ready to be averaged: its colour divided back out of its
/// alpha, to the nearest byte, then weighed by the alpha. The old game read
/// the sheet back from a canvas, which rounds the same way, before it baked;
/// reading it so keeps every island the exact colour it was.
fn weighed(pixel: Pixel) -> Colour {
    let [red, green, blue, alpha] = unpack(pixel).map(u32::from);
    let painted = |channel: u32| match alpha {
        0 => 0,
        255 => channel * 255,
        _ => ((channel * 255 + alpha / 2) / alpha).min(255) * alpha,
    };
    [painted(red), painted(green), painted(blue), alpha].map(|value| value as f32)
}

fn add(sum: &mut Colour, colour: Colour, share: f32) {
    for (channel, value) in sum.iter_mut().zip(colour) {
        *channel += value * share;
    }
}

/// An averaged colour as the game shows it: the pixel of the island's picture,
/// and the light that pixel gives off when the island glows.
fn finish(colour: Colour, look: Look) -> (Pixel, Pixel) {
    let alpha = rounded(colour[3]);
    if alpha < FAINTEST_ALPHA {
        return (CLEAR, CLEAR);
    }
    let alpha = if alpha >= SOLID_ALPHA { 255.0 } else { alpha };
    // The old game kept its bakes in whole bytes before it coloured them, and
    // the palette is steep enough for the rounding to show.
    let painted = [0, 1, 2].map(|channel| rounded(colour[channel] / colour[3]).min(255.0) / 255.0);
    let worn = look.of(island_palette(painted, look));
    let burning = burning(painted);
    let byte = |value: f32| rounded(value * alpha) as u8;
    (
        pack(byte(worn[0]), byte(worn[1]), byte(worn[2]), alpha as u8),
        pack(byte(worn[0] * burning), byte(worn[1] * burning), byte(worn[2] * burning), 0),
    )
}

/// The nearest whole number to one that is not below nothing. Browsers do this in one step, and `f32::round` in many.
fn rounded(value: f32) -> f32 {
    (value + 0.5).floor()
}

/// The hue, in degrees, the crimson tips are turned to: the old game's red, or the one on the box.
const fn tip_hue(look: Look) -> f32 {
    match look {
        Look::Painted => 18.0,
        Look::Shown => 4.0,
    }
}
/// How much of their saturation the crimson tips give up.
const RED_SOFTENING: f32 = 0.14;
/// How far, in degrees, the lemon caps are turned toward gold.
const GOLD_TURN: f32 = 8.0;

/// The colours the islands wear: the sheet's crimson tips become the game's
/// own red and its lemon-yellow caps lean toward gold. Blues are untouched.
fn island_palette([red, green, blue]: [f32; 3], look: Look) -> [f32; 3] {
    let brightest = red.max(green).max(blue);
    let spread = brightest - red.min(green).min(blue);
    if spread < 0.0001 || (brightest != red && brightest != green) {
        return [red, green, blue];
    }
    let hue = if brightest == red { (green - blue) / spread * 60.0 } else { ((blue - red) / spread + 2.0) * 60.0 };
    let saturation = spread / brightest;
    let lit = smoothstep(0.10, 0.20, brightest);
    let crimson =
        smoothstep(-48.0, -32.0, hue) * (1.0 - smoothstep(20.0, 32.0, hue)) * smoothstep(0.28, 0.45, saturation) * lit;
    let lemon =
        smoothstep(34.0, 42.0, hue) * (1.0 - smoothstep(66.0, 76.0, hue)) * smoothstep(0.25, 0.40, saturation) * lit;
    let hue = hue + (tip_hue(look) - hue) * crimson - GOLD_TURN * lemon;
    let saturation = saturation * (1.0 - RED_SOFTENING * crimson);
    [5.0, 3.0, 1.0].map(|offset| {
        let sector = (offset + (hue + 360.0) / 60.0) % 6.0;
        brightest - brightest * saturation * sector.min(4.0 - sector).clamp(0.0, 1.0)
    })
}

/// How much of a painted colour burns, 0 to 1: all of a red fissure, and the
/// cyan cores by how cyan they are.
fn burning([red, green, blue]: [f32; 3]) -> f32 {
    let fissure = red > 0.55 && green < 0.40 && red > blue * 1.4;
    let core = if blue >= 0.6 { ((green.min(blue) - red - 0.15) / 0.35).clamp(0.0, 1.0) } else { 0.0 };
    if fissure { 1.0 } else { core }
}

fn smoothstep(from: f32, to: f32, value: f32) -> f32 {
    let along = ((value - from) / (to - from)).clamp(0.0, 1.0);
    along * along * (3.0 - 2.0 * along)
}
