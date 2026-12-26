//! The moon: a globe of bright wire and one gold continent, painted in the
//! top of the rear plate, that turns. The plate shows one face of it; at load
//! that face is wrapped right round the globe as a map, and every frame each
//! point of the disc looks up what has turned to face the player.
use super::grade::Graded;
use super::{PLATE_ROWS, WIDTH};
use crate::gfx::Pixel;
use crate::gfx::surface::opaque;
use std::f64::consts::{PI, TAU};
use std::ops::Range;

/// The middle of the moon on the rear plate, and its radius, in plate pixels.
pub(super) const CENTRE: [f32; 2] = [608.0, 254.0];
pub(super) const RADIUS: f32 = 118.0;

/// How long the moon takes to turn once with no music, in ticks.
pub(super) const TURN_TICKS: f32 = 50.0 * 60.0;
/// How many times faster again it turns as a beat lands.
pub(super) const BEAT_SURGE: f32 = 5.0;

/// The map of the whole globe: columns of longitude, rows of latitude.
const MAP_COLUMNS: usize = 1536;
const MAP_ROWS: usize = 768;
/// A point's longitude is kept in parts of a map column this fine.
const PARTS: u32 = 32;
/// All the way round, in those parts.
const AROUND: u32 = MAP_COLUMNS as u32 * PARTS;

/// The painted face covers these longitudes of the globe untouched; the rest
/// of the way round is filled with copies of it, `PATCHES` to the turn, each
/// melting into the next over `MELT` of longitude.
const FACE: Range<f64> = -50.0 * DEGREE..38.0 * DEGREE;
const PATCHES: f64 = 18.0;
const MELT: f64 = 7.0 * DEGREE;
const DEGREE: f64 = PI / 180.0;

/// The moon, ready to turn.
pub(super) struct Moon {
    map: Vec<Pixel>,
    rows: Vec<DiscRow>,
    points: Vec<DiscPoint>,
}

/// One row of the disc on the plate.
struct DiscRow {
    row: usize,
    left: usize,
    points: Range<usize>,
}

/// Where on the globe one point of the disc looks, before the moon turns.
struct DiscPoint {
    longitude: u16,
    map_row: u16,
}

/// A stretch of longitudes that shows the painted face turned back by `turned`.
struct Patch {
    until: f64,
    turned: f64,
}

impl Moon {
    pub fn new(graded: &[Graded]) -> Moon {
        let mut moon = Moon { map: wrap(graded), rows: Vec::new(), points: Vec::new() };
        let reach = RADIUS.ceil() as usize;
        for row in CENTRE[1] as usize - reach..=CENTRE[1] as usize + reach {
            let first = moon.points.len();
            let mut left = None;
            for x in (CENTRE[0] as usize - reach..=CENTRE[0] as usize + reach).filter(|&x| x < WIDTH) {
                if let Some(point) = disc_point(x, row) {
                    left.get_or_insert(x);
                    moon.points.push(point);
                }
            }
            if let Some(left) = left {
                moon.rows.push(DiscRow { row, left, points: first..moon.points.len() });
            }
        }
        moon
    }

    /// Redraws the disc where it shows in `rows`, which hold the rear plate
    /// from row `top` down. `turn` counts turns of the moon; only the part
    /// of a turn matters.
    pub fn draw(&self, rows: &mut [Pixel], top: usize, turn: f32) {
        let turn = if turn.is_finite() { turn.rem_euclid(1.0) } else { 0.0 };
        let turned = (AROUND - (turn * AROUND as f32) as u32) % AROUND;
        let shown = top..top + rows.len() / WIDTH;
        for disc in self.rows.iter().filter(|disc| shown.contains(&disc.row)) {
            let out = &mut rows[(disc.row - top) * WIDTH + disc.left..][..disc.points.len()];
            for (out, point) in out.iter_mut().zip(&self.points[disc.points.clone()]) {
                let longitude = (point.longitude as u32 + turned) % AROUND;
                *out = self.map[point.map_row as usize * MAP_COLUMNS + (longitude / PARTS) as usize];
            }
        }
    }
}

/// Where the plate point (x, row) looks on the globe, if it is on the disc.
/// A row of the disc has no gaps: it is a chord of a circle.
fn disc_point(x: usize, row: usize) -> Option<DiscPoint> {
    let across = (x as f32 + 0.5 - CENTRE[0]) / RADIUS;
    let down = (row as f32 + 0.5 - CENTRE[1]) / RADIUS;
    if across * across + down * down >= 1.0 {
        return None;
    }
    let latitude = down.asin();
    let longitude = (across / latitude.cos().max(0.0001)).clamp(-1.0, 1.0).asin();
    Some(DiscPoint {
        longitude: ((longitude / std::f32::consts::TAU + 0.5) * AROUND as f32) as u16,
        map_row: (((latitude / std::f32::consts::PI + 0.5) * MAP_ROWS as f32) as usize).min(MAP_ROWS - 1) as u16,
    })
}

/// What one column of the map shows of the painted face: the sines of the two
/// longitudes that melt together there, and how far the first has melted into
/// the second.
struct Meridian {
    this: f64,
    next: f64,
    melted: f64,
}

fn meridians() -> Vec<Meridian> {
    let patches = patches();
    let meridian = |column| {
        let from_front = (column as f64 + 0.5) / MAP_COLUMNS as f64 * TAU - PI;
        let longitude = (from_front - FACE.start).rem_euclid(TAU) + FACE.start;
        let here = patches.iter().position(|patch| longitude < patch.until).unwrap_or(patches.len() - 1);
        let next_turned = patches.get(here + 1).map_or(TAU, |patch| patch.turned);
        Meridian {
            this: (longitude - patches[here].turned).sin(),
            next: (longitude - next_turned).sin(),
            melted: ((longitude - (patches[here].until - MELT)) / MELT).clamp(0.0, 1.0),
        }
    };
    (0..MAP_COLUMNS).map(meridian).collect()
}

/// Wraps the painted face of the moon right round the globe. The sums are
/// done wide, as the old game did them, so the map is the old game's own.
fn wrap(graded: &[Graded]) -> Vec<Pixel> {
    let meridians = meridians();
    let mut map = Vec::with_capacity(MAP_COLUMNS * MAP_ROWS);
    for map_row in 0..MAP_ROWS {
        let latitude = ((map_row as f64 + 0.5) / MAP_ROWS as f64 - 0.5) * PI;
        let parallel = Parallel {
            reach: RADIUS as f64 * latitude.cos(),
            y: (CENTRE[1] as f64 + RADIUS as f64 * latitude.sin()).floor(),
        };
        map.extend(meridians.iter().map(|Meridian { this, next, melted }| {
            let this = face(graded, *this, &parallel);
            let next = if *melted > 0.0 { face(graded, *next, &parallel) } else { this };
            let [red, green, blue] =
                std::array::from_fn(|channel| (this[channel] * (1.0 - melted) + next[channel] * melted + 0.5) as u8);
            opaque(red, green, blue)
        }));
    }
    map
}

/// The painted face first, then a patch for every two steps round the globe.
fn patches() -> Vec<Patch> {
    let step = TAU / PATCHES;
    let end = FACE.start + TAU;
    let mut patches = vec![Patch { until: FACE.end, turned: 0.0 }];
    let (mut from, mut steps) = (FACE.end, 3.0);
    while from < end - 1e-6 {
        patches.push(Patch { until: (from + 2.0 * step).min(end), turned: steps * step });
        from += 2.0 * step;
        steps += 2.0;
    }
    patches
}

/// One latitude of the painted moon as it lies on the plate: a row, and how
/// far along it the globe reaches either side of the middle.
struct Parallel {
    reach: f64,
    y: f64,
}

/// The colour of the painted moon where a longitude of its near side, given
/// by its sine, shows on a parallel; black beyond the disc's edge.
fn face(graded: &[Graded], longitude_sine: f64, parallel: &Parallel) -> [f64; 3] {
    let [centre_x, centre_y] = CENTRE.map(f64::from);
    let x = (centre_x + parallel.reach * longitude_sine).floor();
    let (across, down) = ((x + 0.5 - centre_x) / RADIUS as f64, (parallel.y + 0.5 - centre_y) / RADIUS as f64);
    if across * across + down * down >= 1.0 {
        return [0.0; 3];
    }
    let index = (parallel.y as usize).min(PLATE_ROWS - 1) * WIDTH + (x as usize).min(WIDTH - 1);
    graded[index].colour.map(f64::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_patches_go_once_round_the_globe() {
        let patches = patches();
        assert_eq!(patches.len(), 8, "the face and seven copies");
        assert!(patches.windows(2).all(|pair| pair[0].until < pair[1].until));
        assert!((patches[7].until - (FACE.start + TAU)).abs() < 1e-9);
        assert!((patches[1].turned - 60.0 * DEGREE).abs() < 1e-9);
    }

    #[test]
    fn the_middle_of_the_disc_looks_at_the_middle_of_the_map() {
        let point = disc_point(CENTRE[0] as usize, CENTRE[1] as usize).expect("the centre is on the disc");
        assert!((point.map_row as usize).abs_diff(MAP_ROWS / 2) <= 1);
        assert!((point.longitude as u32 / PARTS).abs_diff(MAP_COLUMNS as u32 / 2) <= 1);
        assert!(disc_point(CENTRE[0] as usize + 118, CENTRE[1] as usize).is_none(), "the rim is off the disc");
    }

    #[test]
    fn the_map_of_the_globe_is_the_one_the_old_game_wrapped() {
        // A plate of plain arithmetic: map column, map row and the colour that was there.
        const WRAPPED: [(usize, usize, [u8; 3]); 24] = [
            (13, 29, [56, 232, 96]),
            (410, 160, [133, 222, 34]),
            (807, 291, [141, 163, 22]),
            (1204, 422, [236, 116, 72]),
            (65, 553, [83, 90, 141]),
            (462, 684, [175, 53, 239]),
            (859, 47, [118, 226, 130]),
            (1256, 178, [93, 183, 172]),
            (117, 309, [127, 157, 14]),
            (514, 440, [242, 120, 143]),
            (911, 571, [183, 164, 45]),
            (1308, 702, [181, 55, 133]),
            (169, 65, [61, 211, 126]),
            (566, 196, [235, 141, 197]),
            (963, 327, [123, 161, 228]),
            (1360, 458, [238, 124, 95]),
            (221, 589, [32, 47, 230]),
            (618, 720, [145, 35, 6]),
            (1015, 83, [60, 208, 4]),
            (1412, 214, [46, 195, 81]),
            (273, 345, [129, 171, 24]),
            (670, 476, [238, 28, 239]),
            (1067, 607, [5, 55, 12]),
            (1464, 738, [214, 40, 60]),
        ];
        let plate: Vec<Graded> = (0..PLATE_ROWS * WIDTH)
            .map(|index| {
                let (x, y) = (index % WIDTH, index / WIDTH);
                let colour = [(x * 7 + y * 3) as u8, (x ^ y) as u8, ((x * y) >> 3) as u8];
                Graded { old: colour, colour, alpha: 255 }
            })
            .collect();
        let map = wrap(&plate);
        for (column, map_row, colour) in WRAPPED {
            let [red, green, blue, _] = crate::gfx::surface::unpack(map[map_row * MAP_COLUMNS + column]);
            let close = [red, green, blue].iter().zip(&colour).all(|(ours, theirs)| ours.abs_diff(*theirs) <= 1);
            assert!(close, "column {column}, row {map_row}: {:?}, not {colour:?}", [red, green, blue]);
        }
    }
}
