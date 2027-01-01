//! The seeded random numbers behind every chance in the game (xorshift32).

const ZERO_REMAP: u32 = 0x6d2b_79f5;

pub fn seed(seed: u32) -> u32 {
    if seed == 0 { ZERO_REMAP } else { seed }
}

pub fn next(state: &mut u32) -> u32 {
    let mut x = seed(*state);
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    x
}
