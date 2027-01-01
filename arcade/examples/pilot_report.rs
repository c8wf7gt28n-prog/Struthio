//! How each skill of pilot fares: a few seeds flown at every skill until the
//! game is over or the time is up, to choose the attract mode's pilot by.
//!
//!     cargo run --release --example pilot_report
use struthio::pilot::{Pilot, Skill};
use struthio::sim::state::Shell;
use struthio::sim::{Event, State, step};

const SEEDS: [u32; 6] = [3, 11, 77, 202, 1986, 3003];
/// No flight is watched for longer than this: twenty minutes.
const LONGEST_FLIGHT_TICKS: i64 = 20 * 60 * 60;
const TICKS_A_SECOND: f64 = 60.0;
const TICKS_A_MINUTE: f64 = 3600.0;

/// How one flight went.
struct Flight {
    minutes: f64,
    over: bool,
    round: i64,
    score: i64,
    deaths: i64,
    unseated: usize,
    rings: usize,
    eggs: usize,
    /// How busy its hands were: a person manages a few of each a second.
    stick_moves_a_second: f64,
    beats_a_second: f64,
}

fn fly(skill: Skill, seed: u32) -> Flight {
    let mut state = State::new(seed);
    let mut pilot = Pilot::new(skill, seed);
    let (mut unseated, mut rings, mut eggs) = (0, 0, 0);
    let (mut stick, mut stick_moves, mut beats) = ((false, false), 0, 0);
    while state.shell == Shell::Play && state.tick < LONGEST_FLIGHT_TICKS {
        let input = pilot.fly(&state);
        stick_moves += usize::from((input.left, input.right) != stick);
        beats += usize::from(input.flap.is_some());
        stick = (input.left, input.right);
        let events = step(&mut state, &input);
        let count = |wanted: fn(&Event) -> bool| {
            events.iter().filter(|event| wanted(event)).count()
        };
        unseated += count(|event| matches!(event, Event::JoustWin { .. }));
        rings += count(|event| {
            matches!(event, Event::Ring { .. } | Event::GoldRing)
        });
        eggs += count(|event| matches!(event, Event::EggTaken { .. }));
    }
    let seconds = state.tick as f64 / TICKS_A_SECOND;
    Flight {
        minutes: state.tick as f64 / TICKS_A_MINUTE,
        over: state.shell == Shell::GameOver,
        round: state.climb.round,
        score: state.score,
        deaths: state.deaths,
        unseated,
        rings,
        eggs,
        stick_moves_a_second: stick_moves as f64 / seconds,
        beats_a_second: beats as f64 / seconds,
    }
}

fn main() {
    println!(
        "skill    seed  minutes  ended      round    score  deaths  unseated  rings  eggs  stick/s  beats/s"
    );
    for skill in Skill::ALL {
        for seed in SEEDS {
            let flight = fly(skill, seed);
            let ended = if flight.over { "game over" } else { "time up" };
            println!(
                "{:<8} {:>4}  {:>7.1}  {:<9}  {:>5}  {:>7}  {:>6}  {:>8}  {:>5}  {:>4}  {:>7.1}  {:>7.1}",
                format!("{skill:?}"),
                seed,
                flight.minutes,
                ended,
                flight.round,
                flight.score,
                flight.deaths,
                flight.unseated,
                flight.rings,
                flight.eggs,
                flight.stick_moves_a_second,
                flight.beats_a_second
            );
        }
    }
}
