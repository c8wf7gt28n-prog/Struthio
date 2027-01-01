//! One climb of the tower: the rules' state, the camera on it, the record
//! being kept of it, and the ghost of the best flight flying beside it.
use crate::flight::{Flight, Ghost, Profile, Recorder, Replay, SecondChance};
use crate::sim::event::Event;
use crate::sim::state::Shell;
use crate::sim::{Input, State};
use crate::view::camera::Camera;
use crate::view::places::{Moving, Places};

/// How much of a run LAST FLIGHT shows: its last twelve seconds.
const LAST_FLIGHT_TICKS: usize = 12 * 60;

/// Which tower a run climbs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tower {
    /// One nobody has seen.
    Fresh,
    /// Today's: the same for everyone, all day.
    Daily,
}

/// How a run stands with the records.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Standing {
    /// Flown from its first tick: it counts for everything.
    Ranked,
    /// Picked up from a save: its score counts, but there is no flight of it to
    /// keep.
    Continued,
    /// A second chance taken in LAST FLIGHT: it counts for nothing.
    Practice,
    /// Flown by the cabinet itself, to be watched: it counts for nothing and is
    /// never saved.
    Demo,
}

impl Standing {
    /// Whether the run's score may go on record.
    pub fn counts(self) -> bool {
        matches!(self, Standing::Ranked | Standing::Continued)
    }
}

pub struct Run {
    pub state: State,
    pub tower: Tower,
    pub standing: Standing,
    camera: Camera,
    moving: Moving,
    recorder: Recorder,
    ghost: Option<Ghost>,
    /// The climb so far, since this run was taken up.
    pub profile: Profile,
}

impl Run {
    /// A new run on the tower of `seed`, with the ghost of `best` beside it.
    pub fn new(seed: u32, tower: Tower, best: Option<&Flight>) -> Run {
        let seed = seed.max(1);
        Run::of(
            State::new(seed),
            tower,
            Standing::Ranked,
            Recorder::new(seed),
            best.map(at_the_gun),
        )
    }

    /// A run picked up where a save left it.
    pub fn continued(mut state: State) -> Run {
        if state.shell == Shell::Pause {
            state.shell = Shell::Play;
        }
        Run::of(
            state,
            Tower::Fresh,
            Standing::Continued,
            Recorder::joining(),
            None,
        )
    }

    /// A run for the cabinet to fly.
    pub fn demo(seed: u32) -> Run {
        Run { standing: Standing::Demo, ..Run::new(seed, Tower::Fresh, None) }
    }

    /// A run taken over from a replay of this one.
    pub fn second_chance(chance: SecondChance, tower: Tower) -> Run {
        Run::of(chance.state, tower, Standing::Practice, chance.recorder, None)
    }

    fn of(
        state: State,
        tower: Tower,
        standing: Standing,
        recorder: Recorder,
        ghost: Option<Ghost>,
    ) -> Run {
        let camera = Camera::on(&state);
        let moving = Moving::from(Places::of(
            &state,
            ghost.as_ref().and_then(in_sight),
            camera.view(),
        ));
        Run {
            state,
            tower,
            standing,
            camera,
            moving,
            recorder,
            ghost,
            profile: Profile::default(),
        }
    }

    /// Flies one tick, and says what happened in it.
    pub fn fly(&mut self, input: &Input) -> Vec<Event> {
        // A round begins with the player's first move, and the ghost waits for
        // it as the rivals do.
        let under_way = self.state.climb.go;
        let events = self.recorder.step(&mut self.state, input);
        self.profile.note(&self.state, &events);
        if let (Some(ghost), true) = (&mut self.ghost, under_way) {
            ghost.step();
        }
        self.rest();
        events
    }

    /// A tick passes for the camera, and for nobody else.
    pub fn rest(&mut self) {
        let view = self.camera.follow(&self.state);
        self.moving.on_to(Places::of(
            &self.state,
            self.ghost.as_ref().and_then(in_sight),
            view,
        ));
    }

    /// Where everything is with a `share`, 0 to 1, of the last tick gone.
    pub fn places(&self, share: f64) -> Places {
        self.moving.at(share)
    }

    pub fn over(&self) -> bool {
        self.state.shell == Shell::GameOver
    }

    /// The ghost's world at this tick, while its bird is there to be seen.
    pub fn ghost(&self) -> Option<&State> {
        self.ghost.as_ref().and_then(in_sight)
    }

    /// The whole flight so far, if this run may stand as a best flight.
    pub fn flight(&self) -> Option<Flight> {
        (self.standing == Standing::Ranked && self.recorder.ranked())
            .then(|| self.recorder.flight())
            .flatten()
    }

    /// The last of this run, to watch again.
    pub fn last_flight(&self) -> Option<Replay> {
        Replay::last(&self.recorder, LAST_FLIGHT_TICKS)
    }
}

/// A ghost's world, while its bird is there to be seen.
fn in_sight(ghost: &Ghost) -> Option<&State> {
    ghost.state().filter(|state| state.player.active())
}

/// The ghost of a flight, wound on to the tick its own first round began: there
/// it waits for the run beside it to begin, so that the two leave together.
fn at_the_gun(flight: &Flight) -> Ghost {
    let mut ghost = Ghost::of(flight);
    while ghost.state().is_some_and(|state| !state.climb.go) {
        ghost.step();
    }
    ghost
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::state::Flap;

    fn flown(run: &mut Run, ticks: usize) {
        let (flap, glide) = (
            Input { flap: Some(Flap::Straight), ..Input::default() },
            Input::default(),
        );
        for tick in 0..ticks {
            run.fly(if tick % 9 == 0 { &flap } else { &glide });
        }
    }

    #[test]
    fn a_new_run_is_ranked_and_keeps_its_flight() {
        let mut run = Run::new(7, Tower::Fresh, None);
        flown(&mut run, 300);
        let flight =
            run.flight().expect("a run from its first tick has a flight");
        assert_eq!((flight.seed(), flight.summary().ticks), (7, 300));
        assert!(run.last_flight().is_some());
    }

    #[test]
    fn the_ghost_of_a_flight_flies_beside_the_next_run() {
        let mut first = Run::new(7, Tower::Fresh, None);
        flown(&mut first, 150);
        let where_it_was = first.state.player.body;
        flown(&mut first, 50);
        let best = first.flight().expect("flown from the start");
        let mut second = Run::new(8, Tower::Fresh, Some(&best));
        assert!(second.ghost().is_some());
        flown(&mut second, 150);
        assert_eq!(
            second.ghost().map(|ghost| ghost.player.body),
            Some(where_it_was)
        );
        flown(&mut second, 50);
        assert!(second.ghost().is_none(), "the ghost ends with its recording");
    }

    #[test]
    fn the_ghost_waits_for_the_run_to_begin_however_long_either_waited() {
        let glide = Input::default();
        let mut first = Run::new(7, Tower::Fresh, None);
        (0..40).for_each(|_| drop(first.fly(&glide)));
        flown(&mut first, 100);
        let best = first.flight().expect("flown from the start");
        let mut second = Run::new(8, Tower::Fresh, Some(&best));
        (0..300).for_each(|_| drop(second.fly(&glide)));
        let waiting = second.ghost().expect("the ghost is at the gun").tick;
        assert_eq!(
            waiting, 41,
            "wound past its own wait, and no further while this run waits"
        );
        flown(&mut second, 60);
        assert_eq!(
            second.ghost().map(|ghost| ghost.tick),
            Some(100),
            "then tick for tick from the first move"
        );
    }

    #[test]
    fn a_continued_run_plays_on_but_has_no_flight_to_keep() {
        let mut saved = State::new(3);
        saved.shell = Shell::Pause;
        let mut run = Run::continued(saved);
        assert_eq!(run.state.shell, Shell::Play);
        flown(&mut run, 50);
        assert!(run.flight().is_none());
    }

    #[test]
    fn a_second_chance_is_practice() {
        let mut run = Run::new(5, Tower::Daily, None);
        flown(&mut run, 400);
        let mut replay = run.last_flight().expect("there is a flight to watch");
        while !replay.open_to_take_over() {
            replay.step();
        }
        let chance = Run::second_chance(replay.take_over(), run.tower);
        assert_eq!(
            (chance.standing, chance.tower),
            (Standing::Practice, Tower::Daily)
        );
        assert!(chance.flight().is_none());
    }
}
