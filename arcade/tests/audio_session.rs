//! The director through whole runs of the real rules: a rider flown by dice
//! for ten minutes, every tick heard, and everything the host is asked for
//! checked.
use struthio::audio::{Director, Instrument, Moment, Sound};
use struthio::host::Request;
use struthio::sim::state::{Flap, Shell};
use struthio::sim::{Input, State, step};

const TICK_MS: f64 = 1000.0 / 60.0;
const TEN_MINUTES_TICKS: u32 = 10 * 60 * 60;
/// The old mixer's cap on notes ringing at once.
const MOST_RINGING: usize = 32;

/// A rider that flaps often and leans one way for a while, then the other.
fn dice_input(dice: &mut u32, tick: u32) -> Input {
    *dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    let leaning_left = (tick / 97).is_multiple_of(2);
    let flap = (*dice >> 24 < 70).then_some(Flap::Straight);
    Input { left: leaning_left, right: !leaning_left, flap, ..Input::default() }
}

/// Every request of ten minutes of play, with the time it was made at.
fn ten_minutes(seed: u32) -> Vec<(f64, Request)> {
    let mut director = Director::new(&Instrument::build());
    let mut state = State::new(seed);
    let mut dice = seed;
    let mut heard = Vec::new();
    director.moment(Moment::RunStart);
    for tick in 0..TEN_MINUTES_TICKS {
        let now_ms = f64::from(tick) * TICK_MS;
        director.clock(now_ms);
        director.music_at(now_ms % 160_000.0);
        let events = step(&mut state, &dice_input(&mut dice, tick));
        director.hear(&events, &state);
        if state.shell == Shell::GameOver {
            director.moment(Moment::GameOver);
            state = State::new(seed + tick);
            director.moment(Moment::RunStart);
        }
        heard.extend(
            director.requests().into_iter().map(|request| (now_ms, request)),
        );
    }
    heard
}

#[test]
fn ten_minutes_of_play_ask_only_for_what_a_host_can_do() {
    let heard = ten_minutes(11);
    let mut plays = 0;
    for (_, request) in &heard {
        match request {
            Request::Play { sound, gain, pan, pitch } => {
                plays += 1;
                assert!(usize::from(*sound) < Sound::ALL.len());
                assert!(*gain > 0.0 && *gain <= 1.0, "a gain of {gain}");
                assert!((-1.0..=1.0).contains(pan), "a pan of {pan}");
                assert!((0.5..=2.0).contains(pitch), "a pitch of {pitch}");
            }
            Request::Music(music) => {
                assert!(
                    (0.0..=1.0).contains(&music.gain),
                    "a music gain of {}",
                    music.gain
                );
                assert!(
                    (0.0..=1.0).contains(&music.brightness),
                    "a brightness of {}",
                    music.brightness
                );
            }
            other => panic!("the director asked for {other:?}"),
        }
    }
    assert!(plays > 500, "only {plays} sounds in ten minutes");
}

#[test]
fn ten_minutes_of_play_never_fill_the_stage() {
    let instrument = Instrument::build();
    let mut ringing: Vec<f64> = Vec::new();
    let mut flaps_begun_ms: Vec<f64> = Vec::new();
    for (now_ms, request) in ten_minutes(23) {
        let Request::Play { sound, pitch, .. } = request else { continue };
        let sound = Sound::ALL[usize::from(sound)];
        ringing.retain(|until_ms| *until_ms > now_ms);
        ringing.push(now_ms + instrument.length_ms(sound) / f64::from(pitch));
        assert!(
            ringing.len() <= MOST_RINGING,
            "{} sounds ringing at {now_ms} ms",
            ringing.len()
        );
        if sound == Sound::Flap {
            flaps_begun_ms.push(now_ms);
        }
    }
    assert!(flaps_begun_ms.len() > 100);
    assert!(
        flaps_begun_ms.windows(2).all(|pair| pair[1] - pair[0] >= 85.0),
        "two flaps too close together"
    );
}

#[test]
fn the_same_ten_minutes_sound_the_same_twice() {
    assert_eq!(ten_minutes(5), ten_minutes(5));
}
