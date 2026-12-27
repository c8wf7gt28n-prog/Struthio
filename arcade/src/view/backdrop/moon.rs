//! The moon: a globe of bright wire and gold land that turns, high over the city.
//!
//! It is painted on the rear plate, but it is taken off and hung up by itself, for it is the furthest thing there is:
//! while the city sinks out of sight below a climbing bird the moon hardly sinks at all, and is in sight all the way up.
//!
//! The painting shows one face of it, with sea in the west and land in the east. At load that face is wrapped round
//! the globe until it is all the way round, every other time upside down. So however far the moon has turned there is
//! land in sight, and it is seen to turn.
use super::WIDTH;
use super::grade::{Graded, REAR, grade_in, mood_at};
use super::waves::billows;
use crate::gfx::brush::covered;
use crate::gfx::colour::{mix, rgba};
use crate::gfx::surface::opaque;
use crate::gfx::{Cutout, Globe, Pixel, Rect, Stamp, Surface, ease};
use std::f32::consts::{PI, SQRT_2};
use std::ops::Range;

/// The middle of the moon on the playfield: how far across, and how far down with the camera at the floor and at the
/// summit, where the plate shows its first rows and the moon hangs where it is painted.
const ACROSS: usize = 608;
const DOWN: [usize; 2] = [190, 254];
/// The radius of the globe.
const RADIUS: f32 = 124.0;
/// The moon lights the air this far from its middle, by so much of 1 on its dark side and on its bright one.
const HALO: usize = 172;
const HALO_LIGHT: [f32; 2] = [0.18, 0.48];
const HALO_COLOUR: u32 = 0x3C9BE0;

/// The painted moon fits a square that reaches this far from its middle, and its edge is so far across and down.
const REACH: usize = 128;
const PAINTED: [f32; 2] = [118.0, 122.0];
/// Its paint shines into the sky this far from its middle, and there is nothing but sky so many rows further down.
const SHINES: usize = 152;
const SKY: usize = 610;
/// It is graded as if it hung at this height of the tower: in the clear blue of the middle.
const HEIGHT: f32 = 0.5;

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
/// The land of a face goes on into the next one for up to so many columns, with bays so large and coves so large in
/// them; so much of the coast is made by the coves.
const COAST_COLUMNS: usize = 84;
const BAY: f32 = 48.0;
const COVE: f32 = 15.0;
const COVES: f32 = 0.22;
/// The sea, where nothing is painted on it, and how much brighter than on the plate paint shines that has room to.
const SEA: [f32; 3] = [5.0, 14.0, 40.0];
const SHINE: f32 = 1.45;

/// The moon, ready to turn, and the light in the air around it.
pub(super) struct Moon {
    globe: Globe,
    halo: Cutout,
}

impl Moon {
    /// Takes the painted moon off the rear plate, and leaves sky where it was.
    pub fn lift(plate: &mut Surface) -> Moon {
        let map = map(plate);
        uncover_the_sky(plate);
        Moon { globe: Globe::new(map, RADIUS), halo: halo() }
    }

    /// Draws it over the night in `rows`, the playfield's, with the camera so far up the `climb`, from 0 to 1. `turn`
    /// counts turns of the moon; only the part of a turn matters.
    pub fn draw(&self, rows: &mut [Pixel], climb: f64, turn: f32) {
        let [at_the_floor, at_the_summit] = DOWN.map(|down| down as f64);
        let down = (at_the_floor + (at_the_summit - at_the_floor) * climb).round() as usize;
        let left = ACROSS - HALO;
        for (line, row) in rows.as_chunks_mut::<WIDTH>().0.iter_mut().skip(down - HALO).take(2 * HALO).enumerate() {
            self.halo.lay_row(line, 0..WIDTH - left, Stamp::OVER, &mut row[left..]);
        }
        self.globe.draw(rows, WIDTH, (ACROSS as i32, down as i32), turn);
    }

    /// The moon by itself, on a clear ground.
    pub fn alone(&self, turn: f32) -> Surface {
        let reach = self.globe.reach();
        let mut picture = Surface::new(2 * reach as usize, 2 * reach as usize);
        self.globe.draw(picture.pixels_mut(), 2 * reach as usize, (reach, reach), turn);
        picture
    }
}

/// The light in the air around the moon, brightest at its edge, and more of it at the upper right, where that is lit.
fn halo() -> Cutout {
    let mut halo = Surface::new(2 * HALO, 2 * HALO);
    let [least, most] = HALO_LIGHT;
    for (y, row) in halo.rows_mut().enumerate() {
        for (x, pixel) in row.iter_mut().enumerate() {
            let [right, down] = [x, y].map(|at| at as f32 + 0.5 - HALO as f32);
            let away = right.hypot(down);
            if (RADIUS - 1.0..HALO as f32).contains(&away) {
                let near = (HALO as f32 - away) / (HALO as f32 - RADIUS);
                let bright_side = 0.5 + (right - down) / (away * SQRT_2) / 2.0;
                let light = (least + (most - least) * bright_side * bright_side) * near * near;
                *pixel = rgba(HALO_COLOUR, (light * 255.0) as u8);
            }
        }
    }
    Cutout::of(&halo)
}

/// Puts sky from further down the plate where the moon is painted, and wherever its paint shines.
fn uncover_the_sky(plate: &mut Surface) {
    for row in DOWN[1] - SHINES..DOWN[1] + SHINES {
        let half = (SHINES.pow(2) - row.abs_diff(DOWN[1]).pow(2)).isqrt();
        let (left, right) = (ACROSS - half, (ACROSS + half).min(WIDTH));
        let sky = (row + SKY) * WIDTH;
        plate.pixels_mut().copy_within(sky + left..sky + right, row * WIDTH + left);
    }
}

/// The map of the whole moon, from the one face of it that the plate shows.
fn map(plate: &Surface) -> Surface {
    let mut painted = Surface::new(2 * REACH, 2 * REACH);
    let place = Rect::of(&painted).moved((ACROSS - REACH) as i32, (DOWN[1] - REACH) as i32);
    painted.stamp_part(plate, place, 0, 0, Stamp::REPLACE);
    wrap(&face(&grade_in(|_| mood_at(HEIGHT), &painted, &REAR)))
}

/// The face of the painted moon spread flat: its longitudes from left to right, with the land that goes on into the
/// next face, and its latitudes from pole to pole.
fn face(moon: &[Graded]) -> Surface {
    let mut face = Surface::new(FACE_COLUMNS + COAST_COLUMNS, MAP_ROWS);
    let step = (FACE.end - FACE.start) / face.width() as f32;
    let across: Vec<f32> = (0..face.width()).map(|column| (FACE.start + step * (column as f32 + 0.5)).sin()).collect();
    for (down, row) in face.rows_mut().enumerate() {
        let (sin, cos) = (((down as f32 + 0.5) / MAP_ROWS as f32 - 0.5) * PI).sin_cos();
        row.iter_mut().zip(&across).for_each(|(pixel, across)| *pixel = painted(moon, [across * cos, sin]));
    }
    face
}

/// Wraps a face right round the globe.
fn wrap(face: &Surface) -> Surface {
    let mut map = Surface::new(FACES * FACE_COLUMNS, MAP_ROWS);
    for (down, row) in map.rows_mut().enumerate() {
        let upright_and_not = [face.row(down), face.row(MAP_ROWS - 1 - down)];
        for (along, pixel) in row.iter_mut().enumerate() {
            let (number, column) = (along / FACE_COLUMNS, along % FACE_COLUMNS);
            *pixel = upright_and_not[number % 2][column];
            if column < COAST_COLUMNS {
                // As far as the coast it is still the land of the face before.
                let land = upright_and_not[(number + FACES - 1) % FACES % 2][column + FACE_COLUMNS];
                *pixel = mix(*pixel, land, covered(column as f32 + 0.5 - coast(along, down) * COAST_COLUMNS as f32));
            }
        }
    }
    map
}

/// How far out the land reaches at a point of the map, from 0 to 1.
fn coast(along: usize, down: usize) -> f32 {
    let [bays, coves] = [BAY, COVE].map(|size| ease(0.2, 0.8, billows(along as f32 / size, down as f32 / size)));
    bays * (1.0 - COVES) + coves * COVES
}

/// The colour of the painted moon at a place on its disc, which reaches from -1 to 1 both ways, with the sea shining
/// through where it is dark.
fn painted(moon: &[Graded], place: [f32; 2]) -> Pixel {
    let [x, y] = [0, 1].map(|axis| REACH as f32 + PAINTED[axis] * place[axis] - 0.5);
    let (left, top) = (x as usize, y as usize);
    let (right_share, lower_share) = (x - left as f32, y - top as f32);
    let point = |right: usize, down: usize| moon[(top + down) * 2 * REACH + left + right].colour.map(f32::from);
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
    use crate::gfx::colour::BLACK;
    use crate::gfx::surface::unpack;
    use crate::view::backdrop::{PAINTED_ROWS, PLAYFIELD_ROWS, painted as plate_of};

    fn plate() -> Surface {
        plate_of(include_bytes!("../../../art/background-rear.webp"), PAINTED_ROWS)
    }

    /// Whether a pixel is gold land, and not sea or wire.
    fn is_land(pixel: &Pixel) -> bool {
        let [red, _, blue, alpha] = unpack(*pixel);
        alpha == 255 && red > 110 && u32::from(red) > u32::from(blue) + 40
    }

    #[test]
    fn however_far_it_has_turned_there_is_land_in_sight_and_sea_and_it_is_seen_to_turn() {
        let moon = Moon::lift(&mut plate());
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
    fn it_is_in_sight_all_the_way_up_and_hardly_sinks() {
        let moon = Moon::lift(&mut plate());
        let disc = moon.alone(0.3);
        let half = disc.width() / 2;
        for (climb, down) in [(0.0, 190), (0.5, 222), (1.0, 254)] {
            let mut rows = vec![BLACK; WIDTH * PLAYFIELD_ROWS];
            moon.draw(&mut rows, climb, 0.3);
            let around =
                rows.as_chunks::<WIDTH>().0[down - half..].iter().flat_map(|row| &row[ACROSS - half..][..2 * half]);
            let solid = disc.pixels().iter().zip(around).filter(|(disc, _)| unpack(**disc)[3] == 255);
            assert!(solid.into_iter().all(|(disc, seen)| disc == seen), "with the camera at {climb}");
        }
    }

    #[test]
    fn where_it_was_painted_there_is_only_sky_and_the_rest_of_the_plate_is_left_alone() {
        let (before, mut after) = (plate(), plate());
        Moon::lift(&mut after);
        let bright = |plate: &Surface| {
            let square =
                plate.rows().skip(DOWN[1] - REACH).take(2 * REACH).flat_map(|row| &row[ACROSS - REACH..][..2 * REACH]);
            square.filter(|pixel| unpack(**pixel)[..3].iter().any(|channel| *channel > 60)).count()
        };
        assert!(bright(&before) > 15_000 && bright(&after) < 1000, "{} and {}", bright(&before), bright(&after));
        for (index, _) in before.pixels().iter().zip(after.pixels()).enumerate().filter(|(_, (was, is))| was != is) {
            let away = (index % WIDTH).abs_diff(ACROSS).pow(2) + (index / WIDTH).abs_diff(DOWN[1]).pow(2);
            assert!(away <= SHINES.pow(2), "row {}, column {}", index / WIDTH, index % WIDTH);
        }
    }

    #[test]
    fn the_map_goes_round_without_a_seam() {
        let map = map(&plate());
        let last = map.width() - 1;
        let apart = |a: Pixel, b: Pixel| {
            unpack(a).into_iter().zip(unpack(b)).map(|(a, b)| u32::from(a.abs_diff(b))).max().unwrap_or(0)
        };
        let whole = (0..MAP_ROWS).filter(|row| apart(map.at(0, *row), map.at(last, *row)) < 60).count();
        assert!(whole > MAP_ROWS * 9 / 10, "{whole} of {MAP_ROWS} rows join up");
    }
}
