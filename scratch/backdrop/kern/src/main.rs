use std::hint::black_box;
use std::time::Instant;
use struthio::art::decode;

const W: usize = 768;
const H: usize = 1152;

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn time(name: &str, mut f: impl FnMut()) {
    let mut samples = Vec::new();
    for _ in 0..200 {
        let t = Instant::now();
        f();
        samples.push(t.elapsed().as_secs_f64() * 1e3);
    }
    println!("{name:40} {:.3} ms", median(samples));
}

#[inline]
fn over_swar(top: u32, under: u32) -> u32 {
    let keep = 255 - (top >> 24);
    let rb = (under & 0x00ff_00ff) * keep + 0x0080_0080;
    let rb = ((rb + ((rb >> 8) & 0x00ff_00ff)) >> 8) & 0x00ff_00ff;
    let ag = ((under >> 8) & 0x00ff_00ff) * keep + 0x0080_0080;
    let ag = (ag + ((ag >> 8) & 0x00ff_00ff)) & 0xff00_ff00;
    top.wrapping_add(rb | ag)
}

#[inline]
fn over_u64(top: u32, under: u32) -> u32 {
    let keep = (255 - (top >> 24)) as u64;
    let u = under as u64;
    let wide = (u & 0x00ff_00ff) | ((u & 0xff00_ff00) << 24);
    let v = wide * keep + 0x0080_0080_0080_0080;
    let v = ((v + ((v >> 8) & 0x00ff_00ff_00ff_00ff)) >> 8) & 0x00ff_00ff_00ff_00ff;
    top.wrapping_add((v as u32) | ((v >> 24) as u32))
}

#[inline]
fn over_bytes(top: u32, under: u32) -> u32 {
    let t = top.to_le_bytes();
    let u = under.to_le_bytes();
    let keep = 255 - t[3] as u32;
    let mix = |i: usize| {
        let x = u[i] as u32 * keep + 128;
        (t[i] as u32 + ((x + (x >> 8)) >> 8)) as u8
    };
    u32::from_le_bytes([mix(0), mix(1), mix(2), mix(3)])
}

#[inline]
fn lift_swar(pixel: u32, delta: u32, gain: u32) -> u32 {
    let rb = (pixel & 0x00ff_00ff) + ((((delta & 0x00ff_00ff) * gain) >> 8) & 0x00ff_00ff);
    let rb = (rb | (((rb >> 8) & 0x0001_0001) * 0xff)) & 0x00ff_00ff;
    let g = ((pixel >> 8) & 0xff) + ((((delta >> 8) & 0xff) * gain) >> 8);
    let g = g.min(255);
    rb | g << 8 | (pixel & 0xff00_0000)
}

#[inline]
fn lift_bytes(pixel: u32, delta: u32, gain: u32) -> u32 {
    let p = pixel.to_le_bytes();
    let d = delta.to_le_bytes();
    let up = |i: usize| (p[i] as u32 + ((d[i] as u32 * gain) >> 8)).min(255) as u8;
    u32::from_le_bytes([up(0), up(1), up(2), p[3]])
}

fn main() {
    let rear = decode(include_bytes!("/home/user/Struthio/.claude/worktrees/wf_0a97d10a-670-2/arcade/assets/art/background-rear.webp"));
    let near = decode(include_bytes!("/home/user/Struthio/.claude/worktrees/wf_0a97d10a-670-2/arcade/assets/art/background-near.webp"));
    let rear = rear.pixels().to_vec();
    let near = near.pixels().to_vec();
    let mut frame = vec![0u32; W * H];

    time("memcpy rows", || {
        for j in 0..H {
            frame[j * W..(j + 1) * W].copy_from_slice(&rear[(1152 + j) * W..(1153 + j) * W]);
        }
        black_box(&mut frame);
    });
    time("memcpy whole", || {
        frame.copy_from_slice(&rear[1152 * W..2304 * W]);
        black_box(&mut frame);
    });
    // blend 30% of each row (first 230 px)
    let n = 230;
    for (name, f) in [("over_swar", over_swar as fn(u32, u32) -> u32), ("over_u64", over_u64), ("over_bytes", over_bytes)] {
        time(&format!("blend 30% fnptr {name}"), || {
            for j in 0..H {
                let top = &near[(1536 + j * 2 / 3) * W..][..n];
                let out = &mut frame[j * W..][..n];
                for (o, t) in out.iter_mut().zip(top) {
                    *o = f(*t, *o);
                }
            }
            black_box(&mut frame);
        });
    }
    time("blend 30% over_swar inline", || {
        for j in 0..H {
            let top = &near[(1536 + j * 2 / 3) * W..][..n];
            let out = &mut frame[j * W..][..n];
            for (o, t) in out.iter_mut().zip(top) {
                *o = over_swar(*t, *o);
            }
        }
        black_box(&mut frame);
    });
    time("blend 30% over_u64 inline", || {
        for j in 0..H {
            let top = &near[(1536 + j * 2 / 3) * W..][..n];
            let out = &mut frame[j * W..][..n];
            for (o, t) in out.iter_mut().zip(top) {
                *o = over_u64(*t, *o);
            }
        }
        black_box(&mut frame);
    });
    time("blend 30% over_bytes inline", || {
        for j in 0..H {
            let top = &near[(1536 + j * 2 / 3) * W..][..n];
            let out = &mut frame[j * W..][..n];
            for (o, t) in out.iter_mut().zip(top) {
                *o = over_bytes(*t, *o);
            }
        }
        black_box(&mut frame);
    });
    // lift on 340 rows dense
    let gain = black_box(77u32);
    time("lift 340 rows swar inline", || {
        for j in 0..340 {
            let d = &rear[(1700 + j) * W..][..W];
            let out = &mut frame[(600 + j) * W..][..W];
            for (o, d) in out.iter_mut().zip(d) {
                *o = lift_swar(*o, *d, gain);
            }
        }
        black_box(&mut frame);
    });
    time("lift 340 rows bytes inline", || {
        for j in 0..340 {
            let d = &rear[(1700 + j) * W..][..W];
            let out = &mut frame[(600 + j) * W..][..W];
            for (o, d) in out.iter_mut().zip(d) {
                *o = lift_bytes(*o, *d, gain);
            }
        }
        black_box(&mut frame);
    });
    // fused: out = lift(base, delta)
    time("lift fused 340 rows swar", || {
        for j in 0..340 {
            let b = &rear[(1700 + j) * W..][..W];
            let d = &rear[(1300 + j) * W..][..W];
            let out = &mut frame[(600 + j) * W..][..W];
            for ((o, b), d) in out.iter_mut().zip(b).zip(d) {
                *o = lift_swar(*b, *d, gain);
            }
        }
        black_box(&mut frame);
    });
}
