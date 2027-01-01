//! A flight as text, for storage: one line of letters, digits and dots, safe
//! to keep anywhere text is kept. This one takes a ring in three seconds:
//!
//! ```text
//! FLIGHT1.1.200.500.1.R.o189Qxaa9.bebfd571fb6f736d
//! ```
//!
//! Eight fields: the form's name and version, the seed, the ticks flown, the
//! score, the round, `R` for a ranked flight or `P` for practice, the inputs,
//! and a check on everything before it.
//!
//! The inputs are written in letters. A letter stands for what the wings did in
//! a tick, and a number after it says how many ticks in a row they did it. The
//! letter is one of twenty, `a` to `t`: which sides were held (neither, left,
//! right, both) and whether a wing beat (none, plain, left, right, straight).
//! It is a capital when both wings beat together, and it follows an `x` for a
//! dart to the left or a `y` for a dart to the right. The flight above holds
//! and beats to the right for 189 ticks, beats both wings, darts to the left,
//! and does nothing for nine.
//!
//! Every flight has exactly one text, and reading is strict: text that is not
//! exactly what `Flight::to_text` writes is damaged.
use super::verification::Verification;
use super::{Flight, LONGEST_FLIGHT_TICKS, Summary};
use crate::fingerprint::fingerprint;
use crate::sim::Input;
use crate::sim::state::{Flap, Side};
use std::fmt;
use std::str::{Chars, FromStr};

/// The form's name and its version.
const FORM: &str = "FLIGHT1";
/// What every version of the form begins with.
const FORM_NAME: &str = "FLIGHT";
const RANKED: &str = "R";
const PRACTICE: &str = "P";

pub(super) fn write(flight: &Flight) -> String {
    let Flight { seed, inputs, summary } = flight;
    let Summary { score, round, ranked } = summary;
    let rank = if *ranked { RANKED } else { PRACTICE };
    let (ticks, letters) = (inputs.len(), letters_of(inputs));
    let text =
        format!("{FORM}.{seed}.{ticks}.{score}.{round}.{rank}.{letters}");
    let check = check_of(&text);
    format!("{text}.{check}")
}

/// Reads a flight back from its text. What comes back is not yet a `Flight`:
/// it must be flown again, by `Verification::fly`, to the score it claims.
pub fn read(text: &str) -> Result<Verification, Damage> {
    if !text.starts_with(FORM_NAME) {
        return Err(Damage::NotAFlight);
    }
    if text.split('.').next() != Some(FORM) {
        return Err(Damage::UnknownVersion);
    }
    let (text, check) = text.rsplit_once('.').ok_or(Damage::Check)?;
    if check != check_of(text) {
        return Err(Damage::Check);
    }
    let fields: Vec<&str> = text.split('.').collect();
    let [_, seed, ticks, score, round, rank, letters] = fields[..] else {
        return Err(Damage::Check);
    };
    let (seed, ticks) = (number(seed)?, number(ticks)?);
    let (score, round) = (number(score)?, number(round)?);
    let ranked = match rank {
        RANKED => true,
        PRACTICE => false,
        _ => return Err(Damage::Summary),
    };
    if round < 1 || ticks > LONGEST_FLIGHT_TICKS {
        return Err(Damage::Summary);
    }
    let inputs = read_letters(letters, ticks).ok_or(Damage::Inputs)?;
    let summary = Summary { score, round, ranked };
    Ok(Verification::of(Flight { seed, inputs, summary }))
}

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

/// The check is a fingerprint cut short: its first digits, this many.
const CHECK_DIGITS: usize = 16;

fn check_of(text: &str) -> String {
    fingerprint(text.as_bytes())[..CHECK_DIGITS].to_string()
}

/// No number in a flight needs more decimal digits than this.
const LONGEST_NUMBER_DIGITS: usize = 18;

/// A whole number written the one way a flight writes it: in decimal digits,
/// with no sign and no leading zero.
fn number<N: FromStr>(digits: &str) -> Result<N, Damage> {
    let only_digits = digits.bytes().all(|digit| digit.is_ascii_digit());
    let leading_zero = digits.starts_with('0') && digits != "0";
    let too_long = digits.len() > LONGEST_NUMBER_DIGITS;
    if !only_digits || leading_zero || too_long {
        return Err(Damage::Summary);
    }
    digits.parse().map_err(|_| Damage::Summary)
}

/// The inputs of a flight in letters, each with its count.
fn letters_of(inputs: &[u8]) -> String {
    let mut letters = String::new();
    for same in inputs.chunk_by(|a, b| a == b) {
        let input = Input::from_byte(same[0]);
        match input.dart {
            Some(Side::Left) => letters.push(DART_LEFT),
            Some(Side::Right) => letters.push(DART_RIGHT),
            None => {}
        }
        letters.push(letter_of(&input));
        if same.len() > 1 {
            letters.push_str(&same.len().to_string());
        }
    }
    letters
}

/// Reads the inputs of a flight of exactly `ticks` ticks from their letters.
fn read_letters(letters: &str, ticks: usize) -> Option<Vec<u8>> {
    let mut inputs = Vec::with_capacity(ticks);
    let mut letters = letters.chars();
    while let Some(first) = letters.next() {
        let (dart, letter) = match first {
            DART_LEFT => (Some(Side::Left), letters.next()?),
            DART_RIGHT => (Some(Side::Right), letters.next()?),
            letter => (None, letter),
        };
        let input = input_of(letter, dart)?.to_byte();
        let count = read_count(&mut letters)?;
        // One text for each flight: the same tick twice in a row is one letter.
        if inputs.last() == Some(&input) || count > ticks - inputs.len() {
            return None;
        }
        inputs.resize(inputs.len() + count, input);
    }
    (inputs.len() == ticks).then_some(inputs)
}

/// How many ticks the letter just read stands for. A letter for a single tick
/// has no number.
fn read_count(letters: &mut Chars) -> Option<usize> {
    let text = letters.as_str();
    let end = text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len());
    let (digits, rest) = text.split_at(end);
    *letters = rest.chars();
    match digits {
        "" => Some(1),
        "0" | "1" => None,
        _ => number(digits).ok(),
    }
}

/// Before the letter of a tick, for a dart.
const DART_LEFT: char = 'x';
const DART_RIGHT: char = 'y';
/// The letters: for each wing beat, one for each way of holding the sides.
const LETTERS: &str = "abcdefghijklmnopqrst";
const BEATS: [Option<Flap>; 5] = [
    None,
    Some(Flap::Plain),
    Some(Flap::Left),
    Some(Flap::Right),
    Some(Flap::Straight),
];
/// Neither side, left, right, both.
const HOLDS: usize = 4;

/// The letter for the sides held and the wing beat of a tick.
fn letter_of(input: &Input) -> char {
    let beat = BEATS
        .iter()
        .position(|beat| *beat == input.flap)
        .expect("every kind of beat is in the table");
    let hold = usize::from(input.left) + 2 * usize::from(input.right);
    let letter = char::from(LETTERS.as_bytes()[HOLDS * beat + hold]);
    if input.chord { letter.to_ascii_uppercase() } else { letter }
}

/// The tick a letter stands for.
fn input_of(letter: char, dart: Option<Side>) -> Option<Input> {
    let place = LETTERS.find(letter.to_ascii_lowercase())?;
    let (beat, hold) = (place / HOLDS, place % HOLDS);
    Some(Input {
        left: hold % 2 == 1,
        right: hold / 2 == 1,
        flap: BEATS[beat],
        chord: letter.is_ascii_uppercase(),
        dart,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::Proof;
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
        let read = read("FLIGHT1.1.200.500.1.R.o189Qxaa9.bebfd571fb6f736d")
            .expect("undamaged");
        assert_eq!(read.seed(), 1);
        assert_eq!(
            read.summary(),
            Summary { score: 500, round: 1, ranked: true }
        );
        assert_eq!(read.inputs().len(), 200);
        let both_wings = Input {
            flap: Some(Flap::Straight),
            chord: true,
            ..Input::default()
        };
        assert_eq!(read.inputs().nth(189), Some(both_wings));
        assert!(matches!(read.fly(200), Proof::Trusted(_)));
    }

    #[test]
    fn a_flight_is_written_in_letters_digits_and_dots() {
        let text = flown(5, 3000).1.flight().expect("whole").to_text();
        assert!(text.starts_with("FLIGHT1.5.3000."));
        assert!(
            text.bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.')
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
        let summary = Summary { score: 0, round: 1, ranked: false };
        let flight = Flight { seed: 1, inputs, summary };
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
        let check = check_of(&text);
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
