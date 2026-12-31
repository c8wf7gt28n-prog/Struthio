//! The films between the acts. A tap shows the whole of a shot at once, a
//! second tap moves on, and wings held down skip the film. However a film
//! ends, the climb goes on from the same place.
use super::{
    arena,
    data::{Campaign, MILESTONES},
    event::{Ending, Event, Reason},
    state::{Cinema, Shell, Showdown, State},
};
use crate::pilot::PilotInput;

/// A shot has shown all it has to show by this tick.
const REVEAL: i64 = 24;

/// Which boss a milestone is, and so which film follows it.
fn chapter(milestone: i64) -> usize {
    let chapter = MILESTONES.iter().position(|&level| level == milestone);
    chapter.expect("a film for every boss")
}

/// A film at its first frame, or the empty screen after one.
fn reel(milestone: i64) -> Cinema {
    let film_id = match milestone {
        0 => String::new(),
        _ => format!("SKY_{}", chapter(milestone) + 1),
    };
    Cinema {
        pending: milestone,
        film_id,
        shot_index: 0,
        shot_tick: 0,
        skip_ticks: 0,
        release_latched: true,
        layout_version: 2,
    }
}

pub(super) fn enter(state: &mut State, milestone: i64, events: &mut Vec<Event>) {
    state.sim.shell = Shell::CinemaSky;
    state.cinema = reel(milestone);
    events.push(Event::CinemaStart {
        film_id: state.cinema.film_id.clone(),
        milestone,
    });
}

fn complete(game: &Campaign, state: &mut State, events: &mut Vec<Event>, how: Ending) {
    let milestone = state.cinema.pending;
    if milestone == 0 {
        // A film from the theater leads nowhere.
        state.sim.shell = Shell::FilmEnd;
        return;
    }
    let chapter = chapter(milestone);
    let story = &mut state.story;
    story.seen_mask |= 1 << chapter;
    *[
        &mut story.signal_known,
        &mut story.old_circuit_known,
        &mut story.fracture_known,
        &mut story.warning_known,
        &mut story.circuit_released,
    ][chapter] = true;
    state.cinema = reel(0);
    state.boss.phase = Showdown::None;
    state.boss.milestone = 0;
    state.boss.rings_mask = 0;
    state.boss.refill_consumed = false;
    events.push(Event::CinemaComplete { milestone, how });
    if milestone == 29 {
        state.story.complete = true;
        state.sim.shell = Shell::Winner;
        events.push(Event::Winner);
    } else {
        state.circuit.level_cursor = milestone + 1;
        state.circuit.wave_cursor = milestone + 1;
        state.circuit.level_ready = false;
        state.circuit.wave_ready = false;
        state.sim.shell = Shell::Play;
        arena::activate(game, state, events);
    }
    events.push(Event::Checkpoint(Reason::CinemaComplete));
}

pub(super) fn step(
    game: &Campaign,
    state: &mut State,
    input: &PilotInput,
    events: &mut Vec<Event>,
) {
    let shots = game.film(&state.cinema.film_id);
    let film = &mut state.cinema;
    let mut index = film.shot_index as usize;
    let mut tick = film.shot_tick;
    let shot = |shot_index: usize| Event::CinemaShot {
        shot_index,
        shot_id: shots[shot_index].shot_id.clone(),
    };
    let hold = |shot_index: usize| Event::CinemaHold {
        shot_index,
        shot_id: shots[shot_index].shot_id.clone(),
    };
    // The press that ended the duel must be let go before one counts here.
    let press = input.flap.is_some() && !film.release_latched;
    if press {
        film.release_latched = true;
        film.skip_ticks = 1;
        if tick < REVEAL {
            tick = REVEAL;
            events.push(hold(index));
        } else {
            index += 1;
            tick = 0;
            film.shot_index = index as i64;
            events.push(Event::CinemaAdvance { shot_index: index });
            if index >= shots.len() {
                return complete(game, state, events, Ending::Advanced);
            }
            events.push(shot(index));
        }
    }
    if !input.held {
        film.skip_ticks = 0;
        film.release_latched = false;
    } else if press || film.skip_ticks > 0 {
        if !press {
            film.skip_ticks = (film.skip_ticks + 1).min(game.skip_hold);
        }
        if film.skip_ticks >= game.skip_hold {
            return complete(game, state, events, Ending::Skipped);
        }
    }
    if tick >= shots[index].duration_ticks {
        index += 1;
        film.shot_index = index as i64;
        film.shot_tick = 0;
        if index >= shots.len() {
            return complete(game, state, events, Ending::Watched);
        }
        events.push(shot(index));
        return;
    }
    film.shot_tick = tick + 1;
    if tick + 1 == REVEAL {
        events.push(hold(index));
    }
}
