//! The rings as the old game painted them, for the tests alone: what its
//! painters painted is kept in `tests/golden/props/sheet.webp`. The band and the
//! halo have been painted anew since. Their old painters are kept here, and show
//! that the paint still goes on as it did, layer by layer; the shock and the
//! spark are still the old ones, and are held to that sheet themselves.
use super::*;
use crate::art::decode;
use crate::gfx::colour::{rgba, unpack};

const WHITE: Paint = paint(0xFFFDF3);
const CYAN: Paint = paint(0x20C4D7);
const CYAN_LIGHT: Paint = paint(0x7BEFFF);
const CYAN_DARK: Paint = paint(0x0D6875);
const CYAN_DEEP: Paint = paint(0x083A44);
const GOLD: Paint = paint(0xE2A93F);
const GOLD_LIGHT: Paint = paint(0xFFD56A);
const GOLD_DEEP: Paint = paint(0x4A2E08);
const OCHRE: Paint = paint(0xD69543);

/// The colours one band is painted in.
struct Metal {
    deep: Paint,
    main: Paint,
    light: Paint,
    core: Paint,
}

/// The rings of a round and the one at the moon, in that order as on the sheet.
const LIVE: [Metal; 2] = [
    Metal { deep: CYAN_DEEP, main: CYAN, light: CYAN_LIGHT, core: WHITE },
    Metal { deep: GOLD_DEEP, main: GOLD, light: GOLD_LIGHT, core: WHITE },
];

/// The same that cannot be taken yet, with the light gone out of them.
const LOCKED: [Metal; 2] = [
    Metal {
        deep: CYAN_DEEP,
        main: CYAN_DEEP,
        light: CYAN_DARK,
        core: CYAN_DARK,
    },
    Metal { deep: GOLD_DEEP, main: GOLD_DEEP, light: OCHRE, core: OCHRE },
];

/// The light a ring's halo sheds.
const GLOWS: [Paint; 2] = [[64.0, 214.0, 232.0], [226.0, 169.0, 63.0]];

impl Metal {
    /// What the shockwaves and the sparks of such a ring are painted in.
    fn flame(&self) -> Flame {
        Flame { inner: self.light, fire: self.core, ..super::CYAN }
    }
}

/// The inner track carries this many dots.
const DOTS: f64 = 12.0;

/// The band of a ring at one step of its turn: a dark rim, the bevelled band
/// with its travelling segments, a bright inner lip, a track of dots that turns
/// the other way faster, a fixed glint at the upper left, and a notch at the
/// top and the bottom.
fn paint_band(metal: &Metal, step: usize) -> Surface {
    let phase = (step as f64 / BAND_STEPS as f64) * SEGMENT;
    painted(BAND_ACROSS, |[x, y], pixel| {
        let (d, angle) = (x.hypot(y), y.atan2(x));

        let rim = ease(35.2, 34.2, d) * ease(22.2, 23.2, d);
        pixel.lay(metal.deep, rim);

        let band = ease(33.4, 32.4, d) * ease(24.4, 25.4, d);
        if band > 0.0 {
            let segment =
                (0.5 + 0.5 * (SEGMENTS * (angle - phase)).cos()).powf(3.0);
            let lead = (0.5 + 0.5 * (SEGMENTS * (angle - phase) - 0.9).cos())
                .powf(12.0);
            let bevel = ease(32.6, 26.2, d);
            let lit = blended(
                metal.main,
                metal.light,
                (segment * 0.85 + bevel * 0.25).min(1.0),
            );
            let leading = blended(lit, metal.core, lead * 0.55);
            pixel.lay(
                blended(leading, metal.deep, ease(30.8, 33.2, d) * 0.45),
                band,
            );
        }

        let lip = ease(26.6, 25.9, d) * ease(24.3, 25.0, d);
        pixel.lay(metal.light, lip * 0.95);

        let track = ease(20.6, 19.8, d) * ease(17.4, 18.2, d);
        if track > 0.0 {
            let dot = ease(0.55, 0.85, (DOTS * (angle + phase * 1.5)).cos());
            pixel.lay(metal.light, track * dot * 0.82);
        }

        let glint = ease(0.86, 0.98, (angle + 2.35).cos())
            * ease(31.6, 30.2, d)
            * ease(26.2, 27.6, d);
        pixel.lay(metal.core, glint * 0.9);

        let at_a_pole = if y.abs() > 30.0 { 1.0 } else { 0.0 };
        let notch = ease(1.6, 0.9, x.abs())
            * ease(35.6, 34.6, d)
            * ease(31.8, 32.8, d)
            * at_a_pole;
        pixel.lay(metal.light, notch);
    })
}

/// The dark the halo lays down first, so that the ring reads against a bright
/// sky,
const SCRIM: Paint = [4.0, 6.0, 9.0];
/// and how opaque that dark is at the middle.
const SCRIM_PEAK: f64 = 0.62;

/// The halo behind a ring: a soft dark disc, and over it a glow that is
/// brightest where the band runs. `strength` is 0 to 1.
fn paint_halo(glow: Paint, strength: f64) -> Surface {
    painted(HALO_ACROSS, |[x, y], pixel| {
        let d = x.hypot(y);
        let edge = ease(48.0, 42.0, d);
        pixel.lay(SCRIM, (-(d / 26.0).powf(2.4)).exp() * SCRIM_PEAK * edge);
        let around_the_band = (-((d - 29.0) / 9.5).powi(2)).exp();
        let within = (-(d / 30.0).powi(2)).exp() * 0.22;
        pixel.lay(glow, (around_the_band + within) * strength * edge);
    })
}

/// The sines and cosines of two languages may differ in their last digit,
/// which can tip a channel over a rounding: by one of 255, never more.
const TOLERANCE: u8 = 1;

/// The rows of the sheet the ring pictures are on: the bands of each kind,
/// then the halos, the shockwaves and the sparks of both.
const BANDS_ROW: usize = 0;
const HALOS_ROW: usize = 144;
const SHOCKS_ROW: usize = 240;
const SPARKS_ROW: usize = 336;

/// Asserts that `picture` is square, this large, and what the old game's sheet
/// holds with its top-left corner at `corner`.
fn assert_matches(
    picture: &Surface,
    across: usize,
    corner: (usize, usize),
    what: &str,
) {
    let sheet =
        decode(include_bytes!("../../../../tests/golden/props/sheet.webp"));
    assert_eq!((picture.width(), picture.height()), (across, across));
    for y in 0..across {
        for x in 0..across {
            let (ours, theirs) = (
                unpack(picture.at(x, y)),
                unpack(sheet.at(corner.0 + x, corner.1 + y)),
            );
            let apart = ours.iter().zip(theirs).map(|(a, b)| a.abs_diff(b));
            assert!(
                apart.max() <= Some(TOLERANCE),
                "{what} at ({x}, {y}): painted {ours:?}, the old game painted {theirs:?}"
            );
        }
    }
}

#[test]
fn every_band_is_the_band_the_old_game_painted() {
    for (row, (live, locked)) in LIVE.iter().zip(&LOCKED).enumerate() {
        let pictures = (0..BAND_STEPS)
            .map(|step| paint_band(live, step))
            .chain([paint_band(locked, 0)]);
        for (column, band) in pictures.enumerate() {
            assert_matches(
                &band,
                72,
                (column * 72, BANDS_ROW + row * 72),
                &format!("band {column} of ring {row}"),
            );
        }
    }
}

#[test]
fn every_halo_is_the_halo_the_old_game_painted() {
    for (set, glow) in GLOWS.into_iter().enumerate() {
        for (column, strength) in
            [0.34, 0.48, 0.62, 0.78].into_iter().enumerate()
        {
            assert_matches(
                &paint_halo(glow, strength),
                96,
                ((set * 4 + column) * 96, HALOS_ROW),
                &format!("the halo of strength {strength} of ring {set}"),
            );
        }
    }
}

#[test]
fn every_arriving_spark_is_the_spark_the_old_game_painted() {
    for (set, metal) in LIVE.iter().enumerate() {
        for (column, reach) in [3.2, 5.2, 7.2].into_iter().enumerate() {
            assert_matches(
                &paint_spark(&metal.flame(), 15, reach),
                15,
                ((set * 3 + column) * 16, SPARKS_ROW),
                &format!("the spark that reaches {reach} of ring {set}"),
            );
        }
    }
}

#[test]
fn a_shock_painted_at_the_old_size_is_the_shock_the_old_game_painted() {
    for (set, metal) in LIVE.iter().enumerate() {
        for (column, strength) in
            [1.0, 0.72, 0.46, 0.22].into_iter().enumerate()
        {
            assert_matches(
                &paint_shock(&metal.flame(), 96, strength),
                96,
                ((set * 4 + column) * 96, SHOCKS_ROW),
                &format!("the shock of strength {strength} of ring {set}"),
            );
        }
    }
}

#[test]
fn the_finer_shock_is_the_same_wave() {
    let weight = |across: usize| {
        paint_shock(&LIVE[0].flame(), across, 1.0)
            .pixels()
            .iter()
            .map(|&pixel| f64::from(pixel >> 24))
            .sum::<f64>()
    };
    let ratio = weight(192) / weight(96);
    assert!(
        (ratio - 4.0).abs() < 0.04,
        "twice as fine is four times the paint, not {ratio} times"
    );
}

#[test]
fn painted_colours_are_left_exactly_as_they_are() {
    for (hex, alpha) in [(0x0CC8FF, 255), (0x40D6E8, 99)] {
        let cover = f64::from(alpha) / 255.0;
        let once = painted(1, |_, pixel| pixel.lay(paint(hex), cover));
        assert_eq!(once.at(0, 0), rgba(hex, alpha));
    }
}
