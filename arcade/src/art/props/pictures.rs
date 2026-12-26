//! The painters of the egg and of the shimmer. Both are drawn in the old
//! game's pixels, three canvas pixels to each, which is the size they are shown.
use super::EggFrame;
use super::paint::*;
use crate::gfx::Surface;
use std::f64::consts::TAU;

/// Canvas pixels to each of the old game's pixels.
const SCALE: f64 = 3.0;
/// An egg's picture is this many pixels square.
pub const EGG_ACROSS: usize = 36;
/// A shimmer's picture is this many pixels square.
pub const SHIMMER_ACROSS: usize = 96;

/// The middle of the egg, in the old game's pixels of its cell.
const EGG: [f64; 2] = [6.0, 7.6];
/// The ground under the egg, about which a rocking egg tilts.
const EGG_FOOT: [f64; 2] = [6.0, 11.6];
/// How far a rocking egg tilts, in radians.
const EGG_TILT: f64 = 0.22;

/// A point of the egg, given from its middle.
const fn egg(x: f64, y: f64) -> [f64; 2] {
    [EGG[0] + x, EGG[1] + y]
}

/// The pen an egg is drawn with, tilted if the egg is.
fn pen_for(frame: EggFrame) -> Pen {
    let tilt = match frame {
        EggFrame::TiltLeft | EggFrame::RockLeft => -EGG_TILT,
        EggFrame::TiltRight | EggFrame::RockRight => EGG_TILT,
        _ => 0.0,
    };
    Pen::turned(SCALE, tilt, EGG_FOOT)
}

/// Where the middle of an egg's shell is in its picture.
pub fn middle_of_egg(frame: EggFrame) -> [f64; 2] {
    pen_for(frame).on_canvas(EGG)
}

/// An egg: an ivory shell flecked with the colours of the rings.
pub fn paint_egg(frame: EggFrame) -> Surface {
    let mut canvas = Canvas::new(EGG_ACROSS, EGG_ACROSS);
    let pen = pen_for(frame);
    let open = frame == EggFrame::Open;
    Pen::upright(SCALE).ellipse(&mut canvas, [6.0, 11.55], [3.6, 0.55], INK, 0.55);
    let shell = shell();
    let outline: Vec<[f64; 2]> = shell.iter().map(|&[x, y]| egg((x - EGG[0]) * 1.08, (y - EGG[1]) * 1.05)).collect();
    pen.polygon(&mut canvas, &outline, INK, 1.0);
    if open {
        hollow(&pen, &mut canvas);
        pen.polygon(&mut canvas, &broken_shell(&shell), IVORY, 1.0);
    } else {
        pen.polygon(&mut canvas, &shell, IVORY, 1.0);
    }
    let shade =
        [egg(1.6, -3.0), egg(3.4, -0.5), egg(3.1, 2.6), egg(1.2, 4.0), egg(-1.4, 4.0), egg(1.6, 2.4), egg(2.3, -0.4)];
    pen.polygon(&mut canvas, &shade, IVORY_DARK, 0.85);
    if !open {
        pen.ellipse(&mut canvas, egg(-1.25, -2.1), [0.8, 1.25], IVORY_LIGHT, 0.95);
    }
    flecks(&pen, &mut canvas, open);
    match frame {
        EggFrame::FirstCrack => first_crack(&pen, &mut canvas),
        EggFrame::SecondCrack | EggFrame::RockLeft | EggFrame::RockRight => second_crack(&pen, &mut canvas),
        EggFrame::Open => hatchling(&pen, &mut canvas),
        EggFrame::Whole | EggFrame::TiltLeft | EggFrame::TiltRight => {}
    }
    canvas.into_surface()
}

/// The outline of the shell: narrower towards its top.
fn shell() -> Vec<[f64; 2]> {
    const CORNERS: usize = 32;
    (0..CORNERS)
        .map(|corner| (corner as f64 / CORNERS as f64 * TAU).sin_cos())
        .map(|(sin, cos)| {
            let taper = if sin < 0.0 { 1.0 + sin * 0.16 } else { 1.0 };
            egg(cos * (3.45 * taper), sin * 4.05)
        })
        .collect()
}

/// The dark inside of an egg that has opened.
fn hollow(pen: &Pen, canvas: &mut Canvas) {
    pen.ellipse(canvas, egg(0.0, 0.2), [2.6, 2.1], VOID_DEEP, 1.0);
    let mouth = [
        egg(-2.4, -0.6),
        egg(-1.2, -2.6),
        egg(-0.5, -1.6),
        egg(0.5, -2.8),
        egg(1.3, -1.5),
        egg(2.4, -0.6),
        egg(2.2, 1.0),
        egg(-2.2, 1.0),
    ];
    pen.polygon(canvas, &mouth, VOID_DEEP, 1.0);
}

/// The lower half of the shell, its rim broken into teeth.
fn broken_shell(shell: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let angle = |point: &[f64; 2]| (point[1] - EGG[1]).atan2(point[0] - EGG[0]);
    let mut cup: Vec<[f64; 2]> = shell.iter().copied().filter(|point| point[1] > EGG[1] - 0.2).collect();
    cup.sort_by(|a, b| angle(a).total_cmp(&angle(b)));
    let teeth = [
        egg(-3.3, -0.2),
        egg(-2.0, -1.4),
        egg(-1.0, -0.5),
        egg(0.0, -1.6),
        egg(1.2, -0.4),
        egg(2.3, -1.3),
        egg(3.3, -0.2),
    ];
    cup.extend(teeth);
    cup
}

/// The flecks on the shell: where each is from the egg's middle, its colour and its radius.
const FLECKS: [([f64; 2], Colour, f64); 6] = [
    ([-1.6, 0.8], CYAN, 0.6),
    ([1.1, -1.2], GOLD, 0.5),
    ([0.4, 2.2], CYAN_LIGHT, 0.5),
    ([-0.4, -2.6], CYAN, 0.4),
    ([2.0, 1.0], CYAN_LIGHT, 0.38),
    ([-2.0, -0.6], CYAN_DARK, 0.34),
];

fn flecks(pen: &Pen, canvas: &mut Canvas, open: bool) {
    /// An open egg has lost the shell above this height, and its flecks with it.
    const BROKEN_ABOVE: f64 = -0.3;
    for ([x, y], colour, radius) in FLECKS {
        if !(open && y < BROKEN_ABOVE) {
            pen.ellipse(canvas, egg(x, y), [radius, radius], colour, 1.0);
        }
    }
}

/// The crack that runs down from the top of the shell.
const CRACK: [[f64; 2]; 4] = [egg(-0.4, -3.6), egg(0.4, -2.2), egg(-0.6, -1.1), egg(0.6, 0.3)];

fn strokes(pen: &Pen, canvas: &mut Canvas, path: &[[f64; 2]], width: f64, colour: Colour) {
    path.windows(2).for_each(|ends| pen.line(canvas, ends[0], ends[1], width, colour, 1.0));
}

fn first_crack(pen: &Pen, canvas: &mut Canvas) {
    strokes(pen, canvas, &CRACK, 0.42, INK);
}

/// The first crack, lit from inside, and two more branching from it.
fn second_crack(pen: &Pen, canvas: &mut Canvas) {
    first_crack(pen, canvas);
    strokes(pen, canvas, &CRACK, 0.16, CYAN_LIGHT);
    strokes(pen, canvas, &[egg(0.6, 0.3), egg(1.8, 1.0), egg(2.6, 0.4)], 0.36, INK);
    strokes(pen, canvas, &[egg(-0.6, -1.1), egg(-2.0, -0.3)], 0.34, INK);
}

/// What looks out of an open egg, and the cap of shell it has thrown off.
fn hatchling(pen: &Pen, canvas: &mut Canvas) {
    pen.ellipse(canvas, egg(0.0, -0.4), [1.9, 1.3], CYAN_DEEP, 1.0);
    pen.ellipse(canvas, egg(0.0, -0.2), [1.2, 0.8], CYAN_DARK, 0.8);
    pen.line(canvas, egg(-0.8, -0.4), egg(0.8, -0.4), 0.22, CYAN, 1.0);
    let cap = [egg(-2.6, -4.2), egg(-0.6, -5.2), egg(1.6, -4.6), egg(0.4, -3.6), egg(-0.8, -4.0)];
    pen.polygon(canvas, &cap, IVORY_LIGHT, 1.0);
}

/// The column of light a rider arrives in, at one of its four flickers:
/// broken bars of cyan, ticks to either side, and motes around it.
pub fn paint_shimmer(flicker: usize) -> Surface {
    let mut canvas = Canvas::new(SHIMMER_ACROSS, SHIMMER_ACROSS);
    let pen = Pen::upright(SCALE);
    bars(&pen, &mut canvas, flicker);
    ticks(&pen, &mut canvas, flicker);
    motes(&pen, &mut canvas, flicker);
    canvas.into_surface()
}

/// The column the shimmer stands on, in the old game's pixels of its cell.
const COLUMN: f64 = 15.0;

fn bars(pen: &Pen, canvas: &mut Canvas, flicker: usize) {
    /// Each bar of the column: its top and its height.
    const BARS: [[f64; 2]; 6] = [[1.0, 4.0], [6.0, 3.0], [11.0, 5.0], [18.0, 3.0], [23.0, 6.0], [30.0, 2.0]];
    for (bar, [top, height]) in BARS.into_iter().enumerate() {
        let lit = !(bar + flicker).is_multiple_of(4);
        let x = COLUMN + (((bar * 7 + flicker * 3) % 5) as f64 - 2.0) * 0.35;
        let (from, to) = ([x, top], [x, top + height]);
        if lit {
            pen.line(canvas, from, to, 1.5, CYAN_LIGHT, 0.95);
            pen.line(canvas, from, to, 3.6, CYAN, 0.22);
        } else {
            pen.line(canvas, from, to, 0.8, CYAN_DEEP, 0.7);
        }
    }
}

fn ticks(pen: &Pen, canvas: &mut Canvas, flicker: usize) {
    /// Each tick: its length, its height, and the side of the column it is on.
    const TICKS: [[f64; 3]; 4] = [[5.0, 8.0, -1.0], [9.0, 15.0, 1.0], [3.0, 22.0, -1.0], [7.0, 27.0, 1.0]];
    for (tick, [length, y, side]) in TICKS.into_iter().enumerate() {
        let beat = (tick + flicker) % 4;
        let reach = 1.5 + length * if beat == 0 { 0.5 } else { 1.0 };
        let colour = if beat == 1 { CHROME_LIGHT } else { CYAN_DARK };
        pen.line(canvas, [COLUMN + side * 1.5, y], [COLUMN + side * reach, y], 0.9, colour, 0.9);
    }
}

fn motes(pen: &Pen, canvas: &mut Canvas, flicker: usize) {
    for mote in 0..7 {
        let angle = mote as f64 * 2.39 + flicker as f64 * 0.7;
        let radius = (5 + (mote * 5 + flicker * 3) % 7) as f64;
        let colour = if mote % 3 == 0 { WHITE } else { CYAN_LIGHT };
        let centre = [COLUMN + angle.cos() * radius * 0.8, 16.0 + angle.sin() * radius * 1.4];
        pen.ellipse(canvas, centre, [0.45, 0.45], colour, 0.9);
    }
}
