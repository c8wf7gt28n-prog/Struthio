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
use crate::gfx::{Pixel, Surface, ease};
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
    /// The light of its cyan cores.
    pub glow: Glow,
    /// The light of its lava where the heat in it is greatest, and of what that
    /// lights around it.
    pub lava: Glow,
    /// Columns of the picture to the left of the lip: paint that overhangs.
    pub overhang: usize,
}

/// What a pixel of an island is: its paint, the light it gives off as a core,
/// and as lava at its hottest.
struct Baked {
    paint: Pixel,
    core: Pixel,
    heat: Pixel,
}

/// The colour of lava at its hottest, for each part of red in its paint: the
/// red burns to orange and yellow.
const HEAT: [f32; 3] = [1.0, 0.66, 0.2];
/// Lava lights what is around it, as far as this in pixels of the frame...
const LAVA_LIGHTS: usize = 5;
/// ...with this much of its own light, of 1.
const LAVA_LIGHT: f32 = 0.5;
/// Light fainter than this in every colour, of 255, is none.
const FAINTEST_LIGHT: u32 = 6;

/// Sums of red, green and blue, each weighed by its alpha, and of alpha.
type Colour = [f32; 4];

/// The sheet pixels (or rows) under one pixel (or row) of a picture, each with
/// the share of it that it covers.
type Footprint = Vec<(usize, f32)>;

/// Bakes `master` so that its lip, the columns `lip`, is `cut.width` frame
/// pixels wide. The whole master is kept: what is painted outside the lip
/// becomes the picture's overhang.
pub(super) fn bake(
    sheet: &Surface,
    master: &Master,
    lip: Range<usize>,
    cut: Cut,
    mirror: bool,
    look: Look,
) -> Bake {
    let step = lip.len() as f64 / cut.width as f64;
    let before = (lip.start as f64 / step).ceil() as usize;
    let after = ((master.width - lip.end) as f64 / step).ceil() as usize;
    let width = before + cut.width + after;
    let columns = footprints(
        lip.start as f64 - before as f64 * step,
        step,
        width,
        master.width,
    );
    let rows = [
        (0..master.cap_top, cut.decoration),
        (master.cap_top..master.cap_top + CAP_ROWS, cut.cap),
        (master.cap_top + CAP_ROWS..master.height, cut.body),
    ]
    .map(|(band, count)| {
        footprints(
            band.start as f64,
            band.len() as f64 / count as f64,
            count,
            band.end,
        )
    })
    .concat();

    let narrowed = narrow(sheet, master, &columns);
    let [mut picture, mut cores, mut heat] =
        [(); 3].map(|()| Surface::new(width, rows.len()));
    let mut colours = vec![[0.0; 4]; width];
    for (y, row) in rows.iter().enumerate() {
        colours.fill([0.0; 4]);
        for &(source, share) in row {
            colours
                .iter_mut()
                .zip(&narrowed[source * width..])
                .for_each(|(sum, colour)| add(sum, *colour, share));
        }
        for (x, &colour) in colours.iter().enumerate() {
            let baked = finish(colour, look);
            let x = if mirror { width - 1 - x } else { x };
            picture.row_mut(y)[x] = baked.paint;
            cores.row_mut(y)[x] = baked.core;
            heat.row_mut(y)[x] = baked.heat;
        }
    }
    let overhang = if mirror { after } else { before };
    let lip = overhang..overhang + cut.width;
    picture.row_mut(cut.decoration)[lip.clone()].fill(LIP_GOLD);
    for light in [&mut cores, &mut heat] {
        light.row_mut(cut.decoration)[lip.clone()].fill(CLEAR);
    }
    Bake {
        picture,
        glow: Glow::of(&cores),
        lava: Glow::of(&shining(&heat)),
        overhang,
    }
}

/// The light of lava and of what it lights around it: its own, and a share of
/// it spread over its neighbourhood.
fn shining(heat: &Surface) -> Surface {
    let spread = spread(&spread(heat, false), true);
    let mut shining = Surface::new(heat.width(), heat.height());
    for ((shining, own), spread) in
        shining.pixels_mut().iter_mut().zip(heat.pixels()).zip(spread.pixels())
    {
        let (own, spread) = (unpack(*own), unpack(*spread));
        let light = [0, 1, 2].map(|part| {
            (f32::from(own[part]) + f32::from(spread[part]) * LAVA_LIGHT) as u32
        });
        if light.iter().any(|part| *part >= FAINTEST_LIGHT) {
            let [red, green, blue] = light.map(|part| part.min(255) as u8);
            *shining = pack(red, green, blue, 0);
        }
    }
    shining
}

/// Every pixel's light averaged with that of its neighbours as far as lava
/// lights: along its row, or `down` its column.
fn spread(light: &Surface, down: bool) -> Surface {
    let (lines, length) = if down {
        (light.width(), light.height())
    } else {
        (light.height(), light.width())
    };
    let place = |line: usize, along: usize| {
        if down { (line, along) } else { (along, line) }
    };
    let mut spread = Surface::new(light.width(), light.height());
    // The light of a line from its start up to each of its pixels: the light of
    // any stretch is two of these apart.
    let mut so_far = vec![[0u32; 3]; length + 1];
    for line in 0..lines {
        for along in 0..length {
            let (x, y) = place(line, along);
            let colour = unpack(light.at(x, y));
            so_far[along + 1] = [0, 1, 2]
                .map(|part| so_far[along][part] + u32::from(colour[part]));
        }
        for along in 0..length {
            let (from, to) = (
                along.saturating_sub(LAVA_LIGHTS),
                (along + LAVA_LIGHTS + 1).min(length),
            );
            let near =
                [0, 1, 2].map(|part| so_far[to][part] - so_far[from][part]);
            let [red, green, blue] =
                near.map(|sum| (sum / (2 * LAVA_LIGHTS as u32 + 1)) as u8);
            let (x, y) = place(line, along);
            spread.row_mut(y)[x] = pack(red, green, blue, 0);
        }
    }
    spread
}

/// The footprints of `count` pixels in a row, the first starting at `start`
/// and each `step` long, on a line of source pixels that ends at `limit`.
/// Whatever part of a footprint lies off the line is counted as empty.
fn footprints(
    start: f64,
    step: f64,
    count: usize,
    limit: usize,
) -> Vec<Footprint> {
    /// A sliver thinner than this is rounding, not paint.
    const SLIVER: f64 = 1e-6;
    (0..count)
        .map(|pixel| {
            let from = (start + pixel as f64 * step).max(0.0);
            let to = (start + (pixel + 1) as f64 * step).min(limit as f64);
            (from.floor() as usize..to.ceil().max(0.0) as usize)
                .map(|source| {
                    (
                        source,
                        (to.min(source as f64 + 1.0) - from.max(source as f64))
                            / step,
                    )
                })
                .filter(|&(_, share)| share > SLIVER)
                .map(|(source, share)| (source, share as f32))
                .collect()
        })
        .collect()
}

/// Every row of the master brought to the picture's width.
fn narrow(
    sheet: &Surface,
    master: &Master,
    columns: &[Footprint],
) -> Vec<Colour> {
    let mut narrowed = Vec::with_capacity(master.height * columns.len());
    for y in 0..master.height {
        let row =
            &sheet.row(master.top + y)[master.left..master.left + master.width];
        narrowed.extend(columns.iter().map(|column| {
            let mut colour = [0.0; 4];
            for &(source, share) in
                column.iter().filter(|(source, _)| row[*source] != CLEAR)
            {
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
    [painted(red), painted(green), painted(blue), alpha]
        .map(|value| value as f32)
}

fn add(sum: &mut Colour, colour: Colour, share: f32) {
    for (channel, value) in sum.iter_mut().zip(colour) {
        *channel += value * share;
    }
}

/// An averaged colour as the game shows it: the pixel of the island's picture,
/// and the light that pixel gives off.
fn finish(colour: Colour, look: Look) -> Baked {
    let alpha = rounded(colour[3]);
    if alpha < FAINTEST_ALPHA {
        return Baked { paint: CLEAR, core: CLEAR, heat: CLEAR };
    }
    let alpha = if alpha >= SOLID_ALPHA { 255.0 } else { alpha };
    // The old game kept its bakes in whole bytes before it coloured them, and
    // the palette is steep enough for the rounding to show.
    let painted = [0, 1, 2]
        .map(|channel| rounded(colour[channel] / colour[3]).min(255.0) / 255.0);
    let worn = look.of(island_palette(painted, look));
    let byte = |value: f32| rounded(value * alpha) as u8;
    let light = |[red, green, blue]: [f32; 3]| {
        pack(byte(red), byte(green), byte(blue), 0)
    };
    Baked {
        paint: pack(byte(worn[0]), byte(worn[1]), byte(worn[2]), alpha as u8),
        core: light(worn.map(|part| part * core(painted))),
        heat: if is_lava(painted) {
            light(HEAT.map(|part| part * worn[0]))
        } else {
            CLEAR
        },
    }
}

/// The nearest whole number to one that is not below nothing. Browsers do this
/// in one step, and `f32::round` in many.
fn rounded(value: f32) -> f32 {
    (value + 0.5).floor()
}

/// The hue, in degrees, the crimson tips are turned to: the old game's red, or
/// the one on the box.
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
    let hue = if brightest == red {
        (green - blue) / spread * 60.0
    } else {
        ((blue - red) / spread + 2.0) * 60.0
    };
    let saturation = spread / brightest;
    let lit = ease(0.10, 0.20, brightest);
    let crimson = ease(-48.0, -32.0, hue)
        * (1.0 - ease(20.0, 32.0, hue))
        * ease(0.28, 0.45, saturation)
        * lit;
    let lemon = ease(34.0, 42.0, hue)
        * (1.0 - ease(66.0, 76.0, hue))
        * ease(0.25, 0.40, saturation)
        * lit;
    let hue = hue + (tip_hue(look) - hue) * crimson - GOLD_TURN * lemon;
    let saturation = saturation * (1.0 - RED_SOFTENING * crimson);
    [5.0, 3.0, 1.0].map(|offset| {
        let sector = (offset + (hue + 360.0) / 60.0) % 6.0;
        brightest
            - brightest * saturation * sector.min(4.0 - sector).clamp(0.0, 1.0)
    })
}

/// Whether a painted colour is the red of lava.
fn is_lava([red, green, blue]: [f32; 3]) -> bool {
    red > 0.55 && green < 0.40 && red > blue * 1.4
}

/// How much of a painted colour burns as a core does, 0 to 1: by how cyan it
/// is.
fn core([red, green, blue]: [f32; 3]) -> f32 {
    if blue >= 0.6 {
        ((green.min(blue) - red - 0.15) / 0.35).clamp(0.0, 1.0)
    } else {
        0.0
    }
}
