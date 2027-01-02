//! The joust: rising straight up always wins a contact; otherwise the higher
//! lance wins, with a band where lances only clash and a little grace for
//! the player. First a contact of each sort, then the same contact over a
//! whole grid of speeds and heights, which must end as it did in the old game
//! (`golden/joust.txt`).
use struthio::sim::state::{Actor, Body, Class, Kind, Life, Manner};
use struthio::sim::{Event, Input, State, step};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Outcome {
    Win,
    Lose,
    Clash,
    /// The two never touched.
    Nothing,
}

/// The player at (120, 100) px moving at `vx`, `vy` subpixels a tick meets
/// rivals so many pixels higher, climbing or falling as fast.
fn meet(vx: i64, vy: i64, rivals_above_px: &[i64]) -> Vec<Event> {
    let mut state = State::new(9);
    for _ in 0..5 {
        step(&mut state, &Input::default());
    }
    state.player.body = Body { x: 120 * 256, y: 100 * 256, vx, vy };
    state.player.grounded = None;
    state.player.invulnerable = 0;
    let rival = |(number, above): (usize, &i64)| Actor {
        id: 99 + number as i64,
        kind: Kind::Rival,
        class: Class::Hunter,
        manner: Manner::Chaser,
        tier: 1,
        life: Life::Mounted,
        body: Body { x: 120 * 256, y: (100 - above) * 256, vx: 0, vy },
        facing: -1,
        plan: struthio::sim::rivals::Plan::default(),
        timer: 0,
        rng_draws: 0,
        awarded: Some(false),
    };
    state.actors = rivals_above_px.iter().enumerate().map(rival).collect();
    step(&mut state, &Input::default())
}

fn contact(vx: i64, vy: i64, rival_above_px: i64) -> Outcome {
    let events = meet(vx, vy, &[rival_above_px]);
    let saw = |wanted: fn(&Event) -> bool| events.iter().any(wanted);
    if saw(|event| matches!(event, Event::JoustWin { .. })) {
        Outcome::Win
    } else if saw(|event| matches!(event, Event::PlayerDeath { .. })) {
        Outcome::Lose
    } else if saw(|event| matches!(event, Event::JoustClash { .. })) {
        Outcome::Clash
    } else {
        Outcome::Nothing
    }
}

#[test]
fn rising_straight_up_beats_a_rival_six_pixels_higher() {
    assert_eq!(contact(0, -400, 6), Outcome::Win);
}

#[test]
fn rising_straight_up_beats_a_rival_nine_pixels_higher_with_the_boxes_just_touching()
 {
    assert_eq!(contact(0, -400, 9), Outcome::Win);
}

#[test]
fn rising_straight_up_beats_everybody_it_meets_in_one_tick() {
    for first in -9..=9 {
        for second in -9..=9 {
            let events = meet(0, -400, &[first, second]);
            let wins = events
                .iter()
                .filter(|event| matches!(event, Event::JoustWin { .. }));
            assert_eq!(wins.count(), 2, "{first} and {second} px higher");
        }
    }
}

#[test]
fn rising_at_an_angle_still_loses_to_a_higher_rival() {
    assert_eq!(contact(300, -400, 6), Outcome::Lose);
}

#[test]
fn falling_straight_down_still_loses_to_a_higher_rival() {
    assert_eq!(contact(0, 200, 6), Outcome::Lose);
}

#[test]
fn the_higher_lance_still_wins_normally() {
    assert_eq!(contact(300, 200, -6), Outcome::Win);
}

#[test]
fn every_contact_ends_as_the_old_rules_ended_it() {
    let mut contacts = 0;
    for row in include_str!("golden/joust.txt").lines() {
        let mut words = row.split(' ');
        let mut number = || {
            words
                .next()
                .and_then(|word| word.parse::<i64>().ok())
                .expect("a row opens with two speeds")
        };
        let (vx, vy) = (number(), number());
        let outcomes = words.next().expect("and then has its outcomes");
        for (rival_above_px, letter) in (-12..).zip(outcomes.chars()) {
            let expected = match letter {
                'W' => Outcome::Win,
                'L' => Outcome::Lose,
                'C' => Outcome::Clash,
                _ => Outcome::Nothing,
            };
            assert_eq!(
                contact(vx, vy, rival_above_px),
                expected,
                "at {vx}, {vy}, the rival {rival_above_px} px higher"
            );
            contacts += 1;
        }
    }
    assert_eq!(contacts, 9 * 6 * 25, "the whole grid is on record");
}
