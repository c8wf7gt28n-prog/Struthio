//! The best flight on record, sealed for storage. The flight is another
//! module's text and is kept exactly as given. The seal stands in front of it
//! and carries its SHA-256, so a flight that comes back cut short or changed
//! is dropped here. (It would be found out later as well: a flight has a check
//! of its own, and is flown again before it is a ghost. The memory knows
//! nothing of that. It gives back what it was given, or nothing.)
use crate::fingerprint::fingerprint;

/// A longer flight than this is not kept. An hour of play is far shorter.
pub const FLIGHT_LIMIT_BYTES: usize = 1024 * 1024;

/// What every sealed flight begins with; the checksum and one space follow.
const SEAL: &str = "struthio-arcade-flight 1 ";

/// The flight as text to store, or `None` if it is too long to keep.
pub fn seal(flight: &str) -> Option<String> {
    (flight.len() <= FLIGHT_LIMIT_BYTES)
        .then(|| format!("{SEAL}{} {flight}", fingerprint(flight.as_bytes())))
}

/// The flight under a seal, if it is whole and unchanged: sealed again, it
/// must make the same text.
pub fn open(sealed: &str) -> Option<&str> {
    let (_, flight) = sealed.strip_prefix(SEAL)?.split_once(' ')?;
    (seal(flight)? == sealed).then_some(flight)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flight_comes_back_exactly_as_it_was_given() {
        for flight in
            ["", "seed 7\nAAEC//8=\n", " leading and trailing ", "月 🌙 \t\r\n"]
        {
            assert_eq!(open(&seal(flight).unwrap()), Some(flight));
        }
    }

    #[test]
    fn a_flight_of_tens_of_kilobytes_is_kept_and_one_beyond_the_limit_is_not() {
        let long: String = (0..60_000u32)
            .map(|i| char::from(b'A' + (i * 7 % 26) as u8))
            .collect();
        assert_eq!(open(&seal(&long).unwrap()), Some(long.as_str()));
        assert!(seal(&"x".repeat(FLIGHT_LIMIT_BYTES)).is_some());
        assert_eq!(seal(&"x".repeat(FLIGHT_LIMIT_BYTES + 1)), None);
    }

    #[test]
    fn a_flight_cut_short_or_changed_anywhere_is_dropped() {
        let sealed = seal("seed 7 月 AAEC//8=").unwrap();
        for (end, _) in sealed.char_indices() {
            assert_eq!(
                open(&sealed[..end]),
                None,
                "the first {end} bytes were taken for a flight"
            );
        }
        for (at, was) in sealed.char_indices() {
            let mut changed = sealed.clone();
            changed.replace_range(
                at..at + was.len_utf8(),
                if was == 'x' { "y" } else { "x" },
            );
            assert_eq!(
                open(&changed),
                None,
                "a change at byte {at} went unnoticed"
            );
        }
        assert_eq!(open(&format!("{sealed} ")), None);
        assert_eq!(open(""), None);
    }
}
