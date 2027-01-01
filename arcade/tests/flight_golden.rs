//! Flights on record, proven on the four golden runs: recorded, written as
//! text, read back and flown again, each is the same run, digest for digest.
//!
//! Two of the golden runs are "shielded": the test that made them topped up
//! the bird's lives before every tick. That is a device of the tests and no
//! part of the game, so those two prove the text and nothing else; the replay,
//! the proof of a stored flight and the ghost are shown on the two mortal runs.
mod digest;

use struthio::flight::{
    self, Flight, Ghost, LONGEST_REPLAY_TICKS, Recorder, Replay, Verdict,
    Verification,
};

use struthio::sim::state::Shell;
use struthio::sim::{Input, State, step};

/// A golden run: its name, the input byte of every tick, and its digest chain.
struct Golden {
    name: &'static str,
    frames: &'static [u8],
    seed: u32,
    shielded: bool,
    /// The chain's link after every 600 ticks, and after the last.
    links: Vec<&'static str>,
}

macro_rules! golden {
    ($name:literal) => {
        Golden::new(
            $name,
            include_bytes!(concat!("golden/", $name, ".frames")),
            include_str!(concat!("golden/", $name, ".chain")),
        )
    };
}

impl Golden {
    fn new(
        name: &'static str,
        frames: &'static [u8],
        chain: &'static str,
    ) -> Golden {
        let mut lines = chain.lines();
        let mut number = || {
            lines
                .next()
                .unwrap()
                .split(' ')
                .next_back()
                .unwrap()
                .parse::<u32>()
                .unwrap()
        };
        let (seed, shielded) = (number(), number() == 1);
        Golden { name, frames, seed, shielded, links: lines.collect() }
    }

    fn all() -> [Golden; 4] {
        [
            golden!("climb"),
            golden!("mortal"),
            golden!("wild"),
            golden!("wild_mortal"),
        ]
    }

    fn mortal() -> [Golden; 2] {
        [golden!("mortal"), golden!("wild_mortal")]
    }

    fn inputs(&self) -> impl Iterator<Item = Input> + '_ {
        self.frames.iter().map(|byte| Input::from_byte(*byte))
    }

    fn shield(&self, state: &mut State) {
        if self.shielded {
            state.lives = state.lives.max(3);
            state.player.invulnerable = state.player.invulnerable.max(2);
        }
    }

    /// The run flown through a recorder: where it ended, and its record.
    fn recorded(&self) -> (State, Recorder) {
        self.recorded_for(self.frames.len())
    }

    fn recorded_for(&self, ticks: usize) -> (State, Recorder) {
        let (mut state, mut recorder) =
            (State::new(self.seed), Recorder::new(self.seed));
        for input in self.inputs().take(ticks) {
            self.shield(&mut state);
            recorder.step(&mut state, &input);
        }
        (state, recorder)
    }

    fn flight(&self) -> Flight {
        self.recorded().1.flight().expect("recorded from its first tick")
    }

    /// The digest chain of `inputs` flown from `seed` as this run was flown.
    fn links_of(
        &self,
        seed: u32,
        inputs: impl ExactSizeIterator<Item = Input>,
    ) -> Vec<String> {
        let ticks = inputs.len();
        let mut state = State::new(seed);
        let mut link = digest::chain_start(seed);
        let mut links = Vec::new();
        for (tick, input) in (1usize..).zip(inputs) {
            self.shield(&mut state);
            let events = step(&mut state, &input);
            link = digest::chain_next(
                &link,
                &digest::tick_digest(&state, &events),
            );
            if tick.is_multiple_of(600) || tick == ticks {
                links.push(link.clone());
            }
        }
        // A run that ends on a 600th tick has its last link written twice.
        if ticks.is_multiple_of(600) {
            links.push(link);
        }
        links
    }
}

fn verdict_of(mut proof: Verification, slice: usize) -> Verdict {
    loop {
        match proof.fly(slice) {
            Verdict::Pending(more) => proof = more,
            verdict => return verdict,
        }
    }
}

#[test]
fn every_golden_run_written_as_text_and_read_back_flies_its_digest_chain() {
    for golden in Golden::all() {
        let text = golden.flight().to_text();
        let read = flight::read(&text)
            .unwrap_or_else(|damage| panic!("{}: {damage}", golden.name));
        assert_eq!(
            read.summary().ticks,
            golden.frames.len(),
            "{}",
            golden.name
        );
        assert_eq!(
            golden.links_of(read.seed(), read.inputs()),
            golden.links,
            "{}",
            golden.name
        );
    }
}

#[test]
fn ten_minutes_of_the_wildest_flying_is_well_under_twenty_kilobytes_of_text() {
    const TEN_MINUTES_TICKS: usize = 10 * 60 * 60;
    const BOUND_BYTES: usize = 20_000;
    for golden in Golden::all() {
        let text = golden.flight().to_text();
        let ticks = golden.frames.len();
        println!(
            "{}: {ticks} ticks are {} bytes of text",
            golden.name,
            text.len()
        );
        assert!(
            text.len() * TEN_MINUTES_TICKS / ticks < BOUND_BYTES,
            "{}",
            golden.name
        );
    }
    let wild = golden!("wild");
    let text = wild
        .recorded_for(TEN_MINUTES_TICKS)
        .1
        .flight()
        .expect("whole")
        .to_text();
    println!("wild, its first ten minutes: {} bytes of text", text.len());
    assert!(text.len() < BOUND_BYTES);
}

#[test]
fn a_mortal_run_read_back_from_text_is_trusted_and_a_shielded_one_is_refused() {
    for golden in Golden::all() {
        let (end, recorder) = golden.recorded();
        let flight = recorder.flight().expect("whole");
        let proof = flight::read(&flight.to_text()).expect("undamaged");
        assert_eq!(
            (proof.summary().score, proof.summary().round),
            (end.score, end.climb.round)
        );
        match verdict_of(proof, 4096) {
            Verdict::Trusted(trusted) => {
                assert!(
                    !golden.shielded,
                    "{}: the rules alone do not fly a shielded run",
                    golden.name
                );
                assert_eq!(trusted, flight);
            }
            Verdict::Refused => assert!(
                golden.shielded,
                "{} is a flight of the rules alone",
                golden.name
            ),
            Verdict::Pending(_) => unreachable!("flown to a verdict"),
        }
    }
}

#[test]
fn the_last_flight_of_a_mortal_run_is_the_run_again_and_can_be_taken_over_anywhere()
 {
    for golden in Golden::mortal() {
        let (end, recorder) = golden.recorded();
        assert_eq!(end.shell, Shell::GameOver, "{}", golden.name);
        let ticks = golden.frames.len();
        let first = ticks - LONGEST_REPLAY_TICKS;
        let mut original = golden.recorded_for(first).0;
        let mut replay = Replay::last(&recorder, LONGEST_REPLAY_TICKS)
            .expect("ticks are on record");
        for (tick, input) in golden.inputs().enumerate().skip(first) {
            assert_eq!(
                replay.state(),
                &original,
                "{} at tick {tick}",
                golden.name
            );
            if tick.is_multiple_of(97) {
                let chance = replay.clone().take_over();
                assert_eq!(
                    chance.state, original,
                    "{} taken over at tick {tick}",
                    golden.name
                );
                assert_eq!(
                    (chance.recorder.ticks(), chance.recorder.ranked()),
                    (tick, false)
                );
            }
            step(&mut original, &input);
            while replay.state().tick < original.tick {
                assert!(!replay.finished());
                replay.step();
            }
        }
        assert!(replay.finished());
        assert_eq!(replay.state(), &end);
    }
}

#[test]
fn the_ghost_of_a_mortal_run_stays_in_step_and_ends_cleanly() {
    for golden in Golden::mortal() {
        let Verdict::Trusted(best) = verdict_of(
            flight::read(&golden.flight().to_text()).expect("undamaged"),
            4096,
        ) else {
            panic!("{} is a flight of the rules alone", golden.name)
        };
        let mut ghost = Ghost::of(&best);
        let mut original = State::new(golden.seed);
        for (tick, input) in golden.inputs().enumerate() {
            assert_eq!(
                ghost.state(),
                Some(&original),
                "{} at tick {tick}",
                golden.name
            );
            step(&mut original, &input);
            ghost.step();
        }
        assert!(ghost.finished());
        // The live run outlives it: the ghost stays gone.
        (0..600).for_each(|_| ghost.step());
        assert_eq!(ghost.ticks_flown(), golden.frames.len());
        assert_eq!((ghost.state(), ghost.bird()), (None, None));
    }
}

#[test]
fn damaged_text_is_always_refused_and_never_a_panic() {
    let text = golden!("wild_mortal").flight().to_text();
    for cut in 0..text.len() {
        assert!(flight::read(&text[..cut]).is_err(), "cut to {cut} characters");
    }
    // Every character in turn becomes each of three others, then is left out,
    // then doubled.
    let mut dice = 0x2545_F491_u32;
    let mut roll = |limit: usize| {
        dice ^= dice << 13;
        dice ^= dice >> 17;
        dice ^= dice << 5;
        dice as usize % limit
    };
    let bytes = text.as_bytes();
    for place in 0..bytes.len() {
        for _ in 0..3 {
            let mut changed = bytes.to_vec();
            changed[place] = b' '
                + ((bytes[place] - b' ') as usize + 1 + roll(94)) as u8 % 95;
            let changed = String::from_utf8(changed).expect("still ASCII");
            assert!(
                flight::read(&changed).is_err(),
                "character {place} changed"
            );
        }
        let left_out = [&text[..place], &text[place + 1..]].concat();
        assert!(flight::read(&left_out).is_err(), "character {place} left out");
        let doubled = [&text[..=place], &text[place..]].concat();
        assert!(flight::read(&doubled).is_err(), "character {place} doubled");
    }
    for junk in [
        "",
        ".",
        ".......",
        "FLIGHT1",
        "FLIGHT1.......",
        "\u{1F426}",
        "FLIGHT1.1.1.0.1.R.\u{e9}.0",
    ] {
        assert!(flight::read(junk).is_err(), "{junk:?}");
    }
}
