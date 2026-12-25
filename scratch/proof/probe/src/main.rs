//! Replays JavaScript cases through the Rust rules and reports the first tick that differs.
//! usage: probe <cases file> [case id to dump]
//! A case is one line: id \t frames hex \t state json \t digest,digest,...
mod json;
use std::io::{BufRead, Write};
use struthio::sim::{Input, digest, step};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let file = std::fs::File::open(&args[1]).expect("cases file");
    let dump = args.get(2);
    let (mut same, mut differ, mut skipped, mut panicked) = (0, 0, 0, 0);
    let out = std::io::stdout();
    for line in std::io::BufReader::new(file).lines() {
        let line = line.unwrap();
        let mut parts = line.split('\t');
        let (id, frames, state_json, digests) =
            (parts.next().unwrap(), parts.next().unwrap(), parts.next().unwrap(), parts.next().unwrap());
        if dump.is_some_and(|d| d != id) {
            continue;
        }
        let frames: Vec<u8> = (0..frames.len() / 2).map(|i| u8::from_str_radix(&frames[2 * i..2 * i + 2], 16).unwrap()).collect();
        let parsed = json::Json::parse(state_json);
        let mut state = match json::state(&parsed) {
            Ok(state) => state,
            Err(why) => {
                skipped += 1;
                if dump.is_some() {
                    writeln!(out.lock(), "{id}: no Rust twin: {why}").unwrap();
                }
                continue;
            }
        };
        // The reader and the writer agree, or the comparison means nothing.
        let back = digest::state_json(&state);
        if back != state_json && parsed.at("tower").get("mercy").is_some() {
            writeln!(out.lock(), "{id}: READBACK differs").unwrap();
        }
        let expected: Vec<&str> = digests.split(',').collect();
        let result = std::panic::catch_unwind(move || {
            for (t, byte) in frames.iter().enumerate() {
                let events = step(&mut state, &Input::from_byte(*byte));
                let got = digest::tick_digest(&state, &events);
                if got != expected[t] {
                    let serial = state.event_serial - events.len() as i64 + 1;
                    let _ = serial;
                    return Some((t, format!("{:?}", events), digest::state_json(&state)));
                }
            }
            None
        });
        match result {
            Ok(None) => same += 1,
            Ok(Some((t, events, state))) => {
                differ += 1;
                writeln!(out.lock(), "{id}: differs at tick {t}").unwrap();
                if dump.is_some() {
                    writeln!(out.lock(), "EVENTS {events}\nSTATE {state}").unwrap();
                }
            }
            Err(_) => {
                panicked += 1;
                writeln!(out.lock(), "{id}: PANIC").unwrap();
            }
        }
    }
    writeln!(out.lock(), "same {same}, differ {differ}, panicked {panicked}, no twin {skipped}").unwrap();
}
