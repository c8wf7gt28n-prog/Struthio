use super::*;

// Resolve clearance against the entire swept area, so sparks never
// move when a perch passes under them.
fn clear_rings(rings: &V, platforms: &V) -> V {
    let mut out = rings.clone();
    for r in out.as_array_mut().unwrap() {
        let radius = r["radius"].as_i64().unwrap_or(11);
        let x = n(&r["center"][0]);
        let mut y = n(&r["center"][1]);
        for _ in 0..=arr(platforms).len() {
            let before = y;
            for p in arr(platforms) {
                let m = &p["motion"];
                let amp = n(&m["amplitude"]);
                let (dx, dy) = match string(&m["profile"]) {
                    "DRIFT_X_SOFT" | "HOLD_SHIFT_X" => (amp, 0),
                    "BOB_Y_SOFT" => (0, amp),
                    _ => (0, 0),
                };
                let rect = &p["rect"];
                let (left, top) = (n(&rect[0]), n(&rect[1]));
                if x + radius >= left - dx
                    && x - radius <= left + n(&rect[2]) + dx
                    && y + radius + 2 > top - dy
                    && y - radius - 2 < top + n(&rect[3]) + dy
                {
                    y = top - dy - radius - 2;
                }
            }
            if before == y {
                break;
            }
        }
        r["center"][1] = json!(y);
    }
    out
}
fn arcade(a: &V, s: &V) -> V {
    let o = &s["objectives"];
    let course = string(&o["routeId"])
        .strip_prefix("ARC_C")
        .and_then(|v| v.split('_').next()?.parse::<i64>().ok())
        .unwrap_or(1);
    let wave = string(&o["waveId"])
        .strip_prefix("ARC_W")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(1);
    let index = ((course - 1) % 8) as usize;
    let act = (((course.max(wave) - 1) / 8).min(4)) as usize;
    let rec = &a["campaign_levels"][[0usize, 1, 2, 3, 5, 6, 7, 8][index]];
    let hazard = &a["campaign_levels"][[0usize, 5, 11, 17, 23][act]]["hazard"];
    let tier = (1 + (wave - 1) / 6).min(5);
    let mut roster = vec![];
    for (class, count) in [
        ("BOUNDER", 4 - tier / 2),
        ("HUNTER", (1 + (wave - 1) / 3).min(5)),
        ("SHADOW", ((wave - 1) / 5).min(4)),
    ] {
        for _ in 0..count {
            let ghost =
                &a["arcade"]["waveGenerator"]["ghostOrder"][(wave as usize + roster.len()) % 4];
            roster.push(json!({"class":class,"tier":tier,"ghost":ghost}));
        }
    }
    let mut rings = clear_rings(&a["arcade"]["routeBank"][index]["rings"], &rec["platforms"]);
    for r in rings.as_array_mut().unwrap() {
        r["id"] = json!(format!("ARC_R{}", r["order"]));
    }
    json!({"kind":"ARCADE","contentId":format!("ARC_{}",index+1),"platforms":rec["platforms"],"playerSpawn":rec["playerSpawn"],
        "enemySpawns":rec["enemySpawns"],"rings":rings,"rosterList":roster,"maxMounted":(2+tier).min(6),
        "spawnCadenceTicks":96-8*tier,"hazard":hazard,"audioState":format!("ACT_{}",act+1),
        "course":course,"wave":wave,"ringsProgression":true,"combatProgression":true})
}
pub(super) fn arena_content(a: &V, s: &V) -> V {
    if s["sim"]["mode"] == "ARCADE" {
        return arcade(a, s);
    }
    let victory = s["sim"]["shell"] == "WINNER" && arr(&s["boss"]["cleared"]).contains(&json!(29));
    if victory || s["boss"]["phase"] != "NONE" {
        let m = if victory {
            29
        } else {
            n(&s["boss"]["milestone"])
        };
        let rec = &a["campaign_levels"][m as usize - 1];
        let boss = arr(&a["bosses"]["bosses"])
            .iter()
            .find(|b| b["milestone"] == m)
            .unwrap();
        let duel = &rec["duel"];
        let roster = if victory || matches!(string(&s["boss"]["phase"]), "DUEL" | "CLEAR") {
            json!([{"class":"BOSS","tier":duel["tier"],"aiClass":duel["bossClass"],"ghost":duel["ghost"]}])
        } else {
            json!([])
        };
        return json!({"kind":"BOSS","contentId":format!("BOSS_{m:02}"),"milestone":m,"record":rec,"boss":boss,
            "platforms":rec["platformsRingTrial"],"playerSpawn":duel["playerSpawn"],"enemySpawns":[duel["bossSpawn"]],
            "rings":clear_rings(&rec["rings"],&rec["platformsRingTrial"]),"rosterList":roster,"maxMounted":1,
            "spawnCadenceTicks":0,"hazard":rec["hazard"],"audioState":rec["audioState"],"ringsProgression":false,"combatProgression":false});
    }
    let l = n(&s["circuit"]["levelCursor"]);
    let w = n(&s["circuit"]["waveCursor"]);
    let level = l.min(w);
    let rec = &a["campaign_levels"][level as usize - 1];
    let mut roster = vec![];
    for r in arr(&rec["roster"]) {
        for _ in 0..n(&r["count"]) {
            roster.push(json!({"class":r["class"],"tier":r["tier"],"ghost":r["ghost"]}));
        }
    }
    let suffix = if l > w {
        "_COMBAT_DUE"
    } else if l < w {
        "_FLIGHT_DUE"
    } else {
        ""
    };
    let role = |advances| {
        if advances {
            "PROGRESSION"
        } else {
            "SCORE_ONLY"
        }
    };
    json!({"kind":"NORMAL","contentId":format!("L{level:02}"),"level":level,"record":rec,
        "platforms":rec["platforms"],"playerSpawn":rec["playerSpawn"],"enemySpawns":rec["enemySpawns"],
        "rings":clear_rings(&rec["rings"],&rec["platforms"]),"rosterList":roster,"maxMounted":rec["maxMounted"],
        "openingPopulation":rec["openingPopulation"],"spawnCadenceTicks":rec["spawnCadenceTicks"],
        "hazard":rec["hazard"],"audioState":format!("ACT_{}{suffix}",rec["act"]),
        "ringsProgression":l<=w,"combatProgression":w<=l,
        "selection":{"rings":format!("L{level:02}_{}",role(l<=w)),"wave":format!("W{level:02}_{}",role(w<=l))}})
}
fn platform(p: &V, h: &V, t: i64) -> V {
    let m = &p["motion"];
    let mut rect = p["rect"].clone();
    let mut phase = "STATIC";
    let mut tick = t % n(&h["period"]).max(1);
    if m.is_object() {
        let period = n(&m["period"]).max(2);
        tick = t % period;
        let dwell = n(&m["dwell"]).min(period / 4 - 1).max(0);
        let half = (period - 2 * dwell) / 2;
        let ease = |age: i64| {
            let q = (age * 256 / half).clamp(0, 256);
            q * q * (768 - 2 * q) / 65536
        };
        let q = if tick < half + dwell {
            ease(tick - dwell)
        } else {
            256 - ease(tick - half - 2 * dwell)
        };
        let amp = n(&m["amplitude"]);
        phase = string(&m["profile"]);
        let axis = usize::from(phase == "BOB_Y_SOFT");
        rect[axis] = json!(n(&rect[axis]) - amp + amp * 2 * q / 256);
    }
    json!({"id":p["id"],"phase":phase,"tick":tick,"rect":rect,"collidable":true})
}
pub(super) fn build_platforms(c: &V) -> V {
    V::Array(arr(&c["platforms"]).iter().map(|p|if c["kind"]=="BOSS" {
        json!({"id":p["id"],"phase":"RING_TRIAL","tick":0,"rect":p["rect"],"collidable":true})
    }else{platform(p,&c["hazard"],n(&p["phaseOffset"]))}).collect())
}
pub(super) fn step_world(c: &V, s: &mut V) {
    if c["kind"] == "BOSS" {
        return;
    }
    for w in s["world"]["platforms"].as_array_mut().unwrap() {
        if let Some(p) = arr(&c["platforms"]).iter().find(|p| p["id"] == w["id"]) {
            *w = platform(p, &c["hazard"], n(&w["tick"]) + 1);
        }
    }
}
pub(super) fn activate_arena(a: &V, s: &mut V, events: &mut Vec<V>) {
    let c = arena_content(a, s);
    let boss = c["kind"] == "BOSS";
    let k = &a["sim_constants"];
    // The supplied campaign has continuous safe ground in every room.
    let mut lava = c["hazard"]["lavaY"].as_i64().unwrap_or(n(&k["lavaY"]));
    if !boss {
        let floor = &c["platforms"][0]["rect"];
        lava = lava.max(n(&floor[1]) + n(&floor[3]));
    }
    s["world"] =
        json!({"contentId":c["contentId"],"platforms":build_platforms(&c),"lavaY":lava*256});
    s["actors"] = json!([]);
    let mut player = empty_player(n(&c["playerSpawn"][0]), n(&c["playerSpawn"][1]));
    player["wing"] = if boss && s["boss"]["phase"] == "RINGS" {
        k["wingMax"].clone()
    } else {
        s["player"]["wing"].clone()
    };
    s["player"] = player;
    let o = &mut s["objectives"];
    if boss {
        o["routeId"] = json!("BOSS_RING_MASK");
        o["waveId"] = json!("NONE");
    } else if c["kind"] == "NORMAL" {
        o["routeId"] = c["selection"]["rings"].clone();
        o["waveId"] = c["selection"]["wave"].clone();
    }
    o["ringMask"] = json!(0);
    o["spawnCursor"] = json!(0);
    o["authorizedActorIds"] = json!([]);
    o["hostileClear"] = json!(false);
    events.push(
        json!({"type":"ARENA_ACTIVATE","contentId":c["contentId"],"audioState":c["audioState"]}),
    );
}
