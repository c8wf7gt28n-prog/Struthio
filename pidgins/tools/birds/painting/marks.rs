//! What is what on the cover, for a painter who would change its colour:
//! the vest's cloth, the shimmer at the neck, and plain feathers. The
//! outlines are texture-space contours like the torso's. The colours
//! inside them decide the rest.
use super::*;

/// Around the vest: its armhole panel, the strap and the band.
const VEST: &[(i32, i32)] = &[
    (296, 286),
    (456, 286),
    (468, 300),
    (472, 340),
    (478, 390),
    (482, 436),
    (520, 470),
    (560, 450),
    (600, 410),
    (640, 366),
    (672, 366),
    (672, 470),
    (610, 560),
    (540, 612),
    (400, 620),
    (296, 580),
];

/// The neck. It follows the panel's hem down, then the band's hem up to
/// the gold trim, and runs loosely over the cheeks and the nape.
const NECK: &[(i32, i32)] = &[
    (441, 301),
    (450, 309),
    (456, 319),
    (460, 330),
    (462, 341),
    (464, 352),
    (466, 363),
    (468, 375),
    (469, 390),
    (469, 470),
    (480, 498),
    (500, 500),
    (520, 492),
    (540, 484),
    (560, 475),
    (580, 463),
    (590, 453),
    (600, 443),
    (610, 431),
    (620, 419),
    (630, 405),
    (636, 396),
    (642, 387),
    (662, 380),
    (684, 340),
    (664, 292),
    (604, 252),
    (540, 242),
    (470, 262),
    (438, 284),
];

/// The bill, open, with the tongue.
pub(super) const BILL: &[(i32, i32)] = &[
    (587, 259),
    (596, 251),
    (612, 244),
    (628, 239),
    (642, 237),
    (656, 240),
    (667, 246),
    (674, 258),
    (676, 274),
    (674, 290),
    (670, 301),
    (660, 310),
    (650, 322),
    (640, 334),
    (630, 343),
    (618, 344),
    (606, 339),
    (598, 330),
    (593, 316),
    (590, 298),
    (588, 278),
];

/// The name badge and its clip.
const BADGE: &[(i32, i32)] = &[
    (494, 524),
    (540, 502),
    (576, 510),
    (574, 550),
    (528, 558),
    (496, 550),
];

/// For each texel of the cover, 0..=1.
pub(super) struct Marks {
    /// The blue cloth of the vest.
    pub cloth: Vec<f32>,
    /// The teal and violet shimmer of the neck.
    pub shimmer: Vec<f32>,
    /// Feathers that take the colour of the bird.
    pub feather: Vec<f32>,
}

impl Marks {
    pub(super) fn read(texels: &[u8]) -> Self {
        let cover = |outline| -> Vec<f32> {
            SelfMask::build(outline)
                .into_iter()
                .map(|part| f32::from(part) / 16.)
                .collect()
        };
        let (vest, neck, badge, bill) = (cover(VEST), cover(NECK), cover(BADGE), cover(BILL));
        // The hems are dark seams of cloth. Two texels of neck go to the vest.
        let hem = blurred(&neck, 2.);
        let around: Vec<f32> = vest.iter().zip(&neck).map(|(v, n)| v.max(*n)).collect();
        // The shimmer fades toward the head and stops at the cloth.
        let fade = blurred(&around, 6.);
        let at_neck =
            |i: usize| f64::from(fade[i]) * (1. - f64::from(vest[i]) * (1. - f64::from(neck[i])));
        let colours = |key: &dyn Fn(usize, V) -> f64| -> Vec<f32> {
            (0..WIDTH * HEIGHT)
                .map(|i| key(i, texel(texels, i)) as f32)
                .collect()
        };
        // Cloth that is surely cloth, and beside it the seams and edges it thins into.
        let sure = colours(&|i, c| {
            let seam = smooth((f64::from(hem[i]) - 0.8) / 0.15);
            colour::cloth_blue(c) * f64::from(vest[i]) * (1. - seam)
        });
        let beside = blurred(&sure, 1.5);
        let cloth = colours(&|i, c| {
            f64::from(sure[i]).max(colour::faint_blue(c) * sat(3. * f64::from(beside[i])))
        });
        // The painting was stored with loss, in blocks. Colour read texel by
        // texel shows them, so each kind of feather is read through a soft lens.
        let shimmer = blurred(&colours(&|_, c| colour::shimmering(c)), 1.5);
        let feather = blurred(&colours(&|i, c| colour::feathery(c, 1. - at_neck(i))), 2.5);
        let kept = blurred(
            &colours(&|i, _| {
                let (x, y) = ((i % WIDTH) as f64 + 0.5, (i / WIDTH) as f64 + 0.5);
                expression::open_eye(x, y).max(badge[i].max(bill[i]).into())
            }),
            0.8,
        );
        Self {
            shimmer: colours(&|i, _| f64::from(shimmer[i] * (1. - cloth[i])) * at_neck(i)),
            feather: colours(&|i, c| {
                f64::from(feather[i] * (1. - kept[i]) * (1. - cloth[i]))
                    * (1. - colour::trimming(c))
            }),
            cloth,
        }
    }
}

/// A soft copy of a WIDTH × HEIGHT mask: a Gaussian of the given deviation.
fn blurred(mask: &[f32], deviation: f64) -> Vec<f32> {
    let reach = (3. * deviation).ceil() as isize;
    let bell: Vec<f32> = (-reach..=reach)
        .map(|k| (-0.5 * (k as f64 / deviation).powi(2)).exp() as f32)
        .collect();
    let total: f32 = bell.iter().sum();
    let pass = |from: &[f32], step: usize, along: usize, across: usize| -> Vec<f32> {
        let mut to = vec![0.; from.len()];
        for line in 0..across {
            let start = line * if step == 1 { WIDTH } else { 1 };
            for at in 0..along {
                let mut sum = 0.;
                for (k, weight) in bell.iter().enumerate() {
                    let near = (at as isize + k as isize - reach).clamp(0, along as isize - 1);
                    sum += weight * from[start + near as usize * step];
                }
                to[start + at * step] = sum / total;
            }
        }
        to
    };
    pass(&pass(mask, 1, WIDTH, HEIGHT), WIDTH, HEIGHT, WIDTH)
}

#[test]
fn the_cover_is_marked_where_a_painter_would_look() {
    let cover = Cover::get();
    let marks = &cover.marks;
    let at = |mask: &[f32], (x, y): (usize, usize)| mask[y * WIDTH + x];
    // The armhole panel and the band are cloth, and nothing else.
    for cloth in [(400, 440), (420, 480), (560, 520), (600, 480)] {
        assert!(at(&marks.cloth, cloth) > 0.99, "no cloth at {cloth:?}");
        assert!(at(&marks.feather, cloth) < 0.01 && at(&marks.shimmer, cloth) < 0.01);
    }
    // Teal under the chin and violet beside the panel's hem shimmer.
    for neck in [(560, 380), (540, 400), (480, 400), (520, 460)] {
        assert!(at(&marks.shimmer, neck) > 0.99, "no shimmer at {neck:?}");
        assert!(at(&marks.cloth, neck) < 0.01 && at(&marks.feather, neck) < 0.1);
    }
    // The crown, a wing and the flank are plain feathers.
    for plain in [(660, 170), (200, 300), (240, 320), (300, 470)] {
        assert!(at(&marks.feather, plain) > 0.95, "no feather at {plain:?}");
    }
    // An eye, the bill with its tongue, the badge and the gold trim are nobody's to change.
    for kept in [
        (575, 215),
        (694, 265),
        (640, 260),
        (630, 300),
        (620, 320),
        (535, 530),
    ] {
        assert!(at(&marks.feather, kept) < 0.01, "feather at {kept:?}");
    }
    for gold in [(439, 349), (429, 374), (631, 451), (608, 485), (495, 588)] {
        assert!(at(&marks.feather, gold) < 0.03, "feather at {gold:?}");
        assert!(at(&marks.cloth, gold) < 0.01 && at(&marks.shimmer, gold) < 0.01);
    }
}
