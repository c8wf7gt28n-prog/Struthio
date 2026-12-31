//! Validate the mobile texture encodings against the prior 5.3 source.
use image::{Rgba, RgbaImage};
use std::{
    fs,
    path::{Path, PathBuf},
};
#[derive(Default)]
struct Counts {
    count: u64,
    pixels: u64,
    weight: f64,
    error: f64,
    sse: f64,
}
impl Counts {
    fn add(&mut self, reference: &RgbaImage, current: &RgbaImage) {
        assert_eq!(reference.dimensions(), current.dimensions());
        self.count += 1;
        for (&Rgba([r, g, b, a]), &Rgba([rr, gg, bb, aa])) in
            reference.pixels().zip(current.pixels())
        {
            assert_eq!(a, aa, "Transparency changed");
            self.pixels += 1;
            let alpha = f64::from(a) / 255.;
            let delta = (0.2126 * (f64::from(r) - f64::from(rr))
                + 0.7152 * (f64::from(g) - f64::from(gg))
                + 0.0722 * (f64::from(b) - f64::from(bb)))
            .abs();
            self.weight += alpha;
            self.error += alpha * delta;
            self.sse += alpha * delta * delta;
        }
    }
    fn report(&self, label: &str) {
        let psnr = 10. * (255. * 255. * self.weight / self.sse).log10();
        println!("{label} | {} images | {} alpha values matched | mean absolute luma change {:.2}/255 | {:.2} dB",self.count,self.pixels,self.error/self.weight,psnr);
    }
}
fn read(file: &Path) -> RgbaImage {
    image::open(file)
        .unwrap_or_else(|e| panic!("{} {e}", file.display()))
        .into_rgba8()
}
// The flock was painted anew in 6.1, with a portrait in every cell that had
// been spare, so a bird sheet is held to 5.3 only in its size. The example
// check_flock looks over the sheets themselves.
fn check_repainted(old: &RgbaImage, new: &RgbaImage) {
    assert_eq!(old.dimensions(), new.dimensions());
}
fn main() {
    let root =
        PathBuf::from(std::env::args_os().nth(1).expect("path to PIDGINS 5.3")).join("assets");
    let project = Path::new(env!("CARGO_MANIFEST_DIR"));
    for dir in ["birds", "backgrounds", "arena", ""] {
        let mut totals = Counts::default();
        let assets = project.join("assets");
        let current = if dir.is_empty() {
            assets
        } else {
            assets.join("art").join(dir)
        };
        for f in fs::read_dir(current).unwrap() {
            let f = f.unwrap().path();
            if !matches!(f.extension().and_then(|x| x.to_str()), Some("webp" | "png")) {
                continue;
            }
            let mut old = root.join(dir).join(f.file_name().unwrap());
            if !old.is_file() {
                old.set_extension("png");
            }
            let before = read(&old);
            let after = read(&f);
            match dir {
                "birds" => check_repainted(&before, &after),
                _ => totals.add(&before, &after),
            }
        }
        if dir != "birds" {
            totals.report(if dir.is_empty() { "menu" } else { dir });
        }
    }
    let mut total = Counts::default();
    let sheet = read(&root.join("cinema-panels.webp"));
    let film = fs::read(project.join("assets/film.bin")).unwrap();
    let offset = |k: usize| u32::from_le_bytes(film[k * 4..k * 4 + 4].try_into().unwrap()) as usize;
    for i in 0..112 {
        let bytes = &film[offset(i)..offset(i + 1)];
        if bytes.is_empty() {
            continue;
        }
        let new = image::load_from_memory(bytes).unwrap().into_rgba8();
        let rect =
            image::imageops::crop_imm(&sheet, i as u32 % 8 * 768, i as u32 / 8 * 438, 768, 438);
        total.add(&rect.to_image(), &new);
    }
    assert_eq!(total.count, 96);
    total.report("film");
}
