//! The controls must feel as they always did. `golden/input/flights.txt` holds
//! streams of touches, keys and pad readings, one flight for each rule and
//! four long random ones, with what the old game made of them on every tick.
//! Each test flies one flight through `Controls` and must hear the same.
//!
//! This game forgives two thumbs that do not keep time, and the old one did
//! not: so here they get no grace. What the grace does is in `two_thumbs.rs`.
use struthio::host::{Phase, Signal, Tool};
use struthio::input::{Bird, Controls, Device, Grace, Mode, Move, WingPads};
use struthio::sim::state::Side;

const FLIGHTS: &str = include_str!("golden/input/flights.txt");

/// The numbered lines of one flight.
fn flight(name: &str) -> impl Iterator<Item = (usize, &'static str)> {
    let title = format!("flight {name}");
    let lines =
        FLIGHTS.lines().enumerate().map(|(index, line)| (index + 1, line));
    let found = lines
        .skip_while(move |(_, line)| *line != title)
        .skip(1)
        .take_while(|(_, line)| !line.starts_with("flight "));
    let mut found = found.peekable();
    assert!(found.peek().is_some(), "no flight is called {name}");
    found
}

fn number<T: std::str::FromStr>(word: &str) -> T {
    word.parse().unwrap_or_else(|_| panic!("{word:?} is not a number"))
}

fn side(word: &str) -> Side {
    if word == "L" { Side::Left } else { Side::Right }
}

/// One tick of the controls, written the way the recordings write their
/// answers. Taps are left out: the old game had page buttons where the new one
/// has taps.
fn answer(controls: &mut Controls, can_flap: &str, facing: &str) -> String {
    let input =
        controls.tick(Bird { can_flap: can_flap == "1", facing: side(facing) });
    let lit =
        |side, letter| if controls.wing_held(side) { letter } else { '-' };
    let (left, right) = (lit(Side::Left, 'L'), lit(Side::Right, 'R'));
    let letter = |made: Move| match made {
        Move::Up => Some("U"),
        Move::Down => Some("D"),
        Move::Left => Some("L"),
        Move::Right => Some("R"),
        Move::Accept => Some("A"),
        Move::Pause => Some("P"),
        Move::Back => Some("B"),
        Move::Tap { .. } => None,
    };
    let moves: Vec<&str> =
        controls.moves().into_iter().filter_map(letter).collect();
    let moves =
        if moves.is_empty() { "-".to_string() } else { moves.join(",") };
    format!("= {:02x} {left}{right} {moves}", input.to_byte())
}

/// Flies a flight and checks every answer. Returns the controls as it leaves
/// them.
fn fly(name: &str) -> Controls {
    let mut controls = Controls::with_grace(Device::Touch, Grace::NONE);
    let mut now_ms = 0.0;
    let mut heard = None;
    for (line_number, line) in flight(name) {
        let words: Vec<&str> = line.split(' ').collect();
        match words[..] {
            ["at", ms] => now_ms = number(ms),
            ["pads", lx, ly, lw, lh, rx, ry, rw, rh] => {
                controls.set_wing_pads(WingPads::of(
                    [lx, ly, lw, lh].map(number),
                    [rx, ry, rw, rh].map(number),
                ));
            }
            ["ptr", id, phase, x, y] => {
                let phase = match phase {
                    "down" => Phase::Down,
                    "move" => Phase::Move,
                    "up" => Phase::Up,
                    _ => Phase::Cancel,
                };
                controls.hear(
                    &Signal::Pointer {
                        id: number(id),
                        phase,
                        tool: Tool::Finger,
                        x: number(x),
                        y: number(y),
                    },
                    now_ms,
                );
            }
            ["key", code, phase] => {
                controls.hear(
                    &Signal::Key {
                        code: code.into(),
                        down: phase != "up",
                        repeat: phase == "repeat",
                    },
                    now_ms,
                );
            }
            ["pad", index, standard, buttons, axes] => {
                let buttons = u32::from_str_radix(buttons, 16)
                    .expect("buttons are written in hex");
                let axes = axes
                    .split(',')
                    .filter(|axis| *axis != "-")
                    .map(number)
                    .collect();
                controls.hear(
                    &Signal::Pad {
                        index: number(index),
                        standard: standard == "1",
                        buttons,
                        axes,
                    },
                    now_ms,
                );
            }
            ["gone", index] => {
                controls.hear(&Signal::PadGone { index: number(index) }, now_ms)
            }
            ["mode", mode] => controls.set_mode(if mode == "fly" {
                Mode::Flying
            } else {
                Mode::Menu
            }),
            ["letgo"] => controls.let_go(),
            ["blur"] => controls.hear(&Signal::Focus(false), now_ms),
            ["tick", can_flap, facing] => {
                heard = Some(answer(&mut controls, can_flap, facing))
            }
            ["=", ..] => assert_eq!(
                heard.take().as_deref(),
                Some(line),
                "{name}, line {line_number} of flights.txt"
            ),
            _ => panic!(
                "line {line_number} of flights.txt cannot be read: {line:?}"
            ),
        }
    }
    controls
}

/// One test for each flight, and one more that no flight in the file is left
/// unflown.
macro_rules! flights {
    ($($name:ident)+) => {
        $(
            #[test]
            fn $name() {
                let controls = fly(stringify!($name));
                assert!(!controls.wing_held(Side::Left) && !controls.wing_held(Side::Right), "a wing is still down");
            }
        )+

        #[test]
        fn every_flight_on_record_is_flown() {
            let recorded: Vec<&str> = FLIGHTS.lines().filter_map(|line| line.strip_prefix("flight ")).collect();
            assert_eq!(recorded, [$(stringify!($name)),+]);
        }
    };
}

flights! {
    chords_inside_the_window
    chords_outside_the_window
    a_second_wing_after_the_first_has_flown
    the_queue_holds_four_flaps
    a_flap_the_bird_cannot_take_expires
    every_dart_cone
    a_dart_needs_a_tenth_of_the_pad
    a_flick_that_lifts_early_still_darts_and_a_finger_darts_once
    sliding_from_one_wing_to_the_other
    which_wing_a_touch_means
    a_mode_change_lets_go_of_everything
    the_bird_dies_under_a_finger
    the_game_is_hidden
    the_both_wings_keys
    the_meta_key_clears_held_keys
    the_keyboard_dart
    a_pad_axis_that_never_centred
    pad_hats_buttons_and_start
    a_pad_button_held_into_a_menu_and_out
    wings_on_a_menu
    the_pads_move_under_a_finger
    wild_1
    wild_2
    wild_3
    wild_4
}
