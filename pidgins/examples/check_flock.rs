//! From the 6.0 Rust source directory, run
//! cargo run --release --locked --example check_flock -- /path/to/PIDGINS-5.2
//! Both inputs are decoded from the game assets. No rendering or GPU is needed.
use image::RgbaImage;
use serde_json::{json, Value};
use std::{env, path::Path};

const NAMES: [&str; 10] = [
    "Pidgin",
    "Bounder",
    "Hunter",
    "Shadow",
    "The Lot Watcher",
    "The Cart Corral King",
    "The Doorkeeper",
    "The Aisle Captain",
    "The Seed Veteran",
    "Messenger",
];

struct Sheet {
    present: usize,
    median_coverage_pct: f64,
    body_band_width: f64,
    neutral_height: u32,
    toe_y: u32,
}

// Use the same neutral standing pose and fixed band in both releases.
// Alpha weighting counts partially covered pixels proportionally. Folded
// feathers in the band count, so this is a silhouette measure, not a mesh radius.
fn neutral(img: &RgbaImage, edge: u32) -> (f64, u32, u32) {
    let start = (edge * 65).div_ceil(100);
    let end = edge * 75 / 100;
    let mut band = 0_u64;
    let (mut top, mut bottom) = (edge, 0);
    for y in 0..edge {
        for x in 0..edge {
            let alpha = img.get_pixel(x, y)[3];
            if (start..end).contains(&y) {
                band += u64::from(alpha);
            }
            if alpha > 0 {
                top = top.min(y);
                bottom = bottom.max(y);
            }
        }
    }
    assert!(band > 0);
    let width = band as f64 / (255. * f64::from(end - start));
    (width, bottom - top + 1, bottom)
}

fn inspect(path: &Path, role: usize, gallery: bool) -> Sheet {
    let (kind, edge, cols, rows) = if gallery {
        ("face", 384, 4, 4)
    } else {
        ("flight", 192, 9, 8)
    };
    let img = image::open(path.join(format!("{kind}{role}.webp")))
        .unwrap()
        .into_rgba8();
    assert_eq!(img.dimensions(), (edge * cols, edge * rows));
    let mut area = Vec::new();
    for index in 0..cols * rows {
        let (left, top) = (index % cols * edge, index / cols * edge);
        let mut alpha = 0_u64;
        let mut border = 0;
        for y in 0..edge {
            for x in 0..edge {
                let a = img.get_pixel(left + x, top + y)[3];
                alpha += u64::from(a);
                if x == 0 || x == edge - 1 || y == 0 || y == edge - 1 {
                    border |= a;
                }
            }
        }
        // The original studio reserves three character-specific gestures.
        // Padding and unused gestures should have no visible pixels.
        let painted = if gallery {
            match index {
                5 => matches!(role, 6 | 8),
                9 => role == 7,
                13 => role == 1,
                _ => index < 14,
            }
        } else {
            index < 67
        };
        assert_eq!(
            alpha > 0,
            painted,
            "{kind} {role}/{index} unexpected occupancy"
        );
        assert_eq!(border, 0, "{kind} {role}/{index} touches cell edge");
        if painted {
            area.push(alpha)
        }
    }
    area.sort_unstable();
    let midpoint = (area[(area.len() - 1) / 2] + area[area.len() / 2]) as f64 / 2.;
    let (body_band_width, neutral_height, toe_y) = neutral(&img, edge);
    Sheet {
        present: area.len(),
        median_coverage_pct: 100. * midpoint / (255. * f64::from(edge * edge)),
        body_band_width,
        neutral_height,
        toe_y,
    }
}

fn change(old: f64, new: f64) -> f64 {
    100. * (old - new) / old
}
fn round(v: f64) -> f64 {
    (v * 100.).round() / 100.
}

fn compare(old: &Sheet, new: &Sheet) -> Value {
    assert_eq!(old.present, new.present);
    assert!(
        old.toe_y.abs_diff(new.toe_y) <= 1,
        "neutral toe line shifted"
    );
    json!({
        "drawings":new.present,
        "width_px":[round(old.body_band_width),round(new.body_band_width)],
        "width_reduction_pct":round(change(old.body_band_width,new.body_band_width)),
        "neutral_height_px":[old.neutral_height,new.neutral_height],
        "neutral_toe_y":[old.toe_y,new.toe_y],
        "median_occupied_area_pct":[round(old.median_coverage_pct),round(new.median_coverage_pct)],
    })
}

fn main() {
    let baseline = env::args_os()
        .nth(1)
        .expect("Pass the 5.2 Rust project folder");
    let old = Path::new(&baseline).join("assets/birds");
    let new = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/art/birds");
    let mut rows = Vec::new();
    let mut deltas = Vec::new();
    let (mut flights, mut portraits) = (0, 0);
    for (role, name) in NAMES.iter().enumerate() {
        let boss = (4..=8).contains(&role);
        let mut bird = json!({"name":name,"build":if boss {"broad"}else{"slim"}});
        for gallery in [false, true] {
            let before = inspect(&old, role, gallery);
            let after = inspect(&new, role, gallery);
            let delta = change(before.body_band_width, after.body_band_width);
            if boss {
                let kind = if gallery { "face" } else { "flight" };
                let file = format!("{kind}{role}.webp");
                let a = image::open(old.join(&file)).unwrap().into_rgba8();
                let b = image::open(new.join(&file)).unwrap().into_rgba8();
                assert!(
                    a.pixels().zip(b.pixels()).all(|(x, y)| x[3] == y[3]),
                    "{name} silhouette changed in {kind}"
                );
            } else {
                assert!(delta > 0., "{name} did not get narrower");
                if gallery {
                    deltas.push(delta);
                }
            }
            if gallery {
                portraits += after.present;
            } else {
                flights += after.present;
            }
            bird[if gallery { "portrait" } else { "flight" }] = compare(&before, &after);
        }
        rows.push(bird);
    }
    assert_eq!((flights, portraits), (670, 114));
    assert_eq!(deltas.len(), 5);
    deltas.sort_by(f64::total_cmp);
    let report = json!({
        "pair_order":["5.2","6.0"],
        "width_method":"Mean alpha-covered pixels per row in the 65–75% height band of neutral cell 0, including folded feathers.",
        "area_method":"Median percentage of cell area covered by the whole drawing, weighted by alpha, across painted poses.",
        "toe_method":"Lowest nontransparent row of neutral cell 0, counting from zero at the top.",
        "cell_edge_px":{"flight":192,"portrait":384},
        "drawings":{"flight":flights,"portrait":portraits},
        "nontransparent_border_pixels":0,
        "boss_alpha_matches_5_2":true,
        "slim_portrait_width_reduction_pct":{
            "min":round(deltas[0]),"max":round(deltas[deltas.len()-1]),
            "mean":round(deltas.iter().sum::<f64>() / deltas.len() as f64)
        },
        "birds":rows
    });
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
