//! Whatever comes back from storage, the game survives it. A save cut short
//! anywhere, or changed by one character anywhere, is either refused or read
//! as exactly the run that was saved; junk under any key costs only what was
//! under that key; and a save that a forger has signed properly still cannot
//! hold a state that panics the rules.
use std::path::PathBuf;
use struthio::fingerprint::fingerprint;
use struthio::host::Signal;
use struthio::save::json::Json;
use struthio::save::run::{self, Rejected};
use struthio::save::{Entry, Memory, Saved, Seat, Settings, Slot};
use struthio::sim::state::Flap;
use struthio::sim::{Input, State, step};

/// A small generator of whole numbers, the same every run.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % sides as u64) as usize
    }
}

fn input(tick: i64) -> Input {
    let flap = (tick % 9 == 0).then_some(Flap::Straight);
    Input {
        left: tick % 90 < 30,
        right: tick % 90 > 60,
        flap,
        ..Input::default()
    }
}

/// A save this game wrote, some way into a run with rivals about.
fn new_save() -> (State, String) {
    let mut state = State::new(5);
    for tick in 0..1200 {
        step(&mut state, &input(tick));
    }
    assert!(!state.actors.is_empty());
    let text = run::write(&state);
    (state, text)
}

/// A save the old game wrote: slot B of `golden/saves/mid_climb.stored`.
fn old_save() -> (State, String) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden/saves/mid_climb.stored");
    let stored = std::fs::read_to_string(path).expect("the fixture");
    let line = stored
        .lines()
        .find(|line| line.starts_with("struthio.arcade.v1.run.B\t"))
        .expect("slot B");
    let text = line.split_once('\t').expect("key<TAB>value").1.to_string();
    (run::read(&text).expect("the old game's save"), text)
}

#[test]
fn every_prefix_of_a_save_is_refused() {
    for (_, text) in [new_save(), old_save()] {
        assert!(text.is_ascii());
        for end in 0..text.len() {
            assert_eq!(
                run::read(&text[..end]),
                Err(Rejected::Parse),
                "the first {end} bytes of {} were not refused",
                text.len()
            );
        }
        assert!(run::read(&text).is_ok());
    }
}

#[test]
fn a_save_changed_by_one_character_is_refused_or_read_as_the_original() {
    const CHANGES_OF_EACH_KIND: usize = 3000;
    let mut dice = Dice(0x5EED_CAFE);
    for (state, text) in [new_save(), old_save()] {
        let (mut refused, mut harmless) = (0, 0);
        let mut try_it = |changed: String, what: &str| match run::read(&changed)
        {
            Err(_) => refused += 1,
            Ok(read) => {
                assert_eq!(read, state, "{what} gave another run");
                harmless += 1;
            }
        };
        for _ in 0..CHANGES_OF_EACH_KIND {
            let at = dice.roll(text.len());
            // Mostly the characters a save is made of, where a change is most
            // likely to pass.
            let palette =
                b"0123456789-+.eE\"\\{}[]:, \ttruefalsenulABXYZ\n\0\x7f";
            let character = char::from(palette[dice.roll(palette.len())]);
            let (before, after) = (&text[..at], &text[at + 1..]);
            if text.as_bytes()[at] != character as u8 {
                try_it(
                    format!("{before}{character}{after}"),
                    &format!("{character:?} written over byte {at}"),
                );
            }
            try_it(format!("{before}{after}"), &format!("byte {at} removed"));
            try_it(
                format!("{before}{character}{}", &text[at..]),
                &format!("{character:?} put in before byte {at}"),
            );
            try_it(
                format!("{before}é{after}"),
                &format!("é written over byte {at}"),
            );
        }
        // Only space between the parts of a save can change and leave it the
        // same save.
        assert!(
            refused > 3 * CHANGES_OF_EACH_KIND,
            "{refused} refused, {harmless} harmless"
        );
        assert!(
            harmless < CHANGES_OF_EACH_KIND / 5,
            "{refused} refused, {harmless} harmless"
        );
    }
}

#[test]
fn every_digit_of_a_save_matters() {
    let (_, text) = old_save();
    let digits: Vec<usize> = (0..text.len())
        .filter(|at| text.as_bytes()[*at].is_ascii_digit())
        .collect();
    assert!(digits.len() > 500, "{} digits", digits.len());
    for at in digits {
        let other = if text.as_bytes()[at] == b'7' { "3" } else { "7" };
        let changed = format!("{}{other}{}", &text[..at], &text[at + 1..]);
        assert!(
            run::read(&changed).is_err(),
            "the digit at byte {at} can be changed unnoticed"
        );
    }
}

#[test]
fn a_torn_write_to_either_slot_leaves_the_other_save_readable() {
    let ((early, early_text), (late, late_text)) = (new_save(), old_save());
    assert!(late.tick > early.tick);
    for cut in (0..late_text.len()).step_by(41) {
        let torn = &late_text[..cut];
        for pointer in [None, Some("A"), Some("B"), Some("?")] {
            assert_eq!(
                Saved::read(Some(&early_text), Some(torn), pointer).run,
                Some((early.clone(), Slot::A))
            );
            assert_eq!(
                Saved::read(Some(torn), Some(&early_text), pointer).run,
                Some((early.clone(), Slot::B))
            );
        }
    }
}

/// Text nobody should have stored.
fn junk(dice: &mut Dice) -> String {
    let shapes: [&dyn Fn(&mut Dice) -> String; 8] = [
        &|_| String::new(),
        &|dice| "[".repeat(1 + dice.roll(5000)),
        &|dice| "{\"a\":".repeat(1 + dice.roll(5000)),
        &|dice| {
            format!(
                "{{\"best\":{{\"score\":{}}}}}",
                "9".repeat(1 + dice.roll(400))
            )
        },
        &|dice| format!("\"{}", "\\uD83C".repeat(dice.roll(50))),
        &|dice| {
            (0..dice.roll(300))
                .map(|_| {
                    char::from_u32(dice.roll(0x2FFF) as u32)
                        .unwrap_or('\u{fffd}')
                })
                .collect()
        },
        &|dice| {
            "struthio-arcade-flight 1 ".to_string() + &"é".repeat(dice.roll(80))
        },
        &|dice| {
            let (_, text) = new_save();
            let (from, to) = (dice.roll(text.len()), dice.roll(text.len()));
            text[from.min(to)..from.max(to)].to_string()
        },
    ];
    shapes[dice.roll(shapes.len())](dice)
}

#[test]
fn junk_under_every_key_panics_nothing_and_the_game_carries_on() {
    let names = [
        "run.A",
        "run.B",
        "run.active",
        "run.flight",
        "records",
        "table",
        "settings",
        "flight",
    ];
    let mut dice = Dice(0xBAD_5EED);
    let (state, good) = new_save();
    for round in 0..400 {
        let mut memory = Memory::default();
        for seat in ["", "desk."] {
            for name in names {
                let value = if dice.roll(4) == 0 {
                    good.clone()
                } else {
                    junk(&mut dice)
                };
                memory.hear(&Signal::Stored {
                    key: format!("struthio.arcade.v1.{seat}{name}"),
                    value,
                });
            }
        }
        memory.sit(if round % 2 == 0 { Seat::Web } else { Seat::Desk });
        if let Some(run) = memory.run_to_continue() {
            assert_eq!(run, &state, "only the good save can be read as a run");
        }
        // Whatever was there, the game can still use its memory.
        memory.save_run(&state, None);
        assert_eq!(memory.run_to_continue(), Some(&state));
        memory.record(Entry::of(
            &State { score: 1000 + round, ..state.clone() },
            "2026-12-25",
            false,
        ));
        assert!(memory.records().best().is_some_and(|best| best.score >= 1000));
        memory.set_settings(Settings {
            shake: !memory.settings().shake,
            ..memory.settings()
        });
        assert!(memory.keep_best_flight("a flight"));
        assert_eq!(memory.best_flight(), Some("a flight"));
        memory.clear_run();
        assert!(!memory.requests().is_empty());
    }
}

/// A save with some of its numbers changed and its checksum made good again:
/// the reader's ranges are then all that stands between it and the rules.
fn forged(text: &str, dice: &mut Dice) -> String {
    const EXTREMES: [i64; 12] = [
        0,
        1,
        -1,
        5,
        16,
        42,
        127,
        1 << 16,
        -(1 << 16),
        1 << 24,
        -(1 << 24),
        9_007_199_254_740_991,
    ];
    fn change(json: &mut Json, dice: &mut Dice) {
        match json {
            Json::Number(number) if dice.roll(30) == 0 => {
                *number = EXTREMES[dice.roll(EXTREMES.len())]
            }
            Json::List(items) => {
                items.iter_mut().for_each(|item| change(item, dice))
            }
            Json::Object(fields) => {
                // The islands are checked against the tower; changing them only
                // gets the save refused.
                fields
                    .iter_mut()
                    .filter(|(key, _)| key != "world")
                    .for_each(|(_, value)| change(value, dice));
            }
            _ => {}
        }
    }
    let record = Json::read(text).expect("a good save");
    let mut payload = record.field("payload").expect("the state").clone();
    change(&mut payload, dice);
    let signed = |checksum: &str| {
        Json::object([
            ("format", Json::Text(run::FORMAT.into())),
            ("version", Json::Number(run::FORMAT_VERSION)),
            ("payload", payload.clone()),
            ("checksum", Json::Text(checksum.into())),
        ])
    };
    let checksum = fingerprint(signed(&"0".repeat(64)).canonical().as_bytes());
    signed(&checksum).written()
}

#[test]
fn no_state_that_gets_past_the_reader_can_panic_the_rules() {
    let mut dice = Dice(0xF0_46E5);
    let (mut accepted, mut flown) = (0, 0);
    for (_, text) in [new_save(), old_save()] {
        for _ in 0..1500 {
            let Ok(mut state) = run::read(&forged(&text, &mut dice)) else {
                continue;
            };
            accepted += 1;
            let start = state.tick;
            for tick in 0..400 {
                step(&mut state, &input(start % 1000 + tick));
            }
            flown += 1;
            // What the rules made of it must itself be a state that can be
            // saved.
            let _ = run::read(&run::write(&state));
        }
    }
    assert!(
        accepted > 1000,
        "only {accepted} forgeries got past the reader: the test proves little"
    );
    assert_eq!(accepted, flown);
}
