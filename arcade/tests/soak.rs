//! The long flights: the pilot climbs the tower round after round while every
//! tick is checked against the tower's promises. No more rivals than the
//! round allows, none far from the player, none seen to arrive; nobody moved
//! further in a tick than it can fly; the player always in the tower and on
//! the screen; rounds that follow one another cleanly; and a run that can be
//! saved and read back at any moment.
mod digest;

use std::collections::{BTreeMap, BTreeSet};
use struthio::pilot::{Pilot, Skill};
use struthio::save;
use struthio::sim::event::Event;
use struthio::sim::physics::short_way;
use struthio::sim::rules::{BIRD, CORNER_CORRECT_PX, MAX_AIR_SPEED, MAX_FALL};
use struthio::sim::state::{Body, PLAYER, Shell};

use struthio::sim::tower::{
    DESPAWN_DISTANCE, GROUND_Y, ISLANDS, RING_SETS, TOP_Y,
};

use struthio::sim::{State, step};
use struthio::view::camera::{Camera, FLOOR_TOP, SCREEN, SUMMIT_TOP};

/// Flights are saved at every checkpoint the rules ask for, and this often
/// besides.
const SAVE_EVERY_TICKS: i64 = 997;
/// After a death the player is out of sight until this much shimmer is left.
const IN_SIGHT_BELOW_TICKS: i64 = 90;
/// Subpixels to a pixel of the rules.
const PIXEL: i64 = 256;
/// As far as anybody moves in one tick, in subpixels. To the side: as fast as
/// anything flies, one pixel more with an island that carries it or pushes it
/// along, and the slide round the corner of an island. Up and down: as fast as
/// anything falls, and the island's pixel.
const FURTHEST_ACROSS: i64 = MAX_AIR_SPEED + PIXEL + CORNER_CORRECT_PX * PIXEL;
const FURTHEST_DOWN: i64 = MAX_FALL + PIXEL;
/// The player's feet are never shown nearer to the top of the screen than this,
/// in pixels of the rules.
const HIGHEST_FEET: i64 = 15;
/// A bird is drawn from this many pixels above its feet to this many below.
const BIRD_ABOVE_FEET: i64 = 15;
const BIRD_BELOW_FEET: i64 = 2;

/// One flight to make.
struct Flight {
    name: &'static str,
    seed: u32,
    skill: Skill,
    rounds: i64,
    longest_ticks: i64,
    /// Kept alive and unbeatable, as the old game's soak kept its bot: a lost
    /// joust becomes a clash, so the flight goes on and still jousts.
    shielded: bool,
    /// Keep the digest chain (it costs a hash of the whole state every tick).
    chained: bool,
}

/// What a flight came to.
#[derive(Default)]
struct Log {
    ticks: i64,
    rounds: i64,
    rings: i64,
    gold_rings: i64,
    deaths: i64,
    arrivals: i64,
    saves: i64,
    game_over: bool,
    chain: String,
    /// Promises broken, each kind once.
    broken: BTreeSet<String>,
}

fn fly(flight: &Flight) -> Log {
    let mut state = State::new(flight.seed);
    let mut pilot = Pilot::new(flight.skill, flight.seed * 31 + 1);
    let mut camera = Camera::on(&state);
    let mut log =
        Log { chain: digest::chain_start(flight.seed), ..Log::default() };
    for tick in 0..flight.longest_ticks {
        if flight.shielded {
            state.lives = state.lives.max(3);
            state.player.invulnerable = state.player.invulnerable.max(2);
        }
        let input = pilot.fly(&state);
        let before = everybody(&state);
        let events = step(&mut state, &input);
        log.ticks = tick + 1;
        if flight.chained {
            log.chain = digest::chain_next(
                &log.chain,
                &digest::tick_digest(&state, &events),
            );
        }
        if state.shell == Shell::GameOver {
            log.game_over = true;
            break;
        }
        check_tick(&state, &events, &mut camera, &mut log);
        check_moves(&before, &state, &events, &mut log);
        if tick % SAVE_EVERY_TICKS == 0
            || events.iter().any(|event| matches!(event, Event::Checkpoint(_)))
        {
            log.saves += 1;
            if save::run::read(&save::run::write(&state)).as_ref() != Ok(&state)
            {
                log.broken
                    .insert("a saved run did not read back as it was".into());
            }
        }
        if log.rounds >= flight.rounds {
            break;
        }
    }
    log
}

/// Where everybody is, by their numbers.
fn everybody(state: &State) -> BTreeMap<i64, Body> {
    let rivals = state.actors.iter().map(|rival| (rival.id, rival.body));
    rivals.chain([(PLAYER, state.player.body)]).collect()
}

/// Nobody moves further in one tick than it can fly.
fn check_moves(
    before: &BTreeMap<i64, Body>,
    state: &State,
    events: &[Event],
    log: &mut Log,
) {
    // Only the player is ever put down somewhere else.
    let put_down = events.iter().any(|event| {
        matches!(event, Event::PlayerDeath(_) | Event::RoundStart { .. })
    });
    for (id, now) in everybody(state) {
        let Some(was) = before.get(&id) else { continue };
        let across = short_way(was.x, now.x).abs();
        let down = (now.y - was.y).abs();
        if (across > FURTHEST_ACROSS || down > FURTHEST_DOWN)
            && !(id == PLAYER && put_down)
        {
            log.broken.insert(format!(
                "in tick {} rider {id} moved by {across} and {down}",
                state.tick
            ));
        }
    }
}

/// Every promise the tower makes about one tick.
fn check_tick(
    state: &State,
    events: &[Event],
    camera: &mut Camera,
    log: &mut Log,
) {
    let mut broke = |what: String| log.broken.insert(what);
    let view = camera.follow(state);
    let on_screen = |body: &Body, above: i64, below: i64| {
        let feet = body.y + BIRD.bottom * PIXEL;
        feet + below * PIXEL >= view.top
            && feet - above * PIXEL <= view.top + SCREEN
    };
    let in_sight = state.player.invulnerable <= IN_SIGHT_BELOW_TICKS;
    if in_sight && !on_screen(&state.player.body, 0, -HIGHEST_FEET) {
        broke(format!(
            "the player's feet left the screen (round {})",
            state.climb.round
        ));
    }
    if !(SUMMIT_TOP..=FLOOR_TOP).contains(&view.top) {
        broke("the camera left the tower".into());
    }
    let cleared =
        events.iter().any(|event| matches!(event, Event::RoundClear { .. }));
    for event in events {
        match *event {
            Event::Spawn { actor, .. } => {
                log.arrivals += 1;
                match state.actors.iter().find(|rival| rival.id == actor) {
                    Some(rival)
                        if on_screen(
                            &rival.body,
                            BIRD_ABOVE_FEET,
                            BIRD_BELOW_FEET,
                        ) =>
                    {
                        broke("a rival arrived on screen".into());
                    }
                    None if !cleared => {
                        broke("a rival vanished as it arrived".into());
                    }
                    _ => {}
                }
                if !state.climb.go {
                    broke("a rival arrived before the player moved".into());
                }
            }
            Event::Ring { .. } => log.rings += 1,
            Event::GoldRing => log.gold_rings += 1,
            Event::PlayerDeath(_) => log.deaths += 1,
            Event::RoundStart { round } => {
                log.rounds += 1;
                if round != log.rounds + 1 {
                    broke(format!(
                        "round {round} followed round {}",
                        log.rounds
                    ));
                }
                if !state.actors.is_empty() {
                    broke("rivals survived the change of round".into());
                }
                if state.climb.ring_mask != 0 {
                    broke("a round began with rings already taken".into());
                }
                if !std::ptr::eq(
                    state.rules().rings,
                    &RING_SETS[(round as usize - 1) % RING_SETS.len()],
                ) {
                    broke(format!("round {round} hung the wrong rings"));
                }
            }
            Event::RoundClear { .. } if !state.actors.is_empty() => {
                broke("the gold ring left rivals alive".into());
            }
            _ => {}
        }
    }
    let rules = state.rules();
    if state.actors.len() as i64 > rules.cap {
        broke(format!("more than {} rivals and eggs at once", rules.cap));
    }
    if state.actors.iter().any(|actor| {
        (actor.body.y - state.player.body.y).abs() > DESPAWN_DISTANCE * 256
    }) {
        broke("a rival was kept beyond the retiring distance".into());
    }
    if !((TOP_Y - 20) * 256..=GROUND_Y * 256).contains(&state.player.body.y) {
        broke("the player left the tower".into());
    }
    if !(0..=0b111_1111).contains(&state.climb.ring_mask) {
        broke("the ring mask holds a ring that does not exist".into());
    }
}

const TWELVE_ROUNDS: Flight = Flight {
    name: "twelve rounds",
    seed: 11,
    skill: Skill::Expert,
    rounds: 12,
    longest_ticks: 12 * 60 * 60 * 6,
    shielded: true,
    chained: false,
};

/// Checks the flight's log, and shows it to whoever runs the tests with
/// `--nocapture`.
fn assert_sound(flight: &Flight, log: &Log) {
    println!(
        "{} (seed {}, {:?}): {} ticks, {} rounds, {} rings, {} deaths, {} arrivals, {} saves",
        flight.name,
        flight.seed,
        flight.skill,
        log.ticks,
        log.rounds,
        log.rings + log.gold_rings,
        log.deaths,
        log.arrivals,
        log.saves
    );
    assert!(
        log.broken.is_empty(),
        "{} (seed {}): {:#?}",
        flight.name,
        flight.seed,
        log.broken
    );
}

#[test]
fn the_tower_is_eight_screens_of_islands_each_with_its_own_name() {
    assert_eq!(TOP_Y, 360 - 8 * 192);
    let names: BTreeSet<&str> =
        ISLANDS.iter().map(|island| island.id).collect();
    assert_eq!(names.len(), ISLANDS.len());
    for island in &ISLANDS {
        assert!(
            (TOP_Y + 40..=GROUND_Y).contains(&island.rect[1]),
            "{} is outside the tower",
            island.id
        );
    }
}

#[test]
fn pilots_climb_twelve_rounds_with_every_promise_kept() {
    for (seed, skill) in
        [(11, Skill::Expert), (202, Skill::Keen), (3003, Skill::Steady)]
    {
        let flight = Flight { seed, skill, ..TWELVE_ROUNDS };
        let log = fly(&flight);
        assert_sound(&flight, &log);
        assert_eq!(
            log.rounds, 12,
            "the {skill:?} pilot of seed {seed} climbed too slowly: {} ticks",
            log.ticks
        );
        assert_eq!(
            (log.rings, log.gold_rings),
            (72, 12),
            "six rings and a gold one each round"
        );
        assert!(
            log.arrivals > 100 && log.saves > 24,
            "rivals came all the way, and every checkpoint was saved"
        );
    }
}

#[test]
fn even_a_clumsy_pilot_gets_up_the_tower() {
    let flight = Flight {
        name: "three clumsy rounds",
        seed: 58,
        skill: Skill::Clumsy,
        rounds: 3,
        ..TWELVE_ROUNDS
    };
    let log = fly(&flight);
    assert_sound(&flight, &log);
    assert_eq!(log.rounds, 3, "it climbed too slowly: {} ticks", log.ticks);
}

#[test]
fn the_same_seed_flown_twice_gives_the_same_digest_chain() {
    let flight = Flight {
        name: "two rounds",
        rounds: 2,
        longest_ticks: 60_000,
        chained: true,
        ..TWELVE_ROUNDS
    };
    let (first, second) = (fly(&flight), fly(&flight));
    assert_sound(&flight, &first);
    assert_eq!(first.rounds, 2);
    assert_eq!((first.ticks, &first.chain), (second.ticks, &second.chain));
}

#[test]
fn a_mortal_flight_ends_in_game_over() {
    let flight = Flight {
        name: "mortal",
        seed: 77,
        skill: Skill::Steady,
        rounds: 99,
        longest_ticks: 60 * 60 * 60,
        shielded: false,
        chained: false,
    };
    let log = fly(&flight);
    assert_sound(&flight, &log);
    assert!(
        log.game_over,
        "still flying after {} ticks and {} deaths",
        log.ticks, log.deaths
    );
    assert!(log.deaths >= 11, "a run begins with eleven lives");
}
