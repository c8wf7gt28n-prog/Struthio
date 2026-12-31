//! Crests. The cover has feathers to spare: one adrift on the wind, and
//! the fan of the tail. A crest is one of them standing on the head.
use super::*;

/// The loose feather, from its quill to its tip.
const QUILL: (f64, f64) = (299., 247.);
const TIP: (f64, f64) = (404., 174.);
/// Around it, leaving the wind's streaks out.
const LOOSE: &[(i32, i32)] = &[
    (294, 251),
    (300, 238),
    (310, 225),
    (317, 213),
    (326, 203),
    (337, 194),
    (351, 185),
    (367, 178),
    (383, 172),
    (397, 168),
    (409, 166),
    (412, 178),
    (405, 189),
    (395, 199),
    (381, 207),
    (363, 215),
    (347, 221),
    (331, 226),
    (319, 230),
    (309, 240),
    (302, 252),
];
/// The sky it drifts in.
const SKY: V = v3(28., 116., 230.);
/// Where the tail's fan grows from. Its feathers run to the left.
const RUMP: (f64, f64) = (262., 458.);

#[derive(Clone, Copy)]
pub(super) enum Spare {
    /// The loose feather: one slim plume.
    Plume,
    /// The tail: a fan of pointed feathers.
    Fan,
}

/// One spare of the cover on the head.
#[derive(Clone, Copy)]
pub(super) struct Tuft {
    pub spare: Spare,
    /// Where on the head it grows.
    pub base: (f64, f64),
    /// The way it points, in degrees: 0 to the right, -90 up.
    pub turn: f64,
    pub scale: f64,
    /// How much broader than it was painted.
    pub wide: f64,
    /// Mirrored across its own run.
    pub flip: bool,
    /// How much darker than it was painted.
    pub shade: f64,
}

impl Spare {
    /// Where it grows from on the cover, the way it runs, and how long it is.
    fn lie(self) -> ((f64, f64), f64, f64) {
        match self {
            Self::Plume => {
                let (x, y) = (TIP.0 - QUILL.0, TIP.1 - QUILL.1);
                (QUILL, y.atan2(x), x.hypot(y))
            }
            Self::Fan => (RUMP, PI, 90.),
        }
    }
    /// The spare alone at one texel of the cover: its colour and how much of it is there.
    fn texel(self, cover: &Cover, loose: &[u8], i: usize) -> (V, f64) {
        let painted = texel(&cover.texels, i);
        match self {
            Self::Fan => (painted, f64::from(cover.coverage[Tail as usize][i]) / 16.),
            // White on blue: red tells the feather from the sky behind it.
            Self::Plume => {
                let there = smooth((painted.x - 60.) / 150.) * f64::from(loose[i]) / 16.;
                let alone = (painted - SKY * (1. - there)) * (1. / there.max(0.2));
                (alone, there)
            }
        }
    }
    /// The same between texels.
    fn at(self, cover: &Cover, loose: &[u8], x: f64, y: f64) -> (V, f64) {
        let (x, y) = (x - 0.5, y - 0.5);
        if !(0.0..(WIDTH - 1) as f64).contains(&x) || !(0.0..(HEIGHT - 1) as f64).contains(&y) {
            return (V::default(), 0.);
        }
        let (i, j) = (x as usize, y as usize);
        let (u, v) = (x - i as f64, y - j as f64);
        let base = j * WIDTH + i;
        let mut sum = V::default();
        let mut there = 0.;
        for (k, w) in [
            (base, (1. - u) * (1. - v)),
            (base + 1, u * (1. - v)),
            (base + WIDTH, (1. - u) * v),
            (base + WIDTH + 1, u * v),
        ] {
            let (colour, part) = self.texel(cover, loose, k);
            sum = sum + colour * (part * w);
            there += part * w;
        }
        if there < 1e-6 {
            (V::default(), 0.)
        } else {
            (sum * (1. / there), there)
        }
    }
}

impl Tuft {
    /// Stands the tuft on a body's paint layer and adds it to the body's
    /// matte. `worn` is the colour its feathers take on this bird.
    pub(super) fn plant(
        &self,
        cover: &Cover,
        body: &mut [u8],
        matte: &mut [u8],
        worn: impl Fn(V) -> V,
    ) {
        let loose = SelfMask::build(LOOSE);
        let (root, lie, length) = self.spare.lie();
        let length = length * self.scale;
        let (turn_sin, turn_cos) = self.turn.to_radians().sin_cos();
        let (lie_sin, lie_cos) = lie.sin_cos();
        let across = self.scale * self.wide * if self.flip { -1. } else { 1. };
        let reach = (length * 1.2).ceil() as i32 + 2;
        let (low_x, low_y) = (self.base.0 as i32 - reach, self.base.1 as i32 - reach);
        for y in low_y.max(0)..(low_y + 2 * reach).min(HEIGHT as i32) {
            for x in low_x.max(0)..(low_x + 2 * reach).min(WIDTH as i32) {
                // Four looks at each texel: the spare is drawn smaller than it was painted.
                let mut sum = V::default();
                let mut there = 0.;
                for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                    let (px, py) = (
                        f64::from(x) + dx - self.base.0,
                        f64::from(y) + dy - self.base.1,
                    );
                    // Along the tuft and across it, then back to where it lies on the cover.
                    let along = px * turn_cos + py * turn_sin;
                    let aside = py * turn_cos - px * turn_sin;
                    let (a, b) = (along / self.scale, aside / across);
                    let (colour, part) = self.spare.at(
                        cover,
                        &loose,
                        root.0 + a * lie_cos - b * lie_sin,
                        root.1 + a * lie_sin + b * lie_cos,
                    );
                    // It grows out of the head's own feathers.
                    let part = part * smooth((along / length - 0.10) / 0.22);
                    sum = sum + colour * part;
                    there += part;
                }
                if there < 1e-3 {
                    continue;
                }
                let colour = worn(sum * (self.shade / there));
                let there = there / 4.;
                let i = y as usize * WIDTH + x as usize;
                // Over the head where there is head, and alone where there is sky.
                let head = f64::from(matte[i]) / 16. * (1. - there);
                let over = (colour * there + texel(body, i) * head) * (1. / (there + head));
                body[3 * i..3 * i + 3].copy_from_slice(&[
                    over.x.round().clamp(0., 255.) as u8,
                    over.y.round().clamp(0., 255.) as u8,
                    over.z.round().clamp(0., 255.) as u8,
                ]);
                matte[i] = ((there + head) * 16.).round() as u8;
            }
        }
    }
}

#[test]
fn a_plume_stands_where_it_is_planted_and_grows_the_matte() {
    let cover = Cover::get();
    let mut body = cover.texels.clone();
    let mut matte = cover.coverage[Body as usize].clone();
    let tuft = Tuft {
        spare: Spare::Plume,
        // Clear of the head, in the open sky above it.
        base: (636., 120.),
        turn: -90.,
        scale: 0.6,
        wide: 1.,
        flip: false,
        shade: 1.,
    };
    tuft.plant(cover, &mut body, &mut matte, |c| c);
    // All of it stands above its base, within its own length, and nowhere else.
    let grown: Vec<usize> = (0..WIDTH * HEIGHT)
        .filter(|&i| matte[i] != cover.coverage[Body as usize][i])
        .collect();
    assert!(grown.len() > 200, "the plume added {} texels", grown.len());
    for &i in &grown {
        let (x, y) = (i % WIDTH, i / WIDTH);
        assert!(
            (596..676).contains(&x) && (40..120).contains(&y),
            "plume at {x},{y}"
        );
    }
    // It is the white feather, lifted off the blue it drifted in.
    let solid: Vec<V> = grown
        .iter()
        .filter(|&&i| matte[i] == 16)
        .map(|&i| texel(&body, i))
        .collect();
    assert!(solid.len() > 100);
    let mean = solid.iter().fold(V::default(), |sum, &c| sum + c) * (1. / solid.len() as f64);
    assert!(mean.x > 190. && mean.x > mean.z - 12., "{mean:?}");
}
