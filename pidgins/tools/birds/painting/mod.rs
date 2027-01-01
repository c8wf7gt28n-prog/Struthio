//! Pidgin's bind pose is the flight illustration supplied with the game.
//! All coordinates, lighting and feather patterns come from that single
//! paint layer. Articulated parts share UVs where they meet at the joints.
//!
//! The rest of the cast flies in the same layer, each in its own feathers
//! and vest. A boss wears the head of its own portrait and a rival a crest
//! of the illustration's spare feathers. `casting` says who wears what.
use super::*;
mod bill;
mod casting;
mod colour;
mod crest;
mod expression;
mod heads;
mod joints;
mod marks;
pub(super) mod moods;
pub(super) mod parts;
mod raster;
mod torso;
mod wings;
use std::sync::OnceLock;

/// The point of the cover that a pose carries the body by: the chest.
pub(super) const CHEST: [f64; 2] = [466., 389.];
const WIDTH: usize = 1024;
const HEIGHT: usize = 641;
const TOP: usize = 159;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    DistantWing,
    Tail,
    RightFoot,
    LeftFoot,
    Body,
    Wing,
}
use Part::*;

const ORDER: [Part; 6] = [DistantWing, Tail, RightFoot, LeftFoot, Body, Wing];
/// Points of the painting that the game's skeleton must carry as this one
/// does: three to a wing, crown and hem of the body, the tail's tip and a
/// toe of each foot.
pub(crate) const PROBES: [(Part, f64, f64); 11] = [
    (Body, 583., 219.),
    (Body, 511., 521.),
    (Wing, 316., 354.),
    (Wing, 184., 344.),
    (Wing, 54., 200.),
    (DistantWing, 661., 436.),
    (DistantWing, 795., 344.),
    (DistantWing, 979., 63.),
    (Tail, 208., 452.),
    (LeftFoot, 200., 540.),
    (RightFoot, 240., 600.),
];
/// How far below its hip each foot reaches when it stands, the near one
/// first, in the cover's pixels.
pub(crate) fn toes() -> [f64; 2] {
    joints::Skeleton::toes()
}
impl Part {
    fn outline(self) -> &'static [(i32, i32)] {
        match self {
            Body => torso::BODY,
            Tail => torso::TAIL,
            LeftFoot => torso::NEAR_FOOT,
            RightFoot => torso::FAR_FOOT,
            Wing => wings::NEAR,
            DistantWing => wings::FAR,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Action {
    pub frame: i32,
    pub grounded: bool,
    pub flap: f64,
    pub spread: f64,
    pub bank: f64,
    pub bob: f64,
    pub stride: f64,
    pub lift: f64,
    pub pitch: f64,
    pub tilt: f64,
    pub tail: f64,
    pub nod: f64,
    pub blink: f64,
    pub wave: f64,
    pub bow: f64,
}
impl Action {
    /// The pose part of the way from this one to another. It is drawn as
    /// the pose it is on its way to: whatever is particular to that one
    /// has already begun.
    pub(super) fn toward(&self, to: &Self, along: f64) -> Self {
        let mix = |from: f64, to: f64| from + (to - from) * along;
        Self {
            frame: to.frame,
            grounded: to.grounded,
            flap: mix(self.flap, to.flap),
            spread: mix(self.spread, to.spread),
            bank: mix(self.bank, to.bank),
            bob: mix(self.bob, to.bob),
            stride: mix(self.stride, to.stride),
            lift: mix(self.lift, to.lift),
            pitch: mix(self.pitch, to.pitch),
            tilt: mix(self.tilt, to.tilt),
            tail: mix(self.tail, to.tail),
            nod: mix(self.nod, to.nod),
            blink: mix(self.blink, to.blink),
            wave: mix(self.wave, to.wave),
            bow: mix(self.bow, to.bow),
        }
    }
}

fn smooth(t: f64) -> f64 {
    let q = sat(t);
    q * q * (3. - 2. * q)
}

/// The flight illustration, read once: its texels, the parts cut by
/// their contours, and what a painter would call each texel.
struct Cover {
    /// RGB, WIDTH × HEIGHT.
    texels: Vec<u8>,
    /// How much of each texel belongs to each part, 0..=16.
    coverage: [Vec<u8>; 6],
    /// The texels each part can show: low x, low y, high x, high y.
    extent: [[i32; 4]; 6],
    marks: marks::Marks,
}

impl Cover {
    fn get() -> &'static Self {
        static COVER: OnceLock<Cover> = OnceLock::new();
        COVER.get_or_init(|| {
            let sheet = decode(include_bytes!("cover.webp"), WIDTH, 1536);
            let texels = sheet[3 * WIDTH * TOP..3 * WIDTH * (TOP + HEIGHT)].to_vec();
            Self {
                marks: marks::Marks::read(&texels),
                texels,
                coverage: ORDER.map(|part| SelfMask::build(part.outline())),
                extent: ORDER.map(|part| around(part.outline().iter().copied())),
            }
        })
    }
}

/// One bird's copy of the illustration.
struct Plate {
    /// What the body shows: with the bird's own head or crest.
    body: Vec<u8>,
    /// What wings, tail and feet show. A boss's whiskers lie over the far
    /// wing on the body's layer. The wing itself moves clear of them.
    limbs: Vec<u8>,
    coverage: [Vec<u8>; 6],
    extent: [[i32; 4]; 6],
    /// How the lids rest, for a bird that looks out of Pidgin's own eyes.
    lids: Option<expression::Lids>,
    /// The bird's feathers, which its lids are made of.
    feathers: Option<colour::Curve>,
    /// What lies behind the open bill, for a bird that can shut it.
    throat: Option<bill::Throat>,
}

/// Whether the role is drawn from the painting. Every role is. The toy
/// rig that drew the rivals and the bosses before is kept beside it.
pub(super) fn painted(_role: Role) -> bool {
    true
}

fn plate(role: Role) -> &'static Plate {
    static ART: [OnceLock<Plate>; 10] = [const { OnceLock::new() }; 10];
    ART[role as usize].get_or_init(|| casting::of(role).plate())
}

/// FFmpeg already packs the sheets. Each painting is decoded once, in the
/// offline studio. No extra texture ships in the game.
fn decode(webp: &[u8], width: usize, height: usize) -> Vec<u8> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut process = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-threads",
            "1",
            "-i",
            "pipe:0",
            "-frames:v",
            "1",
            "-threads",
            "1",
            "-pix_fmt",
            "rgb24",
            "-f",
            "rawvideo",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("FFmpeg WebP decoder");
    process.stdin.take().unwrap().write_all(webp).unwrap();
    let output = process.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout.len(), width * height * 3);
    output.stdout
}

/// One texel of an RGB layer.
fn texel(layer: &[u8], i: usize) -> V {
    v3(
        layer[3 * i].into(),
        layer[3 * i + 1].into(),
        layer[3 * i + 2].into(),
    )
}

/// The box around some texels, with the margin the sampler reads.
fn around(points: impl Iterator<Item = (i32, i32)>) -> [i32; 4] {
    let mut bounds = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
    for (x, y) in points {
        bounds = [
            bounds[0].min(x - 2),
            bounds[1].min(y - 2),
            bounds[2].max(x + 2),
            bounds[3].max(y + 2),
        ];
    }
    bounds
}

struct SelfMask;
impl SelfMask {
    // Four scanlines per portrait pixel retain the tips of the primaries.
    fn build(vertices: &[(i32, i32)]) -> Vec<u8> {
        let mut alpha = vec![0u8; WIDTH * HEIGHT];
        let mut scan = vec![];
        for j in 0..HEIGHT * 4 {
            let v = (j as f64 + 0.5) * 0.25;
            scan.clear();
            for (a, b) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
                if (f64::from(a.1) > v) != (f64::from(b.1) > v) {
                    let u = f64::from(a.0)
                        + f64::from(b.0 - a.0) * (v - f64::from(a.1)) / f64::from(b.1 - a.1);
                    scan.push((u * 4.).round() as usize);
                }
            }
            scan.sort_unstable();
            for span in scan.chunks_exact(2) {
                for x in span[0]..span[1] {
                    alpha[(j / 4) * WIDTH + x / 4] += 1;
                }
            }
        }
        alpha
    }
}
impl Plate {
    fn sample(&self, part: Part, uv: V) -> Option<(V, f64)> {
        let (x, y) = (uv.x - 0.5, uv.y - 0.5);
        let (i, j) = (x as usize, y as usize);
        if i + 1 >= WIDTH || j + 1 >= HEIGHT {
            return None;
        }
        let base = j * WIDTH + i;
        let mask = &self.coverage[part as usize];
        let layer = if part == Body {
            &self.body
        } else {
            &self.limbs
        };
        let (u, v) = (x - i as f64, y - j as f64);
        let mut sum = V::default();
        let mut alpha = 0.;
        for (k, w) in [
            (base, (1. - u) * (1. - v)),
            (base + 1, u * (1. - v)),
            (base + WIDTH, (1. - u) * v),
            (base + WIDTH + 1, u * v),
        ] {
            if mask[k] == 0 {
                continue;
            }
            let mut a = f64::from(mask[k]) * (w / 16.);
            // The sleeve is painted on the body. Feather the moving
            // arm into this shared patch without rotating the cuff.
            if part == Wing && self.coverage[Body as usize][k] > 0 {
                a *= smooth((397. - uv.x) / 48.) * smooth((411. - uv.y) / 20.);
            }
            sum = sum + texel(layer, k) * a;
            alpha += a;
        }
        if alpha < 0.001 {
            None
        } else {
            Some((sum * (1. / alpha), alpha))
        }
    }
}

#[test]
fn cover_pose_preserves_painted_features() {
    let mut studio = Studio::new(10);
    let reference = plate(Pidgin);
    let portrait = crate::rig::cell(Pidgin, 63, &mut studio, 10);
    // The projected eye, bill, bib, jacket, primaries and tail must
    // still match the corresponding features on the supplied cover.
    for (part, x, y) in [
        (Body, 584., 170.),
        (Body, 623., 244.),
        (Body, 526., 343.),
        (Body, 414., 461.),
        (Wing, 150., 301.),
        (DistantWing, 831., 289.),
        (Tail, 208., 452.),
    ] {
        let (cx, cy, fit) = match part {
            Wing => (380., 354., 0.76),
            DistantWing => (612., 436., 0.68),
            _ => (0., 0., 1.),
        };
        let u = (440.0_f64 + 0.85 * (cx + (x - cx) * fit - 466.)).floor();
        let v = (491.0_f64 + 0.85 * (cy + (y - cy) * fit - 389.)).floor();
        let uv = v3(
            cx + (466. + (u + 0.5 - 440.) / 0.85 - cx) / fit,
            cy + (389. + (v + 0.5 - 491.) / 0.85 - cy) / fit,
            0.,
        );
        let (ink, a) = reference
            .sample(part, uv)
            .unwrap_or_else(|| panic!("feature outside matte at {x},{y}"));
        let offset = 4 * (u as usize + 960 * v as usize);
        let px = &portrait[offset..offset + 4];
        let diff = (ink - v3(px[0].into(), px[1].into(), px[2].into())).norm();
        assert!(
            diff < 1. && a > 0.999 && px[3] == 255,
            "changed cover feature at {x},{y}"
        );
    }
}
