//! Flies the recorded climb and writes what the world holds at chosen ticks,
//! as JSON, for the look-development mock frames. Read-only on the crate.
use std::fmt::Write as _;
use struthio::sim::state::{Kind, Life};
use struthio::sim::tower::{GOLD_RING, ISLANDS};
use struthio::sim::{Event, Input, State, step};

const CLIMB: &[u8] = include_bytes!("/home/user/Struthio/arcade/tests/golden/climb.frames");

fn camera(state: &State) -> i64 {
    let feet = (state.player.body.y.div_euclid(256) + 25) * 2;
    (feet - 220).clamp(-2352, 336)
}

fn json(state: &State) -> String {
    let mut s = String::new();
    let p = &state.player;
    let rules = state.rules();
    write!(
        s,
        "{{\"tick\":{},\"camera\":{},\"score\":{},\"lives\":{},\"round\":{},\"ring_mask\":{},\"kills\":{},\"gold_open\":{},",
        state.tick,
        camera(state),
        state.score,
        state.lives,
        state.climb.round,
        state.climb.ring_mask,
        state.climb.kills,
        state.climb.gold_open()
    )
    .unwrap();
    write!(
        s,
        "\"player\":{{\"x\":{},\"y\":{},\"vx\":{},\"vy\":{},\"facing\":{},\"wing\":{},\"flap_cooldown\":{},\"grounded\":{},\"invulnerable\":{}}},",
        p.body.x,
        p.body.y,
        p.body.vx,
        p.body.vy,
        p.facing,
        p.wing,
        p.flap_cooldown,
        p.grounded.is_some(),
        p.invulnerable
    )
    .unwrap();
    s.push_str("\"actors\":[");
    for (i, a) in state.actors.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        let kind = match a.kind {
            Kind::Rival => "RIVAL",
            Kind::Rider => "RIDER",
            Kind::Egg => "EGG",
        };
        write!(
            s,
            "{{\"id\":{},\"kind\":\"{}\",\"class\":\"{}\",\"life\":\"{}\",\"tier\":{},\"x\":{},\"y\":{},\"vx\":{},\"vy\":{},\"facing\":{},\"timer\":{},\"phase\":{}}}",
            a.id,
            kind,
            a.class.name(),
            a.life.name(),
            a.tier,
            a.body.x,
            a.body.y,
            a.body.vx,
            a.body.vy,
            a.facing,
            a.timer,
            a.phase
        )
        .unwrap();
    }
    s.push_str("],\"platforms\":[");
    for (i, (island, platform)) in ISLANDS.iter().zip(&state.platforms).enumerate() {
        if i > 0 {
            s.push(',');
        }
        let [x, y, w, h] = platform.rect;
        write!(s, "{{\"id\":\"{}\",\"x\":{x},\"y\":{y},\"w\":{w},\"h\":{h},\"look\":{},\"mirror\":{}}}", island.id, island.look, island.mirror).unwrap();
    }
    s.push_str("],\"rings\":[");
    for (i, [x, y]) in rules.rings.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        write!(s, "[{x},{y}]").unwrap();
    }
    write!(s, "],\"gold_ring\":[{},{}]}}", GOLD_RING[0], GOLD_RING[1]).unwrap();
    s
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().map(String::as_str).unwrap_or("scan");
    let mut state = State::new(11);
    match mode {
        "scan" => {
            // Every event worth a frame, and a summary every 30 ticks.
            for (i, &byte) in CLIMB.iter().enumerate() {
                state.lives = state.lives.max(3);
                state.player.invulnerable = state.player.invulnerable.max(2);
                let events = step(&mut state, &Input::from_byte(byte));
                for e in &events {
                    match e {
                        Event::JoustClash { .. }
                        | Event::JoustWin { .. }
                        | Event::Ring { .. }
                        | Event::GoldRingOpen { .. }
                        | Event::GoldRing
                        | Event::EggTaken { .. }
                        | Event::RoundClear { .. }
                        | Event::RoundStart { .. }
                        | Event::LavaContact
                        | Event::LavaRescue
                        | Event::PlayerDeath(_)
                        | Event::Hatch { .. } => println!("{} E {:?}", i + 1, e),
                        _ => {}
                    }
                }
                if (i + 1) % 30 == 0 {
                    let cam = camera(&state);
                    let seen = |y: i64| {
                        let sy = (y.div_euclid(256) + 25) * 2 - cam;
                        (-20..404).contains(&sy)
                    };
                    let mounted = state.actors.iter().filter(|a| a.life == Life::Mounted && seen(a.body.y)).count();
                    let eggs = state.actors.iter().filter(|a| matches!(a.life, Life::Egg | Life::Hatching) && seen(a.body.y)).count();
                    println!(
                        "{} S cam={} round={} rings={:07b} mounted_seen={} eggs_seen={} actors={} px={} py={}",
                        i + 1,
                        cam,
                        state.climb.round,
                        state.climb.ring_mask,
                        mounted,
                        eggs,
                        state.actors.len(),
                        state.player.body.x / 256,
                        state.player.body.y / 256
                    );
                }
            }
        }
        _ => {
            // dump <tick> [<tick> ...]: one JSON line per tick.
            let mut wanted: Vec<usize> = args.iter().skip(1).filter_map(|t| t.parse().ok()).collect();
            wanted.sort_unstable();
            let last = wanted.last().copied().unwrap_or(0);
            for (i, &byte) in CLIMB.iter().enumerate().take(last) {
                state.lives = state.lives.max(3);
                state.player.invulnerable = state.player.invulnerable.max(2);
                step(&mut state, &Input::from_byte(byte));
                if wanted.contains(&(i + 1)) {
                    println!("{}", json(&state));
                }
            }
        }
    }
}
