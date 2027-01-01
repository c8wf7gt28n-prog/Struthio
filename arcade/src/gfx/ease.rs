//! The slope that everything soft in the game follows.

/// 0 up to `from`, 1 beyond `to`, and between them a slope that is eased at
/// both ends: 3x² - 2x³, the plainest curve that is level where it starts and
/// where it stops.
#[inline]
pub fn ease(from: f32, to: f32, x: f32) -> f32 {
    let along = ((x - from) / (to - from)).clamp(0.0, 1.0);
    along * along * (3.0 - 2.0 * along)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_begins_and_ends_gently_and_never_turns_back() {
        assert_eq!(
            [ease(2.0, 4.0, 1.0), ease(2.0, 4.0, 3.0), ease(2.0, 4.0, 9.0)],
            [0.0, 0.5, 1.0]
        );
        let heights: Vec<f32> =
            (0..=100).map(|n| ease(0.0, 100.0, n as f32)).collect();
        assert!(heights.is_sorted());
        assert!(heights[1] < 0.001 && 1.0 - heights[99] < 0.001);
    }
}
