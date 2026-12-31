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

/// The cover's first rows are read as its edge.
const HORIZON: u32 = 6;
/// Open sky has next to no red in it. Cloud, the sun and its glow have more.
const OPEN: f32 = 12.;
/// The glow dims with distance from the sun. Red that climbs again by this
/// much is a cloud lying across it, from where the red was dimmest.
const CLOUD: f32 = 20.;
/// Under such a cloud the glow is taken to die away by this power of the way
/// left to the open sky.
const EASE: f32 = 1.5;
/// A column keeps its own colour at the edge, and has given it up for the
/// sky's one colour this far above, in the cover's pixels.
const SETTLED: f32 = 110.;
/// The sky deepens upward as fast as the painting's does at its edge, easing
/// off over this many of the cover's pixels.
const DEEPENING: f32 = 160.;
/// How far below the edge the painting's sky is sounded for that, and over
/// how many rows at a time.
const SOUNDING: u32 = 32;
const BAND: u32 = 8;

type Rgb = [f32; 3];

/// The sky as a picture: `ROWS` rows above the edge, then `FEATHER` fading rows
/// below it.
pub fn above(cover: &RgbaImage) -> RgbaImage {
    let sky = Sky::read(cover);
    RgbaImage::from_fn(cover.width() / STEP, ROWS + FEATHER, |i, j| {
        let x = (i as f32 + 0.5) * STEP as f32;
        // Rows count down to the edge, then on below it.
        let rise = (ROWS as f32 - j as f32 - 0.5) * STEP as f32;
        let below = (j as f32 + 0.5 - ROWS as f32) / (FEATHER as f32 - 1.);
        let cover = 1. - smooth(below);
        let [r, g, b] = sky
            .at(x, rise)
            .map(|level| level.round().clamp(0., 255.) as u8);
        Rgba([r, g, b, (255. * cover).round() as u8])
    })
}

/// What the painting's edge tells of its sky. The sun sits in the top left
/// corner, so along the edge a column is as far from the sun as it is from
/// the corner, and the edge is the glow's whole profile.
struct Sky {
    /// The open sky at the edge, column by column, without sun or cloud.
    plain: Vec<Rgb>,
    /// The one colour those columns settle to, higher up.
    zenith: Rgb,
    /// What the sun adds, by distance from its corner.
    glow: Vec<Rgb>,
    /// How much lighter the open sky grows with each row down from the edge.
    falling: Rgb,
}

impl Sky {
    fn read(cover: &RgbaImage) -> Sky {
        let edge = smoothed(&edge(cover), 3);
        let open: Vec<usize> = (0..edge.len()).filter(|&x| edge[x][0] < OPEN).collect();
        // The sun's side of the edge ends where the open sky begins.
        let side = open.first().copied().unwrap_or(0);
        let clear = joined(&edge, &open);
        let beside = mean(&clear[side..(side + 24).min(clear.len())]);

        // From the corner the glow is the edge's own colour over the sky beside
        // it, as far as the first cloud. Under the cloud it eases out.
        let mut dimmest = (f32::MAX, 0);
        let cloud = (0..side)
            .find_map(|x| {
                let red = edge[x][0];
                if red < dimmest.0 {
                    dimmest = (red, x)
                }
                (red > dimmest.0 + CLOUD).then_some(dimmest.1 + 1)
            })
            .unwrap_or(side);
        let lit = |x: usize| [0, 1, 2].map(|c| edge[x][c] - beside[c]);
        let glow: Vec<Rgb> = (0..edge.len())
            .map(|x| match x {
                x if x < cloud => lit(x),
                x if x < side && cloud > 0 => {
                    let left = (side - x) as f32 / (side - cloud + 1) as f32;
                    lit(cloud - 1).map(|level| level * left.powf(EASE))
                }
                _ => [0.; 3],
            })
            .collect();

        let plain: Vec<Rgb> = (0..edge.len())
            .map(|x| if x < side { beside } else { clear[x] })
            .collect();
        let plain = smoothed(&plain, 16);
        Sky {
            zenith: mean(&plain),
            plain,
            glow: smoothed(&glow, 6),
            falling: falling(cover),
        }
    }

    /// The colour at a column, `rise` pixels above the edge. Below the edge
    /// only the distance from the sun still counts.
    fn at(&self, x: f32, rise: f32) -> Rgb {
        let up = rise.max(0.);
        let settled = smooth(up / SETTLED);
        let deeper = DEEPENING * (1. - (-up / DEEPENING).exp());
        let (plain, glow) = (sample(&self.plain, x), sample(&self.glow, x.hypot(rise)));
        [0, 1, 2].map(|c| {
            let sky = plain[c] + (self.zenith[c] - plain[c]) * settled;
            sky - self.falling[c] * deeper + glow[c]
        })
    }
}

/// The mean colour of each column over the painting's first rows.
fn edge(cover: &RgbaImage) -> Vec<Rgb> {
    let rows = HORIZON.min(cover.height());
    (0..cover.width())
        .map(|x| {
            let column: Vec<Rgb> = (0..rows).map(|y| rgb(cover, x, y)).collect();
            mean(&column)
        })
        .collect()
}

/// The edge with everything but the open sky taken out: the open sky on either
/// side of a gap is joined across it, and the first and last of it run on to
/// the ends.
fn joined(edge: &[Rgb], open: &[usize]) -> Vec<Rgb> {
    let (Some(&first), Some(&last)) = (open.first(), open.last()) else {
        return edge.to_vec();
    };
    let mut next = 0;
    (0..edge.len())
        .map(|x| {
            while open[next] < x && next + 1 < open.len() {
                next += 1
            }
            let (a, b) = (open[next.saturating_sub(1)], open[next]);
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
        .collect()
}

/// How much lighter the open sky grows with each row down from the edge: its
/// first rows against those `SOUNDING` further down, over the columns that are
/// open sky all the way.
fn falling(cover: &RgbaImage) -> Rgb {
    let depth = SOUNDING + BAND;
    if cover.height() < depth {
        return [0.; 3];
    }
    let open: Vec<u32> = (0..cover.width())
        .filter(|&x| (0..depth).all(|y| rgb(cover, x, y)[0] < OPEN))
        .collect();
    if open.is_empty() {
        return [0.; 3];
    }
    let band = |top: u32| {
        let rows = top..top + BAND;
        let sky: Vec<Rgb> = open
            .iter()
            .flat_map(|&x| rows.clone().map(move |y| rgb(cover, x, y)))
            .collect();
        mean(&sky)
    };
    let (high, low) = (band(0), band(SOUNDING));
    [0, 1, 2].map(|c| (low[c] - high[c]) / SOUNDING as f32)
}

fn rgb(cover: &RgbaImage, x: u32, y: u32) -> Rgb {
    let pixel = cover.get_pixel(x, y);
    [0, 1, 2].map(|c| pixel[c] as f32)
}

fn mean(colours: &[Rgb]) -> Rgb {
    let mut sum = [0.; 3];
    for colour in colours {
        for c in 0..3 {
            sum[c] += colour[c]
        }
    }
    sum.map(|s| s / colours.len().max(1) as f32)
}

/// A line's colour at a place between its entries; past an end, that end's.
fn sample(line: &[Rgb], place: f32) -> Rgb {
    let place = place.clamp(0., line.len() as f32 - 1.);
    let (low, part) = (place.floor() as usize, place.fract());
    let high = (low + 1).min(line.len() - 1);
    [0, 1, 2].map(|c| line[low][c] + (line[high][c] - line[low][c]) * part)
}

/// A running mean over `reach` columns each side; the ends repeat.
fn smoothed(line: &[Rgb], reach: usize) -> Vec<Rgb> {
    let last = line.len() as isize - 1;
    (0..line.len() as isize)
        .map(|x| {
            let near: Vec<Rgb> = (x - reach as isize..=x + reach as isize)
                .map(|near| line[near.clamp(0, last) as usize])
                .collect();
            mean(&near)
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

    /// The sky's colour in the cover's pixels: `x` across, `rise` above the edge.
    fn colour(sky: &RgbaImage, x: u32, rise: u32) -> Rgb {
        let pixel = sky.get_pixel(x / STEP, ROWS - 1 - rise / STEP);
        [0, 1, 2].map(|c| pixel[c] as f32)
    }

    fn apart(a: Rgb, b: Rgb) -> f32 {
        (0..3).map(|c| (a[c] - b[c]).abs()).fold(0., f32::max)
    }

    #[test]
    fn the_sky_above_meets_the_painting_at_its_edge() {
        let cover = cover();
        let sky = above(&cover);
        assert_eq!(sky.dimensions(), (cover.width() / STEP, ROWS + FEATHER));
        // Where the edge is open sky, the row above it is the painting's colour
        // to within a few levels: a wisp may differ, the sky may not.
        let edge = edge(&cover);
        let (mut open, mut worst, mut sum) = (0, 0_f32, 0.);
        for x in (STEP / 2..cover.width()).step_by(STEP as usize) {
            let near = x.saturating_sub(40) as usize..(x as usize + 40).min(edge.len());
            if edge[near].iter().all(|colour| colour[0] < OPEN) {
                let gap = apart(colour(&sky, x, 0), edge[x as usize]);
                (open, worst, sum) = (open + 1, worst.max(gap), sum + gap);
            }
        }
        assert!(open > 100, "only {open} columns of open sky");
        let mean = sum / open as f32;
        assert!(
            mean < 3. && worst < 8.,
            "the sky above is {mean} levels from the painting's, {worst} at worst"
        );
    }

    #[test]
    fn the_sun_goes_on_above_the_edge_as_it_is_below_it() {
        // The sun's corner is as bright just above the edge as the painting is
        // just below it, and so is its glow a little way along.
        let cover = cover();
        let sky = above(&cover);
        for x in [2, 30, 60, 90, 120] {
            let painted = rgb(&cover, x, 1);
            let gap = apart(colour(&sky, x, 0), painted);
            assert!(gap < 30., "{gap} levels apart at {x}");
        }
        assert!(colour(&sky, 2, 0).iter().sum::<f32>() > 660.);
    }

    #[test]
    fn the_glow_is_round_and_the_rest_of_the_sky_is_one_blue() {
        let sky = above(&cover());
        // Straight up from the sun its red dies away, and never comes back.
        let mut red = f32::MAX;
        for rise in (0..ROWS * STEP).step_by(STEP as usize) {
            let here = colour(&sky, 2, rise)[0];
            assert!(here <= red + 1., "red climbs to {here} at {rise}");
            red = here;
        }
        // A notch's height up, the glow is still there beside the sun and
        // gone a glow's reach along: no column of light stands on the edge.
        let far = colour(&sky, 600, 160);
        assert!(colour(&sky, 2, 160)[0] > far[0] + 40.);
        for x in (260..1024).step_by(STEP as usize) {
            let gap = apart(colour(&sky, x, 160), far);
            assert!(gap < 4., "a column {gap} levels off the sky's blue at {x}");
        }
        // And at the top of all, the sky is one colour from side to side.
        let top = (ROWS - 1) * STEP;
        for x in (0..1024).step_by(STEP as usize) {
            let gap = apart(colour(&sky, x, top), colour(&sky, 600, top));
            assert!(gap < 2., "{gap} levels off at {x}, at the top");
        }
    }

    #[test]
    fn the_sky_deepens_upward_and_stays_a_sky() {
        let sky = above(&cover());
        // The open sky as a whole, clear of the sun's side, at a height.
        let open_sky = |rise: u32| {
            let row: Vec<Rgb> = (260..1024)
                .step_by(STEP as usize)
                .map(|x| colour(&sky, x, rise))
                .collect();
            mean(&row)
        };
        let (edge, notch, top) = (open_sky(0), open_sky(160), open_sky((ROWS - 1) * STEP));
        // Deeper at a notch's height, deeper still at the top but not by
        // much, and blue throughout.
        assert!(
            notch[2] < edge[2] - 4. && top[2] < notch[2],
            "{edge:?} {notch:?} {top:?}"
        );
        assert!(edge[2] - top[2] < 30., "{edge:?} {top:?}");
        assert!(top[2] > 150. && top[0] < OPEN, "{top:?}");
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
    fn a_cover_with_no_open_sky_still_gets_one() {
        // A painting that is all cloud has no sun's side and no glow. Its edge
        // is carried up as it is, and nothing fails.
        let cloud = RgbaImage::from_pixel(64, 64, Rgba([230, 230, 240, 255]));
        let sky = above(&cloud);
        assert_eq!(sky.dimensions(), (16, ROWS + FEATHER));
        assert_eq!(sky.get_pixel(8, 0).0, [230, 230, 240, 255]);
        // Nor does a cover too short to sound.
        above(&RgbaImage::from_pixel(8, 2, Rgba([0, 70, 200, 255])));
    }
}
