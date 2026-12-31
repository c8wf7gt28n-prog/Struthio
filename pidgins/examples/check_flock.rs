//! Looks over the flock's finished sheets, as the game ships them:
//! cargo run --release --locked --example check_flock
//! Every bird has all 67 flight drawings and all 14 portraits, each inside its
//! cell, and all ten stand on one toe line in one body. Prints the measurements
//! kept in reports/bird-report.json. The sheets are decoded; nothing is rendered.
use image::RgbaImage;
use serde_json::{json, Value};
use std::path::Path;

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

/// A kind of sheet: its file, the edge of a cell, the cells across and down,
/// and how many of them hold a drawing.
struct Kind {
    name: &'static str,
    edge: u32,
    across: u32,
    down: u32,
    drawings: u32,
}
const FLIGHT: Kind = Kind {
    name: "flight",
    edge: 192,
    across: 9,
    down: 8,
    drawings: 67,
};
const PORTRAIT: Kind = Kind {
    name: "face",
    edge: 384,
    across: 4,
    down: 4,
    drawings: 14,
};

struct Sheet {
    median_coverage_pct: f64,
    body_band_width: f64,
    standing_height: u32,
    toe_y: u32,
}

/// The standing drawing, cell 0: its width across a fixed band of the body,
/// its height, and its lowest row. Alpha counts a part-covered pixel in
/// proportion, and folded feathers in the band count, so the width is of the
/// silhouette.
fn standing(img: &RgbaImage, edge: u32) -> (f64, u32, u32) {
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

fn inspect(birds: &Path, role: usize, kind: &Kind) -> Sheet {
    let name = kind.name;
    let img = image::open(birds.join(format!("{name}{role}.webp")))
        .unwrap()
        .into_rgba8();
    let edge = kind.edge;
    assert_eq!(img.dimensions(), (edge * kind.across, edge * kind.down));
    let mut area = Vec::new();
    for index in 0..kind.across * kind.down {
        let (left, top) = (index % kind.across * edge, index / kind.across * edge);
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
        let drawn = index < kind.drawings;
        assert_eq!(
            alpha > 0,
            drawn,
            "{name} {role}/{index}: a drawing is missing, or padding is not clear"
        );
        assert_eq!(
            border, 0,
            "{name} {role}/{index} touches the edge of its cell"
        );
        if drawn {
            area.push(alpha)
        }
    }
    area.sort_unstable();
    let midpoint = (area[(area.len() - 1) / 2] + area[area.len() / 2]) as f64 / 2.;
    let (body_band_width, standing_height, toe_y) = standing(&img, edge);
    Sheet {
        median_coverage_pct: 100. * midpoint / (255. * f64::from(edge * edge)),
        body_band_width,
        standing_height,
        toe_y,
    }
}

fn round(v: f64) -> f64 {
    (v * 100.).round() / 100.
}

fn measured(kind: &Kind, sheet: &Sheet) -> Value {
    json!({
        "drawings": kind.drawings,
        "width_px": round(sheet.body_band_width),
        "standing_height_px": sheet.standing_height,
        "toe_y": sheet.toe_y,
        "median_occupied_area_pct": round(sheet.median_coverage_pct),
    })
}

fn main() {
    let birds = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/art/birds");
    let mut rows = Vec::new();
    let mut toes: [Vec<u32>; 2] = [Vec::new(), Vec::new()];
    let mut widths: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
    for (role, name) in NAMES.iter().enumerate() {
        let mut bird = json!({ "name": name });
        for (which, kind) in [FLIGHT, PORTRAIT].iter().enumerate() {
            let sheet = inspect(&birds, role, kind);
            toes[which].push(sheet.toe_y);
            widths[which].push(sheet.body_band_width);
            bird[if which == 0 { "flight" } else { "portrait" }] = measured(kind, &sheet);
        }
        rows.push(bird);
    }
    // One toe line for the whole flock, to the pixel: a bird lands on it. And
    // one body: every bird is the cover's painting in its own feathers.
    for toes in &toes {
        assert!(toes.iter().all(|toe| toe == &toes[0]), "toe lines {toes:?}");
    }
    for widths in &widths {
        let apart = |w: &f64| (w - widths[0]).abs();
        assert!(widths.iter().all(|w| apart(w) < 1.), "widths {widths:?}");
    }
    let flock = NAMES.len() as u32;
    let report = json!({
        "edition": env!("CARGO_PKG_VERSION"),
        "width_method": "Mean alpha-covered pixels per row in the 65–75% height band of the standing drawing, cell 0, including folded feathers.",
        "area_method": "Median percentage of cell area covered by the whole drawing, weighted by alpha, across the drawings.",
        "toe_method": "Lowest nontransparent row of the standing drawing, cell 0, counting from zero at the top.",
        "cell_edge_px": { "flight": FLIGHT.edge, "portrait": PORTRAIT.edge },
        "drawings": { "flight": flock * FLIGHT.drawings, "portrait": flock * PORTRAIT.drawings },
        "nontransparent_border_pixels": 0,
        "birds": rows
    });
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
