//! The painting in other colours. A texel is red, green and blue in
//! 0..=255. A painter names a colour by its hue in degrees, how strong
//! it is and how bright, the last two in 0..=1.
use super::*;

#[derive(Clone, Copy)]
struct Hsv {
    hue: f64,
    strength: f64,
    brightness: f64,
}

fn hsv(c: V) -> Hsv {
    let high = c.x.max(c.y).max(c.z);
    let range = high - c.x.min(c.y).min(c.z);
    let sixth = if range <= 0. {
        0.
    } else if high == c.x {
        ((c.y - c.z) / range).rem_euclid(6.)
    } else if high == c.y {
        (c.z - c.x) / range + 2.
    } else {
        (c.x - c.y) / range + 4.
    };
    Hsv {
        hue: 60. * sixth,
        strength: if high <= 0. { 0. } else { range / high },
        brightness: high / 255.,
    }
}

fn rgb_of(c: Hsv) -> V {
    let sixth = c.hue.rem_euclid(360.) / 60.;
    let range = c.brightness * c.strength;
    let low = c.brightness - range;
    let rise = range * (1. - (sixth.rem_euclid(2.) - 1.).abs());
    let (r, g, b) = match sixth as u8 {
        0 => (range, rise, 0.),
        1 => (rise, range, 0.),
        2 => (0., range, rise),
        3 => (0., rise, range),
        4 => (rise, 0., range),
        _ => (range, 0., rise),
    };
    v3(r + low, g + low, b + low) * 255.
}

/// How far a colour's strongest channel stands above its weakest, 0..=1.
fn chroma(c: V) -> f64 {
    (c.x.max(c.y).max(c.z) - c.x.min(c.y).min(c.z)) / 255.
}

/// A colour with any colour of its own: not grey, white or black.
fn lively(c: V) -> f64 {
    smooth((chroma(c) - 0.17) / 0.13)
}

/// From teal through blue and violet to pink, as hues run.
fn cool(hue: f64) -> f64 {
    smooth((hue - 140.) / 20.) * (1. - smooth((hue - 325.) / 20.))
}

/// The blue of the vest's cloth.
pub(super) fn cloth_blue(c: V) -> f64 {
    let Hsv { hue, strength, .. } = hsv(c);
    smooth((hue - 196.) / 10.) * (1. - smooth((hue - 240.) / 10.)) * smooth((strength - 0.36) / 0.2)
}

/// The same blue where a seam or the cloth's edge has thinned it.
pub(super) fn faint_blue(c: V) -> f64 {
    let Hsv { hue, strength, .. } = hsv(c);
    smooth((hue - 190.) / 10.)
        * (1. - smooth((hue - 244.) / 10.))
        * smooth((strength - 0.10) / 0.12)
}

/// The neck's shimmer, where it may be: any feather with a cool colour,
/// however faint, so that the whole neck turns together.
pub(super) fn shimmering(c: V) -> f64 {
    smooth((chroma(c) - 0.05) / 0.07) * cool(hsv(c).hue)
}

/// Gold trim, the bill and the feet: strong, warm, and nobody's to change.
pub(super) fn trimming(c: V) -> f64 {
    smooth((chroma(c) - 0.35) / 0.15) * (1. - cool(hsv(c).hue))
}

/// A feather with no colour of its own. Where `shadows` is 1 the cool
/// cast of a shadow counts as none. At the neck it is the shimmer.
pub(super) fn feathery(c: V, shadows: f64) -> f64 {
    (1. - lively(c)).max(cool(hsv(c).hue) * shadows)
}

/// Feathers in another colour: a curve of its own for each of red,
/// green and blue. Light and shade pass through. The curves decide what
/// colour each becomes.
#[derive(Clone, Copy)]
pub(super) struct Curve {
    pub gain: [f64; 3],
    pub bend: [f64; 3],
    /// The most colour of its own a feather keeps, as chroma.
    pub hint: f64,
}

impl Curve {
    /// Every feather lighter or darker, channel by channel, and no more.
    pub(super) const fn tone(gain: [f64; 3]) -> Self {
        Self {
            gain,
            bend: [1.; 3],
            hint: 1.,
        }
    }
    /// The colour a feather of colour `c` has in these feathers.
    pub(super) fn worn(&self, c: V) -> V {
        let grey = 0.299 * c.x + 0.587 * c.y + 0.114 * c.z;
        let keep = (self.hint / chroma(c).max(1e-3)).min(1.);
        let bent = |own: f64, gain: f64, bend: f64| {
            let base = sat((grey + (own - grey) * keep) / 255.);
            (255. * gain * base.powf(bend)).min(255.)
        };
        v3(
            bent(c.x, self.gain[0], self.bend[0]),
            bent(c.y, self.gain[1], self.bend[1]),
            bent(c.z, self.gain[2], self.bend[2]),
        )
    }
}

/// Cloth or shimmer in other hues: gathered around `hue`, as widely as
/// `spread` of their own range about blue, then made richer and brighter.
#[derive(Clone, Copy)]
pub(super) struct Hues {
    pub hue: f64,
    pub spread: f64,
    pub richer: f64,
    pub brighter: f64,
}

impl Hues {
    /// One hue for all of it.
    pub(super) const fn dyed(hue: f64, richer: f64, brighter: f64) -> Self {
        Self {
            hue,
            spread: 0.,
            richer,
            brighter,
        }
    }
    pub(super) fn worn(&self, c: V) -> V {
        let own = hsv(c);
        rgb_of(Hsv {
            hue: self.hue + (own.hue - 230.) * self.spread,
            strength: sat(own.strength * self.richer),
            brightness: sat(own.brightness * self.brighter),
        })
    }
}

#[test]
fn a_colour_survives_the_trip_through_hue_and_back() {
    for hex in [
        0x959ec8, 0x1a50c8, 0xffd21e, 0x3b3a60, 0xffffff, 0x000000, 0x7f7f7f,
    ] {
        let c = rgb(hex);
        assert!((rgb_of(hsv(c)) - c).norm() < 1e-9, "{hex:06x}");
    }
    assert!((hsv(rgb(0x1a50c8)).hue - 221.4).abs() < 0.1);
}

#[test]
fn the_keys_tell_cloth_shimmer_and_feather_apart() {
    let (cloth, teal, violet, grey, cap, rim, trim) = (
        rgb(0x1450c8),
        rgb(0x3cc8be),
        rgb(0x965fbe),
        rgb(0x8c87a0),
        rgb(0x3b3a60),
        rgb(0xffe1b4),
        rgb(0xffd21e),
    );
    assert!(cloth_blue(cloth) > 0.99 && cloth_blue(violet) < 0.01 && cloth_blue(teal) < 0.01);
    // A seam is cloth too thin to be sure of. A grey feather is not.
    assert!(
        faint_blue(rgb(0x6f86b4)) > 0.99
            && cloth_blue(rgb(0x6f86b4)) < 0.2
            && faint_blue(rgb(0x8c8c90)) < 0.01
    );
    assert!(shimmering(teal) > 0.99 && shimmering(violet) > 0.99 && shimmering(trim) < 0.01);
    // Plain feathers are feathers anywhere. A shadow's blue is one away from the neck.
    assert!(feathery(grey, 0.) > 0.99 && feathery(cap, 0.) > 0.99);
    assert!(feathery(violet, 0.) < 0.01 && feathery(violet, 1.) > 0.99);
    // Sunlit rims, the trim, bills and feet keep the colour they have.
    assert!(feathery(rim, 1.) < 0.05 && feathery(trim, 1.) < 0.01);
    assert!(
        trimming(trim) > 0.99
            && trimming(rim) < 0.2
            && trimming(grey) < 0.01
            && trimming(cloth) < 0.01
    );
}
