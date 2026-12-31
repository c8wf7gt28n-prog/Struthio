//! Pidgin's bind pose is the flight illustration supplied with the game.
//! All coordinates, lighting and feather patterns come from that single
//! paint layer. Articulated parts share UVs where they meet at the joints.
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
    texels: Vec<u8>,
    coverage: [Vec<u8>; 6],
}
fn plate() -> &'static Plate {
    static ART: OnceLock<Plate> = OnceLock::new();
    ART.get_or_init(|| {
        // FFmpeg is already used to pack the sheets. Decode the cover only
        // once, in the offline studio. No extra texture ships in the game.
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
        process
            .stdin
            .take()
            .unwrap()
            .write_all(include_bytes!("cover.webp"))
            .unwrap();
        let output = process.wait_with_output().unwrap();
        assert!(output.status.success());
        assert_eq!(output.stdout.len(), WIDTH * 1536 * 3);
        Plate {
            texels: output.stdout,
            coverage: ORDER.map(|part| SelfMask::build(part.outline())),
        }
    })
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
        let at = 3 * (i + WIDTH * TOP);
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
    let reference = plate();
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
