//! The run in progress as stored text, in exactly the old game's form: a
//! record of four fields, where `payload` is the whole state of the run and
//! `checksum` is the SHA-256 of the record in canonical JSON with the
//! checksum itself set to sixty-four zeros.
//!
//! `read` takes nothing on trust. Text that is not a record, a record of
//! another format, a state the rules could not have reached (an island the
//! tower does not have, a wing fuller than full) and a record whose checksum
//! does not match are each refused, and never with a panic.
//!
//! ```
//! use struthio::save::run;
//! use struthio::sim::State;
//!
//! let state = State::new(7);
//! let text = run::write(&state);
//! assert_eq!(run::read(&text), Ok(state));
//! assert_eq!(run::read(&text.replace("\"lives\":11", "\"lives\":10")), Err(run::Rejected::Checksum));
//! ```
use super::json::{Json, LARGEST_NUMBER};
use crate::sim::digest::{sha256_hex, state_json};
use crate::sim::physics::platform_at;

use crate::sim::rules::{
    EXTRA_LIFE_EVERY, FIRST_EXTRA_LIFE, FLAP_COOLDOWN, LAVA_Y_PX, MAX_LIVES,
    WING_MAX,
};

use crate::sim::state::{
    Actor, Body, Class, Climb, Ghost, Kind, Lava, Life, Platform, Player,
    Shell, State, VERSION,
};

use crate::sim::tower::{ISLAND_COUNT, ISLANDS, Motion};
use std::ops::RangeInclusive;

/// What every saved run calls itself.
pub const FORMAT: &str = "struthio-arcade-save";
/// The version of the record around the state. The state carries its own.
pub const FORMAT_VERSION: i64 = 1;

/// Why stored text was not taken for a run. The old game gave the same
/// reasons, and looked for them in the same order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rejected {
    /// Not JSON, or not a record at all: a write cut short looks like this.
    Parse,
    /// Somebody else's record, or one from a version not yet written.
    UnknownFormat,
    /// Not a state the rules could have left behind.
    Schema,
    /// Changed since it was written.
    Checksum,
}

/// The run as text to store.
pub fn write(state: &State) -> String {
    let payload = state_json(state);
    let checksum = sha256_hex(canonical_record(UNSIGNED, &payload).as_bytes());
    format!(
        r#"{{"format":"{FORMAT}","version":{FORMAT_VERSION},"payload":{payload},"checksum":"{checksum}"}}"#
    )
}

/// The run that stored text holds.
pub fn read(text: &str) -> Result<State, Rejected> {
    let record = Json::read(text).map_err(|_| Rejected::Parse)?;
    if !matches!(record, Json::Object(_) | Json::List(_)) {
        return Err(Rejected::Parse);
    }
    let format = record.field("format").and_then(Json::text);
    let version = record.field("version").and_then(Json::number);
    if format != Some(FORMAT) || version != Some(FORMAT_VERSION) {
        return Err(Rejected::UnknownFormat);
    }
    let (state, payload, checksum) =
        record_parts(&record).ok_or(Rejected::Schema)?;
    // The sum is over the payload as it was stored, which an earlier build
    // may have written with fewer fields than this one writes.
    if sha256_hex(canonical_record(UNSIGNED, &payload.canonical()).as_bytes())
        != checksum
    {
        return Err(Rejected::Checksum);
    }
    Ok(state)
}

/// The checksum a record carries while its own checksum is being taken.
const UNSIGNED: &str =
    "0000000000000000000000000000000000000000000000000000000000000000";

/// The text the checksum is taken over: the record with its keys sorted.
fn canonical_record(checksum: &str, payload: &str) -> String {
    format!(
        r#"{{"checksum":"{checksum}","format":"{FORMAT}","payload":{payload},"version":{FORMAT_VERSION}}}"#
    )
}

/// The state a record holds, the payload it was read from, and the checksum
/// the record claims.
fn record_parts(record: &Json) -> Option<(State, &Json, &str)> {
    let mut fields = Fields::of(record)?;
    fields.field("format")?;
    fields.field("version")?;
    let payload = fields.field("payload")?;
    let checksum = fields.field("checksum")?.text()?;
    fields.end()?;
    let well_formed = checksum.len() == UNSIGNED.len()
        && checksum.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    well_formed.then_some((state(payload)?, payload, checksum))
}

/// Counts and clocks: anything that only ever goes up from nothing.
const COUNT: RangeInclusive<i64> = 0..=LARGEST_NUMBER;
/// Numbers that begin at one: rounds and the names of actors.
const ORDINAL: RangeInclusive<i64> = 1..=LARGEST_NUMBER;
/// Places, in subpixels. The tower is under half a million subpixels tall;
/// this is far outside it and still far too small to overflow the physics.
const PLACE: RangeInclusive<i64> = -(1 << 24)..=1 << 24;
/// Speeds, in subpixels a tick. The fastest thing in the game is under 4096.
const SPEED: RangeInclusive<i64> = -(1 << 16)..=1 << 16;
/// The most rivals, riders and eggs a save may hold.
const MOST_ACTORS: usize = 16;
/// Every ring taken and the gold one too.
const EVERY_RING: i64 = 127;
const MOST_MERCY: i64 = 9;
const LONGEST_HOLD: i64 = 600;
const LONGEST_COOLDOWN: i64 = 1000;
const HIGHEST_TIER: i64 = 5;

fn state(payload: &Json) -> Option<State> {
    let mut fields = Fields::of(payload)?;
    fields.number("version", VERSION..=VERSION)?;
    let mut sim = fields.object("sim")?;
    let mut rng = fields.object("rng")?;
    let mut run = fields.object("run")?;
    let state = State {
        tick: sim.number("tick", COUNT)?,
        shell: sim.named("shell", Shell::from_name)?,
        next_actor_id: sim.number("nextActorId", ORDINAL)?,
        event_serial: sim.number("eventSerial", COUNT)?,
        score: sim.number("score", COUNT)?,
        lives: sim.number("lives", 0..=MAX_LIVES)?,
        rng: u32::try_from(
            rng.number("gameplayState", 0..=i64::from(u32::MAX))?,
        )
        .ok()?,
        player: player(fields.field("player")?)?,
        climb: climb(fields.field("tower")?)?,
        egg_chain: run.number("eggChain", COUNT)?,
        clean: run.bool("clean")?,
        deaths: run.number("deaths", COUNT)?,
        life_bands: run.number("lifeBands", COUNT)?,
        platforms: platforms(fields.field("world")?)?,
        actors: actors(fields.field("actors")?)?,
    };
    sim.end()?;
    rng.end()?;
    run.end()?;
    fields.end()?;
    extra_lives_are_settled(&state).then_some(state)
}

/// The rules hand out every extra life a score has earned the moment it is
/// earned, by counting up to the score; so a save that claims a great score
/// with its extra lives still owed, or more of them handed out than its score
/// could have earned, is not one the rules left, and would have them counting
/// for hours.
fn extra_lives_are_settled(state: &State) -> bool {
    let earned = state.score / EXTRA_LIFE_EVERY + 1;
    let next_at = if state.life_bands == 0 {
        FIRST_EXTRA_LIFE
    } else {
        EXTRA_LIFE_EVERY * state.life_bands.min(earned)
    };
    state.life_bands <= earned && state.score < next_at
}

fn body(fields: &mut Fields) -> Option<Body> {
    Some(Body {
        x: fields.number("x", PLACE)?,
        y: fields.number("y", PLACE)?,
        vx: fields.number("vx", SPEED)?,
        vy: fields.number("vy", SPEED)?,
    })
}

fn facing(fields: &mut Fields) -> Option<i64> {
    fields.number("facing", -1..=1).filter(|facing| *facing != 0)
}

fn player(json: &Json) -> Option<Player> {
    let mut fields = Fields::of(json)?;
    let grounded = match fields.field("groundedPlatformId")? {
        Json::Null => None,
        Json::Text(id) => {
            Some(ISLANDS.iter().position(|island| island.id == id)?)
        }
        _ => return None,
    };
    let player = Player {
        body: body(&mut fields)?,
        grounded,
        facing: facing(&mut fields)?,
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

fn climb(json: &Json) -> Option<Climb> {
    let mut fields = Fields::of(json)?;
    let climb = Climb {
        round: fields.number("round", ORDINAL)?,
        ring_mask: fields.number("ringMask", 0..=EVERY_RING)?,
        kills: fields.number("kills", COUNT)?,
        check: usize::try_from(
            fields.number("check", 0..=ISLAND_COUNT as i64 - 1)?,
        )
        .ok()?,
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

fn actors(json: &Json) -> Option<Vec<Actor>> {
    let list = json.list().filter(|list| list.len() <= MOST_ACTORS)?;
    list.iter().map(actor).collect()
}

fn actor(json: &Json) -> Option<Actor> {
    let mut fields = Fields::of(json)?;
    let actor = Actor {
        id: fields.number("id", ORDINAL)?,
        kind: fields.named("kind", Kind::from_name)?,
        class: fields.named("class", Class::from_name)?,
        ghost: fields.named("ghost", Ghost::from_name)?,
        tier: fields.number("tier", 0..=HIGHEST_TIER)?,
        life: fields.named("lifecycle", Life::from_name)?,
        body: body(&mut fields)?,
        facing: facing(&mut fields)?,
        phase: fields.number("phase", COUNT)?,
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

/// The islands where the save left them. The state keeps only what moves;
/// everything else a save says about the world must be what this tower is,
/// or the save is of some other tower.
fn platforms(world: &Json) -> Option<[Platform; ISLAND_COUNT]> {
    let mut fields = Fields::of(world)?;
    fields.number("lavaY", LAVA_Y_PX * 256..=LAVA_Y_PX * 256)?;
    let list = fields
        .field("platforms")?
        .list()
        .filter(|list| list.len() == ISLAND_COUNT)?;
    fields.end()?;
    let mut platforms = [Platform { tick: 0, rect: [0; 4] }; ISLAND_COUNT];
    for ((platform, json), island) in
        platforms.iter_mut().zip(list).zip(&ISLANDS)
    {
        let mut fields = Fields::of(json)?;
        let motion = match island.motion {
            Motion::Still => "STATIC",
            Motion::Drift { .. } => "DRIFT_X_SOFT",
            Motion::Bob { .. } => "BOB_Y_SOFT",
        };
        let named = fields.field("id")?.text()? == island.id
            && fields.field("phase")?.text()? == motion;
        let solid = fields.bool("collidable")?;
        let tick = fields.number("tick", COUNT)?;
        let rect = fields.field("rect")?.list()?;
        fields.end()?;
        *platform = platform_at(island, tick);
        let in_place = platform.tick == tick
            && rect.iter().map(Json::number).eq(platform.rect.map(Some));
        if !(named && solid && in_place) {
            return None;
        }
    }
    Some(platforms)
}

/// The fields of one object, read one at a time. `end` then says whether
/// every field was read: a save may hold nothing the game does not know.
struct Fields<'a> {
    fields: &'a [(String, Json)],
    read: usize,
}

impl<'a> Fields<'a> {
    fn of(json: &'a Json) -> Option<Fields<'a>> {
        Some(Fields { fields: json.object_fields()?, read: 0 })
    }

    fn has(&self, key: &str) -> bool {
        self.fields.iter().any(|(name, _)| name == key)
    }

    /// The field with this key. The reader refuses repeated keys, so asking
    /// for each key once counts each field once.
    fn field(&mut self, key: &str) -> Option<&'a Json> {
        let (_, value) = self.fields.iter().find(|(name, _)| name == key)?;
        self.read += 1;
        Some(value)
    }

    fn object(&mut self, key: &str) -> Option<Fields<'a>> {
        Fields::of(self.field(key)?)
    }

    fn number(&mut self, key: &str, range: RangeInclusive<i64>) -> Option<i64> {
        self.field(key)?.number().filter(|number| range.contains(number))
    }

    fn bool(&mut self, key: &str) -> Option<bool> {
        self.field(key)?.bool()
    }

    fn named<T>(
        &mut self,
        key: &str,
        from_name: fn(&str) -> Option<T>,
    ) -> Option<T> {
        from_name(self.field(key)?.text()?)
    }

    fn end(self) -> Option<()> {
        (self.read == self.fields.len()).then_some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Input, step};

    /// A run some way in, with rivals about.
    fn flown(seed: u32, ticks: i64) -> State {
        let mut state = State::new(seed);
        for tick in 0..ticks {
            let flap =
                (tick % 9 == 0).then_some(crate::sim::state::Flap::Straight);
            step(
                &mut state,
                &Input {
                    left: tick % 90 < 30,
                    right: tick % 90 > 60,
                    flap,
                    ..Input::default()
                },
            );
        }
        state
    }

    /// The record with one thing in its payload replaced, and signed again:
    /// what a careful forger would store.
    fn forged(state: &State, from: &str, to: &str) -> String {
        let payload = state_json(state);
        assert!(payload.contains(from), "{from} is not in the save");
        let payload = payload.replacen(from, to, 1);
        let checksum =
            sha256_hex(canonical_record(UNSIGNED, &payload).as_bytes());
        canonical_record(&checksum, &payload)
    }

    #[test]
    fn a_run_comes_back_as_it_was_saved() {
        for (seed, ticks) in [(1, 0), (5, 700), (9, 3000)] {
            let state = flown(seed, ticks);
            assert_eq!(read(&write(&state)), Ok(state));
        }
    }

    #[test]
    fn a_save_is_the_old_games_record() {
        let text = write(&State::new(1));
        assert!(text.starts_with(r#"{"format":"struthio-arcade-save","version":1,"payload":{"actors":[],"player":{"#));
        let record = Json::read(&text).unwrap();
        let keys: Vec<&str> = record
            .object_fields()
            .unwrap()
            .iter()
            .map(|(key, _)| key.as_str())
            .collect();
        assert_eq!(keys, ["format", "version", "payload", "checksum"]);
    }

    #[test]
    fn each_refusal_gives_the_old_games_reason() {
        let state = flown(5, 700);
        let text = write(&state);
        assert_eq!(read("not json"), Err(Rejected::Parse));
        assert_eq!(read("7"), Err(Rejected::Parse));
        assert_eq!(
            read("[1]"),
            Err(Rejected::UnknownFormat),
            "to the old game a list was an object of no format"
        );
        assert_eq!(read(&text[..text.len() / 2]), Err(Rejected::Parse));
        assert_eq!(
            read(&text.replace("struthio-arcade-save", "struthio-save")),
            Err(Rejected::UnknownFormat)
        );
        assert_eq!(
            read(&text.replace(
                "\"version\":1,\"payload\"",
                "\"version\":2,\"payload\""
            )),
            Err(Rejected::UnknownFormat)
        );
        assert_eq!(
            read(
                r#"{"format":"struthio-arcade-save","version":1,"payload":{}}"#
            ),
            Err(Rejected::Schema)
        );
        assert_eq!(
            read(&text.replace("\"lives\":11", "\"lives\":12")),
            Err(Rejected::Schema)
        );
        assert_eq!(
            read(&text.replace("\"lives\":11", "\"lives\":10")),
            Err(Rejected::Checksum)
        );
        assert_eq!(
            read(&text.replace("\"checksum\":\"", "\"checksum\":\"0")),
            Err(Rejected::Schema)
        );
    }

    #[test]
    fn a_forged_checksum_does_not_get_an_impossible_state_past_the_reader() {
        let state = flown(5, 700);
        assert_eq!(
            read(&forged(&state, "\"lives\":11", "\"lives\":11")),
            Ok(state.clone()),
            "the forger's tools work"
        );
        let impossible = [
            ("\"check\":0", "\"check\":43"),
            ("\"check\":0", "\"check\":-1"),
            ("\"groundedPlatformId\":null", "\"groundedPlatformId\":\"T99\""),
            ("\"groundedPlatformId\":null", "\"groundedPlatformId\":7"),
            ("\"wing\":0", "\"wing\":65"),
            ("\"facing\":1", "\"facing\":0"),
            ("\"facing\":1", "\"facing\":2"),
            ("\"shell\":\"PLAY\"", "\"shell\":\"play\""),
            ("\"lavaPhase\":\"SAFE\"", "\"lavaPhase\":\"WARM\""),
            ("\"kind\":\"RIVAL\"", "\"kind\":\"DRAGON\""),
            ("\"tier\":1", "\"tier\":6"),
            ("\"gameplayState\":3284290443", "\"gameplayState\":4294967296"),
            ("\"vy\":237", "\"vy\":70000"),
            ("\"x\":10013", "\"x\":9007199254740991"),
            ("\"tick\":700", "\"tick\":-1"),
            ("\"ringMask\":0", "\"ringMask\":128"),
            ("\"lavaY\":90112", "\"lavaY\":90113"),
            ("\"id\":\"T01\"", "\"id\":\"T02\""),
            ("\"phase\":\"STATIC\"", "\"phase\":\"DRIFT_X_SOFT\""),
            ("\"collidable\":true", "\"collidable\":false"),
            ("\"rect\":[0,336,256,16]", "\"rect\":[0,336,256,17]"),
            ("\"rect\":[0,336,256,16]", "\"rect\":[0,336,256]"),
            (
                "\"rect\":[0,336,256,16],\"tick\":0",
                "\"rect\":[0,336,256,16],\"tick\":1",
            ),
            ("\"clean\":true", "\"clean\":1"),
            ("\"score\":0", "\"score\":30000"),
            ("\"score\":0", "\"score\":9007199254740991"),
            ("\"lifeBands\":0", "\"lifeBands\":2"),
            ("\"lifeBands\":0", "\"lifeBands\":9007199254740991"),
            ("\"version\":1", "\"version\":2"),
            ("\"sim\":{", "\"sim\":{\"cheat\":true,"),
            ("\"actors\":[", "\"stranger\":0,\"actors\":["),
        ];
        for (from, to) in impossible {
            assert_eq!(
                read(&forged(&state, from, to)),
                Err(Rejected::Schema),
                "{from} became {to}"
            );
        }
    }

    #[test]
    fn more_actors_than_a_save_may_hold_are_refused() {
        let mut state = flown(9, 3000);
        let one = state.actors[0];
        state.actors.resize(MOST_ACTORS, one);
        assert_eq!(read(&write(&state)), Ok(state.clone()));
        state.actors.push(one);
        assert_eq!(read(&write(&state)), Err(Rejected::Schema));
    }

    #[test]
    fn a_save_from_before_the_newer_fields_is_read_with_their_defaults() {
        let state = flown(5, 700);
        assert_eq!(
            read(&forged(&state, "\"mercy\":0,", "")),
            Ok(state.clone())
        );
        let mut unawarded = state.clone();
        unawarded.actors[0].awarded = None;
        assert_eq!(
            read(&forged(&state, "\"joustAwarded\":false,", "")),
            Ok(unawarded)
        );
    }
}
