//! The camera: which part of the tower is on screen as the player climbs.
//!
//! Heights are the rules' own: subpixels, 256 to a pixel, counted downwards.
//! The tower is drawn twice as tall as the rules measure it, six frame pixels
//! to one of theirs down and only three across, so a screen shows 192 of its
//! 1536 pixels and the tower is eight screens tall. A [`View`] is the height
//! at the top edge of the screen, and says where the rest goes on it.
//!
//! The camera lets the player's feet roam a band in the middle of the screen
//! and follows, easing, only when they leave it. On the last screen it settles
//! on the summit, where the gold ring hangs on the painted moon.
//!
//! ```
//! use struthio::sim::rules::PIXEL;
//! use struthio::sim::tower::GROUND_Y;
//! use struthio::sim::{Input, State, step};
//! use struthio::view::camera::{Camera, FLOOR_TOP};
//!
//! let mut state = State::new(7);
//! let mut camera = Camera::on(&state);
//! step(&mut state, &Input::default());
//! let view = camera.follow(&state);
//! assert_eq!(view.top, FLOOR_TOP, "a run starts at the bottom of the tower");
//! assert_eq!(view.row(GROUND_Y * PIXEL), 1008, "with the grid floor an eighth of the screen from its foot");
//! ```
use super::steady;
use crate::sim::State;
use crate::sim::rules::{BIRD, PIXEL};
use crate::sim::tower::TOP_Y;
use std::ops::RangeInclusive;

/// Frame pixels to a pixel of the rules, across and down.
pub const ACROSS: i64 = 3;
pub const DOWN: i64 = 6;
/// How much of the tower a screen shows.
pub const SCREEN: i64 = 192 * PIXEL;
/// The top of the view at the moon.
pub const SUMMIT_TOP: i64 = TOP_Y * PIXEL;
/// The top of the view at the grid floor: the tower is eight screens tall, so
/// the camera travels seven.
pub const FLOOR_TOP: i64 = SUMMIT_TOP + 7 * SCREEN;

/// What is on screen: the tower from the height `top` down to `top + SCREEN`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct View {
    pub top: i64,
}

impl View {
    /// The same view where the ground may lie so many rows lower on the screen
    /// than the camera puts it, because the picture goes on beneath the
    /// playfield. On the first screen of the tower it is raised, by less with
    /// every row, until it is what it was: more of the tower is in sight for
    /// it, and nothing jumps.
    pub fn with_room_below(self, rows: i64) -> View {
        let near_the_ground = (SCREEN - (FLOOR_TOP - self.top)).max(0);
        let most = rows * PIXEL / DOWN;
        let raised = most * near_the_ground / SCREEN * near_the_ground / SCREEN;
        View { top: self.top - raised }
    }

    /// The row of the playfield, 0 at its top edge, on which a height of the
    /// world is drawn.
    pub fn row(self, y: i64) -> i64 {
        ((y - self.top) * DOWN).div_euclid(PIXEL)
    }

    /// How far up the tower the view is: 0 at the grid floor, 1 at the moon.
    /// The backdrop scrolls by this.
    pub fn altitude(self) -> f64 {
        (FLOOR_TOP - self.top) as f64 / (FLOOR_TOP - SUMMIT_TOP) as f64
    }
}

/// The column of the playfield on which a place across the world is drawn.
pub fn column(x: i64) -> i64 {
    (x * ACROSS).div_euclid(PIXEL)
}

/// The player's feet roam this band of the screen without moving the camera.
const DEAD_ZONE: RangeInclusive<i64> = 75 * PIXEL..=145 * PIXEL;
/// The feet are never shown outside this band, however fast they move.
const KEEP: RangeInclusive<i64> = 20 * PIXEL..=188 * PIXEL;
/// With the feet this close to the summit, the camera settles on it.
const SUMMIT_HOLD: i64 = 165 * PIXEL;
/// Each tick the camera closes this share of the gap to where it wants to be...
const EASE_NUMERATOR: i64 = 4;
const EASE_DENOMINATOR: i64 = 25;
/// ...but never less than a row of the frame, nor more than twenty pixels of
/// the rules.
const EASE_STEPS: RangeInclusive<i64> = PIXEL / DOWN..=20 * PIXEL;

/// Follows the player up and down the tower, a step each tick. One camera
/// watches one run.
#[derive(Clone, Debug)]
pub struct Camera {
    view: View,
}

impl Camera {
    /// A camera on the player, wherever `state` has them.
    pub fn on(state: &State) -> Camera {
        Camera { view: View::centred_on(state) }
    }

    pub fn view(&self) -> View {
        self.view
    }

    /// A tick has passed, leaving `state`: the camera moves with it, and gives
    /// its view.
    pub fn follow(&mut self, state: &State) -> View {
        let (feet, now) = (feet(state), self.view);
        self.view = if !state.player.active() {
            now.eased_to(View::centred_on(state))
        } else if feet - SUMMIT_TOP < SUMMIT_HOLD {
            now.eased_to(View { top: SUMMIT_TOP }).holding(feet, KEEP)
        } else {
            now.eased_to(now.holding(feet, DEAD_ZONE)).holding(feet, KEEP)
        };
        self.view
    }
}

/// Where a camera looks.
impl View {
    /// The view that holds the player's feet in the middle of the dead zone:
    /// where a camera starts, and the way to picture a moment on its own.
    pub fn centred_on(state: &State) -> View {
        let middle = (DEAD_ZONE.start() + DEAD_ZONE.end()) / 2;
        View::within_the_tower(feet(state) - middle)
    }

    /// The nearest view that has the feet in a band of the screen.
    fn holding(self, feet: i64, band: RangeInclusive<i64>) -> View {
        let (highest, lowest) = (feet - band.end(), feet - band.start());
        View::within_the_tower(self.top.clamp(highest, lowest))
    }

    /// The view from a height, or the nearest that shows nothing but the tower.
    fn within_the_tower(top: i64) -> View {
        View { top: top.clamp(SUMMIT_TOP, FLOOR_TOP) }
    }

    /// The view a tick later, on its way to another.
    fn eased_to(self, wanted: View) -> View {
        let gap = wanted.top - self.top;
        let step = (gap.abs() * EASE_NUMERATOR / EASE_DENOMINATOR)
            .clamp(*EASE_STEPS.start(), *EASE_STEPS.end())
            .min(gap.abs());
        View { top: self.top + gap.signum() * step }
    }
}

/// The height the player's feet are drawn at.
fn feet(state: &State) -> i64 {
    steady::player(state)[1] + BIRD.bottom * PIXEL
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::rules::{RESPAWN_HIDDEN, SHIMMER};
    use crate::sim::tower::GROUND_Y;

    /// A state with the player's feet at a height, given in pixels of the
    /// rules.
    fn with_feet_at(height: i64) -> State {
        let mut state = State::new(1);
        state.player.body.y = (height - BIRD.bottom) * PIXEL;
        state
    }

    /// The top of the view, in pixels, at each of `ticks` ticks with the feet
    /// moving `rise` pixels up in each.
    fn followed(
        camera: &mut Camera,
        state: &mut State,
        ticks: usize,
        rise: i64,
    ) -> Vec<f64> {
        let tick = |_| {
            state.player.body.y -= rise * PIXEL;
            camera.follow(state).top as f64 / PIXEL as f64
        };
        (0..ticks).map(tick).collect()
    }

    #[test]
    fn the_camera_rests_while_the_feet_are_in_the_band() {
        let mut state = with_feet_at(0);
        let mut camera = Camera::on(&state);
        let resting = camera.view();
        assert_eq!(
            resting.top,
            -110 * PIXEL,
            "it starts with the feet in the middle of the band"
        );
        for height in [35, -35, 20, 0] {
            state.player.body.y = (height - BIRD.bottom) * PIXEL;
            assert_eq!(
                camera.follow(&state),
                resting,
                "with the feet at {height}"
            );
        }
    }

    #[test]
    fn it_eases_after_feet_that_leave_the_band_and_settles_with_them_on_its_edge()
     {
        let mut state = with_feet_at(0);
        let mut camera = Camera::on(&state);
        followed(&mut camera, &mut state, 1, 85);
        let tops = followed(&mut camera, &mut state, 60, 0);
        let steps: Vec<f64> =
            tops.windows(2).map(|pair| pair[0] - pair[1]).collect();
        assert!(
            steps.is_sorted_by(|now, next| now >= next),
            "it slows all the way: {steps:?}"
        );
        assert_eq!(
            tops.last(),
            Some(&-160.0),
            "50 pixels higher, the feet on the edge of the band"
        );
    }

    #[test]
    fn a_steady_climb_is_followed_steadily() {
        let mut state = with_feet_at(0);
        let mut camera = Camera::on(&state);
        followed(&mut camera, &mut state, 80, 2);
        let tops = followed(&mut camera, &mut state, 80, 2);
        assert!(
            tops.windows(2).all(|pair| (pair[0] - pair[1] - 2.0).abs() < 0.05),
            "{tops:?}"
        );
    }

    #[test]
    fn the_feet_never_leave_the_screen() {
        let mut state = with_feet_at(0);
        let mut camera = Camera::on(&state);
        assert_eq!(
            followed(&mut camera, &mut state, 1, 300),
            [-320.0],
            "a leap up is kept 20 pixels from the top"
        );
        assert_eq!(
            followed(&mut camera, &mut state, 1, -450),
            [-38.0],
            "and a plunge 188 pixels from it"
        );
    }

    #[test]
    fn the_last_screen_settles_on_the_summit() {
        let hold = TOP_Y + SUMMIT_HOLD / PIXEL;
        let mut state = with_feet_at(hold);
        let mut camera = Camera::on(&state);
        assert!(camera.view().top > SUMMIT_TOP);
        let tops = followed(&mut camera, &mut state, 1, 1);
        let more = followed(&mut camera, &mut state, 60, 0);
        assert!(
            tops.iter().chain(&more).is_sorted_by(|now, next| now >= next),
            "it only climbs: {more:?}"
        );
        assert_eq!(camera.view().top, SUMMIT_TOP);
    }

    #[test]
    fn a_player_out_of_sight_is_centred_on() {
        let mut state = with_feet_at(0);
        let mut camera = Camera::on(&state);
        state.player.body.y += 200 * PIXEL;
        state.player.invulnerable = RESPAWN_HIDDEN + SHIMMER;
        let tops = followed(&mut camera, &mut state, 80, 0);
        assert_eq!(
            tops[0], -90.0,
            "it sets off at its fastest, 20 pixels a tick"
        );
        assert_eq!(
            tops.last(),
            Some(&90.0),
            "and comes to rest with the feet mid-band"
        );
    }

    #[test]
    fn with_room_below_the_ground_lies_lower_and_the_tower_above_the_first_screen_as_it_did()
     {
        let seen =
            |rise: i64| View { top: FLOOR_TOP - rise }.with_room_below(120);
        assert_eq!(seen(0).row(GROUND_Y * PIXEL), 1008 + 120);
        assert!(
            [SCREEN, SCREEN + 1, 5 * SCREEN]
                .iter()
                .all(|rise| seen(*rise).top == FLOOR_TOP - rise)
        );
        let tops: Vec<i64> =
            (0..=SCREEN).step_by(64).map(|rise| seen(rise).top).collect();
        let steps = tops.windows(2).map(|pair| pair[0] - pair[1]);
        assert!(
            steps.clone().all(|step| (48..=65).contains(&step)),
            "a climb is never lost, and nothing jumps"
        );
        assert_eq!(
            View { top: FLOOR_TOP }.with_room_below(0),
            View { top: FLOOR_TOP }
        );
    }

    #[test]
    fn the_world_is_drawn_six_rows_to_the_pixel_and_three_columns() {
        let view = View { top: -500 * PIXEL };
        assert_eq!(
            [336, 0, -500, -1176].map(|y| view.row(y * PIXEL)),
            [5016, 3000, 0, -4056]
        );
        assert_eq!(
            [0, 42, 43, 86, 128, 255].map(|y| view.row(y) - 3000),
            [0, 0, 1, 2, 3, 5],
            "to the frame pixel"
        );
        assert_eq!([0, 85, 86, 171, 256].map(column), [0, 0, 1, 2, 3]);
        assert_eq!(View { top: FLOOR_TOP }.altitude(), 0.0);
        assert_eq!(View { top: SUMMIT_TOP }.altitude(), 1.0);
    }
}
