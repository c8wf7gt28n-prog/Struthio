//! 1/256-pixel units. Platform carry precedes integration. Only landings
//! compare fractions, via cross products (avoids floating-point tie breaks).
use super::*;

#[derive(Clone, Copy)]
struct Bounds {
    left: i64,
    right: i64,
    top: i64,
    bottom: i64,
}
const BIRD: Bounds = Bounds {
    left: 8,
    right: 21,
    top: 14,
    bottom: 25,
};
const RIDER: Bounds = Bounds {
    left: 11,
    right: 17,
    top: 15,
    bottom: 25,
};
const EGG: Bounds = Bounds {
    left: 11,
    right: 18,
    top: 17,
    bottom: 25,
};
fn body(r: &V) -> Option<Bounds> {
    match string(&r["lifecycle"]) {
        "MOUNTED" => Some(BIRD),
        "DISMOUNTED" => Some(RIDER),
        "EGG" => Some(EGG),
        _ => None,
    }
}
struct Platform<'a> {
    id: &'a str,
    left: i64,
    top: i64,
    right: i64,
    bottom: i64,
    dx: i64,
    dy: i64,
}
impl Platform<'_> {
    fn overlaps(&self, x: i64, b: Bounds) -> bool {
        [0, -WRAP, WRAP].iter().any(|shift| {
            x + shift + b.left * 256 < self.right && x + shift + b.right * 256 > self.left
        })
    }
}
fn surfaces<'a>(world: &'a V, before: &V) -> Vec<Platform<'a>> {
    arr(&world["platforms"])
        .iter()
        .filter(|p| flag(&p["collidable"]))
        .map(|p| {
            let rect = &p["rect"];
            let left = n(&rect[0]) * 256;
            let top = n(&rect[1]) * 256;
            let (dx, dy) = arr(&before["platforms"])
                .iter()
                .find(|old| flag(&old["collidable"]) && old["id"] == p["id"])
                .map(|old| {
                    (
                        left - n(&old["rect"][0]) * 256,
                        top - n(&old["rect"][1]) * 256,
                    )
                })
                .unwrap_or_default();
            Platform {
                id: string(&p["id"]),
                left,
                top,
                right: left + n(&rect[2]) * 256,
                bottom: top + n(&rect[3]) * 256,
                dx,
                dy,
            }
        })
        .collect()
}
fn footing<'a>(e: &V, b: Bounds, platforms: &[Platform<'a>]) -> Option<&'a str> {
    platforms
        .iter()
        .filter(|p| p.top == n(&e["y"]) + b.bottom * 256 && p.overlaps(n(&e["x"]), b))
        .map(|p| p.id)
        .min()
}
struct Space<'a> {
    k: &'a V,
    platforms: Vec<Platform<'a>>,
    one_way: bool,
}
impl Space<'_> {
    fn carry(&self, e: &mut V, id: &str) {
        if let Some(p) = self.platforms.iter().find(|p| p.id == id) {
            e["x"] = json!((n(&e["x"]) + p.dx).rem_euclid(WRAP));
            e["y"] = json!(n(&e["y"]) + p.dy);
        }
    }
    fn integrate(&self, e: &mut V, b: Bounds, ax: i64, ground: Option<&str>) -> (V, bool) {
        let k = self.k;
        let max = n(&k[if ground.is_some() {
            "maxGroundSpeed"
        } else {
            "maxAirSpeed"
        }]);
        let mut vx = (n(&e["vx"]) + ax).clamp(-max, max);
        let mut vy = n(&e["vy"]);
        vy = if ground.is_none() || vy < 0 {
            (vy + n(&k["gravitySubpxPerTick2"])).min(n(&k["maxFall"]))
        } else {
            0
        };
        let (x, y) = (n(&e["x"]), n(&e["y"]));
        let mut nx = (x + vx).rem_euclid(WRAP);
        let mut ny = y + vy;
        let mut landed = None;
        let mut bump = false;
        if vy >= 0 {
            let mut best = self
                .platforms
                .iter()
                .find(|p| Some(p.id) == ground && p.overlaps(nx, b));
            if best.is_none() {
                let (mut num, mut den) = (0, 1);
                for p in &self.platforms {
                    let (dx, dy) = if ground.is_some() {
                        (0, 0)
                    } else {
                        (p.dx, p.dy)
                    };
                    let distance = p.top - dy - y - b.bottom * 256;
                    let travel = vy - dy;
                    if travel <= 0 || distance < 0 || distance > travel {
                        continue;
                    }
                    let cross_x = x + dx + (vx - dx) * distance / travel;
                    if !p.overlaps(cross_x, b) {
                        continue;
                    }
                    if best.is_none_or(|old| (distance * den, p.id) < (num * travel, old.id)) {
                        best = Some(p);
                        num = distance;
                        den = travel;
                    }
                }
            }
            if let Some(p) = best {
                landed = Some(p.id);
                ny = p.top - b.bottom * 256;
                vy = 0
            }
        } else {
            for p in &self.platforms {
                if self.one_way && p.id != "GROUND" {
                    continue;
                }
                if y + b.top * 256 >= p.bottom && ny + b.top * 256 < p.bottom && p.overlaps(nx, b) {
                    ny = p.bottom - b.top * 256;
                    vy = n(&k["headBumpVy"]);
                    bump = true;
                    break;
                }
            }
        }
        let limit = (n(&k["playTop"]) - b.top) * 256;
        if ny < limit {
            ny = limit;
            if vy < 0 {
                vy = n(&k["headBumpVy"]);
                bump = true
            }
        }
        for p in &self.platforms {
            if landed == Some(p.id) || self.one_way && p.id != "GROUND" {
                continue;
            }
            if ny + b.bottom * 256 <= p.top || ny + b.top * 256 >= p.bottom || !p.overlaps(nx, b) {
                continue;
            }
            if vx > 0 {
                nx = (p.left - b.right * 256).rem_euclid(WRAP)
            } else if vx < 0 {
                nx = (p.right - b.left * 256).rem_euclid(WRAP)
            }
            vx = vx * n(&k["wallBounceNumerator"]) / n(&k["wallBounceDenominator"]);
        }
        e["x"] = json!(nx);
        e["y"] = json!(ny);
        e["vx"] = json!(vx);
        e["vy"] = json!(vy);
        (json!(landed), bump)
    }
}
#[derive(Default)]
pub(super) struct Stroke {
    ax: i64,
    flap: bool,
    side: i64,
    straight: bool,
    correction: bool,
    dart: i64,
}
fn steering(k: &V, p: &V, held: i64) -> i64 {
    let v = n(&p["vx"]);
    let speed = v.abs();
    let ground = !p["groundedPlatformId"].is_null();
    if held == 0 {
        let drag = if ground {
            n(&k["groundFriction"]) + if n(&p["footingTicks"]) < 8 { 8 } else { 0 }
        } else {
            n(&k["airDrag"]) + speed * speed / 32600
        };
        return -v.signum() * speed.min(drag);
    }
    let turn = held * v < 0;
    if ground {
        return held * n(&k[if turn { "skidDecel" } else { "groundAccel" }]);
    }
    held * (n(&k["airAccel"])
        + if turn {
            7 + speed / 42
        } else {
            (n(&k["maxAirSpeed"]) - speed).max(0) / 78
        })
}
pub(super) fn player_intent(a: &V, s: &mut V, i: &PilotInput, events: &mut Vec<V>) -> Stroke {
    let mut it = Stroke::default();
    if !player_active(s) {
        return it;
    }
    let p = &mut s["player"];
    let held = i.steer.map_or(0, Wing::sign);
    if held != 0 {
        p["facing"] = json!(held)
    }
    it.ax = steering(&a["sim_constants"], p, held);
    if let Some(flap) = i.flap {
        if flap == Flap::Straighten {
            it.flap = true;
            it.correction = true;
            events.push(json!({"type":"FLAP_CHORD"}));
        } else if n(&p["flapCooldown"]) == 0 && n(&p["wing"]) > 0 {
            it.flap = true;
            p["wing"] = json!(n(&p["wing"]) - 1);
            p["flapCooldown"] = json!(7);
            p["footingTicks"] = json!(0);
            events.push(json!({"type":"FLAP","kind":flap.label()}));
        }
        it.side = flap.side();
        it.straight = it.flap && it.side == 0;
        if it.straight {
            it.ax = 0;
        }
    }
    if let Some(dart) = i.dart {
        it.dart = dart.sign();
        events.push(json!({"type":"DART","side":dart.label()}));
    }
    it
}
fn apply_stroke(p: &mut V, actors: &V, k: &V, it: Stroke) {
    let max = n(&k["maxAirSpeed"]);
    let impulse = n(&k["flapImpulseSubpxPerTick"]);
    let angled = impulse * 82 / 100;
    if it.flap {
        let mut thrust = impulse;
        if it.side != 0 {
            thrust = angled;
            let vx = n(&p["vx"]);
            let strength = 210 + (-it.side * vx).max(0) / 6;
            p["vx"] = json!((vx + it.side * strength).clamp(-max, max));
            p["facing"] = json!(it.side);
        } else if it.straight {
            if it.correction {
                thrust -= angled
            }
            p["vx"] = json!(0);
        }
        p["vy"] = json!((n(&p["vy"]) - thrust).max(n(&k["flapVyClamp"])));
        p["groundedPlatformId"] = V::Null;
    }
    if it.dart != 0 {
        let target = arr(actors)
            .iter()
            .filter(|r| r["lifecycle"] == "MOUNTED")
            .filter_map(|r| {
                let dx = delta(n(&p["x"]), n(&r["x"]));
                let dy = n(&r["y"]) - n(&p["y"]);
                (dx * it.dart > 0
                    && dx.abs() <= 72 * 256
                    && (4 * 256..=104 * 256).contains(&dy)
                    && dx.abs() <= dy)
                    .then_some((dy + dx.abs(), n(&r["id"]), dx))
            })
            .min();
        let vx = target
            .map(|t| t.2 / 12)
            .unwrap_or(n(&p["vx"]) + it.dart * 96);
        p["vx"] = json!(vx.clamp(-max, max));
        p["vy"] = json!(n(&p["vy"]).max(704.min(n(&k["maxFall"]))));
        p["facing"] = json!(it.dart);
        p["groundedPlatformId"] = V::Null;
        p["footingTicks"] = json!(0);
    }
}
pub(super) fn advance(
    a: &V,
    s: &mut V,
    c: &V,
    it: Stroke,
    intents: Vec<ai::Intent>,
    events: &mut Vec<V>,
) {
    let k = &a["sim_constants"];
    let before = s["world"].clone();
    step_world(c, s);
    let old = surfaces(&before, &V::Null);
    let active = player_active(s);
    let mut p = s["player"].take();
    let mut actors = s["actors"].take();
    let space = Space {
        k,
        platforms: surfaces(&s["world"], &before),
        one_way: c["kind"] == "NORMAL",
    };
    // Repair legacy saves captured during a hazard pulse beneath safe ground.
    if p["lavaPhase"] == "SINK" {
        p["lavaPhase"] = json!("SAFE");
        p["lavaTicks"] = json!(0);
        p["y"] = json!(n(&p["y"]).min((n(&c["platforms"][0]["rect"][1]) - 25) * 256));
        p["vy"] = json!(0);
        p["groundedPlatformId"] = V::Null;
    }
    let floor = p["groundedPlatformId"].take();
    space.carry(&mut p, string(&floor));
    p["groundedPlatformId"] = floor;
    // Hatching and remounting eggs ride along without free movement.
    // Apply carry before the player chooses a dart target.
    for r in actors.as_array_mut().unwrap() {
        let bounds = body(r).or_else(|| (r["kind"] == "EGG").then_some(EGG));
        if let Some(id) = bounds.and_then(|b| footing(r, b, &old)) {
            space.carry(r, id)
        }
    }
    if active {
        let ax = it.ax;
        let flap = it.flap;
        apply_stroke(&mut p, &actors, k, it);
        let ground = p["groundedPlatformId"].take();
        let impact = n(&p["vy"]);
        let (landed, bump) = space.integrate(&mut p, BIRD, ax, ground.as_str());
        let (x, y) = (n(&p["x"]) / 256 + 14, n(&p["y"]) / 256);
        if bump && flap {
            events.push(json!({"type":"HEAD_BUMP","x":x,"y":y+14}))
        }
        if !landed.is_null() {
            if ground.is_null() && impact >= 384 {
                events.push(json!({"type":"LAND","platform":landed,"x":x,"y":y+25,"impact":impact}))
            }
            let ticks = n(&p["footingTicks"]) + 1;
            p["footingTicks"] = json!(ticks);
            let age = ticks - n(&k["wingRechargeArmTicks"]);
            if age >= 0
                && age % n(&k["wingRechargeIntervalTicks"]) == 0
                && n(&p["wing"]) < n(&k["wingMax"])
            {
                p["wing"] = json!(n(&p["wing"]) + 1)
            }
        } else {
            p["footingTicks"] = json!(0)
        }
        p["groundedPlatformId"] = landed;
        if p["lavaPhase"] == "RESCUED" {
            p["lavaPhase"] = json!("SAFE")
        }
    }
    let mut changes = vec![];
    for (r, intent) in actors.as_array_mut().unwrap().iter_mut().zip(intents) {
        let Some(b) = body(r) else { continue };
        let ground = footing(r, b, &space.platforms);
        let mounted = r["lifecycle"] == "MOUNTED";
        let egg = r["lifecycle"] == "EGG";
        let vx = n(&r["vx"]);
        let mut ax = 0;
        if egg {
            r["vx"] = json!(0)
        } else if intent.dir != 0 {
            r["facing"] = json!(intent.dir);
            ax = intent.dir
                * n(&k[if ground.is_some() {
                    "groundAccel"
                } else {
                    "airAccel"
                }]);
        } else {
            let friction = if intent.brake {
                "skidDecel"
            } else if mounted && ground.is_some() {
                "groundFriction"
            } else {
                "airDrag"
            };
            ax = -vx.signum() * vx.abs().min(n(&k[friction]));
        }
        if intent.flap {
            r["vy"] =
                json!((n(&r["vy"]) - n(&k["flapImpulseSubpxPerTick"])).max(n(&k["flapVyClamp"])))
        }
        let (landed, _) = space.integrate(r, b, ax, ground);
        if egg {
            r["vx"] = json!(vx)
        }
        if !mounted && !egg && !landed.is_null() && r["timer"] == 0 {
            changes.push(json!({"id":r["id"],"to":"EGG"}))
        }
    }
    s["_lifecycle"] = V::Array(changes);
    s["actors"] = actors;
    s["player"] = p;
}
