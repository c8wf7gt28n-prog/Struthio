//! Waves and chance: the shapes everything alive in the backdrop moves to.
//! They are the old shader's own, so a star twinkles and a pulse swells
//! exactly as it did.

/// The part of a number after the point, counted up from the whole number below.
pub(super) fn fraction(x: f32) -> f32 {
    x - x.floor()
}

/// One arch over 0 to 1: nothing at the ends, 1 in the middle.
pub(super) fn hump(x: f32) -> f32 {
    4.0 * x * (1.0 - x)
}

/// A wave that swings between 1 and -1 once for every whole number.
pub(super) fn wave(x: f32) -> f32 {
    let along = fraction(x);
    if along < 0.5 { hump(along * 2.0) } else { -hump(along * 2.0 - 1.0) }
}

/// A ramp from 0 at `from` to 1 at `to`, eased at both ends.
pub(super) fn ease(from: f32, to: f32, x: f32) -> f32 {
    let along = ((x - from) / (to - from)).clamp(0.0, 1.0);
    along * along * (3.0 - 2.0 * along)
}

/// A number from 0 to 1 that looks like chance but is always the same for
/// the same place.
pub(super) fn chance(x: f32, y: f32) -> f32 {
    let p = [fraction(x * 0.1031), fraction(y * 0.1031), fraction(x * 0.1031)];
    let stir = p[0] * (p[1] + 33.33) + p[1] * (p[2] + 33.33) + p[2] * (p[0] + 33.33);
    fraction((p[0] + stir + p[1] + stir) * (p[2] + stir))
}

/// A thickness at a point, from 0 to 1, like that of mist: billows a whole number across, with half as large ones on
/// them, and so on.
pub(super) fn billows(x: f32, y: f32) -> f32 {
    const SIZES: [f32; 5] = [1.0, 2.0, 4.0, 8.0, 16.0];
    let whole: f32 = SIZES.iter().map(|finer| 1.0 / finer).sum();
    SIZES.iter().map(|finer| billow((x + 17.0) * finer, (y + 5.0) * finer) / finer).sum::<f32>() / whole
}

/// Billows of one size: a chance thickness at every whole point, eased in between.
fn billow(x: f32, y: f32) -> f32 {
    let (left, top) = (x.floor(), y.floor());
    let (across, down) = (ease(left, left + 1.0, x), ease(top, top + 1.0, y));
    let between = |from: f32, to: f32, along: f32| from + (to - from) * along;
    let row = |row: f32| between(chance(left, row), chance(left + 1.0, row), across);
    between(row(top), row(top + 1.0), down)
}

/// How far through its cycle something is, 0 to 1, when a cycle lasts
/// `period` ticks and began `start` cycles in. The sum is done wide, so a
/// game left running for days still moves smoothly.
pub(super) fn phase(ticks: f64, period: f32, start: f32) -> f32 {
    (ticks / f64::from(period) + f64::from(start)).rem_euclid(1.0) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wave_peaks_a_quarter_in_and_troughs_three_quarters_in() {
        assert_eq!(wave(0.25), 1.0);
        assert_eq!(wave(4.75), -1.0);
        assert_eq!(wave(2.0), 0.0);
    }

    #[test]
    fn chance_is_the_old_shaders_hash() {
        for (x, y, expected) in [(3.0, 7.0, 0.5719), (12.0, 40.0, 0.6357), (60.0, 25.0, 0.1031)] {
            assert!((chance(x, y) - expected).abs() < 2e-3, "chance({x}, {y}) = {}", chance(x, y));
        }
    }

    #[test]
    fn a_phase_stays_between_nought_and_one_however_late_it_is() {
        for ticks in [0.0, 1.0, 12345.0, 1e9, -3.0] {
            let phase = phase(ticks, 90.0, 0.37);
            assert!((0.0..1.0).contains(&phase), "{phase}");
        }
    }
}
