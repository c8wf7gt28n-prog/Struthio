//! Convert the portrait sheets into the smaller HUD and Flight Book icons.
//! Input: 10 raw RGBA sheets, one per character. Output: RGBA on stdout.

use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
};

const COLUMNS: usize = 4;
const CELL: usize = 384;
const SHEET: usize = COLUMNS * CELL;
const ROLES: usize = 10;
const POSES: usize = 14;
const ICON: usize = CELL / 3;
const STRIDE: usize = ROLES * ICON;

fn main() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let dir = args
        .next()
        .map(PathBuf::from)
        .filter(|_| args.next().is_none())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "usage: icons SHEET_DIR"))?;
    let mut icons = vec![0; STRIDE * POSES * ICON * 4];
    for role in 0..ROLES {
        let file = dir.join(format!("face{role}.rgba"));
        let src = fs::read(&file)
            .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", file.display())))?;
        if src.len() != SHEET * SHEET * 4 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "Expected a {SHEET} × {SHEET} RGBA sheet in {}",
                    file.display()
                ),
            ));
        }
        for pose in 0..POSES {
            let origin = pose / COLUMNS * CELL * SHEET + pose % COLUMNS * CELL;
            for y in 0..ICON {
                for x in 0..ICON {
                    let start = origin + 3 * y * SHEET + 3 * x;
                    let dest = 4 * ((pose * ICON + y) * STRIDE + role * ICON + x);
                    icons[dest..dest + 4].copy_from_slice(&sample(&src[start * 4..], SHEET));
                }
            }
        }
    }
    io::stdout().lock().write_all(&icons)
}

/// Average in premultiplied space to prevent dark fringes around feathers.
/// Return straight alpha, as expected by the texture encoder.
fn sample(source: &[u8], stride: usize) -> [u8; 4] {
    let mut rgb = [0u32; 3];
    let mut coverage = 0u32;
    for row in 0..3 {
        let offset = row * stride * 4;
        for px in source[offset..offset + 12].chunks_exact(4) {
            let alpha = u32::from(px[3]);
            coverage += alpha;
            for (sum, &channel) in rgb.iter_mut().zip(px) {
                *sum += alpha * u32::from(channel);
            }
        }
    }
    if coverage == 0 {
        return [0; 4];
    }
    let [r, g, b] = rgb.map(|sum| ((sum + coverage / 2) / coverage) as u8);
    [r, g, b, ((coverage + 4) / 9) as u8]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transparent_background_is_colorless() {
        let mut image = [255u8; 3 * 3 * 4];
        for pixel in image.chunks_exact_mut(4) {
            pixel[3] = 0;
        }
        assert_eq!(sample(&image, 3), [0; 4]);
        image[..4].copy_from_slice(&[34, 61, 129, 255]);
        assert_eq!(sample(&image, 3), [34, 61, 129, 28]);
    }
    #[test]
    fn sample_ignores_adjacent_portraits() {
        let mut image = [255u8; 4 * 3 * 4];
        for row in image.chunks_exact_mut(16) {
            row[12..16].copy_from_slice(&[0, 0, 0, 255]);
        }
        assert_eq!(sample(&image, 4), [255; 4]);
    }
}
