//! Reads a state back from canonical JSON (scratch tool).
use struthio::sim::state::*;
use struthio::sim::tower::ISLANDS;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i64),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}
impl Json {
    pub fn parse(text: &str) -> Json {
        let mut rest = text.as_bytes();
        let value = value(&mut rest);
        assert!(rest.is_empty(), "trailing text");
        value
    }
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Map(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn at(&self, key: &str) -> &Json {
        self.get(key).unwrap_or_else(|| panic!("no {key}"))
    }
    pub fn int(&self) -> i64 {
        match self {
            Json::Int(n) => *n,
            other => panic!("not an integer: {other:?}"),
        }
    }
    pub fn flag(&self) -> bool {
        match self {
            Json::Bool(b) => *b,
            other => panic!("not a flag: {other:?}"),
        }
    }
    pub fn text(&self) -> &str {
        match self {
            Json::Text(t) => t,
            other => panic!("not text: {other:?}"),
        }
    }
    pub fn list(&self) -> &[Json] {
        match self {
            Json::List(l) => l,
            other => panic!("not a list: {other:?}"),
        }
    }
}
fn eat(rest: &mut &[u8], token: &str) -> bool {
    let found = rest.starts_with(token.as_bytes());
    if found {
        *rest = &rest[token.len()..];
    }
    found
}
fn string(rest: &mut &[u8]) -> String {
    assert!(eat(rest, "\""));
    let end = rest.iter().position(|b| *b == b'"').expect("closing quote");
    let text = String::from_utf8(rest[..end].to_vec()).unwrap();
    *rest = &rest[end + 1..];
    text
}
fn value(rest: &mut &[u8]) -> Json {
    if eat(rest, "null") {
        Json::Null
    } else if eat(rest, "true") {
        Json::Bool(true)
    } else if eat(rest, "false") {
        Json::Bool(false)
    } else if rest[0] == b'"' {
        Json::Text(string(rest))
    } else if eat(rest, "[") {
        let mut items = Vec::new();
        while !eat(rest, "]") {
            eat(rest, ",");
            items.push(value(rest));
        }
        Json::List(items)
    } else if eat(rest, "{") {
        let mut fields = Vec::new();
        while !eat(rest, "}") {
            eat(rest, ",");
            let key = string(rest);
            assert!(eat(rest, ":"));
            fields.push((key, value(rest)));
        }
        Json::Map(fields)
    } else {
        let end = rest.iter().position(|b| !(b.is_ascii_digit() || *b == b'-')).unwrap_or(rest.len());
        let n = std::str::from_utf8(&rest[..end]).unwrap().parse().expect("an integer");
        *rest = &rest[end..];
        Json::Int(n)
    }
}

/// Why a JavaScript state has no Rust twin.
pub fn state(json: &Json) -> Result<State, String> {
    let (sim, p, tower, run) = (json.at("sim"), json.at("player"), json.at("tower"), json.at("run"));
    let island = |id: &str| ISLANDS.iter().position(|i| i.id == id).ok_or(format!("unknown island {id}"));
    let body = |j: &Json| Body { x: j.at("x").int(), y: j.at("y").int(), vx: j.at("vx").int(), vy: j.at("vy").int() };
    let mut actors = Vec::new();
    for a in json.at("actors").list() {
        actors.push(Actor {
            id: a.at("id").int(),
            kind: Kind::from_name(a.at("kind").text()).ok_or("kind")?,
            class: Class::from_name(a.at("class").text()).ok_or("class")?,
            ghost: Ghost::from_name(a.at("ghost").text()).ok_or("ghost")?,
            tier: a.at("tier").int(),
            life: Life::from_name(a.at("lifecycle").text()).ok_or("lifecycle")?,
            body: body(a),
            facing: a.at("facing").int(),
            phase: a.at("phase").int(),
            timer: a.at("timer").int(),
            rng_draws: a.at("rngDraws").int(),
            awarded: a.get("joustAwarded").map(Json::flag),
        });
    }
    let saved = json.at("world").at("platforms").list();
    if saved.len() != ISLANDS.len() {
        return Err(format!("{} platforms", saved.len()));
    }
    let mut platforms = [Platform { tick: 0, rect: [0; 4] }; ISLANDS.len()];
    for (i, q) in saved.iter().enumerate() {
        if q.at("id").text() != ISLANDS[i].id {
            return Err("platform order".into());
        }
        let r = q.at("rect").list();
        platforms[i] = Platform { tick: q.at("tick").int(), rect: [r[0].int(), r[1].int(), r[2].int(), r[3].int()] };
    }
    let grounded = match p.at("groundedPlatformId") {
        Json::Null => None,
        id => Some(island(id.text())?),
    };
    Ok(State {
        tick: sim.at("tick").int(),
        shell: Shell::from_name(sim.at("shell").text()).ok_or("shell")?,
        next_actor_id: sim.at("nextActorId").int(),
        event_serial: sim.at("eventSerial").int(),
        score: sim.at("score").int(),
        lives: sim.at("lives").int(),
        rng: u32::try_from(json.at("rng").at("gameplayState").int()).map_err(|_| "rng")?,
        player: Player {
            body: body(p),
            grounded,
            facing: p.at("facing").int(),
            wing: p.at("wing").int(),
            flap_cooldown: p.at("flapCooldown").int(),
            footing_ticks: p.at("footingTicks").int(),
            lava: Lava::from_name(p.at("lavaPhase").text()).ok_or("lava")?,
            lava_ticks: p.at("lavaTicks").int(),
            invulnerable: p.at("invulnerableTicks").int(),
        },
        climb: Climb {
            round: tower.at("round").int(),
            ring_mask: tower.at("ringMask").int(),
            kills: tower.at("kills").int(),
            check: usize::try_from(tower.at("check").int()).map_err(|_| "check")?,
            go: tower.at("go").flag(),
            hold: tower.at("hold").int(),
            cooldown: tower.at("cooldown").int(),
            mercy: tower.get("mercy").map_or(0, Json::int),
        },
        egg_chain: run.at("eggChain").int(),
        clean: run.at("clean").flag(),
        deaths: run.at("deaths").int(),
        life_bands: run.at("lifeBands").int(),
        platforms,
        actors,
    })
}
