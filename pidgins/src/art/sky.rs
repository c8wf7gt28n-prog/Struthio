//! The cover's sky, carried up past the painting's top edge. A phone's glass
//! runs on above the field, behind its notch; the title fills it with more of
//! the painting's own sky. The painting itself is not touched.
use image::{Rgba, RgbaImage};

/// One texel of the sky to this many of the cover's pixels, each way. The sky
/// is smooth, so a quarter of the cover's sharpness is plenty.
pub const STEP: u32 = 4;
/// Rows of sky above the painting's edge.
pub const ROWS: u32 = 128;
/// Rows that lie over the painting's own first rows and fade out, so that a
/// cloud the edge cuts through ends softly.
pub const FEATHER: u32 = 5;

/// The cover's first rows are read as its sky.
const HORIZON: u32 = 16;
/// Open sky is this much bluer than it is red. Cloud and sun are not.
const BLUE: f32 = 95.;
/// The sun sits in the painting's top left corner and glows this far along
/// the edge, in the cover's pixels.
const GLOW: f32 = 170.;

type Rgb = [f32; 3];

/// The sky as a picture: `ROWS` rows above the edge, then `FEATHER` fading rows
/// below it. A column keeps the colour of the open sky at the painting's edge;
/// the sun's glow is laid over it by distance from the sun's corner.
pub fn above(cover: &RgbaImage) -> RgbaImage {
    let edge = edge(cover);
    let open = open_sky(&edge);
    let glow = glow(&edge, &open);
    let at = |line: &[Rgb], place: f32| {
        let place = place.clamp(0., line.len() as f32 - 1.);
        let (low, part) = (place.floor() as usize, place.fract());
        let high = (low + 1).min(line.len() - 1);
        [0, 1, 2].map(|c| line[low][c] + (line[high][c] - line[low][c]) * part)
    };
    RgbaImage::from_fn(cover.width() / STEP, ROWS + FEATHER, |i, j| {
        let x = (i as f32 + 0.5) * STEP as f32;
        // Rows count down to the edge, then on below it.
        let rise = (ROWS as f32 - j as f32 - 0.5) * STEP as f32;
        let (sky, sun) = (at(&open, x), at(&glow, x.hypot(rise)));
        let below = (j as f32 + 0.5 - ROWS as f32) / (FEATHER as f32 - 1.);
        let cover = 1. - smooth(below);
        let level = |c: usize| (sky[c] + sun[c]).round().clamp(0., 255.) as u8;
        Rgba([level(0), level(1), level(2), (255. * cover).round() as u8])
    })
}

/// The mean colour of each column over the painting's first rows.
fn edge(cover: &RgbaImage) -> Vec<Rgb> {
    (0..cover.width())
        .map(|x| {
            let mut sum = [0.; 3];
            for y in 0..HORIZON {
                let pixel = cover.get_pixel(x, y);
                for c in 0..3 {
                    sum[c] += pixel[c] as f32
                }
            }
            sum.map(|s| s / HORIZON as f32)
        })
        .collect()
}

/// The edge with clouds and sun taken out: where a column is not open sky, the
/// open sky on either side of it is joined across, and the whole is smoothed.
fn open_sky(edge: &[Rgb]) -> Vec<Rgb> {
    let blue: Vec<usize> = (0..edge.len())
        .filter(|&x| edge[x][2] - edge[x][0] > BLUE)
        .collect();
    let (Some(&first), Some(&last)) = (blue.first(), blue.last()) else {
        return edge.to_vec();
    };
    let mut right = 0;
    let joined: Vec<Rgb> = (0..edge.len())
        .map(|x| {
            while blue[right] < x && right + 1 < blue.len() {
                right += 1
            }
            let (a, b) = (blue[right.saturating_sub(1)], blue[right]);
            match x {
                x if x <= first => edge[first],
                x if x >= last => edge[last],
                x if b == x => edge[x],
                x => {
                    let part = (x - a) as f32 / (b - a) as f32;
                    [0, 1, 2].map(|c| edge[a][c] + (edge[b][c] - edge[a][c]) * part)
                }
            }
        })
        .collect();
    smoothed(&smoothed(&joined, 60), 60)
}

/// What the sun adds to the open sky along the edge, fading out at `GLOW`.
fn glow(edge: &[Rgb], open: &[Rgb]) -> Vec<Rgb> {
    let lit = smoothed(edge, 6);
    (0..edge.len())
        .map(|x| {
            let reach = smooth((GLOW - x as f32) / (GLOW * 0.5));
            [0, 1, 2].map(|c| (lit[x][c] - open[x][c]).max(0.) * reach)
        })
        .collect()
}

/// A running mean over `reach` columns each side; the ends repeat.
fn smoothed(line: &[Rgb], reach: usize) -> Vec<Rgb> {
    let last = line.len() - 1;
    (0..line.len())
        .map(|x| {
            let mut sum = [0.; 3];
            for near in x as isize - reach as isize..=(x + reach) as isize {
                let column = line[near.clamp(0, last as isize) as usize];
                for c in 0..3 {
                    sum[c] += column[c]
                }
            }
            sum.map(|s| s / (2 * reach + 1) as f32)
        })
        .collect()
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cover() -> RgbaImage {
        image::load_from_memory(include_bytes!("../../assets/start-screen.webp"))
            .unwrap()
            .into_rgba8()
    }

    #[test]
    fn the_sky_above_meets_the_painting_at_its_edge() {
        let cover = cover();
        let sky = above(&cover);
        assert_eq!(sky.dimensions(), (cover.width() / STEP, ROWS + FEATHER));
        // Where the edge is open sky, the row above it is the painting's colour
        // to within a few levels: a ray or a wisp may differ, the sky may not.
        let edge = edge(&cover);
        let (mut open, mut apart) = (0, 0.);
        for i in 0..sky.width() {
            let x = (i * STEP + STEP / 2) as usize;
            let quiet = (x.saturating_sub(40)..(x + 40).min(edge.len()))
                .all(|near| edge[near][2] - edge[near][0] > BLUE);
            if quiet {
                open += 1;
                let above = sky.get_pixel(i, ROWS - 1);
                for c in 0..3 {
                    apart += (above[c] as f32 - edge[x][c]).abs()
                }
            }
        }
        assert!(open > 100, "only {open} columns of open sky");
        let mean = apart / (3 * open) as f32;
        assert!(
            mean < 10.,
            "the sky above is {mean} levels from the painting's"
        );
    }

    #[test]
    fn the_sky_is_whole_above_the_edge_and_gone_below_the_feather() {
        let sky = above(&cover());
        for (_, j, pixel) in sky.enumerate_pixels() {
            match j {
                j if j < ROWS => assert_eq!(pixel[3], 255),
                j if j == ROWS + FEATHER - 1 => assert_eq!(pixel[3], 0),
                _ => assert!(pixel[3] < 255),
            }
        }
    }

    #[test]
    fn the_sun_glows_in_its_corner_and_nowhere_else() {
        let sky = above(&cover());
        let level = |i: u32, j: u32| {
            sky.get_pixel(i, j).0[..3]
                .iter()
                .map(|&c| c as u32)
                .sum::<u32>()
        };
        // Bright beside the sun, at the edge; plain sky straight up from there
        // and far along the edge.
        assert!(level(2, ROWS - 2) > 600);
        assert!(level(2, 0) < 480);
        assert!(level(sky.width() / 2, ROWS - 2) < 300);
    }
}
