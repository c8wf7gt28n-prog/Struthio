//! The camera: which part of the tower is on screen as the player climbs.
//!
//! The camera counts in lines. A screen is 384 lines tall, and the tower is
//! drawn two lines to each pixel the rules measure, so its 1536 pixels fill
//! eight screens (a frame then draws three pixels to the line). Lines are
//! numbered like the world: downwards, the grid floor at 672, the moon's sky
//! starting at -2352. A view is the line at the top edge of the screen.
//!
//! The camera lets the player's feet roam a band in the middle of the screen
//! and follows, easing, only when they leave it. On the last screen it settles
//! on the summit, where the gold ring hangs on the painted moon.
//!
//! ```
//! use struthio::sim::tower::GROUND_Y;
//! use struthio::sim::{Input, State, step};
//! use struthio::view::camera::{Camera, FLOOR_TOP};
//!
//! let mut state = State::new(7);
//! let mut camera = Camera::new();
//! step(&mut state, &Input::default());
//! let view = camera.follow(&state);
//! assert_eq!(view.top, FLOOR_TOP, "a run starts at the bottom of the tower");
//! assert_eq!(view.line(GROUND_Y), 336, "with the grid floor 48 lines above the screen's edge");
//! ```
use crate::sim::State;
use crate::sim::rules::BIRD;
use crate::sim::state::Body;
use crate::sim::tower::TOP_Y;
use std::ops::RangeInclusive;

/// Lines on a screen, top to bottom.
pub const SCREEN_LINES: i64 = 384;
/// The tower is drawn this many lines to each pixel of the rules.
pub const LINES_PER_PIXEL: i64 = 2;
/// The top of the view at the moon.
pub const SUMMIT_TOP: i64 = TOP_Y * LINES_PER_PIXEL;
/// The top of the view at the grid floor: the tower is eight screens tall, so
/// the camera travels seven.
pub const FLOOR_TOP: i64 = SUMMIT_TOP + 7 * SCREEN_LINES;

/// The player's feet roam this band of the screen without moving the camera.
const DEAD_ZONE: RangeInclusive<i64> = 150..=290;
/// The feet are never shown outside this band, however fast they move.
const KEEP: RangeInclusive<i64> = 40..=376;
/// With the feet this close to the summit, the camera settles on it.
const SUMMIT_HOLD: i64 = 330;
/// Each tick the camera closes this share of the gap to where it wants to be...
const EASE_NUMERATOR: u64 = 4;
const EASE_DENOMINATOR: u64 = 25;
/// ...but never fewer lines than this, nor more.
const EASE_STEPS: RangeInclusive<i64> = 2..=40;
/// A frame that was longer in coming is eased as if it took this many ticks.
const MOST_TICKS_EASED: i64 = 5;

/// What is on screen: the tower from line `top` down to `top + SCREEN_LINES`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct View {
    pub top: i64,
}

impl View {
    /// The view that holds the player's feet in the middle of the dead zone:
    /// where a camera starts, and the way to picture a moment on its own.
    pub fn centred_on(state: &State) -> View {
        let middle = (DEAD_ZONE.start() + DEAD_ZONE.end()) / 2;
        View { top: (feet_line(&state.player.body) - middle).clamp(SUMMIT_TOP, FLOOR_TOP) }
    }

    /// The screen line, 0 at the top edge, on which a height of the world is drawn.
    pub fn line(&self, y: i64) -> i64 {
        y * LINES_PER_PIXEL - self.top
    }

    /// The screen line for the top of a picture that is not stretched with the
    /// tower, such as a bird: the row `anchor` of the picture (its feet) is
    /// drawn where the tower puts it, and the rest keeps its own shape.
    pub fn anchored_line(&self, top: i64, anchor: i64) -> i64 {
        self.line(top + anchor) - anchor
    }

    /// How far up the tower the view is: 0 at the grid floor, 1 at the moon.
    /// The backdrop scrolls by this.
    pub fn altitude(&self) -> f64 {
        ((FLOOR_TOP - self.top) as f64 / (FLOOR_TOP - SUMMIT_TOP) as f64).clamp(0.0, 1.0)
    }
}

/// The line of the tower a bird's feet are on.
pub fn feet_line(body: &Body) -> i64 {
    (body.y.div_euclid(256) + BIRD.bottom) * LINES_PER_PIXEL
}

/// Follows the player up and down the tower. One camera watches one run:
/// `reset` it before it watches another.
#[derive(Clone, Debug, Default)]
pub struct Camera {
    seen: Option<Seen>,
}

/// What the camera showed last, and when.
#[derive(Clone, Copy, Debug)]
struct Seen {
    top: i64,
    tick: i64,
}

impl Camera {
    pub fn new() -> Camera {
        Camera::default()
    }

    /// Forgets where it was: the next view is centred on the player.
    pub fn reset(&mut self) {
        self.seen = None;
    }

    /// The view of the state as it is now. Call it once for each frame drawn,
    /// however many ticks went by since the last: the camera eases by the tick.
    pub fn follow(&mut self, state: &State) -> View {
        let feet = feet_line(&state.player.body);
        let hidden = !state.player.active();
        let (mut top, ticks) = match self.seen {
            // A tick earlier than the last one seen is another run: start again.
            Some(seen) if state.tick >= seen.tick => (seen.top, (state.tick - seen.tick).min(MOST_TICKS_EASED)),
            _ => (View::centred_on(state).top, 0),
        };
        let wanted = if hidden {
            View::centred_on(state).top
        } else if feet - SUMMIT_TOP < SUMMIT_HOLD {
            SUMMIT_TOP
        } else {
            top.clamp(feet - DEAD_ZONE.end(), feet - DEAD_ZONE.start()).clamp(SUMMIT_TOP, FLOOR_TOP)
        };
        for _ in 0..ticks {
            top = eased(top, wanted);
        }
        if !hidden {
            top = top.clamp(feet - KEEP.end(), feet - KEEP.start());
        }
        top = top.clamp(SUMMIT_TOP, FLOOR_TOP);
        self.seen = Some(Seen { top, tick: state.tick });
        View { top }
    }
}

/// One tick nearer to `wanted`.
fn eased(top: i64, wanted: i64) -> i64 {
    let gap = wanted.abs_diff(top);
    let share = (gap * EASE_NUMERATOR).div_ceil(EASE_DENOMINATOR) as i64;
    let step = share.clamp(*EASE_STEPS.start(), *EASE_STEPS.end()).min(gap as i64);
    top + (wanted - top).signum() * step
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::digest::sha256_hex;
    use crate::sim::rules::{RESPAWN_HIDDEN, SHIMMER};
    use crate::sim::{Input, step};
    use std::fmt::Write;

    /// A state with the player's feet on a line of the tower.
    fn with_feet_on(line: i64) -> State {
        let mut state = State::new(1);
        state.player.body.y = (line / LINES_PER_PIXEL - BIRD.bottom) * 256;
        state
    }

    /// The camera's view once the state is a tick older and the feet are on `line`.
    fn next(camera: &mut Camera, state: &mut State, line: i64) -> i64 {
        state.tick += 1;
        state.player.body.y = (line / LINES_PER_PIXEL - BIRD.bottom) * 256;
        camera.follow(state).top
    }

    #[test]
    fn the_tower_is_eight_screens_from_the_grid_floor_to_the_moon() {
        assert_eq!((SUMMIT_TOP, FLOOR_TOP), (-2352, 336));
        assert_eq!(FLOOR_TOP + SCREEN_LINES - SUMMIT_TOP, 8 * SCREEN_LINES);
        assert_eq!(Camera::new().follow(&State::new(1)).top, FLOOR_TOP);
    }

    #[test]
    fn feet_inside_the_dead_zone_do_not_move_the_camera() {
        let mut state = with_feet_on(0);
        let mut camera = Camera::new();
        let top = camera.follow(&state).top;
        assert_eq!(top, -220, "a first view puts the feet in the middle of the band");
        for line in [-70, 70, -69, 0, 69] {
            assert_eq!(next(&mut camera, &mut state, line), top, "feet on line {line}");
        }
    }

    #[test]
    fn the_camera_eases_after_feet_that_leave_the_dead_zone() {
        let mut state = with_feet_on(0);
        let mut camera = Camera::new();
        camera.follow(&state);
        // 100 lines above the band: 16 lines the first tick, a sixteenth less each time, never under 2.
        let tops: Vec<i64> = (0..12).map(|_| next(&mut camera, &mut state, -170)).collect();
        assert_eq!(tops, [-236, -250, -262, -272, -280, -287, -293, -298, -302, -305, -308, -310]);
        let settled = (0..20).map(|_| next(&mut camera, &mut state, -170)).last();
        assert_eq!(settled, Some(-320), "it stops with the feet on the band's edge");
    }

    #[test]
    fn the_feet_never_leave_the_screen() {
        let mut state = with_feet_on(0);
        let mut camera = Camera::new();
        camera.follow(&state);
        assert_eq!(next(&mut camera, &mut state, -600), -640, "a leap up is kept 40 lines from the top edge");
        assert_eq!(next(&mut camera, &mut state, 300), -76, "and a plunge 376 lines from it");
    }

    #[test]
    fn the_last_screen_settles_on_the_summit() {
        let mut state = with_feet_on(SUMMIT_TOP + SUMMIT_HOLD);
        let mut camera = Camera::new();
        let below = camera.follow(&state).top;
        assert_eq!(below, SUMMIT_TOP + SUMMIT_HOLD - 220);
        let tops: Vec<i64> = (0..40).map(|_| next(&mut camera, &mut state, SUMMIT_TOP + SUMMIT_HOLD - 2)).collect();
        assert!(tops.is_sorted_by(|a, b| a >= b), "it only climbs: {tops:?}");
        assert_eq!(tops.last(), Some(&SUMMIT_TOP));
    }

    #[test]
    fn a_player_out_of_sight_is_centred_on() {
        let mut state = with_feet_on(0);
        let mut camera = Camera::new();
        camera.follow(&state);
        state.player.invulnerable = RESPAWN_HIDDEN + SHIMMER;
        let tops: Vec<i64> = (0..60).map(|_| next(&mut camera, &mut state, 400)).collect();
        assert_eq!(tops[0], -180, "it sets off at its fastest, 40 lines a tick");
        assert_eq!(tops.last(), Some(&180), "and comes to rest with the feet mid-band");
    }

    #[test]
    fn a_late_frame_is_eased_as_five_ticks_at_most() {
        let mut state = with_feet_on(0);
        let (mut by_the_tick, mut late) = (Camera::new(), Camera::new());
        by_the_tick.follow(&state);
        late.follow(&state);
        let tops: Vec<i64> = (0..9).map(|_| next(&mut by_the_tick, &mut state, -170)).collect();
        assert_eq!(late.follow(&state).top, tops[4], "nine ticks late, five ticks nearer");
        assert_eq!(late.follow(&state).top, tops[4], "and no nearer when no time has passed");
    }

    #[test]
    fn a_new_run_is_seen_afresh() {
        let mut state = with_feet_on(-1000);
        state.tick = 9000;
        let mut camera = Camera::new();
        camera.follow(&state);
        assert_eq!(camera.follow(&State::new(2)).top, FLOOR_TOP, "an earlier tick is another run");
        camera.follow(&state);
        camera.reset();
        state.tick += 1;
        state.player.body.y = 0;
        assert_eq!(camera.follow(&state).top, View::centred_on(&state).top);
    }

    #[test]
    fn the_world_is_drawn_two_lines_to_the_pixel() {
        let view = View { top: -1000 };
        assert_eq!([336, 0, -500, -1176].map(|y| view.line(y)), [1672, 1000, 0, -1352]);
        assert_eq!([311, 0, -500].map(|y| view.anchored_line(y, BIRD.bottom)), [1647, 1025, 25]);
        assert_eq!(View { top: FLOOR_TOP }.altitude(), 0.0);
        assert_eq!(View { top: SUMMIT_TOP }.altitude(), 1.0);
    }

    /// A flight recorded from the JavaScript game, and what its camera made of
    /// it: SHA-256 fingerprints of `TowerCamera` in `render/camera.mjs`, run
    /// under node over the same inputs.
    struct Recorded {
        name: &'static str,
        seed: u32,
        shielded: bool,
        frames: &'static [u8],
        /// Every tick: the camera's top, the centred top, and how far the
        /// rear and the near backdrop have scrolled.
        by_the_tick: &'static str,
        /// The camera's top at each frame of a ragged cadence.
        by_the_frame: &'static str,
    }

    /// Ticks between frames: a frame a tick, doubled frames, and long stalls.
    const RAGGED_CADENCE: [i64; 10] = [1, 1, 2, 1, 3, 6, 1, 0, 4, 9];

    const RECORDED: [Recorded; 4] = [
        Recorded {
            name: "climb",
            seed: 11,
            shielded: true,
            frames: include_bytes!("../../tests/golden/climb.frames"),
            by_the_tick: "81aeeb19a204e0e399ca7f13f2135dd1b90ab893aa19091cfd12102fde20896f",
            by_the_frame: "f32f1acfb8d68822f7430dbce52e90a47d2e786f8712bf94fb9ebec60d7c499f",
        },
        Recorded {
            name: "mortal",
            seed: 77,
            shielded: false,
            frames: include_bytes!("../../tests/golden/mortal.frames"),
            by_the_tick: "0b2d1acc5f296de7fd4747b8178971d7bd042fe34358eee667db417ec65e4e7c",
            by_the_frame: "1c2db212a81759a0336170f96e91fce3ef1f50bdc22973e069ec45e796c06381",
        },
        Recorded {
            name: "wild",
            seed: 2024,
            shielded: true,
            frames: include_bytes!("../../tests/golden/wild.frames"),
            by_the_tick: "615034d4150d16d3cadeb8b2b53fe488152f346a9a26e064105e5aa3d7dd47b5",
            by_the_frame: "b35fc917f2a265481b653c7095f3eba97adf4c104070206034d9cc148b373256",
        },
        Recorded {
            name: "wild_mortal",
            seed: 5,
            shielded: false,
            frames: include_bytes!("../../tests/golden/wild_mortal.frames"),
            by_the_tick: "16bbea22b2050a952f3b6efe55e6c8b5fa0622dac4328d9221cc73607661860e",
            by_the_frame: "5b79a41e5784964feb2b6528ab0ed6c7a7faa331c8cd6f00c69ce46726c4ca91",
        },
    ];

    #[test]
    fn it_shows_what_the_javascript_camera_showed_tick_for_tick() {
        for flight in &RECORDED {
            let mut state = State::new(flight.seed);
            let (mut steady, mut ragged) = (Camera::new(), Camera::new());
            let (mut by_the_tick, mut by_the_frame) = (String::new(), String::new());
            let (mut next_frame, mut cadence) = (0, RAGGED_CADENCE.iter().cycle());
            for (tick, byte) in (0..).zip(flight.frames) {
                if flight.shielded {
                    state.lives = state.lives.max(3);
                    state.player.invulnerable = state.player.invulnerable.max(2);
                }
                step(&mut state, &Input::from_byte(*byte));
                let view = steady.follow(&state);
                let fallen = 1.0 - view.altitude();
                let (rear, near) = ((fallen * 1152.0).round(), (fallen * 1536.0).round());
                writeln!(by_the_tick, "{} {} {rear} {near}", view.top, View::centred_on(&state).top).unwrap();
                while next_frame <= tick {
                    writeln!(by_the_frame, "{}", ragged.follow(&state).top).unwrap();
                    next_frame += cadence.next().unwrap();
                }
            }
            let name = flight.name;
            assert_eq!(sha256_hex(by_the_tick.as_bytes()), flight.by_the_tick, "{name}, a frame a tick");
            assert_eq!(sha256_hex(by_the_frame.as_bytes()), flight.by_the_frame, "{name}, at a ragged cadence");
        }
    }
}
