//! The game as a player meets it: it takes what the host says happened,
//! flies the run forward sixty ticks a second, and draws each frame.
mod wings;

use crate::gfx::colour::{BLACK, rgba};
use crate::gfx::{Align, Ink, Lettering, Rect, Surface};
use crate::host::{FRAME_WIDTH, Game, Request, Signal};
use crate::sim::state::Shell;
use crate::sim::{State, step};
use crate::ui::palette::{CYAN, GOLD, GOLD_DEEP, INK, LAVA, WHITE};
use crate::ui::{Layout, hud};
use crate::view::camera::Camera;
use crate::view::world::World;
use wings::Wings;

/// The rules count time in ticks, sixty to the second.
const TICK_MS: f64 = 1000.0 / 60.0;
/// A late frame catches up by this many ticks at most; time beyond that is let go.
const MOST_TICKS_A_FRAME: u32 = 5;
/// A gap longer than this was a hidden tab, not a slow frame.
const LONGEST_GAP_MS: f64 = 250.0;
const CENTRE: i32 = FRAME_WIDTH as i32 / 2;

/// STRUTHIO, ready for a host to run.
pub struct Struthio {
    layout: Layout,
    frame: Surface,
    /// The art, once it is decoded.
    world: Option<World>,
    run: Run,
    wings: Wings,
    clock: Clock,
    /// Randomness from the host, stirred for each new run.
    entropy: u32,
    /// A seed asked for by whoever launched the game.
    chosen_seed: Option<u32>,
    requests: Vec<Request>,
    /// The loading screen has been shown, so the art may be decoded.
    loading_shown: bool,
}

/// One climb of the tower.
struct Run {
    state: State,
    camera: Camera,
}

impl Run {
    fn new(seed: u32) -> Run {
        Run { state: State::new(seed), camera: Camera::new() }
    }
}

/// Turns the host's clock into whole ticks.
#[derive(Default)]
struct Clock {
    last_ms: Option<f64>,
    owed_ms: f64,
}

impl Clock {
    /// The ticks that fell due by `now_ms`.
    fn ticks_due(&mut self, now_ms: f64) -> u32 {
        let passed = self.last_ms.map_or(0.0, |last| (now_ms - last).clamp(0.0, LONGEST_GAP_MS));
        self.last_ms = Some(now_ms);
        self.owed_ms += passed;
        let due = ((self.owed_ms / TICK_MS) as u32).min(MOST_TICKS_A_FRAME);
        self.owed_ms = if due == MOST_TICKS_A_FRAME { 0.0 } else { self.owed_ms - due as f64 * TICK_MS };
        due
    }
}

impl Struthio {
    pub fn new() -> Struthio {
        let layout = Layout::default();
        Struthio {
            layout,
            frame: Surface::filled(FRAME_WIDTH, layout.height, BLACK),
            world: None,
            run: Run::new(1),
            wings: Wings::default(),
            clock: Clock::default(),
            entropy: 1,
            chosen_seed: None,
            requests: Vec::new(),
            loading_shown: false,
        }
    }

    fn start_run(&mut self) {
        // One step of xorshift: every run of a visit gets its own seed.
        self.entropy ^= self.entropy << 13;
        self.entropy ^= self.entropy >> 17;
        self.entropy ^= self.entropy << 5;
        self.run = Run::new(self.chosen_seed.unwrap_or(self.entropy).max(1));
    }

    fn fly(&mut self, ticks: u32) {
        for _ in 0..ticks {
            let input = self.wings.beat();
            if self.run.state.shell == Shell::GameOver {
                if input.flap.is_some() {
                    self.start_run();
                }
            } else {
                step(&mut self.run.state, &input);
            }
        }
    }

    fn draw(&mut self) {
        let Some(world) = &self.world else { return };
        let (layout, state) = (self.layout, &self.run.state);
        let view = self.run.camera.follow(state);
        world.draw(&mut self.frame, layout.playfield, state, view);
        if !layout.deck.is_empty() {
            self.frame.shade(layout.deck, INK, BLACK);
        }
        if self.wings.touched() {
            for (wing, held) in layout.wings.iter().zip(self.wings.held()) {
                self.frame.fill(*wing, rgba(0x40D6E8, if held { 96 } else { 28 }));
                self.frame.outline(*wing, 3, rgba(0x40D6E8, if held { 255 } else { 120 }));
            }
        }
        hud::draw(&mut self.frame, &layout, state);
        self.draw_words();
    }

    /// The words over the playfield: how a round begins and how a run ends.
    fn draw_words(&mut self) {
        let state = &self.run.state;
        let middle = self.layout.playfield.y + self.layout.playfield.h / 2;
        let title =
            |colour, deep| Lettering { scale: 9, ink: Ink::Shaded(colour, deep), edge: Some(INK), shadow: None };
        let line = |colour| Lettering::edged(3, colour);
        if state.shell == Shell::GameOver {
            self.frame.fill(self.layout.playfield, rgba(0x000000, 150));
            self.frame.write("GAME OVER", CENTRE, middle - 90, Align::Centre, &title(LAVA, GOLD_DEEP));
            self.frame.write("FLAP TO FLY AGAIN", CENTRE, middle + 20, Align::Centre, &line(WHITE));
        } else if !state.climb.go {
            let round = format!("ROUND {}", state.climb.round);
            self.frame.write(&round, CENTRE, middle - 120, Align::Centre, &title(GOLD, GOLD_DEEP));
            self.frame.write("FIND 6 RINGS", CENTRE, middle - 30, Align::Centre, &line(WHITE));
            self.frame.write("THEN THE GOLD RING AT THE MOON", CENTRE, middle + 6, Align::Centre, &line(CYAN));
        }
    }

    fn draw_loading(&mut self) {
        self.frame.fill(Rect::of(&self.frame), BLACK);
        let middle = self.frame.height() as i32 / 2;
        let name = Lettering { scale: 12, ink: Ink::Shaded(GOLD, GOLD_DEEP), edge: Some(INK), shadow: None };
        self.frame.write("STRUTHIO", CENTRE, middle - 80, Align::Centre, &name);
        self.frame.write("WAKING THE BIRDS", CENTRE, middle + 40, Align::Centre, &Lettering::plain(3, CYAN));
    }
}

impl Default for Struthio {
    fn default() -> Struthio {
        Struthio::new()
    }
}

impl Game for Struthio {
    fn signal(&mut self, signal: Signal) {
        match signal {
            Signal::Entropy(entropy) => self.entropy = entropy.max(1),
            Signal::Flag { name, value } if name == "seed" => self.chosen_seed = value.parse().ok(),
            Signal::Viewport { width, height } => {
                self.layout = Layout::fit(width, height);
                if self.frame.height() != self.layout.height {
                    self.frame = Surface::filled(FRAME_WIDTH, self.layout.height, BLACK);
                }
            }
            Signal::Focus(false) => self.wings.let_go(),
            signal => self.wings.hear(&signal, &self.layout),
        }
    }

    fn frame(&mut self, now_ms: f64) -> Option<&Surface> {
        let ticks = self.clock.ticks_due(now_ms);
        if self.world.is_none() {
            if self.loading_shown {
                self.world = Some(World::load());
                self.start_run();
            } else {
                self.loading_shown = true;
                self.draw_loading();
                return Some(&self.frame);
            }
        }
        self.fly(ticks);
        self.draw();
        Some(&self.frame)
    }

    fn requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }
}
