//! Animated lids in the cover artist's original face coordinates. The far
//! eye is foreshortened, so each outline has its own arc and lighting.
use super::*;

// Each point stores the inner and outer extremes of one eye at a latitude
// in its local frame. Smooth Hermite interpolation avoids polygonal edges.
fn corners(v: f64, edge: &[(f64, f64, f64)]) -> (f64, f64) {
    let i = edge.partition_point(|p| p.0 <= v).clamp(1, edge.len() - 1);
    let a = edge[i.saturating_sub(2)];
    let b = edge[i - 1];
    let c = edge[i];
    let d = edge[(i + 1).min(edge.len() - 1)];
    let span = c.0 - b.0;
    let t = sat((v - b.0) / span);
    let u = 1. - t;
    let curve = |a0: f64, b0: f64, c0: f64, d0: f64| {
        b0 + (c0 - b0) * t * t * (1.0 + 2.0 * u)
            + t * u * span * (u * (c0 - a0) / (c.0 - a.0) - t * (d0 - b0) / (d.0 - b.0))
    };
    (curve(a.1, b.1, c.1, d.1), curve(a.2, b.2, c.2, d.2))
}

/// How a bird's lids rest when it is not blinking.
#[derive(Clone, Copy)]
pub(super) struct Lids {
    /// How far shut, 0..=1.
    pub rest: f64,
    /// How much lower the upper lids hang toward the bill than away from it.
    pub frown: f64,
}

impl Lids {
    pub(super) const OPEN: Self = Self {
        rest: 0.,
        frown: 0.,
    };
    /// How far shut the lids are in a pose that blinks by `blink`.
    pub(super) fn shut(&self, blink: f64) -> f64 {
        self.rest + (1. - self.rest) * blink
    }
}

/// A point of the cover in the frame of the eye beside it.
struct Eye {
    near: bool,
    u: f64,
    v: f64,
    /// How far the point is from the opening's corners, along `u`.
    span: f64,
    /// How far inside the opening it is. Outside at zero and below.
    inside: f64,
}

fn eye(x: f64, y: f64) -> Option<Eye> {
    if !(526.0..=728.0).contains(&x) || !(162.0..=307.0).contains(&y) {
        return None;
    }
    let near = x < 643.0;
    let (cx, cy) = if near { (580., 212.) } else { (694., 265.) };
    let (s, c) = 0.41_f64.sin_cos();
    let u = c * (x - cx) + s * (y - cy);
    let v = c * (y - cy) - s * (x - cx);
    // Boundaries follow both lid folds and the soft crease above the cheek.
    let outline: &[(f64, f64, f64)] = if near {
        &[
            (-48., 2., 11.),
            (-45., -9., 19.),
            (-39., -19., 26.),
            (-29., -28., 33.),
            (-13., -35., 37.),
            (0., -38., 39.),
            (13., -38., 37.5),
            (23., -36., 32.),
            (29., -33., 24.),
            (31., -30., 20.),
            (34., -15., 15.),
            (36., -4., 9.),
            (37., 2., 4.),
        ]
    } else {
        &[
            (-43., -6., -1.),
            (-39., -10., 5.),
            (-32., -13., 10.),
            (-18., -15., 16.),
            (0., -16., 20.9),
            (14., -16., 21.5),
            (22., -14., 21.7),
            (29., -9., 21.2),
            (33., -3., 19.),
            (35., 2., 16.),
            (36., 8., 11.),
        ]
    };
    let (left, right) = corners(v, outline);
    let span = (u - left).min(right - u);
    let inside = span
        .min(v - outline[0].0)
        .min(outline[outline.len() - 1].0 - v);
    Some(Eye {
        near,
        u,
        v,
        span,
        inside,
    })
}

/// How much of a texel of the cover is eye: the white, the iris and the
/// dark line around them. A painter of feathers leaves it alone.
pub(super) fn open_eye(x: f64, y: f64) -> f64 {
    eye(x, y).map_or(0., |eye| smooth((eye.inside + 1.) / 2.))
}

/// The lids over the cover's colour at one point. `shut` runs from open
/// at 0 to closed at 1. `feathers` are the bird's own, if not Pidgin's.
pub(super) fn eyelids(
    x: f64,
    y: f64,
    color: V,
    shut: f64,
    frown: f64,
    feathers: &Option<colour::Curve>,
) -> V {
    if shut <= 0. {
        return color;
    }
    let Some(Eye {
        near,
        u,
        v,
        span,
        inside: mask,
    }) = eye(x, y)
    else {
        return color;
    };
    if mask <= 0.0 {
        return color;
    }
    let blink = shut;
    let t = if near {
        (u - 1.) / 37.
    } else {
        (u - 1.5) / 18.75
    };
    let fade = sat(mask / if near { 3.05 } else { 1.62 });
    let q = t * t;
    let closed = -3.3 + 18.5 * q - 1.35 * t;
    let upper = if near {
        -41.7 + 36.5 * q - 7.2 * t
    } else {
        -37.6 + 39.4 * q + 4.1 * t
    };
    let lower = if near {
        34.2 - 8.2 * q - 1.7 * t
    } else {
        35.1 - 10.9 * q + 4.8 * t
    };
    // A frown lowers the upper lid at the corner beside the bill.
    let toward_bill = if near { t } else { -t };
    let line = upper + (closed - upper) * sat(blink + frown * toward_bill);
    let bottom = lower + (closed - lower) * (blink * (0.63 + 0.37 * blink));
    let spread = if near { 0.68 } else { 0.63 };
    let ink = (3.07 - 2.26 * q).clamp(0.22, 3.12);
    let stroke = sat((ink + spread - (v - line).abs()) / (2. * spread)) * sat(span * 0.42);
    let pigment = if near { rgb(0x11091b) } else { rgb(0x421904) };
    let mut painted = color;
    let wick = (0.64 * u - 0.27 * v).sin() * 0.81;
    let seed = (u * 1.26 + 0.67 * v).sin() * (u * 0.63 - v * 2.91).cos();
    let fibers = (u * 3.24 + v * 0.45 + wick).sin() * 0.018
        + (u * 1.94 - v * 0.23).sin() * 0.016
        + seed * 0.025;
    if v < line + ink {
        let shadow = sat((v + 45.0) * 0.025);
        let light = sat(1.0 - (t - 0.11).abs() * 0.92) * shadow;
        let lid = if near {
            mix(rgb(0x3b3a60), rgb(0xaca1bb), light)
        } else {
            mix(rgb(0xa97a68), rgb(0xffedd1), light)
        };
        let glint = sat(1.0 - (v - line + 4.48).abs() * 0.47);
        painted = mix(lid * (1.0 + fibers), rgb(0xfff0d8), glint * 0.26 * light);
    } else if v > bottom {
        let shade = sat((v - bottom) / 13.);
        let light = shade * sat(0.97 - 0.49 * q);
        let lid = if near {
            mix(rgb(0x635a73), rgb(0xa096aa), light)
        } else {
            mix(rgb(0xbd8468), rgb(0xffe2c7), light)
        };
        let rim = sat((v - lower + 13.5 - 1.87 * seed) * 0.071);
        let cheek = if near {
            mix(rgb(0x9e94ab), rgb(0xfde7dc), sat(t + 0.83))
        } else {
            rgb(0xfff3e0)
        };
        let grain = (v * 2.62 + u * 0.54 + wick + seed).sin() * 0.025;
        painted = mix(lid * (1. + fibers), cheek * (1. + grain), rim);
        painted = mix(rgb(0x372338), painted, sat((v - bottom + 0.72) * 0.46));
    }
    let amount = fade * fade * (3. - 2. * fade) * sat(10. * blink);
    let mut lid = mix(painted, pigment, stroke);
    if let Some(curve) = feathers {
        lid = mix(lid, curve.worn(lid), colour::feathery(lid, 1.));
    }
    mix(color, lid, amount)
}
