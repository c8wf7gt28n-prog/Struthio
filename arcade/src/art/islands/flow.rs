//! How the light of the islands moves: their cyan cores burn a little brighter
//! and dimmer in time with the music, and heat flows through their lava.
use crate::gfx::colour::of_255;
use crate::view::backdrop::waves::wave;
use std::f64::consts::PI;

/// The glow with the music silent, and what a full beat adds to it.
const RESTING: f32 = 0.04;
const BEAT: f32 = 0.08;
/// One breath, in ticks: a little over two seconds.
const BREATH_TICKS: f64 = 40.0 * PI;

/// How bright the cores of the islands glow at a tick: the share of their light
/// to add to the frame, between 0.02 and 0.12.
///
/// `beat` is the music's drive: 1 as a beat lands, falling to 0 before the
/// next, and 0 when no music plays. The glow breathes slowly on its own and
/// every beat lifts it. Players who ask for less motion get no glow at all:
/// do not draw it for them.
pub fn glow_gain(tick: i64, beat: f32) -> f32 {
    // Between half of its strength and all of it.
    let breath = 0.75 + 0.25 * wave(cycle(tick, BREATH_TICKS));
    (RESTING + BEAT * beat.clamp(0.0, 1.0)) * breath
}

/// How much of a cycle of so many ticks has gone by at a tick, 0 to 1.
fn cycle(tick: i64, ticks: f64) -> f32 {
    (tick as f64 / ticks).rem_euclid(1.0) as f32
}

/// Lava is never cold: it gives this much of its light at the least, of 1...
const COLDEST: f32 = 0.1;
/// ...and this much where it is hottest.
const HOTTEST: f32 = 0.95;
/// The heat comes along an island in waves: each so many frame pixels long,
/// passing a place in so many ticks, and bringing this share of the heat, the
/// second all that the first leaves. The second runs against the first, back in
/// time and more slowly, so that no swell of heat is like the one before it.
/// Both go evenly into the width of the world, and so the ground, which goes
/// all the way round it, has no seam.
const SWELLS: [(f32, f64, f32); 2] =
    [(128.0, 200.0, 0.6), (192.0, -340.0, 1.0 - 0.6)];
/// From one island to the next the waves are this much of a cycle further on.
const ISLANDS_APART: f32 = 0.38;

/// The heat in the lava of island `number` at a tick: for each of so many
/// columns of its picture, how much of the light of its lava to add there, of
/// 255.
///
/// Every island has waves of its own, and they run the other way on every
/// second one. Players who ask for less motion get none of it: do not draw it
/// for them.
pub fn heat(number: usize, tick: i64, columns: usize) -> Vec<u32> {
    let way = if number.is_multiple_of(2) { 1.0 } else { -1.0 };
    let begun = number as f32 * ISLANDS_APART;
    let mut heats = vec![0.0; columns];
    for (length, ticks, share) in SWELLS {
        let passed = (begun - cycle(tick, ticks)).rem_euclid(1.0);
        for (column, heat) in heats.iter_mut().enumerate() {
            let along = column as f32 * way / length + passed;
            *heat += share * (0.5 + 0.5 * wave(along));
        }
    }
    // Squared: the swells are short and hot, and the stretches between them
    // long and dark.
    let light = |heat| of_255(COLDEST + (HOTTEST - COLDEST) * heat * heat);
    heats.into_iter().map(light).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_glow_breathes_and_every_beat_lifts_it() {
        let gains: Vec<f32> =
            (0..252).map(|tick| glow_gain(tick, 0.0)).collect();
        let (dimmest, brightest) =
            gains.iter().fold((f32::MAX, f32::MIN), |(low, high), &gain| {
                (low.min(gain), high.max(gain))
            });
        assert!(
            (dimmest - 0.02).abs() < 0.001 && (brightest - 0.04).abs() < 0.001,
            "{dimmest} to {brightest}"
        );
        for tick in [0, 31, 100] {
            assert!(
                (glow_gain(tick, 1.0) / glow_gain(tick, 0.0) - 3.0).abs()
                    < 0.001,
                "a full beat triples the glow"
            );
            assert_eq!(
                glow_gain(tick, 7.0),
                glow_gain(tick, 1.0),
                "a drive past its range is held to it"
            );
        }
    }

    /// The heat in every column of an island as wide as the world.
    fn heats(number: usize, tick: i64) -> Vec<u32> {
        heat(number, tick, 768)
    }

    /// The column in which an island is hottest.
    fn hottest(heats: &[u32]) -> usize {
        (0..heats.len()).max_by_key(|column| heats[*column]).unwrap()
    }

    #[test]
    fn lava_is_never_cold_and_its_heat_comes_in_swells() {
        for (number, tick) in [(0, 0), (7, 31), (42, 86_400 * 60)] {
            let heats = heats(number, tick);
            let (coldest, hottest) =
                (*heats.iter().min().unwrap(), *heats.iter().max().unwrap());
            assert!(
                coldest >= (COLDEST * 255.0) as u32
                    && hottest <= (HOTTEST * 255.0) as u32,
                "{coldest} to {hottest}"
            );
            assert!(
                hottest > 4 * coldest,
                "island {number} at {tick}: {coldest} to {hottest}"
            );
            let hot = heats
                .iter()
                .filter(|heat| **heat > (coldest + hottest) / 2)
                .count();
            assert!(
                hot * 3 < heats.len(),
                "the swells are short and the dark between them long: {hot} columns hot"
            );
        }
    }

    #[test]
    fn the_heat_flows_and_on_every_second_island_the_other_way() {
        // Watched for the first wave alone, a tenth of its length at a time.
        let step = SWELLS[0].1 as i64 / 10;
        let moved = |number: usize| {
            let (before, after) = (
                hottest(&heats(number, 0)[..128]),
                hottest(&heats(number, step)[..128]),
            );
            (after as i32 - before as i32 + 64).rem_euclid(128) - 64
        };
        assert_ne!(heats(4, 0), heats(4, 1), "from one tick to the next");
        assert!(moved(4) > 0 && moved(5) < 0, "{} and {}", moved(4), moved(5));
    }

    #[test]
    fn the_ground_goes_round_the_world_and_its_heat_has_no_seam() {
        for tick in [0, 77, 12_345] {
            let heat = heat(0, tick, 768 + 96);
            assert!(
                (0..96).all(
                    |column| heat[column].abs_diff(heat[column + 768]) <= 1
                ),
                "at {tick}"
            );
        }
    }

    #[test]
    fn every_island_has_heat_of_its_own() {
        assert!(
            (1..42).all(|number| heats(number, 500) != heats(number + 2, 500))
        );
    }
}
