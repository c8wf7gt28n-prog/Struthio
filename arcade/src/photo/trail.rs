//! The trail of the lamp: how it swings after the bird, and where on its way
//! its light is caught.
use super::glass::WORLD_WIDE;
use crate::gfx::Point;
use crate::gfx::plane::moved;

/// How far the lamp follows the bird in a tick. It hangs from the saddle, so
/// its path is rounder than the bird's.
const SWING: f32 = 0.34;
/// Its light is caught this often on the way, in pixels of the world.
const STRIDE: f32 = 0.4;
/// No bird gets this far in a tick, in the same pixels: one that does was put
/// there.
const CARRIED: f32 = 24.0;

/// Lets the lamp swing after the bird for a tick, the shorter way around the
/// world. Answers every place where it is caught on the way.
pub fn follow(lamp: &mut Point, bird: Point) -> impl Iterator<Item = Point> {
    let from = *lamp;
    let half = WORLD_WIDE / 2.0;
    let way = [
        (bird[0] - from[0] + half).rem_euclid(WORLD_WIDE) - half,
        bird[1] - from[1],
    ];
    let strides = if way[0].abs().max(way[1].abs()) > CARRIED {
        *lamp = bird;
        0.0
    } else {
        *lamp = moved(from, way, SWING);
        (way[0].hypot(way[1]) * SWING / STRIDE).round()
    };
    (1..=strides as usize)
        .map(move |stride| moved(from, way, SWING * stride as f32 / strides))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lamp_swings_the_shorter_way_around_the_world() {
        let mut lamp = [254.0, 0.0];
        let seen: Vec<Point> = follow(&mut lamp, [8.0, 0.0]).collect();
        assert!(
            (lamp[0] - 257.4).abs() < 0.001 && lamp[1] == 0.0,
            "over the edge, not back across the world"
        );
        assert!(
            seen.len() >= 4
                && seen.iter().all(|place| (254.0..=257.5).contains(&place[0]))
        );
        assert_eq!(seen.last(), Some(&lamp));
    }

    #[test]
    fn a_bird_that_is_put_somewhere_leaves_no_light_on_the_way() {
        let mut lamp = [10.0, 300.0];
        assert_eq!(
            follow(&mut lamp, [90.0, 300.0]).count(),
            0,
            "nothing flew there"
        );
        assert_eq!(lamp, [90.0, 300.0]);
    }
}
