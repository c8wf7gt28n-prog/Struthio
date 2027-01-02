//! The same hands fly the same flights. `golden/input/flights.txt` holds
//! streams of touches, keys and pad readings, one flight for each rule and
//! four long random ones, with what the controls made of them on every tick.
//! Here they are all flown again, and the controls must answer the same.
//!
//! After a deliberate change, `STRUTHIO_BLESS=1 cargo test --test
//! input_oracle` writes the answers afresh. What has changed in the file is
//! then what the change does to a player's hands.
use struthio::host::{Phase, Signal, Tool};
use struthio::input::{Bird, Controls, Device, Mode, Move, WingPads};
use struthio::sim::state::Side;

const FLIGHTS: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/input/flights.txt");

fn number<T: std::str::FromStr>(word: &str) -> T {
    word.parse().unwrap_or_else(|_| panic!("{word:?} is not a number"))
}

/// One flight: the controls, and the time on the host's clock.
struct Flight {
    controls: Controls,
    now_ms: f64,
}

impl Flight {
    fn new() -> Flight {
        Flight { controls: Controls::new(Device::Touch), now_ms: 0.0 }
    }

    /// Does what a line says. A tick is answered with a line of its own.
    fn read(&mut self, line: &str) -> Option<String> {
        let words: Vec<&str> = line.split(' ').collect();
        match words[..] {
            ["at", ms] => self.now_ms = number(ms),
            ["mode", "fly"] => self.controls.set_mode(Mode::Flying),
            ["mode", "menu"] => self.controls.set_mode(Mode::Menu),
            ["letgo"] => self.controls.let_go(),
            ["pads", lx, ly, lw, lh, rx, ry, rw, rh, bx, by, bw, bh] => {
                self.controls.set_wing_pads(WingPads {
                    left: [lx, ly, lw, lh].map(number),
                    right: [rx, ry, rw, rh].map(number),
                    both: [bx, by, bw, bh].map(number),
                });
            }
            ["tick", can_flap, facing] => {
                return Some(self.tick(can_flap == "1", facing));
            }
            _ => self.controls.hear(&signal(&words), self.now_ms),
        }
        None
    }

    /// The input of a tick as its byte, the wings that are lit, and the moves.
    fn tick(&mut self, can_flap: bool, facing: &str) -> String {
        let facing = if facing == "L" { Side::Left } else { Side::Right };
        let input = self.controls.tick(Bird { can_flap, facing });
        let lit = |side, letter| {
            if self.controls.wing_held(side) { letter } else { '-' }
        };
        let (left, right) = (lit(Side::Left, 'L'), lit(Side::Right, 'R'));
        let moves = self.controls.moves().into_iter().map(written);
        let moves: Vec<String> = moves.collect();
        let moves =
            if moves.is_empty() { "-".to_string() } else { moves.join(",") };
        format!("= {:02x} {left}{right} {moves}", input.to_byte())
    }
}

/// The signal that a line is.
fn signal(words: &[&str]) -> Signal {
    match *words {
        ["ptr", id, phase, x, y] => Signal::Pointer {
            id: number(id),
            phase: match phase {
                "down" => Phase::Down,
                "move" => Phase::Move,
                "up" => Phase::Up,
                _ => Phase::Cancel,
            },
            tool: Tool::Finger,
            x: number(x),
            y: number(y),
        },
        ["key", code, phase] => Signal::Key {
            code: code.into(),
            down: phase != "up",
            repeat: phase == "repeat",
        },
        ["pad", index, standard, buttons, axes] => Signal::Pad {
            index: number(index),
            standard: standard == "1",
            buttons: u32::from_str_radix(buttons, 16)
                .expect("buttons are written in hex"),
            axes: axes
                .split(',')
                .filter(|axis| *axis != "-")
                .map(number)
                .collect(),
        },
        ["gone", index] => Signal::PadGone { index: number(index) },
        ["blur"] => Signal::Focus(false),
        _ => panic!("nothing is called {words:?}"),
    }
}

fn written(made: Move) -> String {
    match made {
        Move::Up => "U".into(),
        Move::Down => "D".into(),
        Move::Left => "L".into(),
        Move::Right => "R".into(),
        Move::Accept => "A".into(),
        Move::Pause => "P".into(),
        Move::Back => "B".into(),
        Move::Tap { x, y } => format!("T{x}:{y}"),
    }
}

/// Every flight of a recording, flown again. Each ends with its hands empty.
fn flown_again(recording: &str) -> String {
    let (mut again, mut flight) = (String::new(), Flight::new());
    let land = |flight: &mut Flight, before: &str| {
        let held = [Side::Left, Side::Right]
            .map(|side| flight.controls.wing_held(side));
        assert_eq!(held, [false; 2], "a wing is still down before {before:?}");
        *flight = Flight::new();
    };
    for line in recording.lines().filter(|line| !line.starts_with("= ")) {
        again += &format!("{line}\n");
        if line.starts_with("flight ") {
            land(&mut flight, line);
        } else if let Some(answer) = flight.read(line) {
            again += &format!("{answer}\n");
        }
    }
    land(&mut flight, "the end");
    again
}

#[test]
fn the_same_hands_fly_the_same_flights() {
    let recorded = std::fs::read_to_string(FLIGHTS).expect("the recording");
    let again = flown_again(&recorded);
    if std::env::var_os("STRUTHIO_BLESS").is_some() {
        std::fs::write(FLIGHTS, &again).expect("the recording is ours");
        return;
    }
    let mut flight = "";
    for (number, (now, then)) in again.lines().zip(recorded.lines()).enumerate()
    {
        if let Some(name) = then.strip_prefix("flight ") {
            flight = name;
        }
        assert_eq!(now, then, "{flight}, line {}", number + 1);
    }
    assert_eq!(again.len(), recorded.len());
}
