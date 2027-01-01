//! LAST FLIGHT on the screen: the end of a run flown again under a camera of
//! its own, as smooth when it slows as at full speed.
use crate::flight::{Replay, SecondChance};
use crate::sim::State;
use crate::sim::event::Event;
use crate::view::camera::Camera;
use crate::view::places::{Moving, Places};

pub struct Film {
    replay: Replay,
    camera: Camera,
    /// Where everything was a tick of the run ago, and where it is now.
    flown: Moving,
    /// The same by the cabinet's clock: in slow motion several of its ticks
    /// pass within one of the run's.
    shown: Moving,
    pace: f64,
}

impl Film {
    pub fn of(replay: Replay) -> Film {
        let camera = Camera::on(replay.state());
        let still =
            Moving::from(Places::of(replay.state(), None, camera.view()));
        Film { replay, camera, flown: still.clone(), shown: still, pace: 1.0 }
    }

    /// A tick of the cabinet's clock passes. Says what happened in the run
    /// meanwhile.
    pub fn roll(&mut self) -> Vec<Event> {
        self.pace = self.replay.speed();
        let events = self.replay.step();
        if events.is_some() {
            let view = self.camera.follow(self.replay.state());
            self.flown.on_to(Places::of(self.replay.state(), None, view));
        }
        self.shown.on_to(self.flown.at(self.replay.share()));
        events.unwrap_or_default()
    }

    /// How much of a tick of the run went by at the last tick of the cabinet's
    /// clock: 1 at full speed.
    pub fn pace(&self) -> f64 {
        self.pace
    }

    pub fn state(&self) -> &State {
        self.replay.state()
    }

    /// Where everything is with a `share`, 0 to 1, of the cabinet's last tick
    /// gone.
    pub fn places(&self, share: f64) -> Places {
        self.shown.at(share)
    }

    /// How far through it is, 0 to 1.
    pub fn progress(&self) -> f32 {
        self.replay.progress()
    }

    pub fn finished(&self) -> bool {
        self.replay.finished()
    }

    /// The player may take the wings back now.
    pub fn open_to_take_over(&self) -> bool {
        self.replay.open_to_take_over()
    }

    /// The player takes the wings back.
    pub fn take_over(self) -> SecondChance {
        self.replay.take_over()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::{LONGEST_REPLAY_TICKS, Recorder};
    use crate::sim::Input;
    use crate::sim::state::{Flap, Shell};

    /// The film of a run that flapped straight up until its game was over.
    fn film_of_a_fall() -> Film {
        let (mut state, mut recorder) = (State::new(77), Recorder::new(77));
        for tick in 0.. {
            let flap = (tick % 16 == 0).then_some(Flap::Right);
            recorder.step(&mut state, &Input { flap, ..Input::default() });
            if state.shell == Shell::GameOver {
                break;
            }
        }
        Film::of(
            Replay::last(&recorder, LONGEST_REPLAY_TICKS)
                .expect("ticks are on record"),
        )
    }

    #[test]
    fn slow_motion_moves_on_a_little_in_every_frame() {
        let mut film = film_of_a_fall();
        let (mut slowest, mut still) = (1.0_f64, 0);
        while !film.finished() {
            film.roll();
            slowest = slowest.min(film.pace());
            let (before, after) = (film.places(0.0), film.places(1.0));
            let falling = film.state().player.body.vy.abs() > 200
                && film.state().player.active();
            still += usize::from(falling && before.player == after.player);
        }
        assert!(slowest < 0.4, "the film slows into its big moments");
        assert_eq!(
            still, 0,
            "a falling bird is lower in every frame, however slow the film"
        );
    }
}
