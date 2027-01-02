//! Where everything that moves is drawn, at a tick and between two.
//!
//! The rules move the world sixty times a second. A screen asks for pictures
//! when it likes, and slow motion for many between one tick and the next: a
//! picture in between shows everything on its way.
use super::camera::View;
use super::steady::{self, Position};
use crate::sim::State;
use crate::sim::physics::{short_way, wrapped};
use crate::sim::rules::PIXEL;
use crate::sim::tower::ISLAND_COUNT;
use std::collections::BTreeMap;

/// Where everything is at one moment.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Places {
    pub view: View,
    pub player: Position,
    /// The bird of the best flight, if it flies beside the player.
    pub ghost: Option<Position>,
    pub islands: [Position; ISLAND_COUNT],
    /// Rivals, fallen riders and eggs, by id.
    actors: BTreeMap<i64, Position>,
}

impl Places {
    /// Where everything is in `state`, with a ghost's own state beside it, seen
    /// from `view`.
    pub fn of(state: &State, ghost: Option<&State>, view: View) -> Places {
        let place = |actor| steady::actor(state, actor);
        Places {
            view,
            player: steady::player(state),
            ghost: ghost.map(steady::player),
            islands: steady::islands(state),
            actors: state
                .actors
                .iter()
                .map(|actor| (actor.id, place(actor)))
                .collect(),
        }
    }

    /// Where the rival, fallen rider or egg of this id is.
    pub fn actor(&self, id: i64) -> Option<Position> {
        self.actors.get(&id).copied()
    }

    /// Where everything is with a `share`, 0 to 1, of the way gone from here to
    /// `next`. Who was not here yet is where it arrives.
    fn towards(&self, next: &Places, share: f64) -> Places {
        let went = |from, to| on_the_way(from, to, share);
        let rise = next.view.top - self.view.top;
        Places {
            view: View { top: self.view.top + part(rise, share) },
            player: went(self.player, next.player),
            ghost: next.ghost.map(|to| went(self.ghost.unwrap_or(to), to)),
            islands: std::array::from_fn(|number| {
                went(self.islands[number], next.islands[number])
            }),
            actors: next
                .actors
                .iter()
                .map(|(&id, &to)| (id, went(self.actor(id).unwrap_or(to), to)))
                .collect(),
        }
    }
}

/// Nothing flies this far in a tick, across or down, in subpixels: it was put
/// there, as a player is who comes back to life, and is not shown on the way.
const TOO_FAR: i64 = 16 * PIXEL;

fn on_the_way(from: Position, to: Position, share: f64) -> Position {
    let way = [short_way(from[0], to[0]), to[1] - from[1]];
    if way.iter().any(|step| step.abs() > TOO_FAR) {
        return to;
    }
    [wrapped(from[0] + part(way[0], share)), from[1] + part(way[1], share)]
}

fn part(way: i64, share: f64) -> i64 {
    (way as f64 * share).round() as i64
}

/// Everything on the move by the ticks of a clock: where it was at the last
/// one, and where it is now.
#[derive(Clone, Debug)]
pub struct Moving {
    was: Places,
    is: Places,
}

impl Moving {
    /// Everything standing still.
    pub fn from(places: Places) -> Moving {
        Moving { was: places.clone(), is: places }
    }

    /// A tick has passed, and everything is somewhere else.
    pub fn on_to(&mut self, places: Places) {
        self.was = std::mem::replace(&mut self.is, places);
    }

    /// Where everything is with a `share`, 0 to 1, of the last tick gone.
    pub fn at(&self, share: f64) -> Places {
        self.was.towards(&self.is, share)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::physics::WRAP;
    use crate::sim::state::Flap;
    use crate::sim::{Input, step};
    use crate::view::camera::Camera;

    fn places(state: &State) -> Places {
        Places::of(state, None, Camera::on(state).view())
    }

    #[test]
    fn a_picture_starts_at_one_tick_and_ends_at_the_next() {
        let mut state = State::new(7);
        let mut before = places(&state);
        for tick in 0..900 {
            let flap = (tick % 11 == 0).then_some(Flap::Straight);
            step(&mut state, &Input { flap, ..Input::default() });
            let after = places(&state);
            assert_eq!(before.towards(&after, 1.0), after, "tick {tick}");
            assert_eq!(
                before.towards(&after, 0.0).player,
                before.player,
                "tick {tick}"
            );
            before = after;
        }
    }

    #[test]
    fn everything_goes_the_short_way_round_the_world() {
        assert_eq!(on_the_way([WRAP - 100, 0], [300, 0], 0.5), [100, 0]);
        assert_eq!(on_the_way([100, 50], [WRAP - 100, 150], 0.25), [50, 75]);
    }

    #[test]
    fn who_comes_back_to_life_elsewhere_is_there_at_once() {
        assert_eq!(
            on_the_way([0, 0], [100, TOO_FAR + 1], 0.1),
            [100, TOO_FAR + 1]
        );
    }

    #[test]
    fn who_was_not_there_a_tick_ago_is_where_it_arrived() {
        let (state, mut later) = (State::new(7), State::new(7));
        while later.actors.is_empty() {
            step(
                &mut later,
                &Input { flap: Some(Flap::Straight), ..Input::default() },
            );
        }
        let rival = later.actors[0].id;
        assert_eq!(
            places(&state).towards(&places(&later), 0.5).actor(rival),
            places(&later).actor(rival)
        );
    }
}
