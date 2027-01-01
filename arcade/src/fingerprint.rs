//! The fingerprint of a text: SHA-256, as the standard (FIPS 180-4) has it and
//! with the standard's letters. A text that has lost or changed a single
//! letter has another fingerprint, so a save or a flight that was damaged on
//! its way is found out.

/// The fingerprint, as 64 hexadecimal digits.
pub fn fingerprint(text: &[u8]) -> String {
    sha256(text).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Where every fingerprint begins: the first 32 bits behind the point of the
/// square roots of the first 8 primes.
const START: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c,
    0x1f83d9ab, 0x5be0cd19,
];

/// A number for each of the 64 turns: the same of the cube roots of the first
/// 64 primes.
#[rustfmt::skip]
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1,
    0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
    0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
    0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147,
    0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
    0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
    0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
    0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
    0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn sha256(text: &[u8]) -> [u8; 32] {
    let mut hash = START;
    let (whole, rest) = text.as_chunks::<64>();
    for block in whole {
        stir(&mut hash, block);
    }
    // What is left is closed with a single 1, as many 0s as it takes, and the
    // length of the text in bits.
    let mut tail = rest.to_vec();
    tail.push(0x80);
    while tail.len() % 64 != 56 {
        tail.push(0);
    }
    tail.extend((text.len() as u64 * 8).to_be_bytes());
    for block in tail.as_chunks::<64>().0 {
        stir(&mut hash, block);
    }
    let mut out = [0; 32];
    for (bytes, word) in out.as_chunks_mut::<4>().0.iter_mut().zip(hash) {
        *bytes = word.to_be_bytes();
    }
    out
}

/// Stirs a block of 64 bytes into the hash, in 64 turns.
fn stir(hash: &mut [u32; 8], block: &[u8; 64]) {
    let mut w = [0; 64];
    for (word, bytes) in w.iter_mut().zip(block.as_chunks::<4>().0) {
        *word = u32::from_be_bytes(*bytes);
    }
    for i in 16..64 {
        let (x, y) = (w[i - 15], w[i - 2]);
        let s0 = x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3);
        let s1 = y.rotate_right(17) ^ y.rotate_right(19) ^ (y >> 10);
        w[i] = sum([w[i - 16], s0, w[i - 7], s1]);
    }

    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *hash;
    for (k, w) in K.into_iter().zip(w) {
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let choice = (e & f) ^ (!e & g);
        let majority = (a & b) ^ (a & c) ^ (b & c);
        let t1 = sum([h, s1, choice, k, w]);
        let t2 = sum([s0, majority]);
        (h, g, f, e) = (g, f, e, sum([d, t1]));
        (d, c, b, a) = (c, b, a, sum([t1, t2]));
    }
    for (old, new) in hash.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *old = sum([*old, new]);
    }
}

/// Adds on a dial of 32 bits: past the top it begins again at nought.
fn sum<const N: usize>(numbers: [u32; N]) -> u32 {
    numbers.into_iter().fold(0, u32::wrapping_add)
}
