//! Offline mastering of the supplied soundtrack. Compile with stable rustc.
//! Input is stereo 44.1 kHz little-endian float. Output is dithered s16le.
use std::{env, f64::consts::PI, fs};
const RATE: f64 = 44100.;
const TAU: f64 = 2. * PI;
type Stereo = [f64; 2];

#[derive(Default)]
struct Eq {
    b: [f64; 3],
    a: [f64; 2],
    z: [[f64; 2]; 2],
}
impl Eq {
    fn biquad(b: [f64; 3], a: [f64; 3]) -> Self {
        Self {
            b: b.map(|n| n / a[0]),
            a: [a[1] / a[0], a[2] / a[0]],
            ..Default::default()
        }
    }
    fn cut(hz: f64) -> Self {
        let w = TAU * hz / RATE;
        let c = w.cos();
        let f = w.sin() / 2f64.sqrt();
        Self::biquad(
            [(1. + c) / 2., -1. - c, (1. + c) / 2.],
            [1. + f, -2. * c, 1. - f],
        )
    }
    fn bell(hz: f64, q: f64, db: f64) -> Self {
        let w = TAU * hz / RATE;
        let g = 10f64.powf(db / 40.);
        let b = -2. * w.cos();
        let f = w.sin() / (2. * q);
        Self::biquad([1. + f * g, b, 1. - f * g], [1. + f / g, b, 1. - f / g])
    }
    fn process(&mut self, x: Stereo) -> Stereo {
        let mut out = [0.; 2];
        for ch in 0..2 {
            let y = x[ch] * self.b[0] + self.z[ch][0];
            self.z[ch][0] = x[ch] * self.b[1] - y * self.a[0] + self.z[ch][1];
            self.z[ch][1] = x[ch] * self.b[2] - y * self.a[1];
            out[ch] = y;
        }
        out
    }
}

// Stereo-linked RMS follower. Slow broadband control preserves attacks.
// A faster detector only softens the upper-mid EQ during bright passages.
struct Envelope {
    power: f64,
    rise: f64,
    fall: f64,
    threshold: f64,
    ratio: f64,
    max_db: f64,
}
impl Envelope {
    fn new(rise: f64, fall: f64, threshold: f64, ratio: f64, max_db: f64) -> Self {
        let coefficient = |ms: f64| 1. - (-1000. / (ms * RATE)).exp();
        Self {
            power: 0.,
            rise: coefficient(rise),
            fall: coefficient(fall),
            threshold,
            ratio,
            max_db,
        }
    }
    fn db(&mut self, s: Stereo) -> f64 {
        let instant = (s[0] * s[0] + s[1] * s[1]) * 0.5;
        self.power += (instant - self.power)
            * if instant > self.power {
                self.rise
            } else {
                self.fall
            };
        let over = 10. * self.power.max(1e-12).log10() - self.threshold;
        let excess = if over < -3. {
            0.
        } else if over > 3. {
            over
        } else {
            (over + 3.).powi(2) / 12.
        };
        (excess * (1. - 1. / self.ratio)).min(self.max_db)
    }
}
fn peak(s: Stereo) -> f64 {
    s[0].abs().max(s[1].abs())
}
fn db(x: f64) -> f64 {
    20. * x.max(1e-12).log10()
}
fn metrics(label: &str, data: &[Stereo]) {
    let rms =
        (data.iter().map(|[l, r]| l * l + r * r).sum::<f64>() / (2. * data.len() as f64)).sqrt();
    let top = data.iter().copied().map(peak).fold(0., f64::max);
    println!(
        "{label}: {:.6} seconds, {} frames, {:.2} dBFS sample peak, {:.2} dBFS RMS, {:.2} dB crest",
        data.len() as f64 / RATE,
        data.len(),
        db(top),
        db(rms),
        db(top / rms)
    );
}
fn main() {
    let args: Vec<String> = env::args().collect();
    let input = fs::read(&args[1]).expect("decoded stereo input");
    let mut frames: Vec<Stereo> = input
        .chunks_exact(8)
        .map(|raw| {
            [
                f32::from_le_bytes(raw[..4].try_into().unwrap()) as f64,
                f32::from_le_bytes(raw[4..].try_into().unwrap()) as f64,
            ]
        })
        .collect();
    assert_eq!(
        frames.len(),
        7_925_760,
        "Expected the original 44.1 kHz PIDGINS 4.0 music master"
    );
    metrics("Decoded source", &frames);

    let mut bass = Eq::cut(25.);
    let mut width = Eq::cut(86.);
    let mut body = Eq::bell(134., 0.91, 0.84);
    let mut low_mid = Eq::bell(380., 0.83, -1.45);
    let mut presence = Eq::bell(3150., 0.84, 1.25);
    let mut air = Eq::bell(8790., 0.64, 1.14);
    let mut glare_detector = Eq::cut(4270.);
    let mut glare_cut = Eq::bell(5180., 0.83, -2.3);
    let mut glare = Envelope::new(10., 145., -32., 1.55, 2.3);
    let mut bus = Envelope::new(48., 387., -15.8, 1.39, 1.95);
    let (mut dynamics, mut deharsh, mut gain) = (0f64, 0f64, 1f64);
    let mut norm = 0f64;
    let mut before = 0f64;
    let mut after = 0f64;
    for frame in &mut frames {
        let raw = *frame;
        let [l, r] = bass.process(raw);
        let mid = (l + r) * 0.5;
        let side = width.process([(l - r) * 0.5, 0.])[0] * 1.045;
        let eq =
            air.process(presence.process(low_mid.process(body.process([mid + side, mid - side]))));
        let s = glare.db(glare_detector.process(eq));
        let trim = glare_cut.process(eq);
        let cleaned = [
            eq[0] + (trim[0] - eq[0]) * s / 2.3,
            eq[1] + (trim[1] - eq[1]) * s / 2.3,
        ];
        let reduction = bus.db(cleaned);
        let target = 10f64.powf((0.66 - reduction) / 20.);
        gain += (target - gain) * 0.0032;
        *frame = cleaned.map(|x| x * gain);
        dynamics = dynamics.max(reduction);
        deharsh = deharsh.max(s);
        for ch in 0..2 {
            norm += (frame[ch] - raw[ch]).powi(2);
            before += raw[ch] * raw[ch];
            after += frame[ch] * frame[ch];
        }
    }
    println!("Max broadband reduction {:.2} dB, max upper-band cut {:.2} dB, residual {:.2} dB relative to input, RMS change {:+.2} dB",dynamics,deharsh,10.*(norm/before).log10(),10.*(after/before).log10());

    // The original fades below -47 dBFS for about three seconds. Overlap
    // the remaining reverb under the next attack. No time or pitch change.
    // Choose the quietest joint stereo crossing, preserving adjacent samples
    // at wraparound. Keep the attack at full strength under the decaying tail.
    let start = 176 * 44100 + 30870;
    let stop = 177 * 44100 + 13230;
    let score = |i: usize| {
        let [l, r] = frames[i];
        let [a, b] = frames[i - 1];
        peak([l - a, r - b]) + 0.14 * peak([l, r])
    };
    let cut = (start..stop)
        .min_by(|&a, &b| score(a).total_cmp(&score(b)))
        .unwrap();
    let blend = frames.len() - cut;
    for j in 0..blend {
        let tail = frames[cut + j];
        let level = 0.5 + 0.5 * (PI * j as f64 / blend as f64).cos();
        for ch in 0..2 {
            frames[j][ch] += tail[ch] * level;
        }
    }
    frames.truncate(cut);
    println!(
        "Overlap {:.4} s, seam delta {:.1} dBFS",
        blend as f64 / RATE,
        db(peak([
            frames[0][0] - frames[cut - 1][0],
            frames[0][1] - frames[cut - 1][1]
        ]))
    );
    metrics("Remaster", &frames);
    let mut seed = 0x7ae4132du32;
    let mut noise = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f64 / 4294967296.
    };
    let mut out = Vec::with_capacity(4 * cut);
    for frame in frames {
        for sample in frame {
            assert!(sample.abs() < 0.8);
            let quantized = (sample * 32768. + noise() - noise()).round() as i16;
            out.extend(quantized.to_le_bytes());
        }
    }
    fs::write(&args[2], out).expect("master PCM");
}
