//! Where a frame's time goes: every layer of the picture drawn by itself,
//! natively, and timed, and then whole frames through the game as a host
//! runs it.
//!
//!     cargo run --release --example perf_frame
//!
//! Each layer is timed twice. "warm" is the layer drawn again and again, its
//! pixels still in the processor's cache: the least it can cost. "cold" is
//! the layer drawn after other work has emptied the cache, which is how a
//! browser leaves it between two frames: the page copies five megabytes of
//! picture to the canvas and the compositor reads them again. A phone lives
//! nearer to "cold".
//!
//! The layers are drawn as `view::world` and `game::arcade` draw them, with
//! the same calls in the same order, on the frame of a tall phone (768 by
//! 1662). The browser's own figures come from `tools/perf/run.mjs`.
use std::cell::{Cell, RefCell};
use std::time::Instant;
use struthio::art::islands::{Islands, glow_gain};
use struthio::art::look::Look;
use struthio::art::riders::{self, Livery, Pose, Riders};
use struthio::game::Struthio;
use struthio::gfx::colour::{BLACK, lit, rgba, scaled};
use struthio::gfx::shape::glow;
use struthio::gfx::{Rect, Stamp, Surface};
use struthio::host::{FRAME_WIDTH, Game, Signal};
use struthio::save::Plumage;
use struthio::sim::event::{Award, Death, Event};
use struthio::sim::state::{Class, Side};
use struthio::sim::tower::GOLD_RING;
use struthio::sim::{State, step};
use struthio::ui::card::{Card, Choice, Tone};
use struthio::ui::deck::{Hands, Pulse};
use struthio::ui::hud::Notes;
use struthio::ui::palette::INK;
use struthio::ui::{Deck, Hud, Layout, dusk};
use struthio::view::backdrop::{Backdrop, Moment, Motion};
use struthio::view::camera::{FLOOR_TOP, SCREEN, View};
use struthio::view::fx::Effects;
use struthio::view::places::Places;
use struthio::view::steady;
use struthio::view::world::{Shot, World};

/// The room of a tall phone and of a desktop, in CSS pixels.
const PHONE: (f32, f32) = (390.0, 844.0);
const DESKTOP: (f32, f32) = (1280.0, 800.0);
/// The tower flown, the same every time.
const SEED: u32 = 7;
/// How dark a card's veil is, of 255: the arcade's own figure.
const VEIL: u8 = 205;
/// Draws thrown away before the stopwatch starts.
const WARMING_DRAWS: usize = 20;
/// Draws timed with the cache warm, and with it emptied before each.
const WARM_DRAWS: usize = 200;
const COLD_DRAWS: usize = 40;
/// Larger than any cache of the processors this runs on, so that walking it
/// empties them.
const CACHE_EMPTIER_BYTES: usize = 64 << 20;
const FRAME_MS: f64 = 1000.0 / 60.0;

/// One part of the picture, drawn by itself.
struct Layer<'a> {
    name: &'static str,
    draw: Box<dyn FnMut(&mut Surface) + 'a>,
}

fn layer<'a>(
    name: &'static str,
    draw: impl FnMut(&mut Surface) + 'a,
) -> Layer<'a> {
    Layer { name, draw: Box::new(draw) }
}

/// The median time of a draw, in milliseconds, with the cache warm and with it
/// cold.
struct Cost {
    warm_ms: f64,
    cold_ms: f64,
}

fn main() {
    let layout = Layout::fit(PHONE.0, PHONE.1, true);
    let mut frame = Surface::filled(FRAME_WIDTH, layout.height, BLACK);
    let mut emptier = vec![0_u8; CACHE_EMPTIER_BYTES];

    let backdrop = RefCell::new(Backdrop::load());
    let islands = Islands::load_in(Look::Shown);
    let riders = Riders::load();
    let started = Instant::now();
    let world = RefCell::new(World::load());
    println!(
        "the world's art, loaded as the game loads it: {:.0} ms",
        started.elapsed().as_secs_f64() * 1e3
    );
    println!(
        "a frame of {FRAME_WIDTH} by {}; a refresh is {FRAME_MS:.1} ms\n",
        layout.height
    );

    let state = flown(SEED, 240);
    let floor = View { top: FLOOR_TOP };
    let halfway = View { top: FLOOR_TOP - 3 * SCREEN - SCREEN / 2 };
    let summit = View { top: FLOOR_TOP - 7 * SCREEN };
    let [at_the_floor, up_halfway, at_the_moon] =
        [floor, halfway, summit].map(|view| Places::of(&state, None, view));
    let light = glow(48);
    let fallen = two_ticks_after(&the_player_struck_down(), &state);
    let golden = two_ticks_after(&the_gold_ring_taken(), &state);
    let card = paused_card();
    let playfield = layout.playfield;

    let clock = Clock::default();
    let first_row = playfield.y as usize;
    fn shot(places: &Places, playfield: Rect) -> Shot<'_> {
        Shot {
            places,
            share: 1.0,
            ghost: None,
            playfield,
            beat: 0.5,
            lively: true,
            scanlines: false,
        }
    }
    let deck = Deck::new(Plumage::Cream);
    let mut hud = Hud::new(Plumage::Cream, world.borrow().rings());
    hud.begin(&state);
    let notes = Notes {
        beat: 0.5,
        moon_turn: 0.3,
        lively: true,
        touch: true,
        pausable: true,
        to_beat: Some(20_000),
    };
    let hands = Hands {
        held: [true, false],
        darting: false,
        strength: 0.7,
        resting: false,
    };
    let pulse = Pulse { beat: 0.5, age: 0 };
    let layers = vec![
        layer("the world, at the floor", |frame| {
            draw_world(
                &mut world.borrow_mut(),
                frame,
                &state,
                &shot(&at_the_floor, playfield),
            );
        }),
        layer("the world, halfway up", |frame| {
            draw_world(
                &mut world.borrow_mut(),
                frame,
                &state,
                &shot(&up_halfway, playfield),
            );
        }),
        layer("backdrop, at the floor", |frame| {
            backdrop.borrow_mut().draw(
                frame,
                first_row,
                &clock.moment(floor, Motion::Full),
            );
        }),
        layer("backdrop, halfway up", |frame| {
            backdrop.borrow_mut().draw(
                frame,
                first_row,
                &clock.moment(halfway, Motion::Full),
            );
        }),
        layer("backdrop, at the moon", |frame| {
            backdrop.borrow_mut().draw(
                frame,
                first_row,
                &clock.moment(summit, Motion::Full),
            );
        }),
        layer("backdrop, at the moon, calm", |frame| {
            backdrop.borrow_mut().draw(
                frame,
                first_row,
                &clock.moment(summit, Motion::Reduced),
            );
        }),
        layer("islands, at the floor", |frame| {
            draw_islands(&islands, frame, &state, playfield, floor, Glow::Unlit)
        }),
        layer("islands and glow, at the floor", |frame| {
            draw_islands(&islands, frame, &state, playfield, floor, Glow::Lit);
        }),
        layer("islands and glow, halfway up", |frame| {
            draw_islands(
                &islands,
                frame,
                &state,
                playfield,
                halfway,
                Glow::Lit,
            );
        }),
        layer("riders, nine on screen", |frame| {
            draw_riders(&riders, frame, playfield)
        }),
        layer("lights, six rings", |frame| {
            draw_lights(&light, frame, playfield)
        }),
        layer("effects, the player struck down", |frame| {
            fallen.draw(frame, &shot(&at_the_floor, playfield), true)
        }),
        layer("the same, without its wide light", |frame| {
            fallen.draw(frame, &shot(&at_the_floor, playfield), false)
        }),
        layer("effects, the gold ring taken", |frame| {
            golden.draw(frame, &shot(&at_the_moon, playfield), true)
        }),
        layer("HUD", |frame| {
            hud.draw(frame, &layout, &state, &notes);
            hud.draw_altimeter(frame, playfield, &state, None);
        }),
        layer("the wings", |frame| deck.draw(frame, &layout, &hands, &pulse)),
        layer("dusk at both ends", |frame| dusk::draw(frame, &layout)),
        layer("veil over the frame", |frame| {
            frame.fill(Rect::of(frame), rgba(0x000000, VEIL))
        }),
        layer("card, paused", |frame| card.draw(frame, playfield, 0, 0.5)),
        layer("curtain over the frame", |frame| {
            frame.fill(Rect::of(frame), rgba(0x000000, 128))
        }),
    ];

    println!(
        "{:<34}{:>9}{:>9}{:>14}",
        "layer", "warm ms", "cold ms", "of a refresh"
    );
    for mut layer in layers {
        let cost = time(&mut frame, &mut emptier, &mut layer.draw);
        print_row(layer.name, &cost);
    }

    println!("\nthe ways of laying pixels, each over the whole playfield:");
    println!(
        "{:<34}{:>9}{:>9}{:>14}",
        "way", "warm ms", "cold ms", "ns a pixel"
    );
    let picture = mottled(playfield.w as usize, playfield.h as usize);
    for mut way in ways(&picture, playfield) {
        let cost = time(&mut frame, &mut emptier, &mut way.draw);
        let pixels = f64::from(playfield.w * playfield.h);
        println!(
            "{:<34}{:>9.3}{:>9.3}{:>14.2}",
            way.name,
            cost.warm_ms,
            cost.cold_ms,
            cost.warm_ms * 1e6 / pixels
        );
    }

    println!("\nwhole frames, through the game as a host runs it:");
    println!(
        "{:<34}{:>9}{:>9}{:>14}",
        "screen", "warm ms", "cold ms", "of a refresh"
    );
    for (room, name) in [(PHONE, "phone"), (DESKTOP, "desktop")] {
        whole_frames(room, name, &mut emptier);
    }
}

fn print_row(name: &str, cost: &Cost) {
    println!(
        "{name:<34}{:>9.3}{:>9.3}{:>13.0}%",
        cost.warm_ms,
        cost.cold_ms,
        100.0 * cost.cold_ms / FRAME_MS
    );
}

/// Times a draw: its median when repeated, and its median after the cache was
/// emptied.
fn time(
    frame: &mut Surface,
    emptier: &mut [u8],
    draw: &mut dyn FnMut(&mut Surface),
) -> Cost {
    for _ in 0..WARMING_DRAWS {
        draw(frame);
    }
    let mut warm: Vec<f64> =
        (0..WARM_DRAWS).map(|_| timed(|| draw(frame))).collect();
    let mut cold: Vec<f64> = (0..COLD_DRAWS)
        .map(|_| {
            empty_the_cache(emptier);
            timed(|| draw(frame))
        })
        .collect();
    Cost { warm_ms: median(&mut warm), cold_ms: median(&mut cold) }
}

fn timed(act: impl FnOnce()) -> f64 {
    let started = Instant::now();
    act();
    started.elapsed().as_secs_f64() * 1e3
}

fn median(times: &mut [f64]) -> f64 {
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

/// Writes over more memory than the caches hold, as a browser does between two
/// frames.
fn empty_the_cache(emptier: &mut [u8]) {
    for byte in emptier.iter_mut().step_by(64) {
        *byte = byte.wrapping_add(1);
    }
    std::hint::black_box(emptier);
}

/// A picture with every kind of pixel in it: clear, soft and solid, in many
/// colours.
fn mottled(width: usize, height: usize) -> Surface {
    let mut picture = Surface::new(width, height);
    for (y, row) in picture.rows_mut().enumerate() {
        for (x, pixel) in row.iter_mut().enumerate() {
            *pixel = rgba(
                (x * 0x01_02_03 + y * 0x03_01_02) as u32 & 0xFF_FFFF,
                (x + y) as u8,
            );
        }
    }
    picture
}

/// Every way the game has of laying pixels, so that a slow loop stands out from
/// a fast one.
fn ways<'a>(picture: &'a Surface, playfield: Rect) -> Vec<Layer<'a>> {
    let stamp = |how: Stamp| {
        move |frame: &mut Surface| {
            frame.stamp(picture, playfield.x, playfield.y, how)
        }
    };
    vec![
        layer("stamp, replacing", stamp(Stamp::REPLACE)),
        layer(
            "stamp, replacing, mirrored",
            stamp(Stamp::REPLACE.mirrored(true)),
        ),
        layer("stamp, over", stamp(Stamp::OVER)),
        layer("stamp, over, mirrored", stamp(Stamp::OVER.mirrored(true))),
        layer("stamp, over, faded", stamp(Stamp::OVER.faded(128))),
        layer(
            "stamp, over, tinted, mirrored",
            stamp(Stamp::OVER.tinted(0x9FE8FF, 120).mirrored(true)),
        ),
        layer("stamp, as light", stamp(Stamp::LIGHT)),
        layer(
            "stamp, as light, tinted",
            stamp(Stamp::LIGHT.tinted(0x40D6E8, 255)),
        ),
        layer("an island's glow, row by row", move |frame| {
            add_light(frame, picture, playfield)
        }),
        layer("fill, solid", move |frame| frame.fill(playfield, BLACK)),
        layer("fill, translucent", move |frame| {
            frame.fill(playfield, rgba(0x000000, VEIL))
        }),
        layer("shade", move |frame| frame.shade(playfield, INK, BLACK)),
    ]
}

/// The loop that lights an island's gold, as `view::world` writes it, over
/// every row of the playfield.
fn add_light(frame: &mut Surface, light: &Surface, playfield: Rect) {
    for (y, light) in light.rows().enumerate() {
        let row = &mut frame.row_mut(playfield.y as usize + y)
            [playfield.x as usize..playfield.right() as usize];
        for (under, light) in row.iter_mut().zip(light) {
            *under = lit(*under, scaled(*light, 200));
        }
    }
}

/// A run after `ticks` ticks with no hand on the controls: the rivals have
/// arrived.
fn flown(seed: u32, ticks: usize) -> State {
    let mut state = State::new(seed);
    for _ in 0..ticks {
        step(&mut state, &Default::default());
    }
    state
}

/// The backdrop's own time: it is alive, and what it costs to draw moves with
/// the moment.
#[derive(Default)]
struct Clock {
    ticks: Cell<u32>,
}

impl Clock {
    /// The next moment, a tick after the last, seen from `view`.
    fn moment(&self, view: View, motion: Motion) -> Moment {
        self.ticks.set(self.ticks.get() + 1);
        let seconds = f64::from(self.ticks.get()) / 60.0;
        let beat = 1.0 - (seconds * 2.0).fract() as f32;
        Moment {
            climb: view.altitude(),
            seconds,
            moon_turn: (seconds / 40.0).fract() as f32,
            beat,
            motion,
        }
    }
}

/// A tick, then the world drawn: the backdrop, the islands, the rings and every
/// rider.
fn draw_world(
    world: &mut World,
    frame: &mut Surface,
    state: &State,
    shot: &Shot,
) {
    world.tick(state, &[], shot.beat, 1.0);
    world.draw(frame, state, shot);
}

/// Whether the islands' gold is given its moving light.
#[derive(Clone, Copy, PartialEq)]
enum Glow {
    Lit,
    Unlit,
}

/// The islands as `view::world` draws them: each painted, then its glow added
/// run by run.
fn draw_islands(
    islands: &Islands,
    frame: &mut Surface,
    state: &State,
    playfield: Rect,
    view: View,
    glow: Glow,
) {
    let gain = (glow_gain(state.tick, 0.5) * 255.0) as u32;
    for (number, spot) in steady::islands(state).into_iter().enumerate() {
        let art = islands.art(number);
        for [left, top] in art.places(spot, view) {
            let (left, top) =
                (left as i32 + playfield.x, top as i32 + playfield.y);
            let shown =
                art.cutout.bounds().moved(left, top).intersection(playfield);
            if shown.is_empty() {
                continue;
            }
            frame.lay(&art.cutout, left, top, Stamp::OVER, playfield);
            if glow == Glow::Unlit {
                continue;
            }
            for run in art.glow.runs() {
                let lights = Rect::new(
                    left + run.x as i32,
                    top + run.y as i32,
                    run.light.len() as i32,
                    1,
                )
                .intersection(shown);
                if lights.is_empty() {
                    continue;
                }
                let from = (lights.x - left - run.x as i32) as usize;
                let row = &mut frame.row_mut(lights.y as usize)
                    [lights.x as usize..lights.right() as usize];
                for (under, light) in row.iter_mut().zip(&run.light[from..]) {
                    *under = lit(*under, scaled(*light, gain));
                }
            }
        }
    }
}

/// Nine riders spread over the playfield, in every livery, half of them
/// mirrored.
fn draw_riders(riders: &Riders, frame: &mut Surface, playfield: Rect) {
    for rider in 0..9_i64 {
        let livery = Livery::ALL[rider as usize % Livery::ALL.len()];
        let pose = Pose::new(rider as usize * 20).unwrap_or(Pose::IDLE);
        let side = if rider % 2 == 0 { Side::Right } else { Side::Left };
        let spot = [(20 + rider * 26) * 256, (40 + rider * 16) * 256];
        let picture = riders.picture(livery, pose);
        for place in riders::places(spot, View { top: 0 }) {
            let (left, top) = picture.corner(place.standing(), side);
            let ink = Stamp::OVER.mirrored(side == Side::Left);
            frame.lay(
                picture.cutout(),
                left + playfield.x,
                top + playfield.y,
                ink,
                playfield,
            );
        }
    }
}

/// Six soft lights, as six rings waiting to be taken.
fn draw_lights(light: &Surface, frame: &mut Surface, playfield: Rect) {
    for ring in 0..6 {
        let (x, y) =
            (playfield.x + 40 + ring * 110, playfield.y + 100 + ring * 150);
        frame.stamp(light, x, y, Stamp::LIGHT.tinted(0x40D6E8, 255));
    }
}

fn the_player_struck_down() -> Vec<Event> {
    vec![
        Event::Score {
            award: Award::Joust { class: Class::Bounder, tier: 1 },
            amount: 500,
        },
        Event::JoustClash { a: 0, b: 1 },
        Event::PlayerDeath(Death::Joust),
    ]
}

/// The brightest moment there is: every one of eight rivals is blasted in sight
/// of the moon.
fn the_gold_ring_taken() -> Vec<Event> {
    let [x, y] = GOLD_RING.map(|at| at * 256);
    let blast = |n: i64| {
        let at = [x - 24 * 256 * n, y + 14 * 256 * n];
        [
            Event::Score {
                award: Award::Blast { class: Class::Shadow },
                amount: 750,
            },
            Event::Blast {
                actor: n,
                x: at[0],
                y: at[1],
                armed: true,
                amount: 750,
            },
        ]
    };
    (0..8).flat_map(blast).chain([Event::GoldRing]).collect()
}

/// What is in the air when the light of a blow is at its brightest.
fn two_ticks_after(events: &[Event], state: &State) -> Effects {
    let mut effects = Effects::new();
    effects.take_in(events, state);
    (0..2).for_each(|_| effects.tick(1.0));
    effects
}

fn paused_card() -> Card {
    Card {
        heading: "PAUSED".into(),
        lines: vec![
            ("SCORE 12,500".into(), Tone::Plain),
            ("ROUND 3".into(), Tone::Quiet),
        ],
        choices: vec![Choice::new("RESUME"), Choice::new("END RUN")],
        note: Some((
            "LEFT ← → RIGHT · UP FLAP · DOWN DART · ESC PAUSE".into(),
            Tone::Quiet,
        )),
        ..Card::default()
    }
}

/// The game in a room, and the host's clock.
struct Hosted {
    game: Struthio,
    now_ms: f64,
}

impl Hosted {
    fn in_room((width, height): (f32, f32)) -> Hosted {
        let mut game = Struthio::new();
        game.signal(Signal::Entropy(SEED));
        game.signal(Signal::Flag {
            name: "seed".into(),
            value: SEED.to_string(),
        });
        game.signal(Signal::Viewport { width, height });
        Hosted { game, now_ms: 1000.0 }
    }

    fn press(&mut self, code: &str) {
        for down in [true, false] {
            self.game.signal(Signal::Key {
                code: code.into(),
                down,
                repeat: false,
            });
            self.frame();
        }
    }

    /// One frame, a sixtieth of a second after the last; the time it took, in
    /// milliseconds.
    fn frame(&mut self) -> f64 {
        self.now_ms += FRAME_MS;
        timed(|| {
            self.game.frame(self.now_ms);
        })
    }
}

/// Times the game's own frames in a room of this shape: the title, a run, and a
/// pause.
fn whole_frames(room: (f32, f32), name: &str, emptier: &mut [u8]) {
    let mut hosted = Hosted::in_room(room);
    let screens: [(&str, Option<&str>); 3] = [
        ("title", None),
        ("flying", Some("Enter")),
        ("paused", Some("Escape")),
    ];
    for (screen, key) in screens {
        if let Some(key) = key {
            hosted.press(key);
        }
        // The art loads a piece a frame, and a screen opens through a curtain:
        // let both pass.
        for _ in 0..60 {
            hosted.frame();
        }
        let mut warm: Vec<f64> =
            (0..WARM_DRAWS).map(|_| hosted.frame()).collect();
        let mut cold: Vec<f64> = (0..COLD_DRAWS)
            .map(|_| {
                empty_the_cache(emptier);
                hosted.frame()
            })
            .collect();
        print_row(
            &format!("{name}, {screen}"),
            &Cost { warm_ms: median(&mut warm), cold_ms: median(&mut cold) },
        );
    }
}
