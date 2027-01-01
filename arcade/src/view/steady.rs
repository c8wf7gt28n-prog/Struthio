//! Where things truly are.
//!
//! The rules move an island by whole pixels, one every several ticks, and a
//! pixel of theirs is six rows of the frame: drawn like that, a gentle bob
//! is a stutter. Here an island is where its cycle puts it, to the subpixel,
//! and whoever stands on it is carried along.
use crate::sim::State;
use crate::sim::physics::{self, WRAP};
use crate::sim::state::{Actor, Body};
use crate::sim::tower::{ISLAND_COUNT, ISLANDS, Island, Motion};

/// A place in the world, across and down, in the rules' subpixels: 256 to a
/// pixel.
pub type Spot = [i64; 2];

const SUBPIXELS: i64 = 256;

/// Where the top-left corner of every island is.
pub fn islands(state: &State) -> [Spot; ISLAND_COUNT] {
    std::array::from_fn(|number| {
        place(&ISLANDS[number], state.platforms[number].tick)
    })
}

/// Where the player's bird is.
pub fn player(state: &State) -> Spot {
    carried(&state.player.body, state.player.grounded, state)
}

/// Where a rival, its fallen rider or its egg is.
pub fn actor(state: &State, actor: &Actor) -> Spot {
    carried(
        &actor.body,
        physics::standing(&actor.body, actor.bounds(), &state.platforms),
        state,
    )
}

/// Where an island is, `tick` ticks into its cycle. The rules round it down to
/// a pixel, so half a pixel is taken off here: what is seen is never far from
/// what is felt.
fn place(island: &Island, tick: i64) -> Spot {
    let mut place = [island.rect[0] * SUBPIXELS, island.rect[1] * SUBPIXELS];
    let (axis, amplitude, period) = match island.motion {
        Motion::Still => return place,
        Motion::Drift { amplitude, period, .. } => (0, amplitude, period),
        Motion::Bob { amplitude, period, .. } => (1, amplitude, period),
    };
    // Half the cycle goes out and half comes back, each setting off and
    // arriving gently.
    let half = period / 2;
    let way = (tick % half) as f64 / half as f64;
    let eased = way * way * (3.0 - 2.0 * way);
    let out = if tick < half { eased } else { 1.0 - eased };
    place[axis] += ((amplitude * SUBPIXELS) as f64 * (2.0 * out - 1.0)) as i64
        - SUBPIXELS / 2;
    place
}

/// Where a body is that the rules have standing on an island, or on none.
fn carried(body: &Body, on: Option<usize>, state: &State) -> Spot {
    let Some(number) = on else { return [body.x, body.y] };
    let platform = &state.platforms[number];
    let [x, y] = place(&ISLANDS[number], platform.tick);
    let [ruled_x, ruled_y, ..] = platform.rect;
    [
        (body.x + x - ruled_x * SUBPIXELS).rem_euclid(WRAP),
        body.y + y - ruled_y * SUBPIXELS,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::physics::platform_at;
    use crate::sim::rules::BIRD;

    fn period(island: &Island) -> i64 {
        match island.motion {
            Motion::Still => 1,
            Motion::Drift { period, .. } | Motion::Bob { period, .. } => period,
        }
    }

    /// Every tick of every island's cycle.
    fn cycles() -> impl Iterator<Item = (&'static Island, i64)> {
        ISLANDS.iter().flat_map(|island| {
            (0..period(island)).map(move |tick| (island, tick))
        })
    }

    #[test]
    fn an_island_is_drawn_within_a_pixel_of_where_the_rules_have_it() {
        for (island, tick) in cycles() {
            let (seen, felt) =
                (place(island, tick), platform_at(island, tick).rect);
            let apart =
                [0, 1].map(|axis| (seen[axis] - felt[axis] * SUBPIXELS).abs());
            assert!(
                apart.iter().all(|apart| *apart < 200),
                "{} is {apart:?} subpixels off at {tick}",
                island.id
            );
        }
    }

    #[test]
    fn an_island_glides_where_the_rules_have_it_jump_by_whole_pixels() {
        for (island, tick) in cycles() {
            let (now, next) = (
                place(island, tick),
                place(island, (tick + 1) % period(island)),
            );
            let step = [0, 1].map(|axis| (next[axis] - now[axis]).abs());
            assert!(
                step.iter().all(|step| *step < SUBPIXELS / 4),
                "{} moves {step:?} after tick {tick}",
                island.id
            );
        }
    }

    #[test]
    fn a_bird_stands_on_the_island_it_is_carried_by() {
        let mut state = State::new(1);
        let bobbing = ISLANDS
            .iter()
            .position(|island| matches!(island.motion, Motion::Bob { .. }))
            .expect("one bobs");
        for tick in 0..300 {
            state.platforms[bobbing] = platform_at(&ISLANDS[bobbing], tick);
            state.player.body.y =
                (state.platforms[bobbing].rect[1] - BIRD.bottom) * SUBPIXELS;
            state.player.grounded = Some(bobbing);
            assert_eq!(
                player(&state)[1] + BIRD.bottom * SUBPIXELS,
                islands(&state)[bobbing][1]
            );
        }
        state.player.grounded = None;
        assert_eq!(
            player(&state),
            [state.player.body.x, state.player.body.y],
            "in the air it is where the rules say"
        );
    }
}
