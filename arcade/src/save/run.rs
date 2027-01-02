//! The run in progress as stored text, in exactly the old game's form: a
//! record of four fields, where `payload` is the whole state of the run and
//! `checksum` is the SHA-256 of the record in canonical JSON with the
//! checksum itself set to sixty-four zeros.
//!
//! `read` takes nothing on trust. Text that is not a record, a record of
//! another format, a state the rules could not have reached and a record whose
//! checksum does not match are each refused, and never with a panic.
//!
//! ```
//! use struthio::save::run;
//! use struthio::sim::State;
//!
//! let state = State::new(7);
//! let text = run::write(&state);
//! assert_eq!(run::read(&text), Ok(state));
//! let cheat = text.replace("\"score\":0", "\"score\":9999");
//! assert_eq!(run::read(&cheat), Err(run::Rejected::Checksum));
//! ```
use super::fields::Fields;
use super::json::Json;
use super::state;
use crate::fingerprint::fingerprint;
use crate::sim::State;

/// What every saved run calls itself.
pub const FORMAT: &str = "struthio-arcade-save";
/// The version of the record around the state. The state carries its own.
pub const FORMAT_VERSION: i64 = 1;
/// A SHA-256 in hexadecimal.
const CHECKSUM_DIGITS: usize = 64;

/// Why stored text was not taken for a run. The old game gave the same
/// reasons, and looked for them in the same order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rejected {
    /// Not JSON, or not a record at all: a write cut short looks like this.
    Parse,
    /// Somebody else's record, or one from a version not yet written.
    UnknownFormat,
    /// Not a state the rules could have left behind.
    Schema,
    /// Changed since it was written.
    Checksum,
}

/// The run as text to store.
pub fn write(state: &State) -> String {
    let payload = state::write(state);
    record(&payload, &checksum_of(&payload))
}

fn record(payload: &str, checksum: &str) -> String {
    let head = format!(r#"{{"format":"{FORMAT}","version":{FORMAT_VERSION}"#);
    format!(r#"{head},"payload":{payload},"checksum":"{checksum}"}}"#)
}

/// The fingerprint of the record with its keys in the order of the alphabet,
/// and zeros where the checksum itself will stand.
fn checksum_of(payload: &str) -> String {
    let zeros = "0".repeat(CHECKSUM_DIGITS);
    let head = format!(r#"{{"checksum":"{zeros}","format":"{FORMAT}""#);
    let tail = format!(r#""version":{FORMAT_VERSION}}}"#);
    let record = format!(r#"{head},"payload":{payload},{tail}"#);
    fingerprint(record.as_bytes())
}

/// The run that stored text holds.
pub fn read(text: &str) -> Result<State, Rejected> {
    let record = Json::read(text).map_err(|_| Rejected::Parse)?;
    if !matches!(record, Json::Object(_) | Json::List(_)) {
        return Err(Rejected::Parse);
    }
    if !record.is_of(FORMAT, FORMAT_VERSION) {
        return Err(Rejected::UnknownFormat);
    }
    let (payload, checksum) = signed(&record).ok_or(Rejected::Schema)?;
    let state = state::read(payload).ok_or(Rejected::Schema)?;
    // The sum is over the payload as it was stored, which an earlier build
    // may have written with fewer fields than this one writes.
    if checksum_of(&payload.canonical()) != checksum {
        return Err(Rejected::Checksum);
    }
    Ok(state)
}

/// The payload of a record and the checksum that signs it.
fn signed(record: &Json) -> Option<(&Json, &str)> {
    let mut fields = Fields::of(record)?;
    fields.field("format")?;
    fields.field("version")?;
    let payload = fields.field("payload")?;
    let checksum = fields.field("checksum")?.text()?;
    fields.end()?;
    let well_formed = checksum.len() == CHECKSUM_DIGITS
        && checksum.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    well_formed.then_some((payload, checksum))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::state::{Actor, Climb};
    use crate::sim::{Input, step};

    /// A run some way in, with rivals about.
    fn flown(seed: u32, ticks: i64) -> State {
        let mut state = State::new(seed);
        for tick in 0..ticks {
            let flap =
                (tick % 9 == 0).then_some(crate::sim::state::Flap::Straight);
            step(
                &mut state,
                &Input {
                    left: tick % 90 < 30,
                    right: tick % 90 > 60,
                    flap,
                    ..Input::default()
                },
            );
        }
        state
    }

    /// The record with one thing in its payload replaced, and signed again:
    /// what a careful forger would store.
    fn forged(state: &State, from: &str, to: &str) -> String {
        let payload = state::write(state);
        assert!(payload.contains(from), "{from} is not in the save");
        let payload = payload.replacen(from, to, 1);
        record(&payload, &checksum_of(&payload))
    }

    #[test]
    fn a_run_comes_back_as_it_was_saved() {
        for (seed, ticks) in [(1, 0), (5, 700), (9, 3000)] {
            let state = flown(seed, ticks);
            assert_eq!(read(&write(&state)), Ok(state));
        }
    }

    #[test]
    fn a_save_is_the_old_games_record() {
        let text = write(&State::new(1));
        assert!(text.starts_with(r#"{"format":"struthio-arcade-save","version":1,"payload":{"actors":[],"player":{"#));
        let record = Json::read(&text).unwrap();
        let keys: Vec<&str> = record
            .object_fields()
            .unwrap()
            .iter()
            .map(|(key, _)| key.as_str())
            .collect();
        assert_eq!(keys, ["format", "version", "payload", "checksum"]);
    }

    #[test]
    fn each_refusal_gives_the_old_games_reason() {
        let state = flown(5, 700);
        let text = write(&state);
        assert_eq!(read("not json"), Err(Rejected::Parse));
        assert_eq!(read("7"), Err(Rejected::Parse));
        assert_eq!(
            read("[1]"),
            Err(Rejected::UnknownFormat),
            "to the old game a list was an object of no format"
        );
        assert_eq!(read(&text[..text.len() / 2]), Err(Rejected::Parse));
        assert_eq!(
            read(&text.replace("struthio-arcade-save", "struthio-save")),
            Err(Rejected::UnknownFormat)
        );
        assert_eq!(
            read(&text.replace(
                "\"version\":1,\"payload\"",
                "\"version\":2,\"payload\""
            )),
            Err(Rejected::UnknownFormat)
        );
        assert_eq!(
            read(
                r#"{"format":"struthio-arcade-save","version":1,"payload":{}}"#
            ),
            Err(Rejected::Schema)
        );
        assert_eq!(
            read(&text.replace("\"lives\":11", "\"lives\":12")),
            Err(Rejected::Schema)
        );
        assert_eq!(
            read(&text.replace("\"lives\":11", "\"lives\":10")),
            Err(Rejected::Checksum)
        );
        assert_eq!(
            read(&text.replace("\"checksum\":\"", "\"checksum\":\"0")),
            Err(Rejected::Schema)
        );
    }

    #[test]
    fn a_forged_checksum_does_not_get_an_impossible_state_past_the_reader() {
        let state = flown(5, 700);
        assert_eq!(
            read(&forged(&state, "\"lives\":11", "\"lives\":11")),
            Ok(state.clone()),
            "the forger's tools work"
        );
        let impossible = [
            ("\"check\":0", "\"check\":43"),
            ("\"check\":0", "\"check\":-1"),
            ("\"groundedPlatformId\":null", "\"groundedPlatformId\":\"T99\""),
            ("\"groundedPlatformId\":null", "\"groundedPlatformId\":7"),
            ("\"wing\":0", "\"wing\":65"),
            ("\"facing\":1", "\"facing\":0"),
            ("\"facing\":1", "\"facing\":2"),
            ("\"shell\":\"PLAY\"", "\"shell\":\"play\""),
            ("\"lavaPhase\":\"SAFE\"", "\"lavaPhase\":\"WARM\""),
            ("\"kind\":\"RIVAL\"", "\"kind\":\"DRAGON\""),
            ("\"tier\":1", "\"tier\":6"),
            ("\"gameplayState\":3284290443", "\"gameplayState\":4294967296"),
            ("\"vy\":237", "\"vy\":70000"),
            ("\"x\":10013", "\"x\":9007199254740991"),
            ("\"tick\":700", "\"tick\":-1"),
            ("\"ringMask\":0", "\"ringMask\":128"),
            ("\"lavaY\":90112", "\"lavaY\":90113"),
            ("\"id\":\"T01\"", "\"id\":\"T02\""),
            ("\"phase\":\"STATIC\"", "\"phase\":\"DRIFT_X_SOFT\""),
            ("\"collidable\":true", "\"collidable\":false"),
            ("\"rect\":[0,336,256,16]", "\"rect\":[0,336,256,17]"),
            ("\"rect\":[0,336,256,16]", "\"rect\":[0,336,256]"),
            (
                "\"rect\":[0,336,256,16],\"tick\":0",
                "\"rect\":[0,336,256,16],\"tick\":1",
            ),
            ("\"clean\":true", "\"clean\":1"),
            ("\"score\":0", "\"score\":30000"),
            ("\"score\":0", "\"score\":9007199254740991"),
            ("\"lifeBands\":0", "\"lifeBands\":2"),
            ("\"lifeBands\":0", "\"lifeBands\":9007199254740991"),
            ("\"version\":1", "\"version\":2"),
            ("\"sim\":{", "\"sim\":{\"cheat\":true,"),
            ("\"actors\":[", "\"stranger\":0,\"actors\":["),
        ];
        for (from, to) in impossible {
            assert_eq!(
                read(&forged(&state, from, to)),
                Err(Rejected::Schema),
                "{from} became {to}"
            );
        }
    }

    #[test]
    fn a_save_has_handed_out_the_extra_lives_that_its_score_has_earned() {
        for (score, earned) in [
            (0, 0),
            (29_999, 0),
            (30_000, 1),
            (99_999, 1),
            (100_000, 2),
            (199_999, 2),
            (200_000, 3),
        ] {
            for life_bands in 0..=4 {
                let state = State { score, life_bands, ..State::new(1) };
                assert_eq!(
                    read(&write(&state)).is_ok(),
                    life_bands == earned,
                    "{life_bands} extra lives for {score}"
                );
            }
        }
    }

    #[test]
    fn a_crowd_is_refused_when_it_is_too_big_or_its_numbers_are_wrong() {
        let state = flown(9, 3000);
        let crowd = |ids: &[i64], next_actor_id| {
            let one = state.actors[0];
            let actors = ids.iter().map(|id| Actor { id: *id, ..one });
            let actors = actors.collect();
            read(&write(&State { actors, next_actor_id, ..state.clone() }))
        };
        assert!(crowd(&[1, 2, 3, 4, 5, 6, 7, 8], 9).is_ok());
        let one_too_many = crowd(&[1, 2, 3, 4, 5, 6, 7, 8, 9], 10);
        assert_eq!(one_too_many, Err(Rejected::Schema));
        assert!(crowd(&[3, 4], 5).is_ok());
        for (ids, next) in [([3, 3], 5), ([4, 3], 5), ([3, 4], 4), ([3, 4], 1)]
        {
            assert_eq!(
                crowd(&ids, next),
                Err(Rejected::Schema),
                "{ids:?}, and the next to arrive is {next}"
            );
        }
    }

    #[test]
    fn no_wait_is_longer_than_the_rules_ask_for() {
        for (hold, cooldown, possible) in
            [(75, 240, true), (76, 0, false), (0, 241, false)]
        {
            let mut state = State::new(1);
            state.climb = Climb { hold, cooldown, ..state.climb };
            assert_eq!(
                read(&write(&state)).is_ok(),
                possible,
                "{hold} ticks of hold, {cooldown} of cooldown"
            );
        }
    }

    #[test]
    fn a_save_from_before_the_newer_fields_is_read_with_their_defaults() {
        let state = flown(5, 700);
        assert_eq!(
            read(&forged(&state, "\"mercy\":0,", "")),
            Ok(state.clone())
        );
        let mut unawarded = state.clone();
        unawarded.actors[0].awarded = None;
        assert_eq!(
            read(&forged(&state, "\"joustAwarded\":false,", "")),
            Ok(unawarded)
        );
    }
}
