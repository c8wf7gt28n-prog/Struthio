//! The bosses' heads. Each boss sat for a portrait in the flock painting.
//! Its head, crown and whiskers come from there, cut by a matte in the
//! same layout, and are set on Pidgin's shoulders. The two paintings
//! share the feathers of the neck, where they meet.
use super::*;

/// The flock painting: portraits of this edge, three to a row.
const SITTING: usize = 384;
const FLOCK: (usize, usize) = (1152, 768);
/// The middle of Pidgin's own head on the cover and how far it reaches.
const SKULL: (f64, f64) = (625., 245.);
const REACH: f64 = 108.;
/// From there toward the chest, and how far down that line the chin is.
const NECKLINE: (f64, f64) = (-0.628, 0.779);
const CHIN: f64 = 60.;

#[derive(Clone, Copy)]
pub(super) struct Head {
    /// Which portrait, counted along the rows of the flock painting.
    pub sitter: usize,
    /// This point of the portrait lands on that point of the cover.
    pub from: (f64, f64),
    pub onto: (f64, f64),
    pub scale: f64,
    /// Degrees, clockwise.
    pub turn: f64,
}

/// The flock painting and the heads' matte, texel for texel.
fn flock() -> &'static (Vec<u8>, Vec<u8>) {
    static FLOCK_ART: OnceLock<(Vec<u8>, Vec<u8>)> = OnceLock::new();
    FLOCK_ART.get_or_init(|| {
        let paint = decode(
            include_bytes!("../../../assets/flock.webp"),
            FLOCK.0,
            FLOCK.1,
        );
        let matte = decode(include_bytes!("heads.webp"), FLOCK.0, FLOCK.1);
        (paint, matte.chunks_exact(3).map(|grey| grey[0]).collect())
    })
}

impl Head {
    /// The head's colour and how much of it there is at a point of its portrait.
    fn at(&self, x: f64, y: f64) -> (V, f64) {
        let (x, y) = (x - 0.5, y - 0.5);
        let inside = 0.0..(SITTING - 1) as f64;
        if !inside.contains(&x) || !inside.contains(&y) {
            return (V::default(), 0.);
        }
        let (paint, matte) = flock();
        let (i, j) = (x as usize, y as usize);
        let (u, v) = (x - i as f64, y - j as f64);
        let base = (self.sitter / 3 * SITTING + j) * FLOCK.0 + self.sitter % 3 * SITTING + i;
        let mut sum = V::default();
        let mut there = 0.;
        for (k, w) in [
            (base, (1. - u) * (1. - v)),
            (base + 1, u * (1. - v)),
            (base + FLOCK.0, (1. - u) * v),
            (base + FLOCK.0 + 1, u * v),
        ] {
            let part = f64::from(matte[k]) / 255. * w;
            sum = sum + texel(paint, k) * part;
            there += part;
        }
        if there < 1e-6 {
            (V::default(), 0.)
        } else {
            (sum * (1. / there), there)
        }
    }
    /// Takes Pidgin's head off a body's paint layer and matte, and sets this one on.
    pub(super) fn set(&self, body: &mut [u8], matte: &mut [u8]) {
        let (sin, cos) = self.turn.to_radians().sin_cos();
        for i in 0..WIDTH * HEIGHT {
            let (x, y) = ((i % WIDTH) as f64 + 0.5, (i / WIDTH) as f64 + 0.5);
            // Back through the turn and the scale to the portrait.
            let (px, py) = (x - self.onto.0, y - self.onto.1);
            let (head, crowned) = self.at(
                self.from.0 + (px * cos + py * sin) / self.scale,
                self.from.1 + (py * cos - px * sin) / self.scale,
            );
            // Pidgin's own head goes: its disc, down to the chin.
            let (sx, sy) = (x - SKULL.0, y - SKULL.1);
            let down = sx * NECKLINE.0 + sy * NECKLINE.1;
            let gone = (1. - smooth((sx.hypot(sy) - (REACH + 2.)) / 16.))
                * (1. - smooth((down - CHIN) / 26.));
            let shoulders = f64::from(matte[i]) / 16. * (1. - gone) * (1. - crowned);
            let whole = crowned + shoulders;
            matte[i] = (whole * 16.).round() as u8;
            if whole > 0.004 {
                let over = (head * crowned + texel(body, i) * shoulders) * (1. / whole);
                body[3 * i..3 * i + 3].copy_from_slice(&[
                    over.x.round().clamp(0., 255.) as u8,
                    over.y.round().clamp(0., 255.) as u8,
                    over.z.round().clamp(0., 255.) as u8,
                ]);
            }
        }
    }
}

#[test]
fn a_head_brings_its_crown_and_leaves_no_second_head() {
    let cover = Cover::get();
    let mut body = cover.texels.clone();
    let mut matte = cover.coverage[Body as usize].clone();
    // The Cart Corral King, as the cast has him.
    let king = Head {
        sitter: 1,
        from: (214., 146.),
        onto: (628., 246.),
        scale: 1.08,
        turn: 20.,
    };
    king.set(&mut body, &mut matte);
    let at = |x: usize, y: usize| (matte[y * WIDTH + x], texel(&body, y * WIDTH + x));
    // A gold crown stands above where Pidgin's head ended.
    let gold = (560..680)
        .flat_map(|x| (60..130).map(move |y| (x, y)))
        .filter(|&(x, y)| {
            let (there, c) = at(x, y);
            there == 16 && c.x > 170. && c.y > 110. && c.z < 110.
        })
        .count();
    assert!(gold > 400, "{gold} texels of crown");
    // The vest below is untouched, and the matte is whole from crown to vest.
    assert_eq!(at(400, 440).1.x, texel(&cover.texels, 440 * WIDTH + 400).x);
    assert!(
        (130..440).all(|y| at(560, y).0 > 0),
        "a gap between head and chest"
    );
    // Pidgin's own eye is gone from where it was.
    let eye = at(580, 212).1;
    let hero = texel(&cover.texels, 212 * WIDTH + 580);
    assert!((eye - hero).norm() > 40., "{eye:?} is still {hero:?}");
}
