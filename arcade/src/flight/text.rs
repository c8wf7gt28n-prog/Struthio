//! A flight as text, for storage: one line of letters, digits and dots, safe
//! to keep anywhere text is kept.
//!
//! ```text
//! FLIGHT1.2024.3600.1250.2.R.a57g2c12Fa3528.6a244670f388b08b
//! ```
//!
//! Eight fields: the form's name and version, the seed, the ticks flown, the
//! score, the round, `R` for a ranked flight or `P` for practice, the inputs,
//! and a check on everything before it.
//!
//! The inputs are written as runs. A run is a letter for what the wings did in
//! a tick, then how many ticks in a row they did it (nothing for one). The
//! letter is one of twenty, `a` to `t`: which sides were held (neither, left,
//! right, both) and whether a wing beat (none, plain, left, right, straight).
//! It is a capital when both wings beat together, and it follows an `x` for a
//! dart to the left or a `y` for a dart to the right.
//!
//! Every flight has exactly one text, and reading is strict: text that is not
//! exactly what `Flight::to_text` writes is damaged.
use super::verification::Verification;
use super::{Flight, LONGEST_FLIGHT_TICKS};
use crate::fingerprint::fingerprint;
use crate::sim::Input;
use crate::sim::state::{Flap, Side};
use std::fmt;

/// The form's name and its version.
const FORM: &str = "FLIGHT1";
/// What every version of the form begins with.
const FORM_NAME: &str = "FLIGHT";
const FIELDS: usize = 8;
const SEPARATOR: u8 = b'.';
/// The check is this many hexadecimal digits of a SHA-256.
const CHECK_DIGITS: usize = 16;
/// No number in a flight needs more decimal digits than this, and one this long
/// fits an `i64`.
const LONGEST_NUMBER_DIGITS: usize = 18;

/// A wing beat's place in the letters: none, then each kind.
const BEATS: [Option<Flap>; 5] = [
    None,
    Some(Flap::Plain),
    Some(Flap::Left),
    Some(Flap::Right),
    Some(Flap::Straight),
];

/// The sides held, by their place in the letters: neither, left, right, both.
const HOLDS: usize = 4;
const DART_LEFT: u8 = b'x';
const DART_RIGHT: u8 = b'y';
const RANKED: &str = "R";
const PRACTICE: &str = "P";

/// Why a text is not a flight.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Damage {
    /// It is not a flight's text at all.
    NotAFlight,
    /// It is a flight written by a later version of the game.
    UnknownVersion,
    /// It was cut short or changed since it was written.
    Check,
    /// Its seed, ticks, score, round or rank is not written as a flight's is.
    Summary,
    /// Its inputs are not written as a flight's are, or are not as many as it
    /// says.
    Inputs,
}

impl fmt::Display for Damage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Damage::NotAFlight => "this is not a flight",
            Damage::UnknownVersion => {
                "this flight was written by a later version of the game"
            }
            Damage::Check => "this flight was cut short or changed",
            Damage::Summary => "this flight's summary is not well formed",
            Damage::Inputs => "this flight's inputs are not well formed",
        })
    }
}

impl std::error::Error for Damage {}

/// Reads a flight back from its text. What comes back is not yet a `Flight`:
/// it must be flown again, by `Verification::fly`, to the score it claims.
pub fn read(text: &str) -> Result<Verification, Damage> {
    let fields: Vec<&str> = text.split(char::from(SEPARATOR)).collect();
    let form = fields[0];
    if form != FORM {
        return Err(if form.starts_with(FORM_NAME) {
            Damage::UnknownVersion
        } else {
            Damage::NotAFlight
        });
    }
    let Ok([_, seed, ticks, score, round, rank, inputs, check]) =
        <[&str; FIELDS]>::try_from(fields)
    else {
        return Err(Damage::Check);
    };
    let checked = &text.as_bytes()[..text.len() - check.len() - 1];
    if check != check_of(checked) {
        return Err(Damage::Check);
    }
    let summary = || Damage::Summary;
    let seed = number(seed)
        .and_then(|seed| u32::try_from(seed).ok())
        .ok_or_else(summary)?;
    let ticks = number(ticks)
        .and_then(|ticks| usize::try_from(ticks).ok())
        .ok_or_else(summary)?;
    let score = number(score).ok_or_else(summary)?;
    let round =
        number(round).filter(|round| *round >= 1).ok_or_else(summary)?;
    let ranked = match rank {
        RANKED => true,
        PRACTICE => false,
        _ => return Err(Damage::Summary),
    };
    if ticks > LONGEST_FLIGHT_TICKS {
        return Err(Damage::Summary);
    }
    let inputs = read_inputs(inputs.as_bytes(), ticks).ok_or(Damage::Inputs)?;
    Ok(Verification::of(Flight { seed, inputs, score, round, ranked }))
}

pub(super) fn write(flight: &Flight) -> String {
    let Flight { seed, inputs, score, round, ranked } = flight;
    let rank = if *ranked { RANKED } else { PRACTICE };
    let mut text =
        format!("{FORM}.{seed}.{}.{score}.{round}.{rank}.", inputs.len());
    write_inputs(&mut text, inputs);
    let check = check_of(text.as_bytes());
    text.push(char::from(SEPARATOR));
    text.push_str(&check);
    text
}

fn check_of(text: &[u8]) -> String {
    let mut digest = fingerprint(text);
    digest.truncate(CHECK_DIGITS);
    digest
}

/// A whole number written the one way a flight writes it: in decimal digits,
/// with no sign and no leading zero.
fn number(digits: &str) -> Option<i64> {
    let well_formed = !digits.is_empty()
        && digits.len() <= LONGEST_NUMBER_DIGITS
        && digits.bytes().all(|digit| digit.is_ascii_digit())
        && (digits == "0" || !digits.starts_with('0'));
    if well_formed { digits.parse().ok() } else { None }
}

fn write_inputs(text: &mut String, inputs: &[u8]) {
    for run in inputs.chunk_by(|a, b| a == b) {
        let input = Input::from_byte(run[0]);
        match input.dart {
            Some(Side::Left) => text.push(char::from(DART_LEFT)),
            Some(Side::Right) => text.push(char::from(DART_RIGHT)),
            None => {}
        }
        text.push(char::from(letter_of(&input)));
        if run.len() > 1 {
            text.push_str(&run.len().to_string());
        }
    }
}

/// The letter for the sides held and the wing beat of a tick.
fn letter_of(input: &Input) -> u8 {
    let hold = usize::from(input.left) + 2 * usize::from(input.right);
    let beat = BEATS
        .iter()
        .position(|beat| *beat == input.flap)
        .expect("every kind of beat is in the table");
    let first = if input.chord { b'A' } else { b'a' };
    first + (beat * HOLDS + hold) as u8
}

/// The tick a letter stands for.
fn input_of(letter: u8, dart: Option<Side>) -> Option<Input> {
    let chord = letter.is_ascii_uppercase();
    let place = usize::from(letter.to_ascii_lowercase().checked_sub(b'a')?);
    let flap = *BEATS.get(place / HOLDS)?;
    Some(Input {
        left: place & 1 == 1,
        right: place & 2 == 2,
        flap,
        chord,
        dart,
    })
}

/// Reads the runs of a flight of exactly `ticks` ticks.
fn read_inputs(text: &[u8], ticks: usize) -> Option<Vec<u8>> {
    let mut inputs = Vec::with_capacity(ticks);
    let mut rest = text;
    while !rest.is_empty() {
        let dart = match rest[0] {
            DART_LEFT => Some(Side::Left),
            DART_RIGHT => Some(Side::Right),
            _ => None,
        };
        let (letter, after) =
            rest[usize::from(dart.is_some())..].split_first()?;
        let input = input_of(*letter, dart)?.to_byte();
        let digits =
            after.iter().take_while(|digit| digit.is_ascii_digit()).count();
        let (count, after) = after.split_at(digits);
        let count = if count.is_empty() { 1 } else { run_length(count)? };
        // One text for each flight: a run is never written in two parts.
        if inputs.last() == Some(&input) || count > ticks - inputs.len() {
            return None;
        }
        inputs.resize(inputs.len() + count, input);
        rest = after;
    }
    (inputs.len() == ticks).then_some(inputs)
}

/// How many ticks a run lasts, where its text says: two or more.
fn run_length(digits: &[u8]) -> Option<usize> {
    let count = number(std::str::from_utf8(digits).ok()?)?;
    usize::try_from(count).ok().filter(|count| *count >= 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::Summary;
    use crate::flight::tests::{Dice, flown};

    fn all_inputs() -> impl Iterator<Item = Input> {
        (0..=u8::MAX).map(Input::from_byte)
    }

    #[test]
    fn every_input_has_a_letter_of_its_own() {
        let mut seen = std::collections::HashSet::new();
        for input in all_inputs() {
            let letter = letter_of(&input);
            assert!(
                letter.is_ascii_alphabetic()
                    && ![DART_LEFT, DART_RIGHT]
                        .contains(&letter.to_ascii_lowercase())
            );
            assert_eq!(input_of(letter, input.dart), Some(input));
            seen.insert((letter, input.dart.map(Side::sign)));
        }
        assert_eq!(
            seen.len(),
            120,
            "four holds, five beats, with or without a chord, three darts"
        );
    }

    #[test]
    fn the_text_in_this_module_s_notes_is_a_flight() {
        let read =
            read("FLIGHT1.2024.3600.1250.2.R.a57g2c12Fa3528.6a244670f388b08b")
                .expect("undamaged");
        assert_eq!(read.seed(), 2024);
        assert_eq!(
            read.summary(),
            Summary { score: 1250, round: 2, ticks: 3600, ranked: true }
        );
        let both_wings = Input {
            left: true,
            flap: Some(Flap::Plain),
            chord: true,
            ..Input::default()
        };
        assert_eq!(read.inputs().nth(71), Some(both_wings));
    }

    #[test]
    fn a_flight_is_written_in_letters_digits_and_dots() {
        let text = flown(5, 3000).1.flight().expect("whole").to_text();
        assert!(text.starts_with("FLIGHT1.5.3000."));
        assert!(
            text.bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == SEPARATOR)
        );
    }

    #[test]
    fn a_flight_read_back_claims_what_was_written() {
        for (seed, ticks) in [(5, 0), (5, 1), (77, 2500), (2024, 7000)] {
            let flight = flown(seed, ticks).1.flight().expect("whole");
            let read = read(&flight.to_text()).expect("undamaged");
            assert_eq!(read.seed(), flight.seed());
            assert_eq!(read.summary(), flight.summary());
            assert!(read.inputs().eq(flight.inputs()));
        }
    }

    #[test]
    fn a_long_hold_is_a_letter_and_a_number() {
        let mut inputs = vec![Input::default().to_byte(); 36_000];
        inputs[100] = Input {
            flap: Some(Flap::Straight),
            chord: true,
            dart: Some(Side::Right),
            ..Input::default()
        }
        .to_byte();
        let flight =
            Flight { seed: 1, inputs, score: 0, round: 1, ranked: false };
        let text = flight.to_text();
        assert!(
            text.starts_with("FLIGHT1.1.36000.0.1.P.a100yQa35899."),
            "{text}"
        );
        assert!(read(&text).expect("undamaged").inputs().eq(flight.inputs()));
    }

    /// A text with a good check, whatever it says.
    fn forged(summary: &str, inputs: &str) -> String {
        let text = format!("{summary}.{inputs}");
        let check = check_of(text.as_bytes());
        format!("{text}.{check}")
    }

    #[test]
    fn a_well_checked_text_must_still_be_written_the_one_way() {
        assert!(read(&forged("FLIGHT1.7.5.0.1.R", "a5")).is_ok());
        for inputs in [
            "a2a3", "a05", "a1b4", "a4", "a6", "a5b", "5a", "u5", "xa2xa3",
            "x", "a5x", "é5", "a+5", "",
        ] {
            assert_eq!(
                read(&forged("FLIGHT1.7.5.0.1.R", inputs)).err(),
                Some(Damage::Inputs),
                "{inputs}"
            );
        }
        for summary in [
            "FLIGHT1.07.5.0.1.R",
            "FLIGHT1.4294967296.5.0.1.R",
            "FLIGHT1.7.5.-1.1.R",
            "FLIGHT1.7.5.0.0.R",
            "FLIGHT1.7.5.0.1.r",
            "FLIGHT1.7.+5.0.1.R",
            "FLIGHT1.7.5.0.1234567890123456789.R",
        ] {
            assert_eq!(
                read(&forged(summary, "a5")).err(),
                Some(Damage::Summary),
                "{summary}"
            );
        }
    }

    #[test]
    fn a_text_cannot_ask_for_more_ticks_than_a_flight_may_have() {
        let ticks = LONGEST_FLIGHT_TICKS + 1;
        assert_eq!(
            read(&forged(
                &format!("FLIGHT1.7.{ticks}.0.1.R"),
                &format!("a{ticks}")
            ))
            .err(),
            Some(Damage::Summary)
        );
        assert_eq!(
            read(&forged("FLIGHT1.7.5.0.1.R", "a999999999999999999")).err(),
            Some(Damage::Inputs)
        );
    }

    #[test]
    fn other_texts_say_what_is_wrong_with_them() {
        assert_eq!(read("").err(), Some(Damage::NotAFlight));
        assert_eq!(read("{\"score\":12}").err(), Some(Damage::NotAFlight));
        assert_eq!(
            read(&forged("FLIGHT2.7.5.0.1.R", "a5")).err(),
            Some(Damage::UnknownVersion)
        );
        assert_eq!(
            read("FLIGHT1.7.5.0.1.R.a5.0000000000000000").err(),
            Some(Damage::Check)
        );
        assert_eq!(
            read(&forged("FLIGHT1.7.5.0.1.R", "a5.")).err(),
            Some(Damage::Check),
            "a field too many"
        );
        assert_eq!(
            Damage::Check.to_string(),
            "this flight was cut short or changed"
        );
    }

    #[test]
    fn every_cut_and_every_single_change_is_damage() {
        let text = flown(9, 1500).1.flight().expect("whole").to_text();
        for cut in 0..text.len() {
            assert!(read(&text[..cut]).is_err(), "cut to {cut}");
        }
        let mut changed = text.clone().into_bytes();
        let mut dice = Dice::new(9);
        for _ in 0..4 * text.len() {
            let place = dice.below(text.len() as u32) as usize;
            let original = changed[place];
            // Another printable character, never the same one.
            changed[place] =
                b' ' + (original - b' ' + 1 + dice.below(94) as u8) % 95;
            let damaged = std::str::from_utf8(&changed).expect("still ASCII");
            assert!(
                read(damaged).is_err(),
                "{place}: {} became {}",
                char::from(original),
                char::from(changed[place])
            );
            changed[place] = original;
        }
    }
}
