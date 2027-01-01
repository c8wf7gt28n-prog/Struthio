//! The painters of a ring's pictures. Each works a pixel at a time from how
//! far the pixel is from the middle of its picture, in the measures the old
//! game used: a band is 72 pixels across, a halo and a shock 96, a spark 15.
use super::paint::*;
use super::{BAND_STEPS, RingKind, SparkSize};
use crate::gfx::Surface;
use std::f64::consts::TAU;

/// The colours one band is painted in.
pub struct Tone {
    pub deep: Colour,
    pub main: Colour,
    pub light: Colour,
    pub core: Colour,
}

impl Tone {
    /// A ring that is there to be taken.
    pub const fn live(kind: RingKind) -> Tone {
        match kind {
            RingKind::Cyan => Tone {
                deep: CYAN_DEEP,
                main: CYAN,
                light: CYAN_LIGHT,
                core: WHITE,
            },
            RingKind::Gold => Tone {
                deep: GOLD_DEEP,
                main: GOLD,
                light: GOLD_LIGHT,
                core: WHITE,
            },
        }
    }

    /// A ring that cannot be taken yet: the same band with the light gone out
    /// of it.
    pub const fn locked(kind: RingKind) -> Tone {
        match kind {
            RingKind::Cyan => Tone {
                deep: CYAN_DEEP,
                main: CYAN_DEEP,
                light: CYAN_DARK,
                core: CYAN_DARK,
            },
            RingKind::Gold => Tone {
                deep: GOLD_DEEP,
                main: GOLD_DEEP,
                light: OCHRE,
                core: OCHRE,
            },
        }
    }
}

/// The light a ring's halo sheds.
pub const fn glow(kind: RingKind) -> Colour {
    match kind {
        RingKind::Cyan => [64.0, 214.0, 232.0],
        RingKind::Gold => [226.0, 169.0, 63.0],
    }
}

pub const BAND_ACROSS: usize = 72;
pub const HALO_ACROSS: usize = 96;
/// The size the old game painted its shock at, which every measure of the wave
/// is given in.
const SHOCK_MEASURE: f64 = 96.0;
/// The size the old game painted its sparks at, which the arms of a spark are
/// given in.
const SPARK_MEASURE: f64 = 15.0;

/// The band carries this many bright segments, so an eighth of a turn brings it
/// back to itself.
const SEGMENTS: f64 = 8.0;
/// The inner track carries this many dots.
const DOTS: f64 = 12.0;

/// The band of a ring at one step of its turn: a dark rim, the bevelled band
/// with its travelling segments, a bright inner lip, a track of dots that
/// turns the other way faster, a fixed glint at the upper left, and a notch
/// at the top and the bottom.
pub fn paint_band(tone: &Tone, step: usize) -> Surface {
    let (mut canvas, middle) = Canvas::square(BAND_ACROSS);
    let phase = (step as f64 / BAND_STEPS as f64) * (TAU / SEGMENTS);
    for (x, y, right, down) in canvas.pixel_centres() {
        let (dx, dy) = (right - middle, down - middle);
        let (d, angle) = (dx.hypot(dy), dy.atan2(dx));

        let rim = smooth(35.2, 34.2, d) * smooth(22.2, 23.2, d);
        canvas.lay(x, y, tone.deep, rim);

        let band = smooth(33.4, 32.4, d) * smooth(24.4, 25.4, d);
        if band > 0.0 {
            let segment =
                (0.5 + 0.5 * (SEGMENTS * (angle - phase)).cos()).powf(3.0);
            let lead = (0.5 + 0.5 * (SEGMENTS * (angle - phase) - 0.9).cos())
                .powf(12.0);
            let bevel = smooth(32.6, 26.2, d);
            let lit = mix(
                tone.main,
                tone.light,
                (segment * 0.85 + bevel * 0.25).min(1.0),
            );
            let leading = mix(lit, tone.core, lead * 0.55);
            canvas.lay(
                x,
                y,
                mix(leading, tone.deep, smooth(30.8, 33.2, d) * 0.45),
                band,
            );
        }

        let lip = smooth(26.6, 25.9, d) * smooth(24.3, 25.0, d);
        canvas.lay(x, y, tone.light, lip * 0.95);

        let track = smooth(20.6, 19.8, d) * smooth(17.4, 18.2, d);
        if track > 0.0 {
            let dot = smooth(0.55, 0.85, (DOTS * (angle + phase * 1.5)).cos());
            canvas.lay(x, y, tone.light, track * dot * 0.82);
        }

        let glint = smooth(0.86, 0.98, (angle + 2.35).cos())
            * smooth(31.6, 30.2, d)
            * smooth(26.2, 27.6, d);
        canvas.lay(x, y, tone.core, glint * 0.9);

        let at_a_pole = if dy.abs() > 30.0 { 1.0 } else { 0.0 };
        let notch = smooth(1.6, 0.9, dx.abs())
            * smooth(35.6, 34.6, d)
            * smooth(31.8, 32.8, d)
            * at_a_pole;
        canvas.lay(x, y, tone.light, notch);
    }
    canvas.into_surface()
}

/// The dark the halo lays down first, so that the ring reads against a bright
/// sky,
const SCRIM: Colour = [4.0, 6.0, 9.0];
/// and how opaque that dark is at the middle.
const SCRIM_PEAK: f64 = 0.62;

/// The halo behind a ring: a soft dark disc, and over it a glow that is
/// brightest where the band runs. `strength` is 0 to 1.
pub fn paint_halo(glow: Colour, strength: f64) -> Surface {
    let (mut canvas, middle) = Canvas::square(HALO_ACROSS);
    for (x, y, right, down) in canvas.pixel_centres() {
        let d = (right - middle).hypot(down - middle);
        let edge = smooth(48.0, 42.0, d);
        canvas.lay(
            x,
            y,
            SCRIM,
            (-(d / 26.0).powf(2.4)).exp() * SCRIM_PEAK * edge,
        );
        let around_the_band = (-((d - 29.0) / 9.5).powi(2)).exp();
        let within = (-(d / 30.0).powi(2)).exp() * 0.22;
        canvas.lay(x, y, glow, (around_the_band + within) * strength * edge);
    }
    canvas.into_surface()
}

/// The shockwave: one thin bright circle at the very edge of its picture,
/// hot at its middle. `strength` is 0 to 1.
pub fn paint_shock(across: usize, tone: &Tone, strength: f64) -> Surface {
    let (mut canvas, middle) = Canvas::square(across);
    let measure = SHOCK_MEASURE / across as f64;
    for (x, y, right, down) in canvas.pixel_centres() {
        let d = (right - middle).hypot(down - middle) * measure;
        let wave = smooth(47.5, 45.8, d) * smooth(40.5, 43.5, d);
        let hot = smooth(46.4, 45.4, d) * smooth(43.4, 44.4, d);
        canvas.lay(x, y, tone.light, wave * strength * 0.75);
        canvas.lay(x, y, tone.core, hot * strength);
    }
    canvas.into_surface()
}

/// A spark: a four-pointed star, white where it is brightest.
pub fn paint_spark(across: usize, tone: &Tone, size: SparkSize) -> Surface {
    let (mut canvas, middle) = Canvas::square(across);
    let measure = SPARK_MEASURE / across as f64;
    let arm = match size {
        SparkSize::Small => 3.2,
        SparkSize::Medium => 5.2,
        SparkSize::Large => 7.2,
    };
    for (x, y, right, down) in canvas.pixel_centres() {
        let (dx, dy) =
            ((right - middle).abs() * measure, (down - middle).abs() * measure);
        let cross = (smooth(arm, 0.0, dx) * smooth(1.3, 0.3, dy))
            .max(smooth(arm, 0.0, dy) * smooth(1.3, 0.3, dx));
        let heart = smooth(arm * 0.45, 0.0, dx.hypot(dy)) * 0.8;
        let brightness = cross.max(heart);
        canvas.lay(
            x,
            y,
            mix(tone.light, tone.core, smooth(0.5, 1.0, brightness)),
            brightness,
        );
    }
    canvas.into_surface()
}
