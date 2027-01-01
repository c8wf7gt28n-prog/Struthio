//! A tick's fingerprint: SHA-256 over canonical JSON (keys sorted, integers
//! only). Two runs with the same digests are the same run.
use super::event::{Event, Value};
use super::state::{State, VERSION};
use super::tower::{ISLANDS, Motion};
use std::fmt::Write;

/// The state as canonical JSON. This is also what a save holds.
pub fn state_json(s: &State) -> String {
    let mut o = String::with_capacity(8192);
    write_state(&mut o, s).expect("writing to a string");
    o
}

/// The digest of a tick: its events, and the state it left.
pub fn tick_digest(s: &State, events: &[Event]) -> String {
    let first_serial = s.event_serial - events.len() as i64 + 1;
    let events: Vec<String> = events
        .iter()
        .zip(first_serial..)
        .map(|(e, serial)| event_json(e, serial))
        .collect();
    sha256_hex(
        format!(
            "{{\"events\":[{}],\"state\":{}}}",
            events.join(","),
            state_json(s)
        )
        .as_bytes(),
    )
}

/// The first link of a run's digest chain.
pub fn chain_start(seed: u32) -> String {
    let seed = super::rng::seed(seed);
    sha256_hex(
        format!("{{\"game\":\"STRUTHIO-ARCADE\",\"seed\":{seed}}}").as_bytes(),
    )
}

pub fn chain_next(previous: &str, tick: &str) -> String {
    sha256_hex(
        format!("{{\"prev\":\"{previous}\",\"tick\":\"{tick}\"}}").as_bytes(),
    )
}

fn event_json(event: &Event, serial: i64) -> String {
    let mut fields = event.fields();
    fields.push(("serial", Value::Int(serial)));
    fields.sort_by_key(|(name, _)| *name);
    let fields: Vec<String> = fields
        .into_iter()
        .map(|(name, value)| match value {
            Value::Int(n) => format!("\"{name}\":{n}"),
            Value::Bool(b) => format!("\"{name}\":{b}"),
            Value::Text(t) => format!("\"{name}\":\"{t}\""),
        })
        .collect();
    format!("{{{}}}", fields.join(","))
}

fn write_state(o: &mut String, s: &State) -> std::fmt::Result {
    write!(o, "{{\"actors\":[")?;
    for (i, a) in s.actors.iter().enumerate() {
        let comma = if i > 0 { "," } else { "" };
        write!(
            o,
            "{comma}{{\"class\":\"{}\",\"facing\":{},",
            a.class.name(),
            a.facing
        )?;
        write!(o, "\"ghost\":\"{}\",\"id\":{},", a.ghost.name(), a.id)?;
        if let Some(awarded) = a.awarded {
            write!(o, "\"joustAwarded\":{awarded},")?;
        }
        write!(
            o,
            "\"kind\":\"{}\",\"lifecycle\":\"{}\",",
            a.kind.name(),
            a.life.name()
        )?;
        write!(
            o,
            "\"phase\":{},\"rngDraws\":{},\"tier\":{},\"timer\":{},",
            a.phase, a.rng_draws, a.tier, a.timer
        )?;
        write!(
            o,
            "\"vx\":{},\"vy\":{},\"x\":{},\"y\":{}}}",
            a.body.vx, a.body.vy, a.body.x, a.body.y
        )?;
    }
    let p = &s.player;
    write!(
        o,
        "],\"player\":{{\"facing\":{},\"flapCooldown\":{},",
        p.facing, p.flap_cooldown
    )?;
    write!(o, "\"footingTicks\":{},\"groundedPlatformId\":", p.footing_ticks)?;
    match p.grounded {
        Some(island) => write!(o, "\"{}\"", ISLANDS[island].id)?,
        None => write!(o, "null")?,
    }
    write!(
        o,
        ",\"invulnerableTicks\":{},\"lavaPhase\":\"{}\",",
        p.invulnerable,
        p.lava.name()
    )?;
    write!(
        o,
        "\"lavaTicks\":{},\"vx\":{},\"vy\":{},",
        p.lava_ticks, p.body.vx, p.body.vy
    )?;
    write!(o, "\"wing\":{},\"x\":{},\"y\":{}}},", p.wing, p.body.x, p.body.y)?;
    write!(o, "\"rng\":{{\"gameplayState\":{}}},", s.rng)?;
    write!(o, "\"run\":{{\"clean\":{},\"deaths\":{},", s.clean, s.deaths)?;
    write!(
        o,
        "\"eggChain\":{},\"lifeBands\":{}}},",
        s.egg_chain, s.life_bands
    )?;
    write!(
        o,
        "\"sim\":{{\"eventSerial\":{},\"lives\":{},",
        s.event_serial, s.lives
    )?;
    write!(o, "\"nextActorId\":{},\"score\":{},", s.next_actor_id, s.score)?;
    write!(o, "\"shell\":\"{}\",\"tick\":{}}},", s.shell.name(), s.tick)?;
    let c = &s.climb;
    write!(
        o,
        "\"tower\":{{\"check\":{},\"cooldown\":{},\"go\":{},\"hold\":{},",
        c.check, c.cooldown, c.go, c.hold
    )?;
    write!(
        o,
        "\"kills\":{},\"mercy\":{},\"ringMask\":{},\"round\":{}}},",
        c.kills, c.mercy, c.ring_mask, c.round
    )?;
    write!(
        o,
        "\"version\":{VERSION},\"world\":{{\"lavaY\":{},\"platforms\":[",
        super::rules::LAVA_Y_PX * 256
    )?;
    for (i, (q, island)) in s.platforms.iter().zip(&ISLANDS).enumerate() {
        let comma = if i > 0 { "," } else { "" };
        let phase = match island.motion {
            Motion::Still => "STATIC",
            Motion::Drift { .. } => "DRIFT_X_SOFT",
            Motion::Bob { .. } => "BOB_Y_SOFT",
        };
        let [x, y, w, h] = q.rect;
        write!(
            o,
            "{comma}{{\"collidable\":true,\"id\":\"{}\",\"phase\":\"{phase}\",",
            island.id
        )?;
        write!(o, "\"rect\":[{x},{y},{w},{h}],\"tick\":{}}}", q.tick)?;
    }
    write!(o, "]}}}}")
}

pub fn sha256_hex(message: &[u8]) -> String {
    sha256(message).iter().map(|b| format!("{b:02x}")).collect()
}

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1,
    0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
    0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
    0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147,
    0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
    0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
    0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
    0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
    0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn sha256(msg: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c,
        0x1f83d9ab, 0x5be0cd19,
    ];
    let mut block = |chunk: &[u8; 64]| {
        let mut w = [0u32; 64];
        for (word, bytes) in w.iter_mut().zip(chunk.as_chunks::<4>().0) {
            *word = u32::from_be_bytes(*bytes);
        }
        for i in 16..64 {
            let (a, b) = (w[i - 15], w[i - 2]);
            let s0 = a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3);
            let s1 = b.rotate_right(17) ^ b.rotate_right(19) ^ (b >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6)
                ^ v[4].rotate_right(11)
                ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2)
                ^ v[0].rotate_right(13)
                ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            v = [
                t1.wrapping_add(s0.wrapping_add(maj)),
                v[0],
                v[1],
                v[2],
                v[3].wrapping_add(t1),
                v[4],
                v[5],
                v[6],
            ];
        }
        for (a, b) in h.iter_mut().zip(v) {
            *a = a.wrapping_add(b);
        }
    };
    let (whole, rest) = msg.as_chunks::<64>();
    whole.iter().for_each(&mut block);
    let mut tail = rest.to_vec();
    tail.push(0x80);
    while tail.len() % 64 != 56 {
        tail.push(0);
    }
    tail.extend((msg.len() as u64 * 8).to_be_bytes());
    tail.as_chunks::<64>().0.iter().for_each(&mut block);
    let mut out = [0; 32];
    for (bytes, word) in out.as_chunks_mut::<4>().0.iter_mut().zip(h) {
        *bytes = word.to_be_bytes();
    }
    out
}
