//! The state of a run as the old game wrote it down: canonical JSON, with
//! the keys in the order of the alphabet, no spaces, and whole numbers only.
//! Each part is written and read side by side.
//!
//! Writing takes each struct apart whole, so a field that is added to one of
//! them and forgotten here does not compile. Reading takes nothing on trust: a
//! state that the rules could not have left behind (an island the tower does
//! not have, a wing fuller than full) is refused.
use std::fmt::{self, Write};
use std::ops::RangeInclusive;

use super::fields::Fields;
use super::json::{Json, LARGEST_NUMBER};
use crate::sim::rivals::Plan;
use crate::sim::rules::{
    EXTRA_LIFE_EVERY, FLAP_COOLDOWN, HIGHEST_TIER, LAVA_Y_PX, MAX_LIVES,
    MOST_MERCY, PIXEL, WING_MAX, next_life_at,
};
use crate::sim::state::{
    Actor, Body, Class, Climb, Ghost, Kind, Lava, Life, Platform, Player,
    Shell, State, VERSION,
};
use crate::sim::tower::{ALL_RINGS, GOLD_TAKEN, ISLAND_COUNT, ISLANDS, Island};

/// The state as text.
pub fn write(state: &State) -> String {
    let mut text = String::new();
    write_state(&mut text, state).expect("writing to a string");
    text
}

/// Where the lava lies, in subpixels: 256 to a pixel.
const LAVA_Y: i64 = LAVA_Y_PX * PIXEL;

fn write_state(out: &mut String, state: &State) -> fmt::Result {
    #[rustfmt::skip]
    let State {
        tick, shell, next_actor_id, event_serial, score, lives, rng, player,
        climb, egg_chain, clean, deaths, life_bands, platforms, actors,
    } = state;
    let shell = shell.name();
    write!(out, r#"{{"actors":["#)?;
    for (i, actor) in actors.iter().enumerate() {
        out.push_str(if i > 0 { "," } else { "" });
        write_actor(out, actor)?;
    }
    write!(out, r#"],"player":"#)?;
    write_player(out, player)?;
    write!(out, r#","rng":{{"gameplayState":{rng}}},"#)?;
    write!(out, r#""run":{{"clean":{clean},"deaths":{deaths},"#)?;
    write!(out, r#""eggChain":{egg_chain},"lifeBands":{life_bands}}},"#)?;
    write!(out, r#""sim":{{"eventSerial":{event_serial},"lives":{lives},"#)?;
    write!(out, r#""nextActorId":{next_actor_id},"score":{score},"#)?;
    write!(out, r#""shell":"{shell}","tick":{tick}}},"tower":"#)?;
    write_climb(out, climb)?;
    write!(out, r#","version":{VERSION},"world":{{"lavaY":{LAVA_Y},"#)?;
    write!(out, r#""platforms":["#)?;
    for (i, (island, now)) in ISLANDS.iter().zip(platforms).enumerate() {
        out.push_str(if i > 0 { "," } else { "" });
        write_island(out, island, now)?;
    }
    write!(out, "]}}}}")
}

/// Counts and clocks, whether they go up or down: never less than nothing.
const COUNT: RangeInclusive<i64> = 0..=LARGEST_NUMBER;
/// Numbers that begin at one: rounds and the names of actors.
const ORDINAL: RangeInclusive<i64> = 1..=LARGEST_NUMBER;

/// The state that stored JSON holds, if the rules could have left it behind.
pub(super) fn read(json: &Json) -> Option<State> {
    let mut fields = Fields::of(json)?;
    fields.number("version", VERSION..=VERSION)?;
    let mut sim = fields.object("sim")?;
    let mut rng = fields.object("rng")?;
    let mut run = fields.object("run")?;
    let draw = rng.number("gameplayState", 0..=i64::from(u32::MAX))?;
    let state = State {
        tick: sim.number("tick", COUNT)?,
        shell: sim.named("shell", Shell::from_name)?,
        next_actor_id: sim.number("nextActorId", ORDINAL)?,
        event_serial: sim.number("eventSerial", COUNT)?,
        score: sim.number("score", COUNT)?,
        lives: sim.number("lives", 0..=MAX_LIVES)?,
        rng: u32::try_from(draw).ok()?,
        player: read_player(fields.field("player")?)?,
        climb: read_climb(fields.field("tower")?)?,
        egg_chain: run.number("eggChain", COUNT)?,
        clean: run.bool("clean")?,
        deaths: run.number("deaths", COUNT)?,
        life_bands: run.number("lifeBands", COUNT)?,
        platforms: read_islands(fields.field("world")?)?,
        actors: read_actors(fields.field("actors")?)?,
    };
    sim.end()?;
    rng.end()?;
    run.end()?;
    fields.end()?;
    let possible = everybody_has_a_number(&state) && lives_are_settled(&state);
    possible.then_some(state)
}

/// They arrived one after the other, each with a number of its own, and the
/// next to arrive gets one that nobody has.
fn everybody_has_a_number(state: &State) -> bool {
    let ids = state.actors.iter().map(|actor| actor.id);
    ids.chain([state.next_actor_id]).is_sorted_by(|a, b| a < b)
}

/// The rules hand out every extra life a score has earned the moment it is
/// earned, by counting up to the score; so a save that claims a great score
/// with its extra lives still owed, or more of them handed out than its score
/// could have earned, is not one the rules left. The greatest score a save can
/// hold would have them counting for minutes while the picture stands still.
/// (Before the first is earned, a save may claim that it was: that does no
/// harm.)
fn lives_are_settled(state: &State) -> bool {
    let most = state.score / EXTRA_LIFE_EVERY + 1;
    state.life_bands <= most && state.score < next_life_at(state.life_bands)
}

fn write_player(out: &mut String, player: &Player) -> fmt::Result {
    #[rustfmt::skip]
    let Player {
        body: Body { x, y, vx, vy }, grounded, facing, wing, flap_cooldown,
        footing_ticks, lava, lava_ticks, invulnerable,
    } = player;
    let lava = lava.name();
    write!(out, r#"{{"facing":{facing},"flapCooldown":{flap_cooldown},"#)?;
    write!(out, r#""footingTicks":{footing_ticks},"groundedPlatformId":"#)?;
    match grounded {
        Some(island) => write!(out, r#""{}""#, ISLANDS[*island].id)?,
        None => write!(out, "null")?,
    }
    write!(out, r#","invulnerableTicks":{invulnerable},"#)?;
    write!(out, r#""lavaPhase":"{lava}","lavaTicks":{lava_ticks},"#)?;
    write!(out, r#""vx":{vx},"vy":{vy},"wing":{wing},"x":{x},"y":{y}}}"#)
}

fn read_player(json: &Json) -> Option<Player> {
    let mut fields = Fields::of(json)?;
    let grounded = match fields.field("groundedPlatformId")? {
        Json::Null => None,
        Json::Text(id) => {
            Some(ISLANDS.iter().position(|island| island.id == id)?)
        }
        _ => return None,
    };
    let player = Player {
        body: read_body(&mut fields)?,
        grounded,
        facing: read_facing(&mut fields)?,
        wing: fields.number("wing", 0..=WING_MAX)?,
        flap_cooldown: fields.number("flapCooldown", 0..=FLAP_COOLDOWN)?,
        footing_ticks: fields.number("footingTicks", COUNT)?,
        lava: fields.named("lavaPhase", Lava::from_name)?,
        lava_ticks: fields.number("lavaTicks", COUNT)?,
        invulnerable: fields.number("invulnerableTicks", COUNT)?,
    };
    fields.end()?;
    Some(player)
}

/// Places, in subpixels. The tower is under half a million subpixels tall;
/// this is far outside it and still far too small to overflow the physics.
const PLACE: RangeInclusive<i64> = -(1 << 24)..=1 << 24;
/// Speeds, in subpixels a tick. The fastest thing in the game is under 4096.
const SPEED: RangeInclusive<i64> = -(1 << 16)..=1 << 16;

fn read_body(fields: &mut Fields) -> Option<Body> {
    Some(Body {
        x: fields.number("x", PLACE)?,
        y: fields.number("y", PLACE)?,
        vx: fields.number("vx", SPEED)?,
        vy: fields.number("vy", SPEED)?,
    })
}

fn read_facing(fields: &mut Fields) -> Option<i64> {
    fields.number("facing", -1..=1).filter(|facing| *facing != 0)
}

fn write_climb(out: &mut String, climb: &Climb) -> fmt::Result {
    #[rustfmt::skip]
    let Climb {
        round, ring_mask, kills, check, go, hold, cooldown, mercy,
    } = climb;
    write!(out, r#"{{"check":{check},"cooldown":{cooldown},"#)?;
    write!(out, r#""go":{go},"hold":{hold},"kills":{kills},"#)?;
    write!(out, r#""mercy":{mercy},"ringMask":{ring_mask},"round":{round}}}"#)
}

/// Every ring taken and the gold one too.
const EVERY_RING: i64 = ALL_RINGS | GOLD_TAKEN;
/// The old game's own bounds, in ticks. The rules ask for 75 and for 240 at
/// the most.
const LONGEST_HOLD: i64 = 600;
const LONGEST_COOLDOWN: i64 = 1000;

fn read_climb(json: &Json) -> Option<Climb> {
    let mut fields = Fields::of(json)?;
    let check = fields.number("check", 0..=ISLAND_COUNT as i64 - 1)?;
    let climb = Climb {
        round: fields.number("round", ORDINAL)?,
        ring_mask: fields.number("ringMask", 0..=EVERY_RING)?,
        kills: fields.number("kills", COUNT)?,
        check: usize::try_from(check).ok()?,
        go: fields.bool("go")?,
        hold: fields.number("hold", 0..=LONGEST_HOLD)?,
        cooldown: fields.number("cooldown", 0..=LONGEST_COOLDOWN)?,
        // Builds before the mercy rule saved none, and played as if it were
        // nought.
        mercy: if fields.has("mercy") {
            fields.number("mercy", 0..=MOST_MERCY)?
        } else {
            0
        },
    };
    fields.end()?;
    Some(climb)
}

fn write_actor(out: &mut String, actor: &Actor) -> fmt::Result {
    #[rustfmt::skip]
    let Actor {
        id, kind, class, ghost, tier, life, body: Body { x, y, vx, vy },
        facing, plan, timer, rng_draws, awarded,
    } = actor;
    let (class, ghost) = (class.name(), ghost.name());
    let (kind, life, phase) = (kind.name(), life.name(), packed(*plan));
    write!(out, r#"{{"class":"{class}","facing":{facing},"#)?;
    write!(out, r#""ghost":"{ghost}","id":{id},"#)?;
    if let Some(awarded) = awarded {
        write!(out, r#""joustAwarded":{awarded},"#)?;
    }
    write!(out, r#""kind":"{kind}","lifecycle":"{life}","phase":{phase},"#)?;
    write!(out, r#""rngDraws":{rng_draws},"tier":{tier},"timer":{timer},"#)?;
    write!(out, r#""vx":{vx},"vy":{vy},"x":{x},"y":{y}}}"#)
}

/// The most rivals, riders and eggs a save may hold, as in the old game.
pub(super) const MOST_ACTORS: usize = 16;

fn read_actors(json: &Json) -> Option<Vec<Actor>> {
    let list = json.list().filter(|list| list.len() <= MOST_ACTORS)?;
    list.iter().map(read_actor).collect()
}

fn read_actor(json: &Json) -> Option<Actor> {
    let mut fields = Fields::of(json)?;
    let actor = Actor {
        id: fields.number("id", ORDINAL)?,
        kind: fields.named("kind", Kind::from_name)?,
        class: fields.named("class", Class::from_name)?,
        ghost: fields.named("ghost", Ghost::from_name)?,
        tier: fields.number("tier", 0..=HIGHEST_TIER)?,
        life: fields.named("lifecycle", Life::from_name)?,
        body: read_body(&mut fields)?,
        facing: read_facing(&mut fields)?,
        plan: unpacked(fields.number("phase", COUNT)?),
        timer: fields.number("timer", COUNT)?,
        rng_draws: fields.number("rngDraws", COUNT)?,
        awarded: if fields.has("joustAwarded") {
            Some(fields.bool("joustAwarded")?)
        } else {
            None
        },
    };
    fields.end()?;
    Some(actor)
}

/// A rival's plan in one number, as the old game kept it: bits 0 and 1 say
/// where it steers, bit 2 that it wants to beat its wings, bits 3 to 6 how long
/// they rest, and all the others how long the plan still stands.
fn packed(plan: Plan) -> i64 {
    let dir = match plan.dir {
        -1 => 1,
        1 => 2,
        _ => 0,
    };
    let wants_flap = i64::from(plan.wants_flap);
    plan.window << 7 | plan.flap_cooldown << 3 | wants_flap << 2 | dir
}

fn unpacked(phase: i64) -> Plan {
    Plan {
        window: phase >> 7,
        flap_cooldown: phase >> 3 & 15,
        wants_flap: phase & 4 != 0,
        dir: match phase & 3 {
            1 => -1,
            2 => 1,
            _ => 0,
        },
    }
}

fn write_island(
    out: &mut String,
    island: &Island,
    now: &Platform,
) -> fmt::Result {
    let (id, phase) = (island.id, island.motion());
    let Platform { tick, rect: [x, y, w, h] } = now;
    write!(out, r#"{{"collidable":true,"id":"{id}","phase":"{phase}","#)?;
    write!(out, r#""rect":[{x},{y},{w},{h}],"tick":{tick}}}"#)
}

/// The islands where the save left them. The state keeps only what moves;
/// everything else a save says about the world must be what this tower is,
/// or the save is of some other tower.
fn read_islands(world: &Json) -> Option<[Platform; ISLAND_COUNT]> {
    let mut fields = Fields::of(world)?;
    fields.number("lavaY", LAVA_Y..=LAVA_Y)?;
    let list = fields.field("platforms")?.list()?;
    fields.end()?;
    if list.len() != ISLAND_COUNT {
        return None;
    }
    let pairs = ISLANDS.iter().zip(list);
    let islands = pairs.map(|(island, json)| read_island(island, json));
    islands.collect::<Option<Vec<Platform>>>()?.try_into().ok()
}

fn read_island(island: &Island, json: &Json) -> Option<Platform> {
    let mut fields = Fields::of(json)?;
    let named = fields.field("id")?.text()? == island.id
        && fields.field("phase")?.text()? == island.motion();
    let solid = fields.bool("collidable")?;
    let tick = fields.number("tick", COUNT)?;
    let rect = fields.field("rect")?.list()?;
    fields.end()?;
    let now = island.at(tick);
    let in_place = now.tick == tick
        && rect.iter().map(Json::number).eq(now.rect.map(Some));
    (named && solid && in_place).then_some(now)
}
