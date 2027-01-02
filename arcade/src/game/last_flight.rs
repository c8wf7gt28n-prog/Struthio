//! LAST FLIGHT on the screen: the end of a run flown again under a camera of
//! its own, as smooth when it slows as at full speed.
use crate::flight::Replay;
use crate::sim::event::Event;
use crate::view::camera::Camera;
use crate::view::places::{Moving, Places};

pub struct LastFlight {
    pub replay: Replay,
    pub camera: Camera,
    /// Where everything was a tick of the run ago, and where it is now.
    flown: Moving,
    /// The same by the cabinet's clock: in slow motion several of its ticks
    /// pass within one of the run's.
    shown: Moving,
}

impl LastFlight {
    pub fn of(replay: Replay) -> LastFlight {
        let camera = Camera::on(replay.state());
        let still =
            Moving::from(Places::of(replay.state(), None, camera.view()));
        LastFlight { replay, camera, flown: still.clone(), shown: still }
    }

    /// A tick of the cabinet's clock passes. Says what happened in the run
    /// meanwhile.
    pub fn tick(&mut self) -> Vec<Event> {
        let events = self.replay.step();
        if events.is_some() {
            let view = self.camera.follow(self.replay.state());
            self.flown.on_to(Places::of(self.replay.state(), None, view));
        }
        self.shown.on_to(self.flown.at(self.replay.share()));
        events.unwrap_or_default()
    }

    /// Where everything is with a `share`, 0 to 1, of the cabinet's last tick
    /// gone.
    pub fn places(&self, share: f64) -> Places {
        self.shown.at(share)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::{LONGEST_REPLAY_TICKS, Recorder};
    use crate::game::run::Run;
    use crate::game::seeds::Tower;
    use crate::pilot::{Pilot, Skill};
    use crate::sim::rules::PIXEL;
    use crate::sim::state::{Flap, Shell};
    use crate::sim::{Input, State};

    /// The last of a run that flapped straight up until its game was over.
    fn last_of_a_fall() -> LastFlight {
        let (mut state, mut recorder) = (State::new(77), Recorder::new(77));
        for tick in 0.. {
            let flap = (tick % 16 == 0).then_some(Flap::Right);
            recorder.step(&mut state, &Input { flap, ..Input::default() });
            if state.shell == Shell::GameOver {
                break;
            }
        }
        LastFlight::of(
            Replay::last(&recorder, LONGEST_REPLAY_TICKS)
                .expect("ticks are on record"),
        )
    }

    #[test]
    fn slow_motion_moves_on_a_little_in_every_frame() {
        let mut last = last_of_a_fall();
        let (mut slowest, mut still) = (1.0_f64, 0);
        while !last.replay.finished() {
            slowest = slowest.min(last.replay.speed());
            last.tick();
            let (before, after) = (last.places(0.0), last.places(1.0));
            let player = &last.replay.state().player;
            let falling = player.body.vy.abs() > 200 && player.active();
            still += usize::from(falling && before.player == after.player);
        }
        assert!(slowest < 0.4, "the replay slows into its big moments");
        assert_eq!(
            still, 0,
            "a falling bird is lower in every frame, however slow the replay"
        );
    }

    #[test]
    fn whoever_takes_the_wings_sees_the_tower_from_where_it_was_seen() {
        let mut run = Run::new(4, Tower::Fresh, None);
        let mut pilot = Pilot::new(Skill::Expert, 4);
        for _ in 0..1800 {
            let input = pilot.fly(&run.state);
            run.fly(&input);
        }
        let replay = run.last_flight().expect("there is a flight to watch");
        let mut last = LastFlight::of(replay);
        while !last.replay.finished() {
            last.tick();
            let chance = Run::second_chance(
                last.replay.clone().take_over(),
                last.camera.clone(),
                Tower::Fresh,
            );
            let [seen, taken] = [&last.places(1.0), &chance.places(0.0)]
                .map(|places| places.view.top);
            assert!(
                (taken - seen).abs() <= 20 * PIXEL,
                "no further than a camera goes in a tick: {seen} and {taken}"
            );
        }
    }
}
