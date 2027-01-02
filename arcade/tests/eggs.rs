//! Fallen riders and their eggs: where a rider falls, what carries its egg, and
//! when it hatches.
use struthio::sim::physics::standing;
use struthio::sim::rivals::Plan;
use struthio::sim::rules::{EGG, PIXEL, RIDER, WORLD_WIDTH};
use struthio::sim::state::{Actor, Body, Class, Kind, Life, Manner};
use struthio::sim::tower::{GROUND, GROUND_Y, ISLANDS};
use struthio::sim::{Event, Input, State, step};

/// A fallen rider on its way down.
fn rider_at(body: Body) -> Actor {
    Actor {
        id: 1,
        kind: Kind::Rider,
        class: Class::Bounder,
        manner: Manner::Chaser,
        tier: 1,
        life: Life::Dismounted,
        body,
        facing: 1,
        plan: Plan::default(),
        timer: 0,
        rng_draws: 0,
        awarded: Some(true),
    }
}

/// An egg on the middle of an island, with so many ticks left before it
/// hatches.
fn egg_on([x, y, w, _]: [i64; 4], timer: i64) -> Actor {
    let middle = EGG.left + EGG.right;
    let body = Body {
        x: (x + w / 2) * PIXEL - middle * PIXEL / 2,
        y: (y - EGG.bottom) * PIXEL,
        ..Body::default()
    };
    Actor { kind: Kind::Egg, life: Life::Egg, timer, ..rider_at(body) }
}

#[test]
fn a_rider_falls_straight_down_to_the_ground_wherever_it_is() {
    for x in 0..WORLD_WIDTH {
        let y = GROUND_Y - RIDER.bottom - 32;
        let fallen = Body { x: x * PIXEL, y: y * PIXEL, ..Body::default() };
        let mut state = State::new(1);
        state.actors = vec![rider_at(fallen)];
        while state.actors[0].life != Life::Egg {
            step(&mut state, &Input::default());
        }
        assert_eq!(state.actors[0].body.x, fallen.x, "from {x} px");
    }
}

#[test]
fn an_egg_hatches_on_the_island_it_was_laid_on() {
    let swings = |number: &usize| ISLANDS[*number].swing.is_some();
    for number in (0..ISLANDS.len()).filter(swings) {
        let mut state = State::new(1);
        let egg = egg_on(state.platforms[number].rect, 90);
        state.actors = vec![egg];
        loop {
            // The player hangs in the air across the world: too far to take the
            // egg, and near enough for it to stay.
            let across = egg.body.x + WORLD_WIDTH / 2 * PIXEL;
            state.player.body = Body { x: across, ..egg.body };
            let events = step(&mut state, &Input::default());
            if events.contains(&Event::Remount { actor: egg.id }) {
                break;
            }
            let egg = &state.actors[0];
            assert_eq!(
                standing(&egg.body, egg.bounds(), &state.platforms),
                Some(number),
                "{:?} on {}",
                egg.life,
                ISLANDS[number].id
            );
        }
    }
}

#[test]
fn an_egg_taken_in_its_last_tick_does_not_hatch() {
    let mut state = State::new(1);
    let mut egg = egg_on(ISLANDS[GROUND].rect, 1);
    egg.body.x = state.player.body.x;
    state.actors = vec![egg];
    let events = step(&mut state, &Input::default());
    assert!(events.contains(&Event::EggTaken { actor: egg.id, chain: 1 }));
    let hatched = |event: &Event| matches!(event, Event::Hatch { .. });
    assert!(!events.iter().any(hatched));
}
