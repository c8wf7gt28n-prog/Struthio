//! Look-development helper: flies a recorded run and prints what is where.
//!
//!     dump events <run>            every notable event with its tick
//!     dump state <run> <tick>...   the world at those ticks, as JSON lines
use struthio::sim::state::{Kind, Life};
use struthio::sim::tower::{ISLANDS, RING_SETS, GOLD_RING};
use struthio::sim::{Event, Input, State, step};

const CAMERA_BOTTOM: i64 = 336;
const CAMERA_TOP: i64 = -7 * 336;
const DEAD_ZONE: [i64; 2] = [150, 290];
const KEEP: [i64; 2] = [40, 376];
const SUMMIT_HOLD: i64 = 330;
const SHIMMER: i64 = 150;

/// The old game's tower camera (src/render/camera.mjs), tick for tick.
struct Camera {
    top: Option<f64>,
}
impl Camera {
    fn resolve(&mut self, s: &State, elapsed: i64) -> i64 {
        let feet = (s.player.body.y.div_euclid(256) + 25) * 2;
        let target = (feet - (DEAD_ZONE[0] + DEAD_ZONE[1]) / 2).clamp(CAMERA_TOP, CAMERA_BOTTOM);
        let hidden = s.player.invulnerable > SHIMMER;
        let mut top = self.top.unwrap_or(target as f64);
        let mut desired = top;
        if hidden {
            desired = target as f64;
        } else if (feet as f64) - desired < DEAD_ZONE[0] as f64 {
            desired = (feet - DEAD_ZONE[0]) as f64;
        } else if (feet as f64) - desired > DEAD_ZONE[1] as f64 {
            desired = (feet - DEAD_ZONE[1]) as f64;
        }
        if !hidden && feet - CAMERA_TOP < SUMMIT_HOLD {
            desired = CAMERA_TOP as f64;
        }
        desired = desired.clamp(CAMERA_TOP as f64, CAMERA_BOTTOM as f64);
        for _ in 0..elapsed {
            let delta = desired - top;
            if delta == 0.0 {
                break;
            }
            let step = (delta.abs() * 0.16).ceil().clamp(2.0, 40.0);
            top += delta.signum() * delta.abs().min(step);
        }
        if !hidden {
            top = top.clamp((feet - KEEP[1]) as f64, (feet - KEEP[0]) as f64);
        }
        top = top.clamp(CAMERA_TOP as f64, CAMERA_BOTTOM as f64);
        self.top = Some(top);
        top.round() as i64
    }
}

fn frames(run: &str) -> (&'static [u8], u32, bool) {
    match run {
        "climb" => (include_bytes!("/home/user/Struthio/arcade/tests/golden/climb.frames"), 11, true),
        "mortal" => (include_bytes!("/home/user/Struthio/arcade/tests/golden/mortal.frames"), 0, false),
        "wild" => (include_bytes!("/home/user/Struthio/arcade/tests/golden/wild.frames"), 0, true),
        "wild_mortal" => (include_bytes!("/home/user/Struthio/arcade/tests/golden/wild_mortal.frames"), 0, false),
        _ => panic!("no such run"),
    }
}

fn chain_head(run: &str) -> (u32, bool) {
    let text = std::fs::read_to_string(format!("/home/user/Struthio/arcade/tests/golden/{run}.chain")).unwrap();
    let mut lines = text.lines();
    let mut number = || lines.next().unwrap().split(' ').next_back().unwrap().parse::<u32>().unwrap();
    (number(), number() == 1)
}

fn state_json(s: &State, camera: i64) -> String {
    let mut out = String::new();
    out += &format!(
        "{{\"tick\":{},\"camera\":{},\"score\":{},\"lives\":{},\"round\":{},\"ring_mask\":{},\"kills\":{},\"gold_open\":{},",
        s.tick,
        camera,
        s.score,
        s.lives,
        s.climb.round,
        s.climb.ring_mask,
        s.climb.kills,
        s.climb.gold_open()
    );
    let p = &s.player;
    out += &format!(
        "\"player\":{{\"x\":{},\"y\":{},\"vx\":{},\"vy\":{},\"facing\":{},\"wing\":{},\"grounded\":{},\"invulnerable\":{},\"flap_cooldown\":{}}},",
        p.body.x,
        p.body.y,
        p.body.vx,
        p.body.vy,
        p.facing,
        p.wing,
        p.grounded.map_or(-1, |g| g as i64),
        p.invulnerable,
        p.flap_cooldown
    );
    out += "\"actors\":[";
    for (i, a) in s.actors.iter().enumerate() {
        if i > 0 {
            out += ",";
        }
        let kind = match a.kind {
            Kind::Rival => "RIVAL",
            Kind::Rider => "RIDER",
            Kind::Egg => "EGG",
        };
        let life = match a.life {
            Life::Spawning => "SPAWNING",
            Life::Mounted => "MOUNTED",
            Life::Dismounted => "DISMOUNTED",
            Life::Egg => "EGG",
            Life::Hatching => "HATCHING",
            Life::Remounting => "REMOUNTING",
        };
        out += &format!(
            "{{\"id\":{},\"kind\":\"{}\",\"class\":\"{}\",\"life\":\"{}\",\"x\":{},\"y\":{},\"vx\":{},\"vy\":{},\"facing\":{},\"timer\":{},\"tier\":{},\"phase\":{}}}",
            a.id,
            kind,
            a.class.name(),
            life,
            a.body.x,
            a.body.y,
            a.body.vx,
            a.body.vy,
            a.facing,
            a.timer,
            a.tier,
            a.phase
        );
    }
    out += "],\"platforms\":[";
    for (i, (island, platform)) in ISLANDS.iter().zip(&s.platforms).enumerate() {
        if i > 0 {
            out += ",";
        }
        let [x, y, w, h] = platform.rect;
        out += &format!(
            "{{\"id\":\"{}\",\"x\":{},\"y\":{},\"w\":{},\"h\":{},\"look\":{},\"mirror\":{},\"rest\":[{},{},{},{}]}}",
            island.id, x, y, w, h, island.look, island.mirror, island.rect[0], island.rect[1], island.rect[2], island.rect[3]
        );
    }
    out += "],\"rings\":[";
    let rings = &RING_SETS[((s.climb.round.max(1) - 1) as usize) % RING_SETS.len()];
    for (i, r) in rings.iter().enumerate() {
        if i > 0 {
            out += ",";
        }
        out += &format!("{{\"order\":{},\"x\":{},\"y\":{},\"taken\":{}}}", i + 1, r[0], r[1], s.climb.ring_mask >> i & 1 == 1);
    }
    out += &format!("],\"gold_ring\":[{},{}]}}", GOLD_RING[0], GOLD_RING[1]);
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().map(String::as_str).unwrap_or("events");
    let run = args.get(1).map(String::as_str).unwrap_or("climb");
    let (bytes, _, _) = frames(run);
    let (seed, shielded) = chain_head(run);
    let wanted: Vec<i64> = args.iter().skip(2).filter_map(|t| t.parse().ok()).collect();
    let last = wanted.iter().copied().max().unwrap_or(bytes.len() as i64);
    let mut state = State::new(seed);
    let mut camera = Camera { top: None };
    let mut prev_tick: Option<i64> = None;
    for &byte in bytes.iter().take(last as usize) {
        if shielded {
            state.lives = state.lives.max(3);
            state.player.invulnerable = state.player.invulnerable.max(2);
        }
        let events = step(&mut state, &Input::from_byte(byte));
        // The old page drew once a tick: the camera sees every tick.
        let elapsed = prev_tick.map_or(0, |t| (state.tick - t).clamp(0, 5));
        prev_tick = Some(state.tick);
        let top = camera.resolve(&state, elapsed);
        if mode == "events" {
            for e in &events {
                let text = match e {
                    Event::Flap(_) | Event::FlapChord | Event::Checkpoint(_) | Event::Check { .. } => continue,
                    other => format!("{other:?}"),
                };
                println!(
                    "{} cam {} player {} {} | {}",
                    state.tick,
                    top,
                    state.player.body.x / 256,
                    state.player.body.y / 256,
                    text
                );
            }
        } else if wanted.contains(&state.tick) {
            println!("{}", state_json(&state, top));
        }
    }
}
