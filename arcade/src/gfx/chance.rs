//! Numbers that look thrown and never change: for stars, embers and grain that
//! fall today where they fell before.

/// A number from 0 to 1, always the same for the same `n` and `salt`, and like
/// no other. Each multiplication carries what one bit says to all the bits
/// above it, and each shift brings it down again. The shifts and the odd
/// numbers are those of the hash function xxHash, and the salt's number is that
/// of MurmurHash.
pub fn chance(n: u32, salt: u32) -> f32 {
    let mut hash = n.wrapping_mul(0x9E37_79B1) ^ salt.wrapping_mul(0x5BD1_E995);
    hash = (hash ^ (hash >> 15)).wrapping_mul(0x85EB_CA77);
    hash = (hash ^ (hash >> 13)).wrapping_mul(0xC2B2_AE3D);
    (hash ^ (hash >> 16)) as f32 / u32::MAX as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chances_are_spread_evenly_and_never_change() {
        let mut tenths = [0; 10];
        for n in 0..10_000 {
            tenths[(chance(n, 3) * 9.999) as usize] += 1;
        }
        assert!(
            tenths.iter().all(|count| (900..1100).contains(count)),
            "{tenths:?}"
        );
        assert_eq!(chance(7, 3), chance(7, 3));
        assert_ne!(chance(7, 3), chance(7, 4));
    }
}
