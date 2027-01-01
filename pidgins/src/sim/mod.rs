//! The rules of PIDGINS. Time moves only by ticks, sixty to the second, in
//! whole numbers, and nothing is read but the pilot's hands. The same hands
//! on the same flight give the same flight, on every machine, which is what
//! lets a recording stand in for a proof.
mod arena;
mod circuit;
mod contact;
mod data;
mod event;
mod film;
mod flight;
mod flock;
mod rings;
mod rivals;
mod showdown;
mod state;

#[cfg(test)]
pub mod proof;
#[cfg(test)]
mod wire;

pub use arena::Arena;
#[cfg(test)]
pub use data::Part;
pub use data::{Campaign, Shot, Sting, MILESTONES, ROUTE};
pub use event::{Event, Lunge, Reason};
pub use rivals::Round;
pub use state::*;

use crate::pilot::PilotInput;

/// Every flight starts with the same dice, so that a recording replays.
const SEED: u32 = 1;

pub struct Rules {
    game: Campaign,
    /// The room of the last tick, kept while the climb stays in it.
    room: Option<(Place, Arena)>,
}

/// What decides which room a flight is in.
type Place = (i64, i64, i64, Showdown);

impl Rules {
    pub fn authored() -> Self {
        Self {
            game: Campaign::authored(),
            room: None,
        }
    }
    pub fn game(&self) -> &Campaign {
        &self.game
    }
    /// The room a flight is in.
    pub fn arena(&self, state: &State) -> Arena {
        Arena::of(&self.game, state)
    }
    /// Whether a flight read from a save is somewhere this game has. A save
    /// may say anything, and the rules trust the flight they are given.
    pub fn accepts(&self, state: &State) -> bool {
        let levels = 1..=self.game.levels.len() as i64;
        let climb = &state.circuit;
        let film = &state.cinema;
        let shots = 0..self.game.film(&film.film_id).len() as i64;
        levels.contains(&climb.level_cursor)
            && levels.contains(&climb.wave_cursor)
            && (climb.level_cursor - climb.wave_cursor).abs() <= 1
            && Arena::exists(state)
            && (state.sim.shell != Shell::CinemaSky
                || shots.contains(&film.shot_index)
                    && (film.pending == 0 || MILESTONES.contains(&film.pending)))
    }

    fn fresh(&self) -> State {
        State {
            sim: Sim {
                next_actor_id: 1,
                lives: self.game.flight.start_lives,
                ..Sim::default()
            },
            rng: Dice {
                gameplay_state: SEED,
            },
            player: Pilot::at([32, 310]),
            world: World {
                content_id: "NONE".into(),
                lava_y: self.game.flight.lava_y * UNIT,
                platforms: Vec::new(),
            },
            objectives: Objectives {
                route_id: "NONE".into(),
                wave_id: "NONE".into(),
                ..Objectives::default()
            },
            circuit: Circuit {
                level_cursor: 1,
                wave_cursor: 1,
                ..Circuit::default()
            },
            story: Story {
                version: 2,
                ..Story::default()
            },
            cinema: Cinema {
                layout_version: 2,
                ..Cinema::default()
            },
            ..State::default()
        }
    }
    /// A new flight, at the foot of the climb.
    pub fn begin(&self) -> State {
        let mut state = self.fresh();
        state.sim.shell = Shell::Play;
        arena::activate(&self.game, &mut state, &mut Vec::new());
        state
    }
    /// A flight that opens at the trial of one boss, on a few lives, with
    /// the bosses before it beaten.
    pub fn challenge(&self, boss: usize) -> State {
        let mut state = self.begin();
        let milestone = self.game.bosses[boss].milestone;
        state.sim.lives = self.game.flight.continue_lives;
        state.circuit.level_cursor = milestone;
        state.circuit.wave_cursor = milestone;
        state.boss.phase = Showdown::Rings;
        state.boss.milestone = milestone;
        state.boss.cleared = self.game.bosses[..boss]
            .iter()
            .map(|boss| boss.milestone)
            .collect();
        arena::activate(&self.game, &mut state, &mut Vec::new());
        state
    }
    /// A film shown for its own sake, which leads nowhere.
    pub fn screening(&self, film: &str) -> State {
        let mut state = self.fresh();
        state.sim.shell = Shell::CinemaSky;
        state.cinema.film_id = film.into();
        state
    }
    /// Fly on from a flight that ran out of lives.
    pub fn carry_on(&self, state: &mut State) {
        state.sim.lives = self.game.flight.continue_lives;
        state.sim.shell = Shell::Play;
    }

    pub fn tick(&mut self, state: &mut State, input: &PilotInput) -> Vec<Event> {
        let mut events = Vec::new();
        match state.sim.shell {
            Shell::CinemaSky => film::step(&self.game, state, input, &mut events),
            Shell::Play => {
                let showdown = &state.boss;
                let place = (
                    state.circuit.level_cursor,
                    state.circuit.wave_cursor,
                    showdown.milestone,
                    showdown.phase,
                );
                if self.room.as_ref().is_none_or(|(at, _)| *at != place) {
                    self.room = Some((place, Arena::of(&self.game, state)));
                }
                let arena = &self.room.as_ref().expect("a room for the flight").1;
                Turn::new(&self.game, arena, state, &mut events).play(input);
            }
            Shell::Attract | Shell::FilmEnd | Shell::Gameover | Shell::Winner => {}
        }
        state.sim.event_serial += events.len() as i64;
        state.sim.tick += 1;
        events
    }
}

/// One tick of play in the making: the room it is played in, the flight it
/// changes, and what it has decided so far.
struct Turn<'a> {
    game: &'a Campaign,
    arena: &'a Arena,
    state: &'a mut State,
    events: &'a mut Vec<Event>,
    /// Rivals whose lives change once the tick's contacts are settled.
    fates: Vec<(i64, Fate)>,
    /// The pilot fell this tick, and if so, whether on the last life.
    fell: bool,
    out_of_lives: bool,
    boss_beaten: bool,
    /// The last Spark of a trial was flown this tick.
    entrance_begun: bool,
    /// The climb has moved on, and the flight is due in another room.
    arrival: Option<Reason>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fate {
    Unseated,
    Egg,
    Gone,
}

impl<'a> Turn<'a> {
    fn new(
        game: &'a Campaign,
        arena: &'a Arena,
        state: &'a mut State,
        events: &'a mut Vec<Event>,
    ) -> Self {
        Self {
            game,
            arena,
            state,
            events,
            fates: Vec::new(),
            fell: false,
            out_of_lives: false,
            boss_beaten: false,
            entrance_begun: false,
            arrival: None,
        }
    }

    fn play(mut self, input: &PilotInput) {
        if self.state.boss.phase == Showdown::Transition {
            // Nothing flies while a boss makes its entrance.
            return self.showdown();
        }
        self.count_down();
        let stroke = self.stroke(input);
        let wishes = self.wishes();
        self.fly(stroke, wishes);
        self.contacts();
        self.lives();
        self.objectives();
        self.showdown();
        self.transitions();
    }

    /// Whether the pilot can touch the world: back in flight, and not
    /// fallen this very tick.
    fn can_collect(&self) -> bool {
        self.state.player.flies() && !self.fell
    }

    /// Every so many points is a life. A flight with lives to the brim
    /// still uses the points up.
    fn score(&mut self, amount: i64) {
        let k = &self.game.flight;
        let sim = &mut self.state.sim;
        sim.score += amount;
        let bands = &mut self.state.one_time.extra_life_bands;
        while *bands < sim.score / k.extra_life_every {
            *bands += 1;
            if sim.lives < k.max_lives {
                sim.lives += 1;
                self.events.push(Event::ExtraLife { lives: sim.lives });
            }
        }
    }

    /// The pilot is unseated, and comes back at the door of the room.
    fn pilot_falls(&mut self) {
        let fallen = self.state.player.body;
        self.events.push(Event::PlayerDeath {
            x: fallen.x / UNIT + 14,
            y: fallen.y / UNIT + 18,
        });
        self.state.player = Pilot {
            invulnerable_ticks: 174,
            ..Pilot::at(self.arena.pilot_spawn)
        };
        let lives = &mut self.state.sim.lives;
        *lives = (*lives - 1).max(0);
        self.out_of_lives = *lives == 0;
        self.fell = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flight_from_a_save_must_be_somewhere_the_game_has() {
        let rules = Rules::authored();
        let start = rules.begin();
        let showing = rules.screening("SKY_1");
        let after = |from: &State, change: fn(&mut State)| {
            let mut state = from.clone();
            change(&mut state);
            rules.accepts(&state)
        };
        assert!(rules.accepts(&start) && rules.accepts(&showing));
        assert!((0..5).all(|boss| rules.accepts(&rules.challenge(boss))));
        // The halves of the climb a level apart, as an older version left
        // them, and further apart, as none did.
        assert!(after(&start, |state| state.circuit.wave_cursor = 2));
        assert!(!after(&start, |state| state.circuit.wave_cursor = 3));
        // Below the climb and above it.
        assert!(!after(&start, |state| state.circuit.wave_cursor = 0));
        assert!(!after(&start, |state| {
            state.circuit.level_cursor = 30;
            state.circuit.wave_cursor = 30;
        }));
        // A room where a boss waits, and a boss where a room is.
        assert!(!after(&start, |state| {
            state.circuit.level_cursor = 5;
            state.circuit.wave_cursor = 5;
        }));
        assert!(!after(&start, |state| {
            state.boss.phase = Showdown::Rings;
            state.boss.milestone = 6;
        }));
        // A film past its last shot, one nobody made, and one that leads
        // to a level with no boss.
        assert!(!after(&showing, |state| state.cinema.shot_index = 99));
        assert!(!after(&showing, |state| state.cinema.film_id = "SKY_9".into()));
        assert!(!after(&showing, |state| state.cinema.pending = 6));
    }
}
