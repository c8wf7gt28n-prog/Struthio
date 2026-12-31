//! Offline texture mastering. Input is the unmodified 5.0 source folder.
//! The mobile encoder reads these lossless masters. No preview or intermediate
//! screenshot is ever used to build a game texture.
use image::{imageops::FilterType, RgbaImage};
use serde_json::{json, Value as V};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug)]
enum Kind {
    Portrait,
    Sky,
    Foreground,
    Story,
    Interface,
    Poster,
    Badge,
    Perch,
    Icon,
}
#[derive(Clone, Copy)]
struct Style {
    fine: f32,
    local: f32,
    curve: f32,
    chroma: f32,
    lift: f32,
    warmth: f32,
}
impl Kind {
    fn style(self, stage: usize) -> Style {
        use Kind::*;
        // Soft skies and the bright play plane receive different contrast.
        // Hold color on the flock, protect the darkest ink, shift the lighting
        // from dawn to the warm seed room as the flight moves indoors.
        let (fine, local, curve, chroma, lift, warmth) = match self {
            Portrait => (0.32, 0.11, 0.18, 0.043, 2.0, 0.12),
            Sky => (
                0.085,
                0.075,
                0.095,
                0.032,
                2.9,
                [0.4, 0.7, -0.42, 0., 0.83, 1.1][stage],
            ),
            Foreground => (
                0.21,
                0.11,
                0.145,
                0.041,
                2.3,
                [0.38, 0.65, -0.34, 0., 0.61, 0.95][stage],
            ),
            Story => (0.34, 0.145, 0.19, 0.056, 3.2, 0.23),
            Interface => (0.25, 0.11, 0.14, 0.047, 2.1, 0.),
            Poster => (0.24, 0.116, 0.135, 0.049, 1.7, 0.25),
            Badge => (0.23, 0.10, 0.16, 0.049, 1.2, 0.42),
            Perch => (0.29, 0.10, 0.157, 0.04, 1.3, 0.24),
            Icon => (0.35, 0.14, 0.21, 0.054, 2.0, 0.30),
        };
        Style {
            fine,
            local,
            curve,
            chroma,
            lift,
            warmth,
        }
    }
}
#[derive(Clone, Copy)]
struct Tile {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}
fn grid(w: usize, h: usize, cw: usize, ch: usize) -> Vec<Tile> {
    assert!(w.is_multiple_of(cw) && h.is_multiple_of(ch));
    (0..h)
        .step_by(ch)
        .flat_map(|y| (0..w).step_by(cw).map(move |x| Tile { x, y, w: cw, h: ch }))
        .collect()
}
fn tiles(base: &Path, name: &str) -> Vec<Tile> {
    let table: V = serde_json::from_slice(&fs::read(base.join(name)).unwrap()).unwrap();
    table
        .as_object()
        .unwrap()
        .values()
        .map(|v| {
            let rect = if v.is_object() { &v["rect"] } else { v };
            let at = |i: usize| rect[i].as_f64().unwrap().round() as usize;
            Tile {
                x: at(0),
                y: at(1),
                w: at(2),
                h: at(3),
            }
        })
        .collect()
}
#[inline]
fn lum(p: &[u8]) -> f32 {
    p[0] as f32 * 0.2126 + p[1] as f32 * 0.7152 + p[2] as f32 * 0.0722
}
/// Alpha-weighted summed-area table. Both 3x3 detail and 11x11 structure
/// are evaluated within the current tile. RGB in transparent pixels never
/// darkens an adjacent outline.
fn restore(src: &RgbaImage, out: &mut RgbaImage, t: Tile, s: Style) {
    let stride = src.width() as usize;
    let m = t.w + 1;
    let mut table = vec![[0u64; 2]; (t.h + 1) * m];
    let index = |x: usize, y: usize| 4 * ((y + t.y) * stride + x + t.x);
    let old = src.as_raw();
    let buf: &mut [u8] = out.as_mut();
    for y in 0..t.h {
        let (mut total, mut mass) = (0, 0);
        for x in 0..t.w {
            let i = index(x, y);
            let a = old[i + 3] as u64;
            total += a * (54 * old[i] as u64 + 183 * old[i + 1] as u64 + 19 * old[i + 2] as u64);
            mass += a;
            let j = (y + 1) * m + x + 1;
            table[j] = [total + table[j - m][0], mass + table[j - m][1]];
        }
    }
    for y in 0..t.h {
        for x in 0..t.w {
            let i = index(x, y);
            // Expand real edge color underneath zero alpha by one texel.
            // GPU bilinear interpolation can then sample the edge cleanly.
            if old[i + 3] == 0 {
                let mut rgb = [0u32; 3];
                let mut wt = 0;
                for sy in y.saturating_sub(1)..=(y + 1).min(t.h - 1) {
                    for sx in x.saturating_sub(1)..=(x + 1).min(t.w - 1) {
                        let j = index(sx, sy);
                        let a = old[j + 3] as u32;
                        wt += a;
                        for c in 0..3 {
                            rgb[c] += a * old[j + c] as u32;
                        }
                    }
                }
                for c in 0..3 {
                    buf[i + c] = ((rgb[c] + wt / 2) / wt.max(1)) as u8;
                }
                continue;
            }
            let mean = |r: usize| {
                let left = x.saturating_sub(r);
                let right = (x + r + 1).min(t.w);
                let top = y.saturating_sub(r) * m;
                let bot = (y + r + 1).min(t.h) * m;
                let box_sum = |k: usize| {
                    table[bot + right][k] + table[top + left][k]
                        - table[bot + left][k]
                        - table[top + right][k]
                };
                box_sum(0) as f32 / (256. * box_sum(1).max(1) as f32)
            };
            let y0 = lum(&old[i..]);
            let fine = mean(1);
            let wide = mean(5);
            let p = y0 / 255.;
            let window = 4. * p * (1. - p);
            let dead_zone = |v: f32| v.signum() * (v.abs() - 1.8).max(0.);
            // Suppress codec grit and limit the boost around dark ink.
            let detail = dead_zone(y0 - fine) * s.fine + dead_zone(fine - wide) * s.local;
            let dehalo = detail / (1. + detail.abs() / 12.);
            let tone = (s.curve * (y0 - 127.5) * 0.5 + s.lift * (1. - p)) * window;
            let adjust = tone + dehalo * (0.48 + 0.52 * window);
            let mut lo = 255u8;
            let mut hi = 0u8;
            for &v in &old[i..i + 3] {
                lo = lo.min(v);
                hi = hi.max(v)
            }
            let sat = s.chroma * (1. - (hi - lo) as f32 / 255.).powi(2);
            for c in 0..3 {
                let k = old[i + c] as f32;
                let tint = [1.0, 0.1, -1.1][c] * s.warmth * window * (p * 4. - 1.);
                let shift = adjust + (k - y0) * sat + tint;
                // Roll off additions in the last few display values.
                let headroom = if shift > 0. { 255. - k } else { k };
                let delta = shift * (headroom / 14.).clamp(0., 1.);
                buf[i + c] = (k + delta).round().clamp(k.min(1.), k.max(254.)) as u8;
            }
        }
    }
}
fn metrics(a: &RgbaImage, b: &RgbaImage) -> V {
    let mut visible = 0u64;
    let mut changed = 0u64;
    let mut max = 0u8;
    let mut shift = 0u64;
    let mut diff = 0u64;
    let mut before = 0.;
    let mut after = 0.;
    for (p, q) in a.pixels().zip(b.pixels()) {
        assert_eq!(p[3], q[3]);
        if p[3] == 0 {
            continue;
        }
        visible += 1;
        changed += u64::from(p != q);
        for k in 0..3 {
            let delta = p[k].abs_diff(q[k]);
            diff += delta as u64;
            max = max.max(delta);
            shift += u64::from((q[k] == 0 || q[k] == 255) && q[k] != p[k]);
        }
        before += lum(&p.0) as f64;
        after += lum(&q.0) as f64;
    }
    assert!(changed > 0 && visible > 0);
    assert_eq!(shift, 0);
    let round = |x: f64| (x * 1000.).round() / 1000.;
    json!({"visible":visible,"changed":changed,"changed_percent":round(100.*changed as f64/visible as f64),
        "mean_channel_change":round(diff as f64/(visible as f64*3.)),"max_channel_change":max,
        "new_extreme_channels":shift,"mean_luminance_shift":round((after-before)/visible as f64),"alpha_preserved":true})
}
fn main() {
    let args: Vec<_> = env::args_os().collect();
    assert_eq!(
        args.len(),
        3,
        "supply separate input (5.0 project) and output (lossless master) roots"
    );
    let base = PathBuf::from(&args[1]).canonicalize().unwrap();
    let dest = PathBuf::from(&args[2]).canonicalize().unwrap();
    assert_ne!(base, dest);
    let src = base.join("assets");
    let out = dest.join("assets");
    let mut work = vec![];
    use Kind::*;
    for (name, kind, w, h) in [
        ("cinema-panels.webp", Story, 384, 219),
        ("start-screen.webp", Poster, 1024, 1536),
        ("flock.webp", Portrait, 384, 384),
        ("medals.webp", Badge, 240, 240),
        ("rush.webp", Poster, 1056, 396),
        ("icon-512.png", Icon, 512, 512),
        ("wing.png", Interface, 288, 288),
        ("arena/decks.png", Perch, 0, 0),
        ("arena/fx.png", Interface, 0, 0),
    ] {
        work.push((name.to_string(), kind, w, h, 0))
    }
    for i in 0..6 {
        work.push((
            format!("backgrounds/stage-{i}-rear.webp"),
            Sky,
            768,
            2112,
            i,
        ));
        work.push((
            format!("backgrounds/stage-{i}-near.webp"),
            Foreground,
            768,
            3584,
            i,
        ));
        work.push((format!("arena/map-{i}.webp"), Interface, 192, 528, i));
    }
    let mut report = Vec::new();
    for (name, kind, cw, ch, stage) in work {
        let before = fs::read(src.join(&name)).unwrap();
        let input = image::load_from_memory(&before).unwrap().into_rgba8();
        let (w, h) = input.dimensions();
        let regions = if cw == 0 {
            tiles(&src, &name.replace(".png", ".json"))
        } else {
            grid(w as usize, h as usize, cw, ch)
        };
        let mut result = input.clone();
        for t in &regions {
            assert!(t.x + t.w <= w as usize && t.y + t.h <= h as usize);
            restore(&input, &mut result, *t, kind.style(stage));
        }
        let path = out.join(&name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        result.save(&path).unwrap();
        let bytes = fs::read(&path).unwrap();
        let decoded = image::load_from_memory(&bytes).unwrap().into_rgba8();
        assert_eq!(
            result.as_raw().as_slice(),
            decoded.as_raw().as_slice(),
            "lossless verification failed for {name}"
        );
        let stats = metrics(&input, &decoded);
        println!(
            "{name} {} bytes, {}% visible pixels changed",
            bytes.len(),
            stats["changed_percent"]
        );
        report.push(json!({"file":name,"style":format!("{kind:?}"),"tiles":regions.len(),"size":[w,h],
                           "input_crc32":format!("{:08x}",crc32fast::hash(&before)),"master_crc32":format!("{:08x}",crc32fast::hash(&bytes)),"changes":stats}));
        if name == "icon-512.png" {
            fs::copy(&path, dest.join("android/res/drawable-nodpi/pidgins.png")).unwrap();
            let rgb = image::DynamicImage::ImageRgba8(result).into_rgb8();
            image::imageops::resize(&rgb, 1024, 1024, FilterType::Lanczos3)
                .save(dest.join("ios/Pidgins/Assets.xcassets/AppIcon.appiconset/AppIcon.png"))
                .unwrap();
        }
    }
    fs::write(
        dest.join("texture-report.json"),
        serde_json::to_string_pretty(&report).unwrap(),
    )
    .unwrap();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adjacent_cells_never_leak() {
        let mut a = RgbaImage::from_pixel(8, 8, image::Rgba([98, 123, 140, 255]));
        let mut b = a.clone();
        let tile = Tile {
            x: 0,
            y: 0,
            w: 4,
            h: 8,
        };
        restore(&a, &mut b, tile, Kind::Portrait.style(0));
        for y in 0..8 {
            for x in 4..8 {
                a.put_pixel(x, y, image::Rgba([255; 4]))
            }
        }
        let mut c = a.clone();
        restore(&a, &mut c, tile, Kind::Portrait.style(0));
        for y in 0..8 {
            for x in 0..4 {
                assert_eq!(b.get_pixel(x, y), c.get_pixel(x, y));
            }
        }
    }
}
