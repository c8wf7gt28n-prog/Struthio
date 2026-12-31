//! The second half of a simulation tick, from joust contacts to story cuts.
//! State uses the checkpoint's field names so mid-flight saves can resume
//! without a separate set of timers or a second source of progression.
use super::*;

const UNIT: i64 = 256;
const WIDTH: i64 = 256 * UNIT;
const JOUST_SCORE: i64 = 500;
const EGG_SCORE: i64 = 500;
const BOSS_HITS: i64 = 3;
const STAGGER: i64 = 84;
const TRIAL: i64 = 19 * 60;
const SHIMMER: i64 = 90;
const RESPAWN: i64 = 84;
const MILESTONES: [i64; 5] = [5, 11, 17, 23, 29];
const ROUTE: [i64; 15] = [1, 2, 5, 6, 7, 11, 12, 13, 17, 18, 19, 23, 24, 25, 29];

pub(super) fn combat(a: &V, s: &mut V, c: &V, events: &mut Vec<V>) {
    joust(a, s, c, events);
    lifecycle(a, s, c, events);
    objectives(a, s, c, events);
    boss_stage(a, s, c, events);
    transitions(a, s, events);
}

fn list(x: &mut V) -> &mut Vec<V> {
    x.as_array_mut().expect("expected checkpoint array")
}

fn normal(s: &V, c: &V) -> bool {
    s["sim"]["mode"] == "CAMPAIGN" && c["kind"] == "NORMAL"
}

fn can_collect(s: &V) -> bool {
    player_active(s) && !flag(&s["_locked"]) && !flag(&s["_deathThisTick"])
}

fn checkpoint(events: &mut Vec<V>, reason: &str) {
    events.push(json!({"type":"CHECKPOINT_REQUEST","reason":reason}));
}

/// A full life reserve still consumes a score band, including across restores.
fn add_score(a: &V, s: &mut V, amount: i64, events: &mut Vec<V>) {
    let k = &a["sim_constants"];
    let score = n(&s["sim"]["score"]) + amount;
    s["sim"]["score"] = json!(score);
    let band = score / n(&k["extraLifeEvery"]);
    while n(&s["oneTime"]["extraLifeBands"]) < band {
        s["oneTime"]["extraLifeBands"] = json!(n(&s["oneTime"]["extraLifeBands"]) + 1);
        let lives = n(&s["sim"]["lives"]);
        if lives < n(&k["maxLives"]) {
            s["sim"]["lives"] = json!(lives + 1);
            events.push(json!({"type":"EXTRA_LIFE","lives":lives+1}));
        }
    }
}

// Contacts use half-open rectangles in integer subpixels. A mounted player
// or rival occupies [8,21) x [14,25). The larger catch area [5,24) x [5,26)
// includes the visible shell while the narrower egg footbox governs landings.
fn touching(bird: &V, other: &V, egg: bool) -> bool {
    let dx = delta(n(&bird["x"]), n(&other["x"]));
    let dy = n(&other["y"]) - n(&bird["y"]);
    if egg {
        dx.abs() < 16 * UNIT && dy > -12 * UNIT && dy < 20 * UNIT
    } else {
        dx.abs() < 13 * UNIT && dy.abs() < 11 * UNIT
    }
}

fn bounce(k: &V, left: &mut V, right: &mut V, dx: i64, player: bool) {
    let side = if dx >= 0 { 1 } else { -1 };
    let overlap = (13 * UNIT + 1 - dx.abs()).max(0);
    left["x"] = json!((n(&left["x"]) - side * ((overlap + 1) / 2)).rem_euclid(WIDTH));
    right["x"] = json!((n(&right["x"]) + side * (overlap / 2)).rem_euclid(WIDTH));
    left["vx"] = json!(-side * n(&k["lanceBounceVx"]));
    right["vx"] = json!(side * n(&k["lanceBounceVx"]));
    left["vy"] = k["lanceBounceVy"].clone();
    right["vy"] = k["lanceBounceVy"].clone();
    if player {
        left["groundedPlatformId"] = V::Null;
    }
}

fn joust(a: &V, s: &mut V, c: &V, events: &mut Vec<V>) {
    if !can_collect(s) {
        return;
    }
    let k = &a["sim_constants"];
    let p = &s["player"];
    let vertical = n(&p["vy"]) < 0 && n(&p["vx"]) == 0 && p["groundedPlatformId"].is_null();

    // Snapshot overlapping pairs before the first impact. Resolve in actor ID
    // order, rechecking each contact after earlier bounces have moved birds.
    let mut actors = std::mem::take(list(&mut s["actors"]));
    let mut mounted: Vec<_> = actors
        .iter()
        .enumerate()
        .filter(|(_, r)| r["lifecycle"] == "MOUNTED")
        .map(|(i, _)| i)
        .collect();
    mounted.sort_unstable_by_key(|&i| n(&actors[i]["id"]));
    let mut contacts = Vec::new();
    for &i in &mounted {
        if touching(&s["player"], &actors[i], false) {
            contacts.push((None, i));
        }
    }
    for (slot, &i) in mounted.iter().enumerate() {
        for &j in &mounted[slot + 1..] {
            if touching(&actors[i], &actors[j], false) {
                contacts.push((Some(i), j));
            }
        }
    }
    let mut defeated = Vec::new();
    for (lhs, j) in contacts {
        if defeated.contains(&j) || lhs.is_some_and(|i| defeated.contains(&i)) {
            continue;
        }
        let (first, second) = match lhs {
            None => (&mut s["player"], &mut actors[j]),
            Some(i) if i < j => {
                let (l, r) = actors.split_at_mut(j);
                (&mut l[i], &mut r[0])
            }
            Some(i) => {
                let (l, r) = actors.split_at_mut(i);
                (&mut r[0], &mut l[j])
            }
        };
        if !touching(first, second, false) {
            continue;
        }
        let first_id = n(&first["id"]);
        let id = n(&second["id"]);
        let dx = delta(n(&first["x"]), n(&second["x"]));
        let cx = (n(&first["x"]) + dx / 2).rem_euclid(WIDTH) / UNIT + 14;
        let cy = (n(&first["y"]) + n(&second["y"])) / (2 * UNIT) + 18;
        let clash = json!({"type":"JOUST_CLASH","a":first_id,"b":id,"x":cx,"y":cy});
        if lhs.is_some() {
            bounce(k, first, second, dx, false);
            events.push(clash);
            continue;
        }
        let dy = n(&first["y"]) - n(&second["y"]);
        let protected = n(&first["invulnerableTicks"]) > 0;
        let tie = n(&k["lanceTieBandSubpx"]);
        let rival = &mut actors[j];
        let boss = rival["class"] == "BOSS";
        let staggered = boss && n(&s["boss"]["hurt"]) > 0;
        // A two-wing climb wins at any height unless the boss is recovering.
        if !staggered && !vertical && dy > tie + n(&k["playerGraceSubpx"]) && !protected {
            *list(&mut s["actors"]) = actors;
            player_death(s, c, events, "JOUST");
            return;
        }
        if staggered || (!vertical && dy >= -tie) {
            bounce(k, &mut s["player"], rival, dx, true);
            events.push(clash);
            continue;
        }
        let x = n(&rival["x"]) / UNIT + 14;
        let y = n(&rival["y"]) / UNIT + 18;
        if boss {
            let hits = n(&s["boss"]["hits"]) + 1;
            s["boss"]["hits"] = json!(hits);
            events.push(json!({"type":"BOSS_HIT","rival":id,"hits":hits,
                "remaining":(BOSS_HITS-hits).max(0),"x":x,"y":y}));
            if hits < BOSS_HITS {
                s["boss"]["hurt"] = json!(STAGGER);
                let start = boss_clock_start(c);
                for w in list(&mut s["world"]["platforms"]) {
                    w["tick"] = json!(start);
                }
                rival["tier"] = json!((n(&rival["tier"]) + 1).min(5));
                bounce(k, &mut s["player"], rival, dx, true);
                rival["vx"] = json!(2 * n(&rival["vx"]));
                rival["vy"] = json!(3 * n(&k["lanceBounceVy"]));
                add_score(a, s, JOUST_SCORE / 2, events);
                continue;
            }
        }
        defeated.push(j);
        events.push(json!({"type":"JOUST_WIN","rival":id,"cls":rival["class"],"x":x,"y":y}));
        if !normal(s, c) || !flag(&rival["joustAwarded"]) {
            add_score(a, s, JOUST_SCORE, events);
        }
        if normal(s, c) {
            rival["joustAwarded"] = json!(true);
        }
        let next = if boss { "REMOVED" } else { "DISMOUNTED" };
        list(&mut s["_lifecycle"]).push(json!({"id":id,"to":next,"why":"JOUST"}));
        if boss {
            s["_bossDefeated"] = json!(true);
        }
        bounce(k, &mut s["player"], rival, dx, true);
    }

    // The shell must separate for six ticks before it can be caught in air.
    for r in &actors {
        let airborne = r["lifecycle"] == "DISMOUNTED";
        if airborne && n(&r["timer"]) > n(&a["lifecycle"]["timers"]["dismountMinimum"]) - 6 {
            continue;
        }
        if (airborne || r["lifecycle"] == "EGG") && touching(&s["player"], r, true) {
            list(&mut s["_lifecycle"])
                .push(json!({"id":r["id"],"to":"REMOVED","why":"EGG_COLLECTED"}));
            events.push(json!({"type":"EGG","actor":r["id"],"airborne":airborne,
                "x":n(&r["x"])/UNIT+14,"y":n(&r["y"])/UNIT+15}));
            add_score(a, s, EGG_SCORE, events);
        }
    }
    *list(&mut s["actors"]) = actors;
}

fn spark_progress(s: &V, c: &V) -> usize {
    if flag(&c["ringsProgression"]) {
        (n(&s["objectives"]["ringMask"]) as u32).count_ones().min(6) as usize
    } else {
        6
    }
}

fn spawn_limit(s: &V, c: &V) -> usize {
    let total = arr(&c["rosterList"]).len();
    if normal(s, c) {
        // First Spark is peaceful. The next four each release a quarter.
        total * spark_progress(s, c).min(5).saturating_sub(1) / 4
    } else {
        total
    }
}

pub(super) fn spawn_anchor(s: &V, c: &V, index: usize) -> V {
    let anchors = arr(&c["enemySpawns"]);
    if !normal(s, c) {
        return anchors[index % anchors.len()].clone();
    }
    let beat = spark_progress(s, c).min(5);
    let y = n(&c["rings"][beat]["center"][1]) - 25;
    let mut ordered: Vec<_> = anchors
        .iter()
        .map(|pos| ((n(&pos[1]) - y).abs(), pos))
        .collect();
    // Stable sorting keeps authored order for ties.
    ordered.sort_by_key(|&(d, _)| d);
    let opening = n(&c["openingPopulation"]) as usize;
    let minimum = if index < opening {
        opening.min(anchors.len())
    } else {
        1
    };
    let count = ordered
        .iter()
        .take_while(|&&(d, _)| d <= ordered[0].0 + 20)
        .count()
        .max(minimum);
    ordered[index % count].1.clone()
}

fn lifecycle(a: &V, s: &mut V, c: &V, events: &mut Vec<V>) {
    let timers = &a["lifecycle"]["timers"];
    let campaign = normal(s, c);
    let requests = std::mem::take(list(&mut s["_lifecycle"]));
    let actors = list(&mut s["actors"]);
    for r in actors.iter_mut() {
        if campaign
            && r.get("joustAwarded").is_none()
            && matches!(
                r["lifecycle"].as_str(),
                Some("DISMOUNTED" | "EGG" | "HATCHING" | "REMOUNTING")
            )
        {
            // Saves predating the award marker must never pay twice.
            r["joustAwarded"] = json!(true);
        }
        if r["timer"] != 0 {
            continue;
        }
        match r["lifecycle"].as_str() {
            Some("SPAWNING" | "REMOUNTING") => {
                let remount = r["lifecycle"] == "REMOUNTING";
                if remount {
                    r["kind"] = json!("RIVAL");
                    r["vx"] = json!(0);
                    r["vy"] = json!(0);
                }
                r["lifecycle"] = json!("MOUNTED");
                r["phase"] = json!(0);
                events.push(json!({"type":if remount {"REMOUNT"} else {"MOUNT"},"actor":r["id"]}));
            }
            Some("EGG") => {
                // A catch wins over a hatch on the final collectible frame.
                if requests
                    .iter()
                    .any(|req| req["id"] == r["id"] && req["to"] == "REMOVED")
                {
                    continue;
                }
                r["lifecycle"] = json!("HATCHING");
                r["timer"] = timers["hatching"].clone();
                events.push(json!({"type":"HATCH","actor":r["id"]}));
            }
            Some("HATCHING") => {
                r["lifecycle"] = json!("REMOUNTING");
                r["timer"] = timers["remounting"].clone();
            }
            _ => {}
        }
    }
    for request in requests {
        let Some(r) = actors.iter_mut().find(|r| r["id"] == request["id"]) else {
            continue;
        };
        if r["lifecycle"] == "REMOVED" {
            continue;
        }
        match request["to"].as_str() {
            Some("DISMOUNTED") => {
                r["lifecycle"] = json!("DISMOUNTED");
                r["kind"] = json!("RIDER");
                r["timer"] = timers["dismountMinimum"].clone();
            }
            Some("EGG") => {
                r["lifecycle"] = json!("EGG");
                r["kind"] = json!("EGG");
                r["timer"] = timers["egg"].clone();
                r["vx"] = json!(0);
            }
            Some("REMOVED") => r["lifecycle"] = json!("REMOVED"),
            _ => {}
        }
    }
    actors.retain(|r| r["lifecycle"] != "REMOVED");
    s["objectives"]["authorizedActorIds"] =
        V::Array(actors.iter().map(|r| r["id"].clone()).collect());
    spawn(a, s, c, events);
}

fn spawn(a: &V, s: &mut V, c: &V, events: &mut Vec<V>) {
    let index = n(&s["objectives"]["spawnCursor"]) as usize;
    if c["kind"] == "BOSS"
        || index >= spawn_limit(s, c)
        || flag(&s["_locked"])
        || n(&s["player"]["invulnerableTicks"]) > RESPAWN + SHIMMER - 45
    {
        return;
    }
    let k = &a["sim_constants"];
    let actors = arr(&s["actors"]);
    let live = actors
        .iter()
        .filter(|r| {
            matches!(
                r["lifecycle"].as_str(),
                Some("SPAWNING" | "MOUNTED" | "REMOUNTING" | "HATCHING")
            )
        })
        .count();
    if live >= n(&c["maxMounted"]) as usize {
        return;
    }
    let opening = normal(s, c) && index < (n(&c["openingPopulation"]) as usize);
    let cadence = n(&c["spawnCadenceTicks"]);
    let next_timer = if opening {
        n(&k["waveIntroTicks"]) - n(&k["openingStaggerTicks"])
    } else {
        SHIMMER - cadence
    };
    if actors
        .last()
        .is_some_and(|r| r["lifecycle"] == "SPAWNING" && n(&r["timer"]) > next_timer)
    {
        return;
    }
    if !opening && normal(s, c) && n(&s["sim"]["tick"]) % cadence != 0 {
        return;
    }

    let entry = &c["rosterList"][index];
    let pos = spawn_anchor(s, c, index);
    let id = n(&s["sim"]["nextActorId"]);
    let timer = if (actors.is_empty() && index == 0) || opening {
        n(&k["waveIntroTicks"])
    } else {
        SHIMMER
    };
    let actor = json!({"id":id,"kind":"RIVAL","class":entry["class"],"ghost":entry["ghost"],
        "tier":entry["tier"],"lifecycle":"SPAWNING","x":n(&pos[0])*UNIT,"y":n(&pos[1])*UNIT,
        "vx":0,"vy":0,"facing":if n(&pos[0])<128 {1} else {-1},"phase":0,"timer":timer,"rngDraws":0});
    s["sim"]["nextActorId"] = json!(id + 1);
    list(&mut s["actors"]).push(actor);
    s["objectives"]["spawnCursor"] = json!(index + 1);
    list(&mut s["objectives"]["authorizedActorIds"]).push(json!(id));
    events.push(json!({"type":"SPAWN","actor":id,"cls":entry["class"],"ghost":entry["ghost"]}));
}

fn ring_contact(s: &V, ring: &V, trial: bool) -> bool {
    let p = &s["player"];
    // Center of the pilot's footbox at (14.5,19.5) relative to the sprite.
    let dx = delta(UNIT * n(&ring["center"][0]), n(&p["x"]) + 29 * UNIT / 2);
    let dy = n(&p["y"]) + 39 * UNIT / 2 - UNIT * n(&ring["center"][1]);
    let radius = UNIT * n(&ring["radius"]);
    if dx * dx + dy * dy <= radius * radius {
        return true;
    }
    if !trial {
        return false;
    }
    // The timed trial also accepts chest contact at closest approach.
    let chest = dy - 12 * UNIT;
    let reach = radius.min(10 * UNIT);
    dx * dx + chest * chest <= reach * reach
        && (dx * n(&p["vx"]) + dy * n(&p["vy"]) >= 0
            || n(&s["world"]["platforms"][0]["tick"]) >= TRIAL)
}

fn trial_rings(a: &V, s: &mut V, c: &V, events: &mut Vec<V>) {
    let milestone = n(&s["boss"]["milestone"]);
    let mut mask = n(&s["boss"]["ringsMask"]);
    for (i, ring) in arr(&c["rings"]).iter().enumerate() {
        let bit = 1_i64 << i;
        let paid = mask & bit != 0;
        if !paid && !ring_contact(s, ring, true) {
            continue;
        }
        let award = json!(format!("BOSS_SPARK_{milestone}_{i}"));
        // Seed the ledger from partially completed trials in older saves.
        let ledger = list(&mut s["oneTime"]["courseAwards"]);
        if !ledger.contains(&award) {
            ledger.push(award);
            if !paid {
                add_score(a, s, n(&a["sim_constants"]["ringScoreBase"]), events);
            }
        }
        if !paid {
            mask |= bit;
            s["boss"]["ringsMask"] = json!(mask);
            events.push(json!({"type":"RING","ringId":ring["id"],"boss":true,"mask":mask}));
        }
    }
    if mask == n(&a["bosses"]["common"]["ringMaskComplete"]) {
        s["boss"]["phase"] = json!("TRANSITION");
        for w in list(&mut s["world"]["platforms"]) {
            w["phase"] = json!("TRANSITION");
            w["tick"] = json!(0);
        }
        s["_transitionStarted"] = json!(true);
        events.push(json!({"type":"BOSS_RINGS_COMPLETE","milestone":milestone}));
    }
}

fn allowed_order(s: &V, c: &V) -> usize {
    if !normal(s, c) {
        return usize::MAX;
    }
    let total = arr(&c["rosterList"]).len();
    let cursor = n(&s["objectives"]["spawnCursor"]) as usize;
    let live = arr(&s["objectives"]["authorizedActorIds"]).len();
    let resolved = cursor.saturating_sub(live).min(total);
    let combat = if flag(&c["combatProgression"]) && total > 0 {
        resolved * 6 / total
    } else {
        6
    };
    (spark_progress(s, c).min(combat + 2) + 1).min(6)
}

fn route_rings(a: &V, s: &mut V, c: &V, events: &mut Vec<V>) -> bool {
    let rings = arr(&c["rings"]);
    let mask = n(&s["objectives"]["ringMask"]);
    let Some(next) = rings
        .iter()
        .find(|r| mask & (1_i64 << (n(&r["order"]) - 1)) == 0)
    else {
        return false;
    };
    let order = n(&next["order"]) as usize;
    if order > allowed_order(s, c) || !ring_contact(s, next, false) {
        return false;
    }
    s["objectives"]["ringMask"] = json!(mask | (1_i64 << (order - 1)));
    add_score(
        a,
        s,
        n(&a["sim_constants"]["ringScoreBase"]) * order as i64,
        events,
    );
    events.push(json!({"type":"RING","ringId":next["id"],"order":order,"progression":c["ringsProgression"]}));
    if order != rings.len() {
        return false;
    }

    // The last Spark closes the entire wave, including its queued arrivals.
    let total = arr(&c["rosterList"]).len();
    let remaining = arr(&s["objectives"]["authorizedActorIds"]).len()
        + total.saturating_sub(n(&s["objectives"]["spawnCursor"]) as usize);
    s["actors"] = json!([]);
    s["_lifecycle"] = json!([]);
    let o = &mut s["objectives"];
    o["ringMask"] = json!(0);
    o["authorizedActorIds"] = json!([]);
    o["spawnCursor"] = json!(total);
    o["hostileClear"] = json!(true);
    events.push(json!({"type":"SPARK_CLEAR","remaining":remaining}));
    events.push(json!({"type":"HOSTILE_CLEAR","progression":c["combatProgression"]}));
    true
}

fn objectives(a: &V, s: &mut V, c: &V, events: &mut Vec<V>) {
    let can_fly = can_collect(s)
        && !matches!(
            s["boss"]["phase"].as_str(),
            Some("TRANSITION" | "DUEL" | "CLEAR")
        );
    if c["kind"] == "BOSS" {
        if can_fly {
            trial_rings(a, s, c, events);
        }
        return;
    }
    let route = can_fly && route_rings(a, s, c, events);
    let mut clear = route;
    let total = arr(&c["rosterList"]).len();
    let o = &mut s["objectives"];
    if !flag(&o["hostileClear"])
        && total > 0
        && n(&o["spawnCursor"]) as usize == total
        && arr(&o["authorizedActorIds"]).is_empty()
    {
        clear = true;
        o["hostileClear"] = json!(true);
        events.push(json!({"type":"HOSTILE_CLEAR","progression":c["combatProgression"]}));
    }
    if !route && !clear {
        return;
    }
    if s["sim"]["mode"] == "ARCADE" {
        arcade_transaction(a, s, c, route, clear, events);
    } else {
        reduce_circuit(a, s, route, clear, events);
    }
}

fn arcade_transaction(a: &V, s: &mut V, c: &V, route: bool, clear: bool, events: &mut Vec<V>) {
    if route {
        let mut course = n(&c["course"]);
        let award = json!(format!("ARC_C{course}"));
        let ledger = list(&mut s["oneTime"]["courseAwards"]);
        if !ledger.contains(&award) {
            ledger.push(award);
            add_score(a, s, n(&a["sim_constants"]["courseBonusBase"]), events);
            events.push(json!({"type":"COURSE_BONUS","course":course}));
        }
        course += 1;
        s["objectives"]["routeId"] = json!(format!("ARC_C{course}_R{}", (course - 1) % 8 + 1));
        events.push(json!({"type":"COURSE_ADVANCE","course":course}));
    }
    if clear {
        let wave = n(&c["wave"]) + 1;
        s["objectives"]["waveId"] = json!(format!("ARC_W{wave}"));
        s["objectives"]["spawnCursor"] = json!(0);
        s["objectives"]["hostileClear"] = json!(false);
        events.push(json!({"type":"WAVE_ADVANCE","wave":wave}));
    }
    s["_arcadeCourseAdvance"] = json!(route);
    s["_arcadeWaveAdvance"] = json!(clear);
    checkpoint(events, "ARCADE_TRANSACTION");
}

/// The two cursors may be one sector apart in old checkpoints. Apply both
/// commits against the same snapshot, then drain at most one queued advance.
fn reduce_circuit(a: &V, s: &mut V, mut route: bool, mut clear: bool, events: &mut Vec<V>) {
    let pre = &s["circuit"];
    let mut level = n(&pre["levelCursor"]);
    let mut wave = n(&pre["waveCursor"]);
    let mut lr = flag(&pre["levelReady"]);
    let mut wr = flag(&pre["waveReady"]);
    let mut serial = n(&pre["syncSerial"]);
    if route {
        let next = ROUTE
            .into_iter()
            .find(|&i| i > level.min(wave))
            .unwrap_or(29);
        level = next - 1;
        wave = level;
        lr = false;
        wr = false;
    }
    let uncleared = |i| MILESTONES.contains(&i) && !arr(&s["boss"]["cleared"]).contains(&json!(i));
    if uncleared(level.max(wave)) {
        if level > wave && route {
            route = false;
            events.push(json!({"type":"ROUTE_SCORE_ONLY"}));
        }
        if wave > level && clear {
            clear = false;
            events.push(json!({"type":"WAVE_SCORE_ONLY"}));
        }
        if !route && !clear {
            return;
        }
    }
    assert!(
        (level - wave).abs() <= 1,
        "CIRCUIT_ILLEGAL PRESTATE_FRONTIER"
    );
    assert!(
        s["boss"]["phase"] == "NONE",
        "CIRCUIT_ILLEGAL ORDINARY_EVENT_DURING_BOSS"
    );
    let (pl, pw, old_lr, old_wr) = (level, wave, lr, wr);
    let mut changes = Vec::new();
    if route {
        if pl <= pw {
            level += 1;
            changes.push("LEVEL_COMMIT");
        } else {
            lr = true;
            changes.push("LEVEL_READY");
        }
    }
    if clear {
        if pw <= pl {
            wave += 1;
            changes.push("WAVE_COMMIT");
        } else {
            wr = true;
            changes.push("WAVE_READY");
        }
    }
    let boss = level == wave && uncleared(level);
    if boss {
        assert!(!lr && !wr, "CIRCUIT_ILLEGAL READY_AT_BOSS_FRONTIER");
        let b = &mut s["boss"];
        b["milestone"] = json!(level);
        b["phase"] = json!("RINGS");
        b["ringsMask"] = json!(0);
        b["refillConsumed"] = json!(false);
        b["hits"] = json!(0);
        b["hurt"] = json!(0);
        changes.push("BOSS_ENTER");
    } else if level == wave && (pl != pw || (route && clear)) {
        add_score(a, s, 500, events);
        s["player"]["wing"] = json!((n(&s["player"]["wing"]) + 4).min(64));
        serial += 1;
        changes.push("CIRCUIT_SYNC");
        if old_lr && !route {
            lr = false;
            level += 1;
            changes.push("LEVEL_READY_COMMIT");
        } else if old_wr && !clear {
            wr = false;
            wave += 1;
            changes.push("WAVE_READY_COMMIT");
        }
    }
    s["circuit"] = json!({"levelCursor":level,"waveCursor":wave,"levelReady":lr,
        "waveReady":wr,"syncSerial":serial});
    for change in changes {
        events.push(json!({"type":change}));
    }
    s["_bossEnter"] = json!(boss);
    let arena = level.min(wave);
    let activate = boss || s["world"]["contentId"] != format!("L{arena:02}");
    s["_newArena"] = json!(activate);
    if !activate {
        let rings = if level > wave {
            "SCORE_ONLY"
        } else {
            "PROGRESSION"
        };
        let combat = if wave > level {
            "SCORE_ONLY"
        } else {
            "PROGRESSION"
        };
        s["objectives"]["routeId"] = json!(format!("L{arena:02}_{rings}"));
        s["objectives"]["waveId"] = json!(format!("W{arena:02}_{combat}"));
    }
    checkpoint(events, "CIRCUIT_TRANSACTION");
}

/// Shared trial and duel clock. All platforms store the same tick to preserve
/// the remaining time in both old checkpoints and fresh saves.
pub(super) fn boss_stage(a: &V, s: &mut V, c: &V, events: &mut Vec<V>) {
    if c["kind"] != "BOSS" || flag(&s["_transitionStarted"]) {
        return;
    }
    let trial = s["boss"]["phase"] == "RINGS";
    let entrance = s["boss"]["phase"] == "TRANSITION";
    let duel = s["boss"]["phase"] == "DUEL";
    if !(trial && can_collect(s) || entrance || duel && n(&s["boss"]["hurt"]) == 0) {
        return;
    }
    let t = n(&s["world"]["platforms"][0]["tick"]) + 1;
    for p in list(&mut s["world"]["platforms"]) {
        p["tick"] = json!(t);
    }
    if trial && t >= TRIAL {
        s["boss"]["ringsMask"] = json!(0);
        s["player"]["wing"] = a["sim_constants"]["wingMax"].clone();
        activate_arena(a, s, events);
        events.push(json!({"type":"BOSS_TRIAL_TIMEOUT","milestone":s["boss"]["milestone"]}));
        checkpoint(events, "BOSS_TRIAL_RETRY");
    }
    if !entrance {
        return;
    }
    let tr = &c["record"]["transition"];
    let duel = &c["record"]["duel"];
    s["_locked"] = json!(true);
    if t == n(&tr["removePlatformsAt"]) {
        for p in list(&mut s["world"]["platforms"]) {
            if p["id"] != "GROUND" {
                p["collidable"] = json!(false);
                p["phase"] = json!("REMOVED");
            }
        }
        events.push(json!({"type":"BOSS_PLATFORMS_REMOVED","phaseTick":t}));
    }
    if t == n(&tr["restoreGroundAt"]) {
        for p in list(&mut s["world"]["platforms"]) {
            if p["id"] == "GROUND" {
                p["collidable"] = json!(true);
                p["phase"] = json!("DUEL_GROUND");
                break;
            }
        }
        events.push(json!({"type":"BOSS_GROUND_RESTORED","phaseTick":t}));
    }
    if t == n(&tr["placeActorsAt"]) {
        let mut player = empty_player(n(&duel["playerSpawn"][0]), n(&duel["playerSpawn"][1]));
        player["wing"] = s["player"]["wing"].clone();
        s["player"] = player;
        let id = n(&s["sim"]["nextActorId"]);
        let pos = &duel["bossSpawn"];
        s["actors"] = json!([{"id":id,"kind":"RIVAL","class":"BOSS","ghost":duel["ghost"],
            "tier":duel["tier"],"lifecycle":"MOUNTED","x":UNIT*n(&pos[0]),"y":UNIT*n(&pos[1]),
            "vx":0,"vy":0,"facing":-1,"phase":0,"timer":0,"rngDraws":0}]);
        s["sim"]["nextActorId"] = json!(id + 1);
        s["objectives"]["authorizedActorIds"] = json!([id]);
        s["objectives"]["spawnCursor"] = json!(1);
        s["boss"]["hits"] = json!(0);
        s["boss"]["hurt"] = json!(0);
        events.push(json!({"type":"BOSS_ACTORS_PLACED","phaseTick":t,"actor":id}));
    }
    if t >= boss_clock_start(c) {
        s["boss"]["phase"] = json!("DUEL");
        if !flag(&s["boss"]["refillConsumed"]) {
            s["player"]["wing"] = duel["wingRefill"].clone();
            s["boss"]["refillConsumed"] = json!(true);
            events.push(json!({"type":"WING_REFILL","wing":duel["wingRefill"]}));
        }
        events.push(json!({"type":"BOSS_DUEL_UNLOCK","phaseTick":t}));
        checkpoint(events, "BOSS_DUEL");
    }
}

fn transitions(a: &V, s: &mut V, events: &mut Vec<V>) {
    if flag(&s["_pendingGameOver"]) {
        s["sim"]["shell"] = json!("GAMEOVER");
        events.push(json!({"type":"GAMEOVER"}));
        checkpoint(events, "GAMEOVER");
        return;
    }
    if flag(&s["_deathThisTick"]) {
        events.push(json!({"type":"RESPAWN_SCHEDULED"}));
        checkpoint(events, "DEATH");
    }
    if flag(&s["_bossDefeated"]) {
        let m = s["boss"]["milestone"].clone();
        s["boss"]["phase"] = json!("CLEAR");
        let cleared = list(&mut s["boss"]["cleared"]);
        if !cleared.contains(&m) {
            cleared.push(m.clone());
        }
        let rewards = list(&mut s["oneTime"]["bossRewards"]);
        if !rewards.contains(&m) {
            rewards.push(m.clone());
            add_score(a, s, n(&a["sim_constants"]["courseBonusBase"]), events);
        }
        events.push(json!({"type":"BOSS_CLEAR","milestone":m}));
        enter_cinema(s, n(&m), events);
        events.push(json!({"type":"CHECKPOINT_REQUEST","reason":"BOSS_CLEAR","forced":true}));
        return;
    }
    if flag(&s["_newArena"]) {
        activate_arena(a, s, events);
        checkpoint(
            events,
            if flag(&s["_bossEnter"]) {
                "BOSS_ENTER"
            } else {
                "ARENA_ACTIVATE"
            },
        );
        return;
    }
    if flag(&s["_arcadeCourseAdvance"]) {
        let c = arena_content(a, s);
        s["world"]["contentId"] = c["contentId"].clone();
        s["world"]["platforms"] = build_platforms(&c);
        events.push(json!({"type":"ARENA_ACTIVATE","contentId":c["contentId"],"audioState":c["audioState"]}));
    }
    if flag(&s["_arcadeWaveAdvance"]) {
        s["actors"] = json!([]);
        s["objectives"]["authorizedActorIds"] = json!([]);
        events.push(json!({"type":"WAVE_INTRO"}));
    }
}

const STORY_FLAGS: [&str; 5] = [
    "signalKnown",
    "oldCircuitKnown",
    "fractureKnown",
    "warningKnown",
    "circuitReleased",
];

fn chapter(m: i64) -> usize {
    MILESTONES
        .iter()
        .position(|&v| v == m)
        .expect("unknown film milestone")
}

fn film_state(m: i64) -> V {
    let film = if m == 0 {
        String::new()
    } else {
        format!("SKY_{}", chapter(m) + 1)
    };
    json!({"pending":m,"filmId":film,"shotIndex":0,"shotTick":0,"skipTicks":0,
        "releaseLatched":true,"layoutVersion":2})
}

fn enter_cinema(s: &mut V, m: i64, events: &mut Vec<V>) {
    s["sim"]["shell"] = json!("CINEMA_SKY");
    s["cinema"] = film_state(m);
    events.push(json!({"type":"CINEMA_START","filmId":s["cinema"]["filmId"],"milestone":m}));
}

/// Watched, skipped, and manually advanced films share this commit path.
fn complete_film(a: &V, s: &mut V, events: &mut Vec<V>, how: &str) {
    let m = n(&s["cinema"]["pending"]);
    if m == 0 {
        s["sim"]["shell"] = json!("FILM_END");
        return;
    }
    let index = chapter(m);
    s["story"]["seenMask"] = json!(n(&s["story"]["seenMask"]) | (1_i64 << index));
    s["story"][STORY_FLAGS[index]] = json!(true);
    s["cinema"] = film_state(0);
    let b = &mut s["boss"];
    b["phase"] = json!("NONE");
    b["milestone"] = json!(0);
    b["ringsMask"] = json!(0);
    b["refillConsumed"] = json!(false);
    events.push(json!({"type":"CINEMA_COMPLETE","milestone":m,"how":how}));
    if m == 29 {
        s["story"]["complete"] = json!(true);
        s["sim"]["shell"] = json!("WINNER");
        events.push(json!({"type":"WINNER"}));
    } else {
        let circuit = &mut s["circuit"];
        circuit["levelCursor"] = json!(m + 1);
        circuit["waveCursor"] = json!(m + 1);
        circuit["levelReady"] = json!(false);
        circuit["waveReady"] = json!(false);
        s["sim"]["shell"] = json!("PLAY");
        activate_arena(a, s, events);
    }
    checkpoint(events, "CINEMA_COMPLETE");
}

pub(super) fn step_cinema(a: &V, s: &mut V, input: &PilotInput, events: &mut Vec<V>) {
    const REVEAL: i64 = 24;
    let c = &mut s["cinema"];
    let mut shots: Vec<_> = arr(&a["cinema"]["shots"])
        .iter()
        .filter(|shot| shot["filmId"] == c["filmId"])
        .collect();
    shots.sort_by_key(|shot| n(&shot["shotIndex"]));
    let mut index = n(&c["shotIndex"]) as usize;
    let mut tick = n(&c["shotTick"]);
    let hold = n(&a["cinema"]["skipHoldTicks"]);
    let press = input.flap.is_some() && !flag(&c["releaseLatched"]);
    if press {
        c["releaseLatched"] = json!(true);
        c["skipTicks"] = json!(1);
        if tick < REVEAL {
            tick = REVEAL;
            events.push(
                json!({"type":"CINEMA_HOLD","shotIndex":index,"shotId":shots[index]["shotId"]}),
            );
        } else {
            index += 1;
            tick = 0;
            c["shotIndex"] = json!(index);
            events.push(json!({"type":"CINEMA_ADVANCE","shotIndex":index}));
            if index >= shots.len() {
                return complete_film(a, s, events, "ADVANCED");
            }
            events.push(
                json!({"type":"CINEMA_SHOT","shotIndex":index,"shotId":shots[index]["shotId"]}),
            );
        }
    }
    if input.held {
        if press || n(&c["skipTicks"]) > 0 {
            if !press {
                c["skipTicks"] = json!((n(&c["skipTicks"]) + 1).min(hold));
            }
            if n(&c["skipTicks"]) >= hold {
                return complete_film(a, s, events, "SKIPPED");
            }
        }
    } else {
        c["skipTicks"] = json!(0);
        c["releaseLatched"] = json!(false);
    }
    let shot = shots[index];
    if tick >= n(&shot["durationTicks"]) {
        index += 1;
        c["shotIndex"] = json!(index);
        c["shotTick"] = json!(0);
        if index >= shots.len() {
            return complete_film(a, s, events, "WATCHED");
        }
        events
            .push(json!({"type":"CINEMA_SHOT","shotIndex":index,"shotId":shots[index]["shotId"]}));
        return;
    }
    let cue = &shot["audioCueTick"];
    if cue == tick || arr(cue).iter().any(|v| v == tick) {
        events.push(json!({"type":"CINEMA_CUE","cue":shot["audioCue"],"shotId":shot["shotId"]}));
    }
    c["shotTick"] = json!(tick + 1);
    if tick + 1 == REVEAL {
        events.push(json!({"type":"CINEMA_HOLD","shotIndex":index,"shotId":shot["shotId"]}));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn authority() -> V {
        serde_json::from_str(include_str!("../assets/world.json")).unwrap()
    }

    #[test]
    fn wraps_at_both_edges_and_respects_hitbox_boundaries() {
        let mut p = empty_player(255, 20);
        let mut r = empty_player(12, 20);
        assert!(!touching(&p, &r, false));
        assert!(touching(&p, &r, true));
        r["x"] = json!(12 * UNIT - 1);
        assert!(touching(&r, &p, false));
        let dx = delta(n(&p["x"]), n(&r["x"]));
        bounce(&authority()["sim_constants"], &mut p, &mut r, dx, true);
        assert!(!touching(&p, &r, false));
        assert_eq!(n(&p["vx"]), -n(&r["vx"]));
    }

    #[test]
    fn last_tick_chest_pass_can_recover_all_fifteen_trial_sparks_without_double_points() {
        let a = authority();
        for m in MILESTONES {
            let mut s = json!({"sim":{"mode":"CAMPAIGN","score":0},"boss":{"phase":"RINGS",
                "milestone":m,"ringsMask":0},"oneTime":{"extraLifeBands":0,"courseAwards":[]},
                "player":empty_player(0,0),"world":{"platforms":[{"tick":0}]}});
            let c = arena_content(&a, &s);
            for (i, ring) in arr(&c["rings"]).iter().enumerate() {
                let mut events = Vec::new();
                s["player"]["x"] = json!(n(&ring["center"][0]) * UNIT - 29 * UNIT / 2);
                s["player"]["y"] = json!(n(&ring["center"][1]) * UNIT - 15 * UNIT / 2);
                s["player"]["vy"] = json!(-300);
                s["world"]["platforms"][0]["tick"] = json!(0);
                trial_rings(&a, &mut s, &c, &mut events);
                assert!(events.is_empty());
                s["player"]["vy"] = json!(100);
                trial_rings(&a, &mut s, &c, &mut events);
                assert_eq!(events.len(), 1);
                assert_eq!(s["boss"]["ringsMask"], 1 << i);
                s["boss"]["ringsMask"] = json!(0);
                s["player"]["vy"] = json!(-300);
                s["world"]["platforms"][0]["tick"] = json!(TRIAL);
                trial_rings(&a, &mut s, &c, &mut events);
                assert_eq!(events.len(), 2);
                assert_eq!(s["boss"]["ringsMask"], 1 << i);
                assert_eq!(s["sim"]["score"], 500 * (i + 1));
                s["boss"]["ringsMask"] = json!(0);
            }
        }
    }

    #[test]
    fn catching_an_egg_on_its_last_tick_suppresses_hatch() {
        let a = authority();
        let c = json!({"kind":"NORMAL","rosterList":[]});
        let mut s = json!({"sim":{"mode":"CAMPAIGN","score":0},"player":empty_player(16,50),
            "objectives":{"authorizedActorIds":[7]},"oneTime":{"extraLifeBands":0},"_lifecycle":[],
            "actors":[{"id":7,"lifecycle":"EGG","timer":0,"x":16*UNIT,"y":50*UNIT}]});
        let mut events = Vec::new();
        joust(&a, &mut s, &c, &mut events);
        lifecycle(&a, &mut s, &c, &mut events);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0]["type"], "EGG");
        assert_eq!(s["sim"]["score"], EGG_SCORE);
        assert!(arr(&s["actors"]).is_empty());
        assert!(arr(&s["objectives"]["authorizedActorIds"]).is_empty());
    }

    #[test]
    fn first_press_needs_release_and_held_skip_ends_the_last_film_once() {
        let a = crate::game::engine().authority;
        let mut s = json!({"story":{"seenMask":15},"sim":{},"boss":{"phase":"CLEAR"}});
        let mut events = Vec::new();
        let press = PilotInput {
            flap: Some(Flap::Climb),
            held: true,
            ..Default::default()
        };
        enter_cinema(&mut s, 29, &mut events);
        step_cinema(&a, &mut s, &press, &mut events);
        assert_eq!(s["cinema"]["skipTicks"], 0);
        step_cinema(&a, &mut s, &PilotInput::default(), &mut events);
        step_cinema(&a, &mut s, &press, &mut events);
        assert_eq!(s["cinema"]["shotTick"], 25);
        for _ in 1..n(&a["cinema"]["skipHoldTicks"]) {
            assert_eq!(s["sim"]["shell"], "CINEMA_SKY");
            step_cinema(
                &a,
                &mut s,
                &PilotInput {
                    held: true,
                    ..Default::default()
                },
                &mut events,
            );
        }
        assert_eq!(s["sim"]["shell"], "WINNER");
        assert_eq!(s["story"]["seenMask"], 31);
        assert!(flag(&s["story"]["complete"]));
        assert_eq!(events[2]["how"], "SKIPPED");
        complete_film(&a, &mut s, &mut events, "WATCHED");
        assert_eq!(events.iter().filter(|e| e["type"] == "WINNER").count(), 1);
    }
}
