//! The pictures on the HUD, in the pixel art of the game: three frame pixels to each of theirs.
use crate::gfx::colour::{BLACK, mix, rgb};
use crate::gfx::{Pixel, Rect, Surface};
use crate::ui::palette::{INK, NIGHT};
use crate::ui::pixel_art::painted;

/// Frame pixels to a pixel of the art.
pub const SCALE: i32 = 3;

/// Gold from its brightest light to its deepest shade.
pub const GOLDS: [Pixel; 5] = [rgb(0xFFF6C4), rgb(0xFFDC64), rgb(0xF2A92C), rgb(0xB86F14), rgb(0x6A3A08)];
/// The same gold, ablaze.
const BLAZING: [Pixel; 5] = [rgb(0xFFFFFF), rgb(0xFFF6C4), rgb(0xFFDC64), rgb(0xFFAE3A), rgb(0xE2702A)];
pub const CYANS: [Pixel; 5] = [rgb(0xF2FFFF), rgb(0x9CF6FF), rgb(0x40D6E8), rgb(0x168CB4), rgb(0x0B4A70)];
const DARK_CYANS: [Pixel; 5] = [rgb(0x31507A), rgb(0x24406A), rgb(0x1A3054), rgb(0x12223E), rgb(0x0B162A)];

/// The rider's helmet with its plume, for the lives that are left.
const HELMET: [&str; 13] = [
    "    RRRR      ",
    "  RRRRRRR     ",
    " RRRrrRYYYY   ",
    "RRrr rYYGGGG  ",
    "Rr   rYGGGGGG ",
    "r    YYGGGGGGg",
    "     YGGGGGGGg",
    "     Ykkkkkkkk",
    "     GGGGGGGg ",
    "     GGgGkGkg ",
    "     gGgGGGg  ",
    "     gGGGkg   ",
    "    ggggggg   ",
];

/// Two lances crossed, for the rivals unseated.
const LANCES: [&str; 12] = [
    "W           W",
    "WW         WW",
    " Ws       sW ",
    "  Gg     gG  ",
    "   Gg   gG   ",
    "    Gg gG    ",
    "     GgG     ",
    "    gG Gg    ",
    " rRgG   GgRr ",
    "  RG     GR  ",
    " Gg       gG ",
    "Gg         gG",
];

const CROWN: [&str; 7] =
    ["Y    Y    Y", "Y   YYY   Y", "YY YYGYY YY", "YGYYGGGYYGY", "YGGGGGGGGGg", "GGRGGCGGRGg", "ggggggggggg"];

fn colour_of(ink: u8) -> Pixel {
    match ink {
        b'Y' => GOLDS[0],
        b'G' => GOLDS[2],
        b'g' => GOLDS[3],
        b'R' => rgb(0xF0382C),
        b'r' => rgb(0x9A1420),
        b'W' => rgb(0xF4F7FF),
        b's' => rgb(0x9FB0CC),
        b'C' => CYANS[2],
        _ => INK,
    }
}

pub fn helmet() -> Surface {
    painted(&HELMET, SCALE, colour_of)
}

pub fn lances() -> Surface {
    painted(&LANCES, SCALE, colour_of)
}

pub fn crown() -> Surface {
    painted(&CROWN, 2, colour_of)
}

/// The medallion's side and the radius its gems sit at, in pixels of the art.
pub const MEDALLION_SIDE: i32 = 45;
pub const GEMS_AT: f32 = 18.0;
/// The side of a gem.
pub const GEM_SIDE: i32 = 11;
/// The medallion's band runs between these radii, and is outlined on both sides.
const BAND: (f32, f32) = (14.4, 21.4);
const OUTLINE: f32 = 1.1;

/// The gold ring of the round with night inside it; `ablaze` once the ring itself hangs at the moon.
pub fn medallion(ablaze: bool) -> Surface {
    let golds = if ablaze { &BLAZING } else { &GOLDS };
    round_picture(MEDALLION_SIDE, |x, y, radius| {
        let (inner, outer) = BAND;
        if radius > outer + OUTLINE {
            None
        } else if radius > outer || (inner - OUTLINE..inner).contains(&radius) {
            Some(INK)
        } else if radius >= inner {
            Some(band_tone(golds, x, y, radius, BAND))
        } else {
            // The night inside, a little lighter towards its foot, as the sky over the grid.
            let down = ((y / inner + 1.0) * 127.0) as u32;
            Some(mix(mix(BLACK, NIGHT, 200), rgb(if ablaze { 0x5A3208 } else { 0x16305C }), down * 3 / 5))
        }
    })
}

/// A ring to take, as a gem in the medallion's band: lit once it is taken, an empty setting until then.
pub fn gem(lit: bool) -> Surface {
    let band = (1.7, 4.2);
    round_picture(GEM_SIDE, |x, y, radius| {
        if radius > band.1 + OUTLINE {
            None
        } else if radius > band.1 || radius < band.0 {
            Some(INK)
        } else {
            Some(band_tone(if lit { &CYANS } else { &DARK_CYANS }, x, y, radius, band))
        }
    })
}

/// The tone of a point on a round band that is lit from the upper left, as a ring of metal is.
fn band_tone(tones: &[Pixel; 5], x: f32, y: f32, radius: f32, (inner, outer): (f32, f32)) -> Pixel {
    let half = (outer - inner) / 2.0;
    let lean = ((radius - inner - half) / half).clamp(-1.0, 1.0);
    let towards_the_light = -(0.55 * x + 0.83 * y) / radius.max(0.1);
    let light = towards_the_light * lean * 0.9 + (1.0 - lean * lean).sqrt() * 0.35;
    tones[(2.4 - light * 2.6).round().clamp(0.0, 4.0) as usize]
}

/// A square picture of the art, painted by where each pixel lies from its middle and how far.
fn round_picture(side: i32, paint: impl Fn(f32, f32, f32) -> Option<Pixel>) -> Surface {
    let mut picture = Surface::new((side * SCALE) as usize, (side * SCALE) as usize);
    let middle = (side - 1) as f32 / 2.0;
    for (across, down) in (0..side).flat_map(|down| (0..side).map(move |across| (across, down))) {
        let (x, y) = (across as f32 - middle, down as f32 - middle);
        if let Some(colour) = paint(x, y, x.hypot(y)) {
            picture.fill(Rect::new(across * SCALE, down * SCALE, SCALE, SCALE), colour);
        }
    }
    picture
}
