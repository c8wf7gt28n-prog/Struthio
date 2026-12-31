//! Checkpointed rival intentions. One random draw per decision window,
//! including the decisions that a boss's attack or stagger overrides.
use super::*;
#[derive(Default, Clone, Copy)]
pub(super) struct Intent {
    pub dir: i64,
    pub flap: bool,
    pub brake: bool,
}
fn draw(s: &mut V) -> i64 {
    let mut x = n(&s["rng"]["gameplayState"]) as u32;
    if x == 0 {
        x = 0x6d2b79f5
    }
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    s["rng"]["gameplayState"] = json!(x);
    x.into()
}
fn rival(k: &V, s: &mut V, c: &V, r: &mut V) -> Intent {
    let class = if r["class"] == "BOSS" {
        string(&c["record"]["duel"]["bossClass"])
    } else {
        string(&r["class"])
    };
    let (base, period, threshold) = match class {
        "BOUNDER" => (24, 10, -10),
        "HUNTER" => (12, 8, -2),
        "SHADOW" | "BOSS" => (8, 8, 4),
        _ => (12, 6, 4),
    };
    let phase = n(&r["phase"]);
    let mut window = phase >> 7;
    let mut cooldown = (phase >> 3) & 15;
    let mut wanted = phase & 4 != 0;
    let mut dir = [0, -1, 1, 0][(phase & 3) as usize];
    if window == 0 {
        let dice = draw(s);
        let p = &s["player"];
        let (px, py) = (n(&p["x"]), n(&p["y"]));
        let (x, y) = (n(&r["x"]), n(&r["y"]));
        let tier = n(&r["tier"]).max(0);
        let stall = n(&r["timer"]) >= n(&k["stallHuntTicks"]);
        window = if stall {
            4
        } else {
            (base + (5 - tier) * 3).max(4)
        };
        let ahead = (px + 4 * n(&p["vx"]), py + 4 * n(&p["vy"]));
        let (tx, ty) = match if stall { "BLINKY" } else { string(&r["ghost"]) } {
            "PINKY" => ahead,
            "INKY" => (WRAP - ahead.0, 384 * 256 - ahead.1),
            "CLYDE" if delta(x, px).abs() <= 72 * 256 && (py - y).abs() <= 72 * 256 => {
                let corner = if c["kind"] == "NORMAL" {
                    combat::spawn_anchor(s, c, n(&r["id"]) as usize - 1)
                } else {
                    c["enemySpawns"][0].clone()
                };
                (n(&corner[0]) * 256, n(&corner[1]) * 256)
            }
            _ => (px, py),
        };
        let dx = delta(x, tx);
        dir = if dx.abs() > 512 { dx.signum() } else { 0 };
        wanted = ty - y < threshold * 256 || dice & 15 == 15;
        if (class == "BOUNDER" && dice & 15 == 0) || (class == "SHADOW" && dice & 3 == 0) {
            dir = -dir
        }
        if (dice >> 4) % 6 > tier && !stall {
            dir = 0
        }
        if !player_active(s) {
            dir = 0;
            wanted = y > 192 * 256
        }
        wanted |= y + 49 * 256 > n(&s["world"]["lavaY"]);
        cooldown = 0;
        r["rngDraws"] = json!(n(&r["rngDraws"]) + 1);
    } else {
        window -= 1
    }
    let flap = wanted && cooldown == 0;
    cooldown = if flap { period } else { (cooldown - 1).max(0) };
    let code = match dir {
        -1 => 1,
        1 => 2,
        _ => 0,
    };
    r["phase"] = json!((window << 7) | (cooldown << 3) | ((wanted as i64) << 2) | code);
    Intent {
        dir,
        flap,
        brake: false,
    }
}
fn boss(s: &V, c: &V, r: &mut V, it: &mut Intent, events: &mut Vec<V>) {
    let hurt = n(&s["boss"]["hurt"]);
    let (x, y) = (n(&r["x"]), n(&r["y"]));
    let toward = if delta(x, n(&s["player"]["x"])) >= 0 {
        1
    } else {
        -1
    };
    if hurt > 0 {
        it.dir = -toward;
        it.flap = hurt % 8 == 0 && y > 140 * 256;
        return;
    }
    if s["boss"]["phase"] != "DUEL" || !player_active(s) {
        return;
    }
    let profiles = [
        [60, 24, 36, 54, 10],
        [42, 22, 40, 48, 9],
        [32, 26, 34, 50, 10],
        [32, 22, 42, 44, 8],
        [24, 20, 46, 40, 8],
    ];
    let [scout, windup, commit, recover, period] =
        profiles[(n(&c["record"]["act"]) - 1).clamp(0, 4) as usize];
    let elapsed = (n(&s["world"]["platforms"][0]["tick"]) - boss_clock_start(c)).max(0);
    let beat = elapsed % (scout + windup + commit + recover) - scout;
    let mut cue = None;
    if beat < 0 {
        return;
    }
    if beat < windup {
        if beat == 0 {
            r["facing"] = json!(toward);
            cue = Some("BOSS_WINDUP")
        }
        it.dir = 0;
        it.brake = true;
        it.flap = y > 260 * 256 && beat % 12 == 0;
    } else if beat < windup + commit {
        if beat == windup {
            cue = Some("BOSS_COMMIT")
        }
        it.dir = n(&r["facing"]);
        it.flap = y > (n(&s["player"]["y"]) - 12 * 256).clamp(72 * 256, 280 * 256)
            && (beat - windup) % period == 0;
    } else {
        it.dir = 0;
        it.flap = false
    }
    if let Some(kind) = cue {
        events.push(json!({"type":kind,"actor":r["id"],"milestone":s["boss"]["milestone"],"x":x/256+14,"y":y/256+14,"direction":r["facing"]}));
    }
}
pub(super) fn intents(a: &V, s: &mut V, c: &V, events: &mut Vec<V>) -> Vec<Intent> {
    let mut actors = s["actors"].take();
    let mut out = Vec::with_capacity(arr(&actors).len());
    for r in actors.as_array_mut().unwrap() {
        let mut it = Intent::default();
        if r["lifecycle"] == "MOUNTED" {
            it = rival(&a["sim_constants"], s, c, r);
            if r["class"] == "BOSS" {
                boss(s, c, r, &mut it, events)
            }
        }
        out.push(it);
    }
    s["actors"] = actors;
    out
}
