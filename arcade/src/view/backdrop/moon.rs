//! The moon: a globe of bright wire and gold land, painted in the top of the rear plate, that turns.
//!
//! The plate shows one face of it, with sea in the west and land in the east. At load that face is wrapped round the
//! globe until it is all the way round, every other time upside down. So however far the moon has turned there is land
//! in sight, and it is seen to turn.
use super::grade::Graded;
use super::waves::{billows, ease};
use super::{PLATE_ROWS, WIDTH};
use crate::gfx::chance::chance;
use crate::gfx::surface::opaque;
use crate::gfx::{Globe, Pixel, Surface};
use std::f32::consts::PI;
use std::ops::Range;

/// The middle of the moon on the rear plate, and from there to its painted edge, across and down.
pub(super) const CENTRE: [f32; 2] = [608.0, 254.0];
const PAINTED: [f32; 2] = [118.0, 122.0];
/// The radius of the globe, which covers the painted moon and its edge.
pub(super) const RADIUS: f32 = 124.0;

/// How long the moon takes to turn once with no music, in ticks.
pub(super) const TURN_TICKS: f32 = 50.0 * 60.0;
/// How many times faster again it turns as a beat lands.
pub(super) const BEAT_SURGE: f32 = 5.0;

/// The map of the globe is so many faces round, each of so many columns, and has so many rows from pole to pole.
const FACES: usize = 3;
const FACE_COLUMNS: usize = 384;
const MAP_ROWS: usize = 576;
/// The longitudes of the painted moon that make a face: any further round it is painted too much from the side.
const FACE: Range<f32> = -50.0 * DEGREE..58.0 * DEGREE;
const DEGREE: f32 = PI / 180.0;
/// The land of a face goes on into the next one for up to so many columns, with bays so large, and specks so large off
/// its shore; so much of the coast is made by those.
const COAST_COLUMNS: usize = 84;
const BAY: f32 = 48.0;
const SPECK: usize = 2;
const SPECKS: f32 = 0.18;
/// The sea, where nothing is painted on it, and how much brighter than on the plate paint shines that has room to.
const SEA: [f32; 3] = [5.0, 14.0, 40.0];
const SHINE: f32 = 1.45;

/// The moon, ready to turn.
pub(super) struct Moon(Globe);

impl Moon {
    /// Takes the moon off a rear plate, which should have no air in front of it yet.
    pub fn new(plate: &[Graded]) -> Moon {
        Moon(Globe::new(wrap(&face(plate)), RADIUS))
    }

    /// Redraws the disc where it shows in `rows`, which hold the rear plate from row `top` down. `turn` counts turns
    /// of the moon; only the part of a turn matters.
    pub fn draw(&self, rows: &mut [Pixel], top: usize, turn: f32) {
        let [x, y] = CENTRE.map(|middle| middle as i32);
        self.0.draw(rows, WIDTH, (x, y - top as i32), turn);
    }

    /// The moon by itself, on a clear ground.
    pub fn alone(&self, turn: f32) -> Surface {
        let reach = self.0.reach();
        let mut picture = Surface::new(2 * reach as usize, 2 * reach as usize);
        self.0.draw(picture.pixels_mut(), 2 * reach as usize, (reach, reach), turn);
        picture
    }
}

/// The face of the painted moon spread flat: its longitudes from left to right, with the land that goes on into the
/// next face, and its latitudes from pole to pole.
fn face(plate: &[Graded]) -> Surface {
    let mut face = Surface::new(FACE_COLUMNS + COAST_COLUMNS, MAP_ROWS);
    let step = (FACE.end - FACE.start) / face.width() as f32;
    let across: Vec<f32> = (0..face.width()).map(|column| (FACE.start + step * (column as f32 + 0.5)).sin()).collect();
    for (down, row) in face.rows_mut().enumerate() {
        let (sin, cos) = (((down as f32 + 0.5) / MAP_ROWS as f32 - 0.5) * PI).sin_cos();
        row.iter_mut().zip(&across).for_each(|(pixel, across)| *pixel = painted(plate, [across * cos, sin]));
    }
    face
}

/// Wraps a face right round the globe.
fn wrap(face: &Surface) -> Surface {
    let mut map = Surface::new(FACES * FACE_COLUMNS, MAP_ROWS);
    for (down, row) in map.rows_mut().enumerate() {
        let upright_and_not = [face.row(down), face.row(MAP_ROWS - 1 - down)];
        for (along, pixel) in row.iter_mut().enumerate() {
            let (mut number, mut column) = (along / FACE_COLUMNS, along % FACE_COLUMNS);
            if column < COAST_COLUMNS && (column as f32) < coast(along, down) * COAST_COLUMNS as f32 {
                // Here it is still the land of the face before.
                (number, column) = ((number + FACES - 1) % FACES, column + FACE_COLUMNS);
            }
            *pixel = upright_and_not[number % 2][column];
        }
    }
    map
}

/// How far out the land reaches at a point of the map, from 0 to 1.
fn coast(along: usize, down: usize) -> f32 {
    let bays = ease(0.2, 0.8, billows(along as f32 / BAY, down as f32 / BAY));
    let specks = chance((down / SPECK * FACES * FACE_COLUMNS + along / SPECK) as u32, 5);
    bays * (1.0 - SPECKS) + specks * SPECKS
}

/// The colour of the painted moon at a place on its disc, which reaches from -1 to 1 both ways, with the sea shining
/// through where it is dark.
fn painted(plate: &[Graded], place: [f32; 2]) -> Pixel {
    let [x, y] = [0, 1].map(|axis| CENTRE[axis] + PAINTED[axis] * place[axis] - 0.5);
    let (left, top) = (x as usize, y as usize);
    let (right_share, lower_share) = (x - left as f32, y - top as f32);
    let point = |right: usize, down: usize| {
        plate[(top + down).min(PLATE_ROWS - 1) * WIDTH + (left + right).min(WIDTH - 1)].colour.map(f32::from)
    };
    let between = |from: [f32; 3], to: [f32; 3], share: f32| -> [f32; 3] {
        std::array::from_fn(|channel| from[channel] + (to[channel] - from[channel]) * share)
    };
    let [upper, lower] = [0, 1].map(|down| between(point(0, down), point(1, down), right_share));
    let paint = between(upper, lower, lower_share);
    // Every channel grows alike, so that gold stays gold.
    let shine = SHINE.min(255.0 / paint.into_iter().fold(1.0, f32::max));
    let paint = paint.map(|channel| channel * shine);
    let [red, green, blue] =
        std::array::from_fn(|channel| (paint[channel] + SEA[channel] * (1.0 - paint[channel] / 255.0) + 0.5) as u8);
    opaque(red, green, blue)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::decode;
    use crate::gfx::surface::unpack;
    use crate::view::backdrop::grade::{REAR, grade};

    fn plate() -> Vec<Graded> {
        grade(&decode(include_bytes!("../../../art/background-rear.webp")), &REAR)
    }

    /// Whether a pixel is gold land, and not sea or wire.
    fn is_land(pixel: &Pixel) -> bool {
        let [red, _, blue, alpha] = unpack(*pixel);
        alpha == 255 && red > 110 && u32::from(red) > u32::from(blue) + 40
    }

    #[test]
    fn however_far_it_has_turned_there_is_land_in_sight_and_sea_and_it_is_seen_to_turn() {
        let moon = Moon::new(&plate());
        let disc = PI * RADIUS * RADIUS;
        for step in 0..36 {
            let [now, later] = [0.0, 0.02].map(|on| moon.alone(step as f32 / 36.0 + on));
            let land = now.pixels().iter().filter(|pixel| is_land(pixel)).count() as f32 / disc;
            assert!((0.02..0.4).contains(&land), "{land} of the disc is land at step {step}");
            let pairs = now.pixels().iter().zip(later.pixels());
            let changed = pairs.filter(|(now, later)| is_land(now) != is_land(later)).count() as f32 / disc;
            assert!(changed > 0.01, "a second on, {changed} of the disc has changed at step {step}");
        }
    }

    #[test]
    fn the_globe_covers_the_painted_moon_with_its_edge() {
        let plate = plate();
        let from_the_middle = |index: usize| {
            let place = [index % WIDTH, index / WIDTH].map(|at| at as f32 + 0.5);
            (place[0] - CENTRE[0]).hypot(place[1] - CENTRE[1])
        };
        let ring =
            (0..PLATE_ROWS / 4 * WIDTH).filter(|index| (RADIUS + 1.0..RADIUS + 9.0).contains(&from_the_middle(*index)));
        assert!(ring.into_iter().all(|index| plate[index].peak() < 0.5), "some of it looks out from behind the globe");
    }

    #[test]
    fn the_map_goes_round_without_a_seam() {
        let map = wrap(&face(&plate()));
        let last = map.width() - 1;
        let apart = |a: Pixel, b: Pixel| {
            unpack(a).into_iter().zip(unpack(b)).map(|(a, b)| u32::from(a.abs_diff(b))).max().unwrap_or(0)
        };
        let whole = (0..MAP_ROWS).filter(|row| apart(map.at(0, *row), map.at(last, *row)) < 60).count();
        assert!(whole > MAP_ROWS * 9 / 10, "{whole} of {MAP_ROWS} rows join up");
    }
}
