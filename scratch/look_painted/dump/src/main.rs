//! A copy of first_light, changed: flies a recorded flight and writes what the
//! world holds (not a picture) as JSON, so the look can be composed elsewhere.
//!
//!     look_dump events <flight>            every event with its tick
//!     look_dump state <flight> <tick>...   the state after each tick
use struthio::sim::state::{Kind, Life};
use struthio::sim::tower::ISLANDS;
use struthio::sim::{Input, State, step};

const GOLDEN: &str = "/home/user/Struthio/arcade/tests/golden";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().map(String::as_str).unwrap_or("events");
    let flight = args.get(1).map(String::as_str).unwrap_or("climb");
    let frames = std::fs::read(format!("{GOLDEN}/{flight}.frames")).expect("the flight");
    let chain = std::fs::read_to_string(format!("{GOLDEN}/{flight}.chain")).expect("the chain");
    let mut lines = chain.lines();
    let mut number = || lines.next().unwrap().split(' ').next_back().unwrap().parse::<u32>().unwrap();
    let (seed, shielded) = (number(), number() == 1);
    let wanted: Vec<usize> = args.iter().skip(2).filter_map(|t| t.parse().ok()).collect();

    let mut state = State::new(seed);
    if mode == "state" && wanted.contains(&0) {
        println!("{}", describe(&state));
    }
    for (i, &byte) in frames.iter().enumerate() {
        if shielded {
            state.lives = state.lives.max(3);
            state.player.invulnerable = state.player.invulnerable.max(2);
        }
        let events = step(&mut state, &Input::from_byte(byte));
        let tick = i + 1;
        if mode == "events" {
            for event in &events {
                let text = format!("{event:?}");
                if text.starts_with("Flap") { continue; }
                let feet = (state.player.body.y.div_euclid(256) + 25) * 2;
                println!("{tick} {} y={} top={} round={} mask={} actors={}", text, state.player.body.y.div_euclid(256), (feet - 220).clamp(-2352, 336), state.climb.round, state.climb.ring_mask, state.actors.len());
            }
        } else if mode == "scan" {
            let feet = (state.player.body.y.div_euclid(256) + 25) * 2;
            let top = (feet - 220).clamp(-2352, 336);
            let mut seen = String::new();
            let mut count = 0;
            for a in &state.actors {
                let sy = ((a.body.y.div_euclid(256) + 25) * 2 - top) * 3;
                if sy > 60 && sy < 1100 {
                    count += 1;
                    seen.push_str(&format!(" {}:{:?}:{:?}@{},{}", a.id, a.class, a.life, a.body.x.div_euclid(256) * 3, sy));
                }
            }
            if count >= 2 && tick % 5 == 0 {
                println!("{tick} top={top} p=({},{}) inv={} n={count}{seen}", state.player.body.x.div_euclid(256) * 3, (feet - top) * 3, state.player.invulnerable);
            }
        } else if wanted.contains(&tick) {
            println!("{}", describe(&state));
        }
    }
}

fn describe(state: &State) -> String {
    let feet = (state.player.body.y.div_euclid(256) + 25) * 2;
    let top = (feet - 220).clamp(-2352, 336);
    let mut out = String::new();
    out.push_str(&format!(
        "{{\"tick\":{},\"top\":{},\"score\":{},\"lives\":{},\"round\":{},\"ring_mask\":{},\"kills\":{},\"gold_open\":{},",
        state.tick, top, state.score, state.lives, state.climb.round, state.climb.ring_mask, state.climb.kills, state.climb.gold_open()
    ));
    let p = &state.player;
    out.push_str(&format!(
        "\"player\":{{\"x\":{},\"y\":{},\"vx\":{},\"vy\":{},\"facing\":{},\"wing\":{},\"grounded\":{},\"cooldown\":{},\"invulnerable\":{}}},",
        p.body.x, p.body.y, p.body.vx, p.body.vy, p.facing, p.wing, p.grounded.map_or(-1, |i| i as i64), p.flap_cooldown, p.invulnerable
    ));
    out.push_str("\"actors\":[");
    for (i, a) in state.actors.iter().enumerate() {
        if i > 0 { out.push(','); }
        let kind = match a.kind { Kind::Rival => "RIVAL", Kind::Rider => "RIDER", Kind::Egg => "EGG" };
        let life = match a.life {
            Life::Spawning => "SPAWNING", Life::Mounted => "MOUNTED", Life::Dismounted => "DISMOUNTED",
            Life::Egg => "EGG", Life::Hatching => "HATCHING", Life::Remounting => "REMOUNTING",
        };
        out.push_str(&format!(
            "{{\"id\":{},\"kind\":\"{}\",\"class\":\"{}\",\"life\":\"{}\",\"tier\":{},\"x\":{},\"y\":{},\"vx\":{},\"vy\":{},\"facing\":{},\"timer\":{}}}",
            a.id, kind, a.class.name(), life, a.tier, a.body.x, a.body.y, a.body.vx, a.body.vy, a.facing, a.timer
        ));
    }
    out.push_str("],\"islands\":[");
    for (i, (island, platform)) in ISLANDS.iter().zip(&state.platforms).enumerate() {
        if i > 0 { out.push(','); }
        let [x, y, w, h] = platform.rect;
        out.push_str(&format!(
            "{{\"id\":\"{}\",\"look\":{},\"mirror\":{},\"x\":{},\"y\":{},\"w\":{},\"h\":{}}}",
            island.id, island.look, island.mirror, x, y, w, h
        ));
    }
    out.push_str("]}");
    out
}
