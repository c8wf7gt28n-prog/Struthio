//! One tick. `Tick::run` is its table of contents, and the five files beside
//! this one are its chapters, in the order in which they are played.
use super::event::{Award, Checkpoint, Death, Event};
use super::physics::{self, Area, Mover, integrate, short_way, wrapped};
use super::rivals::{self, Intent, Plan};
use super::rng;
use super::rules::*;
use super::state::*;
use super::tower::*;

mod arrivals;
mod eggs;
mod jousts;
mod motion;
mod rounds;

use motion::Wish;

/// Plays one tick and returns what happened in it.
pub fn step(state: &mut State, input: &Input) -> Vec<Event> {
    let mut events = Vec::new();
    if state.shell == Shell::Play {
        let mut tick = Tick::new(state);
        tick.run(input);
        events = tick.events;
    }
    state.event_serial += events.len() as i64;
    state.tick += 1;
    events
}

/// Flies the player alone, with everything else at rest: for whoever wants to
/// explore the tower.
pub fn fly_player(state: &mut State, input: &Input) {
    let mut tick = Tick::new(state);
    tick.count_down();
    let wish = tick.read_wings(input);
    tick.move_player(&wish);
}

struct Tick<'a> {
    state: &'a mut State,
    rules: RoundRules,
    events: Vec<Event>,
    /// What is to become of whom, by number. It is asked for while everybody
    /// moves and jousts, and done when they all have.
    changes: Vec<(i64, Change)>,
    /// A cleared round is being savoured: nobody steers.
    locked: bool,
    died: bool,
}

enum Change {
    Unseated,
    BecomesEgg,
    Gone,
}

impl<'a> Tick<'a> {
    fn new(state: &'a mut State) -> Tick<'a> {
        let rules = state.rules();
        Tick {
            state,
            rules,
            events: Vec::new(),
            changes: Vec::new(),
            locked: false,
            died: false,
        }
    }

    fn run(&mut self, input: &Input) {
        self.open_round(input);
        self.count_down();
        let steering = self.playing();
        let wish =
            if steering { self.read_wings(input) } else { Wish::default() };
        let intents = self.intents();
        self.move_islands();
        // The world holds its breath while the player sinks.
        let sinks = self.state.player.lava == Lava::Sink && wish.flap.is_none();
        if steering {
            self.move_player(&wish);
        }
        if !(steering && sinks) {
            self.move_actors(&intents);
        }
        self.jousts();
        self.take_eggs();
        self.make_changes();
        self.grow_up();
        self.departures();
        self.arrivals();
        self.rings();
        self.close();
    }

    /// The player's bird is there, to be steered and to touch things.
    fn playing(&self) -> bool {
        self.state.player.active() && !self.locked
    }

    fn count_down(&mut self) {
        let p = &mut self.state.player;
        p.since_beat = (p.since_beat + 1).min(LATE_WING_WINDOW);
        p.invulnerable = (p.invulnerable - 1).max(0);
        if p.lava == Lava::Sink {
            p.lava_ticks = (p.lava_ticks - 1).max(0);
        }
        for a in &mut self.state.actors {
            match a.life {
                // In the saddle the clock runs up, as far as the stall.
                Life::Mounted if a.timer < STALL_HUNT => a.timer += 1,
                Life::Mounted => {}
                _ => a.timer = (a.timer - 1).max(0),
            }
        }
    }

    /// What every rival means to do this tick.
    fn intents(&mut self) -> Vec<Intent> {
        (0..self.state.actors.len())
            .map(|i| match self.state.actors[i].life {
                Life::Mounted => rivals::fly(self.state, i),
                _ => Intent::default(),
            })
            .collect()
    }

    fn award(&mut self, award: Award, amount: i64) {
        let s = &mut *self.state;
        s.score += amount;
        self.events.push(Event::Score { award, amount });
        while s.score >= next_life_at(s.life_bands) {
            s.life_bands += 1;
            if s.lives < MAX_LIVES {
                s.lives += 1;
                self.events.push(Event::ExtraLife { lives: s.lives });
            }
        }
    }

    fn kill_player(&mut self, cause: Death) {
        let Body { x, y, .. } = self.state.player.body;
        self.events.push(Event::PlayerDeath { cause, x, y });
        let s = &mut *self.state;
        s.deaths += 1;
        s.egg_chain = 0;
        s.clean = false;
        s.climb.mercy = (s.climb.mercy + 1).min(MOST_MERCY);
        s.lives = (s.lives - 1).max(0);
        s.player = Player::at(spawn_point(s.climb.check));
        s.player.invulnerable = RESPAWN_HIDDEN + SHIMMER;
        self.died = true;
    }
}
