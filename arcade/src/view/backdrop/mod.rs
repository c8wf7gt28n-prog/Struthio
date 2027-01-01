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
//! use struthio::view::backdrop::{Backdrop, Moment, PLAYFIELD_ROWS, WIDTH};
//!
//! let mut backdrop = Backdrop::load();
//! // A tall phone: the playfield starts under a HUD 120 rows deep, and there is room for thumbs beneath it.
//! let mut frame = Surface::new(WIDTH, 120 + PLAYFIELD_ROWS + 300);
//! let halfway = Moment { climb: 0.5, seconds: 12.0, ..Moment::default() };
//! backdrop.draw(&mut frame, 120, &halfway);
//! assert!(frame.pixels().iter().all(|pixel| pixel >> 24 == 255), "it is night from edge to edge");
//! ```
use crate::art::decode;
use crate::gfx::Surface;
use std::iter::repeat;

mod air;
mod grade;
mod light;
mod moon;
mod night;
mod pillars;
mod sky;
mod spans;
mod tide;
mod waves;

use moon::Moon;
use night::Night;
use pillars::Pillars;
use sky::Sky;

/// How wide the plates, the playfield and the frame are, in pixels.
pub const WIDTH: usize = 768;
/// How many rows of the frame the playfield fills.
pub const PLAYFIELD_ROWS: usize = 1152;
/// How many rows a frame may show beneath the playfield.
pub const MOST_ROWS_BELOW: usize = 400;
/// How many rows of the rear plate were painted: the last is the foot of the
/// tower.
const PAINTED_ROWS: usize = 2 * PLAYFIELD_ROWS;
/// How many it has.
const PLATE_ROWS: usize = PAINTED_ROWS + MOST_ROWS_BELOW;
/// The game's clock: ticks in a second.
const TICKS_PER_SECOND: f64 = 60.0;

/// One moment of the backdrop: everything `draw` needs to know.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Moment {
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
    /// Whether everything moves or only the moon.
    pub motion: Motion,
}

/// How much of the backdrop moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Motion {
    /// Everything alive is alive.
    #[default]
    Full,
    /// For a player who has asked for less motion: only the moon turns.
    Reduced,
}

/// The moon's turn one tick on. It turns once in fifty seconds when the
/// music is quiet and up to six times as fast as a beat lands (`beat` is 0 to
/// 1); with motion reduced, pass no beat.
///
/// ```
/// use struthio::view::backdrop::moon_turn_after_tick;
///
/// let mut moon_turn = 0.0;
/// for _tick in 0..3000 {
///     moon_turn = moon_turn_after_tick(moon_turn, 0.0);
/// }
/// assert!(moon_turn < 0.001 || moon_turn > 0.999, "fifty quiet seconds bring it right round");
/// ```
pub fn moon_turn_after_tick(moon_turn: f32, beat: f32) -> f32 {
    let beat = if beat.is_finite() { beat.clamp(0.0, 1.0) } else { 0.0 };
    let turn = moon_turn + (1.0 + moon::BEAT_SURGE * beat) / moon::TURN_TICKS;
    if turn.is_finite() { turn.rem_euclid(1.0) } else { 0.0 }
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
    moon: Moon,
    sky: Sky,
}

impl Rear {
    /// Decodes and grades the plate, and finds everything in it that moves.
    pub fn load() -> Rear {
        let mut painting = painted(
            include_bytes!("../../../art/background-rear.webp"),
            PAINTED_ROWS,
        );
        let moon = Moon::lift(&mut painting);
        let mut plate =
            grade::grade(&going_on(&painting), PAINTED_ROWS, &grade::REAR);
        let sky = Sky::new(&plate);
        air::lay_over(&mut plate);
        Rear { night: Night::new(&plate), moon, sky }
    }

    /// The whole backdrop: loads the near plate too, and stands it in front.
    pub fn with_pillars(self) -> Backdrop {
        let painting = painted(
            include_bytes!("../../../art/background-near.webp"),
            pillars::PAINTED_ROWS,
        );
        let plate = grade::grade(
            &going_on(&painting),
            pillars::PAINTED_ROWS,
            &grade::NEAR,
        );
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

    /// Draws the backdrop for a moment over the whole of a frame whose
    /// playfield begins on row `top`. Every pixel is written, solid, down to
    /// `MOST_ROWS_BELOW` rows beneath the playfield.
    ///
    /// The frame must be `WIDTH` wide.
    pub fn draw(&mut self, frame: &mut Surface, top: usize, moment: &Moment) {
        assert_eq!(
            frame.width(),
            WIDTH,
            "the backdrop is painted for a frame {WIDTH} wide"
        );
        let shown = frame.height().min(top + PLAYFIELD_ROWS + MOST_ROWS_BELOW);
        let rows = &mut frame.pixels_mut()[..shown * WIDTH];
        // Whatever the host's clock says, the backdrop has an answer.
        let ticks = if moment.seconds.is_finite() {
            moment.seconds * TICKS_PER_SECOND
        } else {
            0.0
        };
        let alive = moment.motion == Motion::Full;
        let climb = if moment.climb.is_finite() {
            moment.climb.clamp(0.0, 1.0)
        } else {
            1.0
        };
        let rest = 1.0 - climb;

        let night_top = plate_top(rest, PAINTED_ROWS, top);
        self.rear.night.draw(rows, night_top, ticks, moment.beat, alive);
        if alive {
            self.rear.sky.draw(rows, night_top, ticks, moment.beat);
        }
        self.rear.moon.draw(
            &mut rows[top.min(shown) * WIDTH..],
            climb,
            moment.moon_turn,
        );
        let pillars_top = plate_top(rest, pillars::PAINTED_ROWS, top);
        self.pillars.draw(rows, pillars_top, ticks, moment.beat, alive);
    }
}

/// Decodes a plate, which the build promises has as many rows as it must have.
fn painted(webp: &[u8], rows: usize) -> Surface {
    let plate = decode(webp);
    assert_eq!(
        (plate.width(), plate.height()),
        (WIDTH, rows),
        "the plate is {WIDTH} by {rows}"
    );
    plate
}

/// A plate that goes on beneath its last row, with that row over and over, for
/// as far as a frame may show. The grade lets it sink into the dark there.
fn going_on(plate: &Surface) -> Surface {
    let mut longer =
        Surface::new(plate.width(), plate.height() + MOST_ROWS_BELOW);
    let last = plate.row(plate.height() - 1);
    for (to, from) in longer.rows_mut().zip(plate.rows().chain(repeat(last))) {
        to.copy_from_slice(from);
    }
    longer
}

/// The first row on show of a plate with so many `painted` rows, when `rest` of
/// the climb is still to come and the playfield begins on row `top` of the
/// frame. At the summit the plate's first row is the frame's; at the floor its
/// last painted row is the playfield's.
fn plate_top(rest: f64, painted: usize, top: usize) -> usize {
    (rest * (painted - PLAYFIELD_ROWS).saturating_sub(top) as f64).round()
        as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::surface::unpack;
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

    fn drawn(moment: &Moment) -> Surface {
        let mut frame =
            Surface::filled(WIDTH, ABOVE + PLAYFIELD_ROWS + BELOW, UNTOUCHED);
        backdrop().draw(&mut frame, ABOVE, moment);
        frame
    }

    fn moments() -> impl Iterator<Item = Moment> {
        let climbs =
            [0.0, 0.0004, 0.13, 0.25, 0.5, 0.7, 0.75, 0.9, 0.9996, 1.0];
        let times = [0.0, 0.4, 3.1, 7.6, 61.0, 4000.5];
        climbs.into_iter().zip(times.into_iter().cycle()).map(
            |(climb, seconds)| Moment {
                climb,
                seconds,
                moon_turn: seconds as f32 / 50.0,
                beat: (seconds as f32).fract(),
                motion: Motion::Full,
            },
        )
    }

    #[test]
    fn every_pixel_of_the_frame_is_written_and_solid_all_the_way_up_the_tower()
    {
        for moment in moments() {
            let frame = drawn(&moment);
            assert!(
                frame.pixels().iter().all(|&pixel| pixel != UNTOUCHED),
                "a pixel was missed at {moment:?}"
            );
            assert!(
                frame.pixels().iter().all(|&pixel| unpack(pixel)[3] == 255),
                "one is not solid at {moment:?}"
            );
        }
    }

    #[test]
    fn a_frame_taller_than_the_night_is_left_as_it_was_beneath_it() {
        let deepest = 5 + PLAYFIELD_ROWS + MOST_ROWS_BELOW;
        let mut frame = Surface::filled(WIDTH, deepest + 3, UNTOUCHED);
        backdrop().draw(&mut frame, 5, &Moment::default());
        let (night, beneath) = frame.pixels().split_at(deepest * WIDTH);
        assert!(
            night.iter().all(|&pixel| pixel != UNTOUCHED)
                && beneath.iter().all(|&pixel| pixel == UNTOUCHED)
        );
    }

    #[test]
    fn the_same_moment_always_gives_the_same_pixels() {
        for moment in moments() {
            assert_eq!(drawn(&moment), drawn(&moment), "{moment:?}");
        }
    }

    #[test]
    fn a_climb_or_a_clock_that_makes_no_sense_still_draws_the_tower() {
        let floor = drawn(&Moment::default());
        let summit = drawn(&Moment { climb: 1.0, ..Moment::default() });
        assert_eq!(
            drawn(&Moment { climb: -3.0, ..Moment::default() }),
            floor,
            "below the floor is the floor"
        );
        assert_eq!(
            drawn(&Moment { climb: 9.0, ..Moment::default() }),
            summit,
            "above the summit is the summit"
        );
        assert_eq!(
            drawn(&Moment { climb: f64::NAN, ..Moment::default() }),
            summit
        );
        for seconds in [f64::NAN, f64::INFINITY, -1e300, 1e300, -5.0] {
            for beat in [f32::NAN, f32::INFINITY, -2.0, 7.0] {
                let frame = drawn(&Moment {
                    climb: 0.9,
                    seconds,
                    moon_turn: beat,
                    beat,
                    motion: Motion::Full,
                });
                assert!(frame.pixels().iter().all(|&pixel| pixel >> 24 == 255));
            }
        }
    }

    #[test]
    fn a_frame_too_short_for_the_playfield_gets_the_rows_that_fit() {
        let whole = drawn(&Moment { climb: 0.5, ..Moment::default() });
        let mut short = Surface::filled(WIDTH, ABOVE + 300, UNTOUCHED);
        backdrop().draw(
            &mut short,
            ABOVE,
            &Moment { climb: 0.5, ..Moment::default() },
        );
        assert_eq!(short.pixels(), &whole.pixels()[..(ABOVE + 300) * WIDTH]);
        backdrop().draw(
            &mut Surface::filled(WIDTH, 3, UNTOUCHED),
            1200,
            &Moment::default(),
        );
    }

    #[test]
    fn the_plates_slide_from_the_foot_of_the_tower_to_its_summit() {
        // A playfield with nothing above it shows the rows that the old game
        // showed.
        assert_eq!(
            [1.0, 0.25, 0.0].map(|rest| plate_top(rest, 2304, 0)),
            [1152, 288, 0]
        );
        assert_eq!(plate_top(1.0 - 1000.0 / 2688.0, 2304, 0), 723);
        for painted in [PAINTED_ROWS, pillars::PAINTED_ROWS] {
            let last_of_the_playfield =
                plate_top(1.0, painted, 112) + 112 + PLAYFIELD_ROWS;
            assert_eq!(
                last_of_the_playfield, painted,
                "at the foot the playfield ends with the painting"
            );
            assert_eq!(
                plate_top(0.0, painted, 112),
                0,
                "and at the summit both begin with the frame"
            );
        }
    }

    #[test]
    fn the_climb_moves_the_backdrop_and_the_clock_brings_it_to_life() {
        let floor = drawn(&Moment::default());
        assert_ne!(floor, drawn(&Moment { climb: 0.5, ..Moment::default() }));
        assert_ne!(floor, drawn(&Moment { seconds: 0.5, ..Moment::default() }));
    }

    #[test]
    fn with_motion_reduced_the_clock_changes_nothing_but_the_moon() {
        let still = |seconds: f64| {
            drawn(&Moment {
                climb: 0.3,
                seconds,
                motion: Motion::Reduced,
                ..Moment::default()
            })
        };
        assert_eq!(still(0.0), still(33.3), "and that keeps its own time");
    }
}
