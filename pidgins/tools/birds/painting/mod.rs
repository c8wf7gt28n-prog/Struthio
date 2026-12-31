//! Pidgin's bind pose is the flight illustration supplied with the game.
//! All coordinates, lighting and feather patterns come from that single
//! paint layer. Articulated parts share UVs where they meet at the joints.
//!
//! The bosses fly in the same layer. Each boss's plate is that illustration
//! wearing the head of the boss's own portrait, with a matte that says how
//! far the new head, its crown and its whiskers reach beyond Pidgin's.
use super::*;
mod expression;
mod joints;
mod raster;
mod torso;
mod wings;
use std::sync::OnceLock;

const WIDTH: usize = 1024;
const HEIGHT: usize = 641;
const TOP: usize = 159;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    DistantWing,
    Tail,
    RightFoot,
    LeftFoot,
    Body,
    Wing,
}
use Part::*;

const ORDER: [Part; 6] = [DistantWing, Tail, RightFoot, LeftFoot, Body, Wing];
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
}

fn smooth(t: f64) -> f64 {
    let q = sat(t);
    q * q * (3. - 2. * q)
}

struct Plate {
    /// The painting, RGB, WIDTH × HEIGHT.
    texels: Vec<u8>,
    /// How much of each texel belongs to each part, 0..=16.
    coverage: [Vec<u8>; 6],
    /// The texels each part can show: low x, low y, high x, high y.
    extent: [[i32; 4]; 6],
    /// The lids are authored at Pidgin's own eyes.
    blinks: bool,
}

/// Whether the role is drawn from a painted plate, not from the toy rig.
pub(super) fn painted(role: Role) -> bool {
    matches!(
        role,
        Pidgin | Watcher | CartKing | Doorkeeper | Captain | Veteran
    )
}

fn plate(role: Role) -> &'static Plate {
    static ART: [OnceLock<Plate>; 10] = [const { OnceLock::new() }; 10];
    ART[role as usize].get_or_init(|| match role {
        Pidgin => Plate::cover(),
        Watcher => Plate::cast(include_bytes!("plates/watcher.webp")),
        CartKing => Plate::cast(include_bytes!("plates/king.webp")),
        Doorkeeper => Plate::cast(include_bytes!("plates/doorkeeper.webp")),
        Captain => Plate::cast(include_bytes!("plates/captain.webp")),
        Veteran => Plate::cast(include_bytes!("plates/veteran.webp")),
        Bounder | Hunter | Shadow | Messenger => unreachable!("{role:?} has no plate"),
    })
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

impl Plate {
    /// Pidgin: the flight illustration, every part cut by its contour.
    fn cover() -> Self {
        let cover = decode(include_bytes!("cover.webp"), WIDTH, 1536);
        Self {
            texels: cover[3 * WIDTH * TOP..3 * WIDTH * (TOP + HEIGHT)].to_vec(),
            coverage: ORDER.map(|part| SelfMask::build(part.outline())),
            extent: ORDER.map(|part| around(part.outline().iter().copied())),
            blinks: true,
        }
    }
    /// A boss: the painting on the left and the matte of its body, head and
    /// crown on the right. Wings, tail and feet keep Pidgin's contours.
    fn cast(webp: &[u8]) -> Self {
        let pair = decode(webp, 2 * WIDTH, HEIGHT);
        let mut texels = Vec::with_capacity(3 * WIDTH * HEIGHT);
        let mut matte = Vec::with_capacity(WIDTH * HEIGHT);
        for row in pair.chunks_exact(6 * WIDTH) {
            texels.extend_from_slice(&row[..3 * WIDTH]);
            // Sixteen levels, as the contours have. Coding noise stays clear.
            matte.extend(
                row[3 * WIDTH..]
                    .chunks_exact(3)
                    .map(|grey| ((u32::from(grey[0]) * 16 + 127) / 255) as u8),
            );
        }
        let inked = (0..WIDTH * HEIGHT)
            .filter(|&i| matte[i] > 0)
            .map(|i| ((i % WIDTH) as i32, (i / WIDTH) as i32));
        let body = around(inked);
        let mut coverage = ORDER.map(|part| SelfMask::build(part.outline()));
        let mut extent = ORDER.map(|part| around(part.outline().iter().copied()));
        coverage[Body as usize] = matte;
        extent[Body as usize] = body;
        Self {
            texels,
            coverage,
            extent,
            blinks: false,
        }
    }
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
    fn color(&self, i: usize) -> V {
        let at = 3 * i;
        v3(
            self.texels[at].into(),
            self.texels[at + 1].into(),
            self.texels[at + 2].into(),
        )
    }
    fn sample(&self, part: Part, uv: V) -> Option<(V, f64)> {
        let (x, y) = (uv.x - 0.5, uv.y - 0.5);
        let (i, j) = (x as usize, y as usize);
        if i + 1 >= WIDTH || j + 1 >= HEIGHT {
            return None;
        }
        let base = j * WIDTH + i;
        let mask = &self.coverage[part as usize];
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
            let color = self.color(k);
            sum = sum + color * a;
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
    let portrait = Bird::new(Pidgin, 63).cell(&mut studio, 10);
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
