//! Nobody changes the rules without noticing. Five long flights and a number
//! of scenes are flown again, and every ten seconds of each must leave the
//! fingerprint that is on record: of everything that happened in them, and of
//! every state they went through.
//!
//! A flight begins as every run does, from a seed. A scene is arranged, to
//! reach what no flight can: above all the lava, which is under the ground.
//!
//! The second test is a table of contents. Everything that the rules can say,
//! and every turn they take without a word, is somewhere on record.
mod record;

use record::{CLIMB, MORTAL, NOUGHT, Recording, WILD, WILD_MORTAL};
use std::collections::BTreeSet;
use std::fmt::Write;
use std::sync::LazyLock;
use struthio::fingerprint::fingerprint;
use struthio::pilot::{Pilot, Skill};
use struthio::sim::rivals::Plan;
use struthio::sim::rules::{
    FEWEST_RIVALS, FLAP_COOLDOWN, MAX_LIVES, MERCY_AFTER, PIXEL, STALL_HUNT,
};
use struthio::sim::state::{
    Actor, Body, Class, Flap, Kind, Lava, Life, Manner, Shell, Side,
};
use struthio::sim::tower::GROUND;
use struthio::sim::{Event, Input, State, step};

/// Ticks to a fingerprint.
const PRINT_EVERY: usize = 600;

/// Everything on record.
static RUNS: LazyLock<Vec<Run>> = LazyLock::new(|| {
    let flights = [CLIMB, MORTAL, WILD, WILD_MORTAL, NOUGHT];
    if record::anew() {
        flights.iter().for_each(fly_anew);
    }
    let flights = flights.iter().map(Run::of_a_flight);
    flights.chain(SCENES.iter().map(Run::of_a_scene)).collect()
});

struct Run {
    name: &'static str,
    start: State,
    inputs: Vec<Input>,
    shielded: bool,
}

impl Run {
    fn of_a_flight(flight: &Recording) -> Run {
        Run {
            name: flight.name,
            start: State::new(flight.seed),
            inputs: flight.inputs(),
            shielded: flight.shielded,
        }
    }

    fn of_a_scene(scene: &Scene) -> Run {
        let mut start = State::new(3);
        (scene.arrange)(&mut start);
        let held =
            scene.hands.iter().map(|(ticks, input)| vec![*input; *ticks]);
        Run {
            name: scene.name,
            start,
            inputs: held.flatten().collect(),
            shielded: false,
        }
    }

    /// Flies it, and shows every tick: the state before it, what was pressed,
    /// the state after it, and what happened.
    fn fly(&self, mut watch: impl FnMut(&State, &Input, &State, &[Event])) {
        let mut state = self.start.clone();
        for input in &self.inputs {
            if self.shielded {
                record::shield(&mut state);
            }
            let before = state.clone();
            let events = step(&mut state, input);
            watch(&before, input, &state, &events);
        }
    }
}

#[test]
fn every_flight_and_every_scene_goes_as_it_did() {
    let mut prints = String::new();
    for run in RUNS.iter() {
        let (mut ticks, mut told) = (0, String::new());
        run.fly(|_, _, state, events| {
            write!(told, "{events:?} {state:?}").expect("writing to a string");
            ticks += 1;
            if ticks % PRINT_EVERY == 0 || ticks == run.inputs.len() {
                let print = &fingerprint(told.as_bytes())[..16];
                prints += &format!("{print} {}, tick {ticks}\n", run.name);
                told.clear();
            }
        });
    }
    record::hold("rules.txt", &prints);
}

#[test]
fn everything_the_rules_do_is_on_record() {
    let mut met = BTreeSet::new();
    for run in RUNS.iter() {
        run.fly(|before, input, after, events| {
            met.extend(events.iter().map(name_of));
            for (name, taken) in QUIET_TURNS {
                if taken(before, input, after) {
                    met.insert(name.to_string());
                }
            }
        });
    }
    let quiet = QUIET_TURNS.map(|(name, _)| name);
    let all = EVENTS.iter().chain(&quiet).map(|name| name.to_string());
    assert_eq!(met, all.collect());
}

/// What an event is called: its name, and the first name that is in it.
fn name_of(event: &Event) -> String {
    let text = format!("{event:?}");
    let words = text.split(|c: char| !c.is_alphabetic());
    let names = words.filter(|word| word.starts_with(char::is_uppercase));
    names.take(2).collect::<Vec<_>>().join(" ")
}

const EVENTS: [&str; 44] = [
    "Score Joust",
    "Score Egg",
    "Score Ring",
    "Score Blast",
    "Score CleanRound",
    "Score RoundClear",
    "ExtraLife",
    "Checkpoint Death",
    "Checkpoint RoundStart",
    "Checkpoint RoundClear",
    "Checkpoint GameOver",
    "GameOver",
    "Flap Left",
    "Flap Right",
    "Flap Straight",
    "Flap Late",
    "Dart Left",
    "Dart Right",
    "LavaContact",
    "LavaRescue",
    "PlayerDeath Joust",
    "PlayerDeath Lava",
    "RespawnScheduled",
    "Check",
    "JoustClash",
    "JoustWin Bounder",
    "JoustWin Hunter",
    "JoustWin Shadow",
    "Spawn Bounder",
    "Spawn Hunter",
    "Spawn Shadow",
    "Despawn",
    "EggTaken",
    "Hatch",
    "Remount",
    "RoundStart",
    "Go",
    "Ring",
    "GoldRingOpen",
    "GoldRing",
    "Blast Bounder",
    "Blast Hunter",
    "Blast Shadow",
    "RoundClear",
];

/// The turns that the rules take without a word: whether a tick took it, by the
/// state before, what was pressed, and the state after.
type Turn = (&'static str, fn(&State, &Input, &State) -> bool);

const QUIET_TURNS: [Turn; 6] = [
    ("there is no breath for a beat", |before, input, _| {
        let bird = &before.player;
        let rested = bird.since_beat >= FLAP_COOLDOWN;
        input.flap.is_some() && rested && bird.wing == 0
    }),
    ("a rival left alone comes hunting", |before, _, _| {
        before.actors.iter().any(|rival| {
            let waited = rival.timer >= STALL_HUNT;
            rival.life == Life::Mounted && waited && rival.plan.window == 0
        })
    }),
    ("mercy keeps a rival away", |before, _, after| {
        let cap = after.rules().cap;
        let due = before.climb.cooldown == 0 && after.climb.cooldown == 0;
        let one_short = after.actors.len() as i64 == cap - 1;
        let mercy = after.climb.mercy >= MERCY_AFTER && cap > FEWEST_RIVALS;
        due && one_short && mercy && after.player.active()
    }),
    ("there is no room for an arrival", |before, _, after| {
        before.climb.cooldown == 0 && after.climb.cooldown == 12
    }),
    ("a life is earned with every life in hand", |before, _, after| {
        let earned = after.life_bands > before.life_bands;
        earned && before.lives == MAX_LIVES && after.lives == MAX_LIVES
    }),
    ("the game is over already", |before, _, _| {
        before.shell == Shell::GameOver
    }),
];

// The flights, and who flew them.

/// What somebody presses in each tick.
type Hands = Box<dyn FnMut(&State) -> Input>;

/// Flies a flight anew, and puts on record what was pressed.
fn fly_anew(flight: &Recording) {
    let (mut hands, ends) = who_flies(flight);
    let mut state = State::new(flight.seed);
    let mut pressed = Vec::new();
    while !ends(&state, pressed.len()) {
        let input = hands(&state);
        flight.prepare(&mut state);
        step(&mut state, &input);
        pressed.push(input.to_byte());
    }
    record::write(&flight.file(), &pressed);
}

/// Whose hands a flight is in, and whether it ends at a state, after so many
/// ticks.
fn who_flies(flight: &Recording) -> (Hands, fn(&State, usize) -> bool) {
    let pilot = |skill| {
        let mut pilot = Pilot::new(skill, flight.seed * 31 + 1);
        Box::new(move |state: &State| pilot.fly(state))
    };
    match flight.name {
        "climb" => (pilot(Skill::Expert), |state, _| state.climb.round > 11),
        "mortal" => (pilot(Skill::Steady), is_over),
        "wild" => (at_random(2024), |_, ticks| ticks == 60_000),
        "wild_mortal" => (at_random(99), is_over),
        // It sets out with a dart and nothing else, and goes on when the game
        // is over.
        "nought" => (dart_and_then(at_random(1)), |_, ticks| ticks == 10_000),
        name => unreachable!("nobody flies {name}"),
    }
}

fn is_over(state: &State, _ticks: usize) -> bool {
    state.shell == Shell::GameOver
}

fn dart_and_then(mut hands: Hands) -> Hands {
    Box::new(move |state| match state.tick {
        0 => Input { dart: Some(Side::Right), ..NOTHING },
        _ => hands(state),
    })
}

/// Hands that know nothing of the game: they hold a side for a while, or none,
/// beat whatever wings about seven times a second, and seldom dart.
fn at_random(mut dice: u32) -> Hands {
    let mut chance = move || {
        dice = dice.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        f64::from(dice) / 2_f64.powi(32)
    };
    let (mut side, mut ticks_held) = (None, 0);
    Box::new(move |_| {
        ticks_held -= 1;
        if ticks_held <= 0 {
            ticks_held = 5 + (chance() * 50.0) as i64;
            let sides = [Some(Side::Left), Some(Side::Right), None];
            side = sides[(chance() * 3.0) as usize];
        }
        let (beats, darts) = (chance() < 0.12, chance() < 0.012);
        let flap = match (chance() * 4.0) as usize {
            _ if !beats => None,
            1 => Some(Flap::Left),
            2 => Some(Flap::Right),
            3 if chance() < 0.6 => Some(Flap::Late),
            _ => Some(Flap::Straight),
        };
        let to_left = darts && chance() < 0.5;
        let dart = if to_left { Side::Left } else { Side::Right };
        Input {
            left: side == Some(Side::Left),
            right: side == Some(Side::Right),
            flap,
            dart: darts.then_some(dart),
        }
    })
}

// The scenes.

const NOTHING: Input =
    Input { left: false, right: false, flap: None, dart: None };
const LEFT: Input = Input { left: true, ..NOTHING };
const RIGHT: Input = Input { right: true, ..NOTHING };
const UP: Input = Input { flap: Some(Flap::Straight), ..NOTHING };
const LEFT_WING: Input = Input { flap: Some(Flap::Left), ..NOTHING };
const RIGHT_WING: Input = Input { flap: Some(Flap::Right), ..NOTHING };
const LATE_WING: Input = Input { flap: Some(Flap::Late), ..NOTHING };
const DART: Input = Input { dart: Some(Side::Right), ..NOTHING };

/// A moment that no flight reaches, and what is pressed from there on: each
/// input for so many ticks.
struct Scene {
    name: &'static str,
    arrange: fn(&mut State),
    hands: &'static [(usize, Input)],
}

/// A place in the lava.
const LAVA_Y: i64 = 330;

const SCENES: [Scene; 17] = [
    Scene {
        name: "rescued from the lava",
        arrange: |s| sink(s, LAVA_Y),
        hands: &[(10, NOTHING), (1, UP), (200, NOTHING)],
    },
    Scene {
        name: "rescued by a wing to the left",
        arrange: |s| sink(s, LAVA_Y),
        hands: &[(17, NOTHING), (1, LEFT_WING), (200, LEFT)],
    },
    Scene {
        name: "rescued by the second wing",
        arrange: |s| sink(s, LAVA_Y),
        hands: &[(1, LEFT_WING), (2, NOTHING), (1, LATE_WING), (150, NOTHING)],
    },
    Scene {
        name: "rescued from deep in the lava",
        arrange: |s| sink(s, 400),
        hands: &[(5, NOTHING), (1, UP), (300, NOTHING)],
    },
    Scene {
        name: "sinking from inside the ground",
        arrange: |s| sink(s, 320),
        hands: &[(30, NOTHING), (1, UP), (100, RIGHT)],
    },
    Scene {
        name: "lost to the lava",
        arrange: |s| sink(s, LAVA_Y),
        hands: &[(120, NOTHING), (300, RIGHT)],
    },
    Scene {
        name: "the last life lost to the lava",
        arrange: |s| {
            sink(s, LAVA_Y);
            s.lives = 1;
        },
        hands: &[(60, NOTHING)],
    },
    Scene {
        name: "a dart in the lava, and a beat too late",
        arrange: |s| sink(s, LAVA_Y),
        hands: &[(3, NOTHING), (1, DART), (16, NOTHING), (1, UP), (150, LEFT)],
    },
    Scene {
        name: "sinking where there is no lava",
        arrange: |s| {
            s.player.lava = Lava::Sink;
            s.player.lava_ticks = 40;
            s.player.grounded = Some(GROUND);
        },
        hands: &[(12, RIGHT), (1, RIGHT_WING), (200, RIGHT)],
    },
    Scene {
        name: "the rivals in the lava",
        arrange: |s| {
            let rivals =
                [rival(120, LAVA_Y), rider(60, LAVA_Y), egg(200, LAVA_Y)];
            cast(s, rivals);
        },
        hands: &[(300, NOTHING)],
    },
    Scene {
        name: "a joust in the lava",
        arrange: |s| {
            sink(s, LAVA_Y);
            let x = s.player.body.x / PIXEL;
            let shadow = Actor {
                class: Class::Shadow,
                manner: Manner::Mirror,
                ..rival(x - 8, LAVA_Y + 2)
            };
            cast(s, [rival(x + 6, LAVA_Y - 12), shadow]);
        },
        hands: &[(8, NOTHING), (1, UP), (240, RIGHT)],
    },
    Scene {
        name: "eggs in the air",
        arrange: |s| {
            let mut high = Actor { timer: 3000, ..egg(150, -20) };
            high.body.vx = 99;
            cast(s, [egg(60, 100), high]);
        },
        hands: &[(400, NOTHING)],
    },
    Scene {
        name: "a rider falls a long way",
        arrange: |s| {
            let mut falling = rider(150, 100);
            falling.body.vx = 300;
            cast(s, [falling]);
        },
        hands: &[(900, NOTHING)],
    },
    Scene {
        name: "a rival that has waited too long",
        arrange: |s| {
            let waited =
                Actor { timer: 5000, manner: Manner::Shy, ..rival(120, 100) };
            cast(s, [waited]);
        },
        hands: &[(300, LEFT)],
    },
    Scene {
        name: "random numbers from nought",
        arrange: |s| s.rng = 0,
        hands: &[(300, RIGHT)],
    },
    Scene {
        name: "a dart between two rivals equally near",
        arrange: |s| {
            (s.player.body.x, s.player.body.y) = (100 * PIXEL, 100 * PIXEL);
            cast(s, [rival(120, 140), rival(130, 130), rival(80, 140)]);
        },
        hands: &[(1, DART), (100, NOTHING)],
    },
    Scene {
        name: "paused",
        arrange: |s| s.shell = Shell::Pause,
        hands: &[(20, RIGHT_WING)],
    },
];

/// Puts the player's bird so low.
fn sink(s: &mut State, y: i64) {
    s.player.body.y = y * PIXEL;
}

/// Puts somebody into the world: whoever comes next.
fn cast<const N: usize>(s: &mut State, actors: [Actor; N]) {
    for actor in actors {
        s.actors.push(Actor { id: s.next_actor_id, ..actor });
        s.next_actor_id += 1;
    }
}

/// A rival in mid air.
fn rival(x: i64, y: i64) -> Actor {
    Actor {
        id: 0,
        kind: Kind::Rival,
        class: Class::Hunter,
        manner: Manner::Chaser,
        tier: 1,
        life: Life::Mounted,
        body: Body { x: x * PIXEL, y: y * PIXEL, vx: 0, vy: 0 },
        facing: -1,
        plan: Plan::default(),
        timer: 0,
        rng_draws: 0,
        awarded: Some(false),
    }
}

fn rider(x: i64, y: i64) -> Actor {
    let (kind, life) = (Kind::Rider, Life::Dismounted);
    Actor { kind, life, timer: 30, awarded: Some(true), ..rival(x, y) }
}

fn egg(x: i64, y: i64) -> Actor {
    let (kind, life) = (Kind::Egg, Life::Egg);
    Actor { kind, life, timer: 300, awarded: Some(true), ..rival(x, y) }
}
