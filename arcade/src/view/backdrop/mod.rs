//! The backdrop: the painted night behind the tower and everything alive in it.
//!
//! Two painted plates, each as wide as the frame. The rear one, two playfields
//! tall, is the night itself: the stars, a city of spires and the grid floor.
//! The near one, three playfields tall, is the pillars either side of the
//! tower. Both slide down as the player climbs, the pillars faster, so the
//! tower has depth; and high over the city, further away than all of it, hangs
//! the moon.
//!
//! The night knows no edge of the playfield: it fills the whole frame, under
//! the HUD and under the player's thumbs. Beneath the last row that was
//! painted it is dark, for as far as the tallest frame can show.
//!
//! The plates are still, and the backdrop is the first and largest thing in
//! every frame, so it pays only for what moves: the moon's disc as it turns,
//! the stars that twinkle, the lines that a pulse of light is crossing, and an
//! eighth of the rows, whose turn it is to be lit anew. Everything else is
//! copied straight from paint that was graded once, at load.
//!
//! What moves is the old game's: the light that travels over the whole night,
//! the turning moon, the twinkling stars, the shooting star, the breathing
//! city, the pulses on the grid, the glints on the vines, and the swell of it
//! all on the music's beat. Three things are new. The paint takes a colour
//! journey with the climb: out of the dark into a deep blue, teal over the
//! city, blue above it and violet under the moon. The city glows into the air
//! around it, and clouds hang in the sky. And once a minute or so a slow gold
//! comet crosses it.
//!
//! ```
//! use struthio::gfx::Surface;
//! use struthio::view::backdrop::{Backdrop, Vantage, PLAYFIELD_ROWS, WIDTH};
//!
//! let mut backdrop = Backdrop::load();
//! // A tall phone: the playfield starts under a HUD 120 rows deep, and there is room for thumbs beneath it.
//! let mut frame = Surface::new(WIDTH, 120 + PLAYFIELD_ROWS + 300);
//! let halfway = Vantage { climb: 0.5, seconds: 12.0, ..Vantage::default() };
//! backdrop.draw(&mut frame, 120, &halfway);
//! assert!(frame.pixels().iter().all(|pixel| pixel >> 24 == 255), "it is night from edge to edge");
//! ```
use super::camera::{ACROSS, DOWN, SCREEN};
use crate::art::decode;
use crate::gfx::Surface;
use crate::sim::rules::{PIXEL, TICKS_PER_SECOND, WORLD_WIDTH};

mod clouds;
mod falling;
mod grade;
mod haze;
mod journey;
mod moon;
mod night;
mod pillars;
mod shine;
mod stars;
mod tide;
pub(crate) mod waves;

pub use moon::moon_turn_after_tick;

use grade::{NEAR_LIGHT, REAR_LIGHT, grade};
use moon::Moon;
use night::Night;
use pillars::Pillars;
use stars::Stars;

/// How wide the plates, the playfield and the frame are, in pixels.
pub const WIDTH: usize = (WORLD_WIDTH * ACROSS) as usize;
/// How many rows of the frame the playfield fills.
pub const PLAYFIELD_ROWS: usize = (SCREEN / PIXEL * DOWN) as usize;
/// How many rows a frame may show beneath the playfield: the tallest has 1664,
/// and 112 of them are above it, for the HUD.
pub const MOST_ROWS_BELOW: usize = 400;
/// How many rows of each plate were painted, the last of them the foot of the
/// tower: the plate of the night, and that of the pillars.
const NIGHT_ROWS: usize = 2 * PLAYFIELD_ROWS;
const PILLAR_ROWS: usize = 3 * PLAYFIELD_ROWS;

/// From where the backdrop is seen, and when.
#[derive(Clone, Copy, Debug, Default)]
pub struct Vantage {
    /// How far up the tower the camera is: 0 at the grid floor, 1 at the
    /// moon. It is `View::altitude()`.
    pub climb: f64,
    /// How long the backdrop has been alive, in seconds. Everything that
    /// moves keeps time by it.
    pub seconds: f64,
    /// How far the moon has turned, in turns. The music hurries it: carry
    /// it from tick to tick with `moon_turn_after_tick`.
    pub moon_turn: f32,
    /// The music's beat: 1 as a beat lands, falling to 0 before the next.
    /// The city, the floor, the stars and the gold all swell with it.
    pub beat: f32,
    /// For a player who has asked for less motion: nothing but the moon moves.
    pub calm: bool,
}

/// What everything alive in the night moves by.
#[derive(Clone, Copy)]
struct Now {
    /// How long the backdrop has been alive, in ticks and parts of one.
    ticks: f64,
    /// The music's beat, 0 to 1.
    beat: f32,
}

/// The painted night, loaded and graded, ready to draw itself.
pub struct Backdrop {
    rear: Rear,
    pillars: Pillars,
}

/// The rear plate and everything alive in it. It is most of the work of loading
/// a backdrop, so whoever has something to show for it meanwhile may load it
/// first, by itself.
pub struct Rear {
    night: Night,
    stars: Stars,
    moon: Moon,
}

impl Rear {
    /// Decodes and grades the plate, and finds everything in it that moves.
    pub fn load() -> Rear {
        let mut painting =
            decode(include_bytes!("../../../art/background-rear.webp"));
        let moon = Moon::lift(&mut painting);
        let mut plate = grade(&painting, REAR_LIGHT);
        let stars = Stars::new(&plate);
        haze::lay_over(&mut plate);
        Rear { night: Night::new(&plate), stars, moon }
    }

    /// The whole backdrop: loads the near plate too, and stands it in front.
    pub fn with_pillars(self) -> Backdrop {
        let painting =
            decode(include_bytes!("../../../art/background-near.webp"));
        let plate = grade(&painting, NEAR_LIGHT);
        Backdrop { rear: self, pillars: Pillars::new(&plate) }
    }
}

impl Backdrop {
    /// Decodes and grades the two plates, and finds everything in them that
    /// moves. It takes a good part of a second: do it once.
    pub fn load() -> Backdrop {
        Rear::load().with_pillars()
    }

    /// The moon by itself, on a clear ground, turned by `turn` turns.
    pub fn moon(&self, turn: f32) -> Surface {
        self.rear.moon.alone(turn)
    }

    /// Draws the backdrop over the whole of a frame whose playfield begins on
    /// row `top`. Every pixel is written, solid, for at least
    /// `MOST_ROWS_BELOW` rows beneath the playfield.
    ///
    /// The frame must be `WIDTH` wide.
    pub fn draw(&mut self, frame: &mut Surface, top: usize, vantage: &Vantage) {
        let climb = if vantage.climb.is_nan() {
            1.0
        } else {
            vantage.climb.clamp(0.0, 1.0)
        };
        let now = (!vantage.calm).then(|| Now {
            ticks: vantage.seconds * TICKS_PER_SECOND as f64,
            beat: vantage.beat.clamp(0.0, 1.0),
        });

        let night_top = plate_top(NIGHT_ROWS, climb, top);
        self.rear.night.draw(frame, night_top, now);
        if let Some(now) = now {
            self.rear.stars.draw(frame, night_top, now);
            falling::draw(frame, night_top, now.ticks);
        }
        self.rear.moon.draw(frame, top, climb, vantage.moon_turn);
        self.pillars.draw(frame, plate_top(PILLAR_ROWS, climb, top), now);
    }
}

/// The first row on show of a plate with so many `painted` rows, when the
/// playfield begins on row `top` of the frame. At the summit the plate's first
/// row is the frame's; at the floor its last painted row is the playfield's.
fn plate_top(painted: usize, climb: f64, top: usize) -> usize {
    let hidden_at_the_floor = painted.saturating_sub(PLAYFIELD_ROWS + top);
    ((1.0 - climb) * hidden_at_the_floor as f64).round() as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::unpack;
    use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

    /// Rows above the playfield in the test frames, and below it.
    const ABOVE: usize = 112;
    const BELOW: usize = 398;
    /// What the frames hold before a draw: not a colour the backdrop makes.
    const UNTOUCHED: u32 = 0x1234_5678;

    /// One backdrop for every test: it takes a while to load, and what was
    /// drawn before must not matter to it.
    fn backdrop() -> MutexGuard<'static, Backdrop> {
        static BACKDROP: LazyLock<Mutex<Backdrop>> =
            LazyLock::new(|| Mutex::new(Backdrop::load()));
        BACKDROP.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn drawn(vantage: &Vantage) -> Surface {
        let mut frame =
            Surface::filled(WIDTH, ABOVE + PLAYFIELD_ROWS + BELOW, UNTOUCHED);
        backdrop().draw(&mut frame, ABOVE, vantage);
        frame
    }

    fn vantages() -> impl Iterator<Item = Vantage> {
        let climbs =
            [0.0, 0.0004, 0.13, 0.25, 0.5, 0.7, 0.75, 0.9, 0.9996, 1.0];
        let times = [0.0, 0.4, 3.1, 7.6, 61.0, 4000.5];
        climbs.into_iter().zip(times.into_iter().cycle()).map(
            |(climb, seconds)| Vantage {
                climb,
                seconds,
                moon_turn: seconds as f32 / 50.0,
                beat: (seconds as f32).fract(),
                calm: false,
            },
        )
    }

    #[test]
    fn every_pixel_of_the_frame_is_written_and_solid_all_the_way_up_the_tower()
    {
        for vantage in vantages() {
            let frame = drawn(&vantage);
            assert!(
                frame.pixels().iter().all(|&pixel| pixel != UNTOUCHED),
                "a pixel was missed at {vantage:?}"
            );
            assert!(
                frame.pixels().iter().all(|&pixel| unpack(pixel)[3] == 255),
                "one is not solid at {vantage:?}"
            );
        }
    }

    #[test]
    fn a_frame_taller_than_the_night_is_left_as_it_was_beneath_it() {
        let deepest = 5 + PLAYFIELD_ROWS + MOST_ROWS_BELOW;
        let mut frame = Surface::filled(WIDTH, deepest + 3, UNTOUCHED);
        backdrop().draw(&mut frame, 5, &Vantage::default());
        let (night, beneath) = frame.pixels().split_at(deepest * WIDTH);
        assert!(
            night.iter().all(|&pixel| pixel != UNTOUCHED)
                && beneath.iter().all(|&pixel| pixel == UNTOUCHED)
        );
    }

    #[test]
    fn the_same_moment_always_gives_the_same_pixels() {
        for vantage in vantages() {
            assert_eq!(drawn(&vantage), drawn(&vantage), "{vantage:?}");
        }
    }

    #[test]
    fn a_climb_or_a_clock_that_makes_no_sense_still_draws_the_tower() {
        let floor = drawn(&Vantage::default());
        let summit = drawn(&Vantage { climb: 1.0, ..Vantage::default() });
        assert_eq!(
            drawn(&Vantage { climb: -3.0, ..Vantage::default() }),
            floor,
            "below the floor is the floor"
        );
        assert_eq!(
            drawn(&Vantage { climb: 9.0, ..Vantage::default() }),
            summit,
            "above the summit is the summit"
        );
        assert_eq!(
            drawn(&Vantage { climb: f64::NAN, ..Vantage::default() }),
            summit
        );
        for seconds in [f64::NAN, f64::INFINITY, -1e300, 1e300, -5.0] {
            for beat in [f32::NAN, f32::INFINITY, -2.0, 7.0] {
                let frame = drawn(&Vantage {
                    climb: 0.9,
                    seconds,
                    moon_turn: beat,
                    beat,
                    calm: false,
                });
                assert!(frame.pixels().iter().all(|&pixel| pixel >> 24 == 255));
            }
        }
    }

    #[test]
    fn a_frame_too_short_for_the_playfield_gets_the_rows_that_fit() {
        let whole = drawn(&Vantage { climb: 0.5, ..Vantage::default() });
        let mut short = Surface::filled(WIDTH, ABOVE + 300, UNTOUCHED);
        backdrop().draw(
            &mut short,
            ABOVE,
            &Vantage { climb: 0.5, ..Vantage::default() },
        );
        assert_eq!(short.pixels(), &whole.pixels()[..(ABOVE + 300) * WIDTH]);
        backdrop().draw(
            &mut Surface::filled(WIDTH, 3, UNTOUCHED),
            1200,
            &Vantage::default(),
        );
    }

    #[test]
    fn the_plates_slide_from_the_foot_of_the_tower_to_its_summit() {
        // A playfield with nothing above it shows the rows that the old game
        // showed.
        assert_eq!(
            [0.0, 0.75, 1.0].map(|climb| plate_top(2304, climb, 0)),
            [1152, 288, 0]
        );
        assert_eq!(plate_top(2304, 1000.0 / 2688.0, 0), 723);
        for painted in [NIGHT_ROWS, PILLAR_ROWS] {
            let last_of_the_playfield =
                plate_top(painted, 0.0, 112) + 112 + PLAYFIELD_ROWS;
            assert_eq!(
                last_of_the_playfield, painted,
                "at the foot the playfield ends with the painting"
            );
            assert_eq!(
                plate_top(painted, 1.0, 112),
                0,
                "and at the summit both begin with the frame"
            );
        }
    }

    #[test]
    fn the_climb_moves_the_backdrop_and_the_clock_brings_it_to_life() {
        let floor = drawn(&Vantage::default());
        assert_ne!(floor, drawn(&Vantage { climb: 0.5, ..Vantage::default() }));
        assert_ne!(
            floor,
            drawn(&Vantage { seconds: 0.5, ..Vantage::default() })
        );
    }

    #[test]
    fn with_motion_reduced_the_clock_changes_nothing_but_the_moon() {
        let still = |seconds: f64| {
            drawn(&Vantage {
                climb: 0.3,
                seconds,
                calm: true,
                ..Vantage::default()
            })
        };
        assert_eq!(still(0.0), still(33.3), "and that keeps its own time");
    }
}
