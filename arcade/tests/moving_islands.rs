//! Islands on the move: each carries whoever stands on it, and pushes along
//! whoever it runs into.
use struthio::sim::physics::{Area, short_way};
use struthio::sim::rules::{BIRD, PIXEL};
use struthio::sim::state::Body;
use struthio::sim::tower::ISLANDS;
use struthio::sim::{Input, State, step};

/// Every island that swings, by its number, with each tick of its swing in
/// which it moves.
fn moving() -> impl Iterator<Item = (usize, i64)> {
    ISLANDS.iter().enumerate().flat_map(|(number, island)| {
        let moves =
            |&tick: &i64| island.at(tick).rect != island.at(tick + 1).rect;
        let period = island.swing.map_or(0, |swing| swing.period);
        (0..period).filter(moves).map(move |tick| (number, tick))
    })
}

/// A bird beside an island: on which of its four sides, how many subpixels
/// away, and how fast it flies further away.
type Place = (usize, i64, i64);

/// How far the player's bird is from an island on each of its sides, in
/// subpixels: to the left of it, to the right, above and below.
fn gaps(state: &State, number: usize) -> [i64; 4] {
    let bird = state.player.area();
    let island = Area::rect(state.platforms[number].rect);
    [
        short_way(bird.right, island.left),
        short_way(island.right, bird.left),
        island.top - bird.bottom,
        bird.top - island.bottom,
    ]
}

fn put_beside(state: &mut State, number: usize, (side, gap, speed): Place) {
    let [x, y, w, h] = state.platforms[number].rect.map(|px| px * PIXEL);
    state.player.body = Body {
        x: x + w / 2 - (BIRD.left + BIRD.right) * PIXEL / 2,
        y: y + h / 2 - (BIRD.top + BIRD.bottom) * PIXEL / 2,
        ..Body::default()
    };
    let way = gap - gaps(state, number)[side];
    let body = &mut state.player.body;
    match side {
        0 => (body.x, body.vx) = (body.x - way, -speed),
        1 => (body.x, body.vx) = (body.x + way, speed),
        2 => (body.y, body.vy) = (body.y - way, -speed),
        _ => (body.y, body.vy) = (body.y + way, speed),
    }
}

/// Whether a neighbour is so near that the bird is held between two islands.
fn squeezed(state: &State, number: usize) -> bool {
    let Area { left, right, top, bottom } = state.player.area();
    let (left, right) = (left - 2 * PIXEL, right + 2 * PIXEL);
    let room = Area { left, right, top, bottom };
    let others = state.platforms.iter().enumerate();
    others
        .filter(|(other, _)| *other != number)
        .any(|(_, platform)| room.overlaps(&Area::rect(platform.rect)))
}

#[test]
fn a_bird_stays_on_its_side_of_an_island_that_runs_into_it() {
    let keeps_its_side = |number: usize, tick, place: Place| {
        let mut state = State::new(1);
        state.platforms[number] = ISLANDS[number].at(tick);
        put_beside(&mut state, number, place);
        if squeezed(&state, number) {
            return true;
        }
        step(&mut state, &Input::default());
        gaps(&state, number)[place.0] >= 0
    };
    for (number, tick) in moving() {
        for side in 0..4 {
            for gap in [0, 64, 128, 192] {
                for speed in [-400, -200, -21, 0, 21, 200, 400] {
                    let place = (side, gap, speed);
                    assert!(
                        keeps_its_side(number, tick, place),
                        "{} at tick {tick} of its swing: {place:?}",
                        ISLANDS[number].id
                    );
                }
            }
        }
    }
}
