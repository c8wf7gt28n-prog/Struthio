//! A globe: a map wrapped right round a ball and seen from in front, as it
//! turns in a light that does not.
use super::colour::{CLEAR, dimmed, mix, of_255, over, rgb, rgba};
use super::plane::{dot, length_of};
use super::{Cutout, Pixel, Point, Rect, Stamp, Surface};
use std::f32::consts::{FRAC_1_SQRT_2, PI, TAU};

/// A map on a ball.
pub struct Globe {
    map: Surface,
    /// The rows of the disc that the ball shows, from the top down.
    chords: Vec<Chord>,
    /// What lies over the ball and stays as it is while that turns.
    light: Cutout,
}

/// One row of the disc that a ball shows. All of it has the same latitude.
struct Chord {
    /// The columns of the disc that lie to the left of the ball.
    left: usize,
    /// The longitude that each of its points shows before the globe turns, in
    /// parts of a map column.
    longitudes: Vec<u16>,
    /// The row of the map that lies along it.
    map_row: usize,
}

/// A longitude is kept in parts of a map column this fine.
const PARTS: u32 = 32;

impl Globe {
    /// Wraps a map round a ball of this radius. The map's middle column faces
    /// the viewer until the globe turns, and its rows run from pole to pole.
    /// Panics if the map has too many columns to tell the parts of each one
    /// apart.
    pub fn new(map: Surface, radius: f32) -> Globe {
        assert!(
            once_round(&map) <= 1 << 16,
            "a map of {} columns is too fine",
            map.width()
        );
        // How far from the middle of the ball the middle of each row that meets
        // it is, in radii, and so of each column.
        let reach = radius.ceil() as i32;
        let places: Vec<f32> = (-reach..reach)
            .map(|at| (at as f32 + 0.5) / radius)
            .filter(|place| place.abs() < 1.0)
            .collect();
        let chords = places
            .iter()
            .map(|down| Chord::new(*down, &places, &map))
            .collect();
        Globe { chords, light: Cutout::of(&light(radius)), map }
    }

    /// How far from its middle the globe can touch a pixel, across and down.
    pub fn reach(&self) -> i32 {
        self.light.width() as i32 / 2
    }

    /// Draws the globe `turn` turns round, its middle at (`x`, `y`). It may
    /// hang over the top or the foot of the surface, but not over its sides.
    pub fn draw(&self, onto: &mut Surface, (x, y): (i32, i32), turn: f32) {
        let round = once_round(&self.map);
        // The further it has turned, the further back on the map is what it
        // shows: everything goes off to the right.
        let turned = round - (turn.rem_euclid(1.0) * round as f32) as u32;
        let across = self.chords.len() as i32;
        let disc = Rect::new(x - across / 2, y - across / 2, across, across);
        for ((_, row), run) in onto.runs_within(disc) {
            let chord = &self.chords[(row - disc.y) as usize];
            let map = self.map.row(chord.map_row);
            let ball = run[chord.left..].iter_mut();
            for (pixel, longitude) in ball.zip(&chord.longitudes) {
                let longitude = u32::from(*longitude) + turned;
                // Past its last column the map begins again.
                let longitude = if longitude < round {
                    longitude
                } else {
                    longitude - round
                };
                *pixel = map[(longitude / PARTS) as usize];
            }
        }
        onto.lay_centred(&self.light, (x, y), Stamp::OVER);
    }
}

impl Chord {
    /// The chord of a ball so far `down` from its middle, and what it shows of
    /// a map. It lies in the middle of the `places` across the disc.
    fn new(down: f32, places: &[f32], map: &Surface) -> Chord {
        let half = (1.0 - down * down).sqrt();
        let left = places.iter().filter(|across| **across <= -half).count();
        let longitude = |across: &f32| {
            let turned_away = (across / half).asin() / TAU;
            ((turned_away + 0.5) * once_round(map) as f32) as u16
        };
        Chord {
            left,
            longitudes: places[left..places.len() - left]
                .iter()
                .map(longitude)
                .collect(),
            map_row: ((down.asin() / PI + 0.5) * map.height() as f32) as usize,
        }
    }
}

/// The whole way round a map, in parts of a column.
fn once_round(map: &Surface) -> u32 {
    map.width() as u32 * PARTS
}

/// How far beyond the ball the soft side of its line may reach, in pixels.
const BEYOND: usize = 2;
/// The light falls on it from the upper right.
const LIGHT_FROM: Point = [FRAC_1_SQRT_2, -FRAC_1_SQRT_2];

/// What lies over a ball: dusk on its far side, a shine on its near one, and
/// the line around it.
fn light(radius: f32) -> Surface {
    let side = 2 * (radius.ceil() as usize + BEYOND);
    // The line is a pixel thicker for every seventy of radius.
    let thick = 1.2 + radius / 70.0;
    Surface::painted_from_the_middle(side, |from_the_middle| {
        let away = length_of(from_the_middle);
        // By how many pixels it is nearer to the light than the middle is, and
        // so from -1 on the far side to 1 on the near one: over the ball, and
        // on the line around it.
        let nearer = dot(from_the_middle, LIGHT_FROM);
        let towards = nearer / radius;
        let facing = (nearer / away).clamp(-1.0, 1.0);
        let line =
            ((thick + 1.0) / 2.0 - (away - radius).abs()).clamp(0.0, 1.0);
        let ball = if away < radius { shading(towards) } else { CLEAR };
        over(ball, rim(facing, line))
    })
}

/// The dusk on the side away from the light, and the shine on the side towards
/// it, of 1.
const DUSK: f32 = 0.5;
const SHINE: f32 = 0.26;
const SHINE_COLOUR: u32 = 0x3C78D2;

fn shading(towards: f32) -> Pixel {
    // Dusk begins just inside the near side, slowly, and is as deep as it gets
    // just inside the far one.
    let dusk = DUSK * (0.5 - 0.55 * towards).clamp(0.0, 1.0).powf(1.4);
    let shine = SHINE * towards.max(0.0).powi(3);
    over(rgba(0x000000, of_255(dusk)), rgba(SHINE_COLOUR, of_255(shine)))
}

/// The bright line around a ball, at one place: its colour, and how bright it
/// is, of 1.
struct Rim {
    colour: Pixel,
    bright: f32,
}

/// On the far side, halfway round, and where the light falls on it.
const FAR: Rim = Rim { colour: rgb(0x1054B4), bright: 0.45 };
const HALFWAY: Rim = Rim { colour: rgb(0x35C4FF), bright: 0.75 };
const NEAR: Rim = Rim { colour: rgb(0xFFF4DA), bright: 1.0 };

fn rim(facing: f32, line: f32) -> Pixel {
    let end = if facing < 0.0 { FAR } else { NEAR };
    let along = facing.abs();
    let colour = mix(HALFWAY.colour, end.colour, of_255(along));
    let bright = HALFWAY.bright + (end.bright - HALFWAY.bright) * along;
    dimmed(colour, line * bright)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::unpack;

    /// A map with a white stripe from pole to pole down its middle, on black.
    fn striped() -> Surface {
        let mut map = Surface::new(64, 32);
        for row in map.rows_mut() {
            row.iter_mut().enumerate().for_each(|(x, pixel)| {
                *pixel = rgb(if x.abs_diff(32) < 3 { 0xFFFFFF } else { 0 })
            });
        }
        map
    }

    fn drawn(turn: f32) -> Surface {
        let mut frame = Surface::new(48, 48);
        Globe::new(striped(), 20.0).draw(&mut frame, (24, 24), turn);
        frame
    }

    fn brightness(pixel: Pixel) -> u32 {
        unpack(pixel)[..3].iter().map(|channel| u32::from(*channel)).sum()
    }

    /// The middle of the stripe where it crosses a picture's middle row, the
    /// line around the ball left out.
    fn stripe(frame: &Surface) -> Option<usize> {
        let mut bright = (8..40).filter(|x| brightness(frame.at(*x, 24)) > 300);
        let first = bright.next()?;
        Some((first + bright.next_back().unwrap_or(first)) / 2)
    }

    #[test]
    fn the_middle_of_the_map_faces_the_viewer_until_the_globe_turns_and_goes_off_to_the_right()
     {
        assert!(
            stripe(&drawn(0.0)).is_some_and(|column| column.abs_diff(24) <= 1)
        );
        assert!(
            stripe(&drawn(0.1))
                .is_some_and(|column| (30..39).contains(&column))
        );
        assert_eq!(stripe(&drawn(0.5)), None, "now it is behind");
        assert_eq!(drawn(1.0), drawn(0.0), "and once round it is back");
        assert_eq!(drawn(f32::NAN), drawn(0.0));
    }

    #[test]
    fn a_globe_is_round_and_touches_nothing_beyond_its_reach() {
        let globe = Globe::new(striped(), 20.0);
        assert_eq!(globe.reach(), 22);
        let frame = drawn(0.3);
        for (x, y) in (0..48).flat_map(|y| (0..48).map(move |x| (x, y))) {
            let [across, down] = [x, y].map(|at| at as f32 + 0.5 - 24.0);
            let solid = unpack(frame.at(x, y))[3] == 255;
            match across.hypot(down) {
                away if away < 20.0 => assert!(solid, "column {x}, row {y}"),
                away if away > 22.0 => {
                    assert_eq!(frame.at(x, y), CLEAR, "column {x}, row {y}")
                }
                _ => {}
            }
        }
    }

    #[test]
    fn it_is_lit_from_the_upper_right_however_it_has_turned() {
        for turn in [0.0, 0.2, 0.45, 0.7] {
            let frame = drawn(turn);
            let [near, far] =
                [(37, 10), (10, 37)].map(|(x, y)| brightness(frame.at(x, y)));
            assert!(near > far + 100, "{near} and {far} at {turn}");
        }
    }

    #[test]
    fn a_globe_half_out_of_sight_shows_the_half_that_is_not() {
        let globe = Globe::new(striped(), 20.0);
        let [mut above, mut below] =
            [Surface::new(48, 48), Surface::new(48, 48)];
        globe.draw(&mut above, (24, 0), 0.0);
        globe.draw(&mut below, (24, 48), 0.0);
        let whole = drawn(0.0);
        assert!((0..24).all(|y| above.row(y) == whole.row(y + 24)
            && below.row(y + 24) == whole.row(y)));
        assert!(
            (24..48).all(|y| above.row(y).iter().all(|pixel| *pixel == CLEAR))
        );
    }
}
