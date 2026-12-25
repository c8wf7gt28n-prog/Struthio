//! The game as a player meets it: it takes what the host says happened,
//! flies the run forward sixty ticks a second, and draws each frame.
mod arcade;
mod clock;
mod screen;
mod words;

use crate::art::decode;
use crate::gfx::colour::BLACK;
use crate::gfx::{Align, Lettering, Rect, Surface};
use crate::host::{FRAME_WIDTH, Game, Phase, Request, Signal};
use crate::input::{Controls, Device, Mode};
use crate::ui::palette::{CYAN, DIM, GOLD, GOLD_DEEP, GOLD_PALE, INK};
use crate::ui::{Layout, hud};
use crate::view::world::{Loading, World};
use arcade::{Arcade, Seeds};
use clock::Clock;

const CENTRE: i32 = FRAME_WIDTH as i32 / 2;
/// The pieces of art to load: the world's, and the title's poster.
const LOADING_STEPS: usize = Loading::STEPS + 1;
/// Wing pads that no finger can find: on a menu a touch is a tap.
const NO_WING_PAD: [f32; 4] = [-9999.0, -9999.0, 0.0, 0.0];

/// STRUTHIO, ready for a host to run.
pub struct Struthio {
    layout: Layout,
    frame: Surface,
    controls: Controls,
    clock: Clock,
    /// The time of the frame being made, on the host's clock.
    now_ms: f64,
    stage: Stage,
    seeds: Option<Seeds>,
    /// The player asked the device for less motion.
    calm: bool,
    requests: Vec<Request>,
}

enum Stage {
    Waking(Box<Waking>),
    On(Box<Arcade>),
}

/// The art being made ready, a piece each frame.
#[derive(Default)]
struct Waking {
    world: Loading,
    /// The title's picture, fitted to the frame.
    poster: Option<Surface>,
    /// The loading screen has been seen, so a slow step may begin.
    shown: bool,
}

impl Waking {
    fn done(&self) -> usize {
        self.world.done() + usize::from(self.poster.is_some())
    }

    /// Loads the next piece; after the last, hands over what the arcade is made of.
    fn step(&mut self) -> Option<(World, Surface)> {
        if !self.shown {
            self.shown = true;
        } else if self.poster.is_none() {
            let painted = decode(include_bytes!("../../assets/art/hero-art.webp"));
            let rows = painted.height() * FRAME_WIDTH / painted.width().max(1);
            self.poster = Some(painted.resized(FRAME_WIDTH, rows));
        } else if self.world.done() < Loading::STEPS {
            self.world.step();
        } else {
            return self.world.finish().zip(self.poster.take());
        }
        None
    }
}

impl Struthio {
    pub fn new() -> Struthio {
        let layout = Layout::default();
        Struthio {
            layout,
            frame: Surface::filled(FRAME_WIDTH, layout.height, BLACK),
            controls: Controls::new(Device::Keys),
            clock: Clock::default(),
            now_ms: 0.0,
            stage: Stage::Waking(Box::default()),
            seeds: Some(Seeds { entropy: 1, asked: None, today: String::new() }),
            calm: false,
            requests: Vec::new(),
        }
    }

    fn flag(&mut self, name: &str, value: &str) {
        match name {
            "touch" => self.controls = Controls::new(Device::Touch),
            "calm" => self.calm = true,
            _ => {}
        }
        if let Some(seeds) = &mut self.seeds {
            match name {
                "seed" => seeds.asked = value.parse().ok(),
                "date" => seeds.today = value.to_string(),
                _ => {}
            }
        }
    }

    /// The wing pads are under the thumbs in flight and out of reach on a menu.
    fn place_wing_pads(&mut self) {
        let [left, right] = self.layout.wings.map(|wing| [wing.x, wing.y, wing.w, wing.h].map(|side| side as f32));
        match self.controls.mode() {
            Mode::Flying => self.controls.set_wing_pads(left, right),
            Mode::Menu => self.controls.set_wing_pads(NO_WING_PAD, NO_WING_PAD),
        }
    }

    /// Loads the next piece of art, and switches the arcade on after the last.
    fn wake(&mut self) {
        let Stage::Waking(waking) = &mut self.stage else { return };
        if let Some((world, poster)) = waking.step()
            && let Some(seeds) = self.seeds.take()
        {
            let mut arcade = Arcade::new(world, poster, seeds);
            arcade.lively = !self.calm;
            self.stage = Stage::On(Box::new(arcade));
        }
    }

    fn draw_loading(&mut self, done: usize) {
        let whole = Rect::new(0, 0, FRAME_WIDTH as i32, self.layout.height as i32);
        self.frame.fill(whole, BLACK);
        let middle = whole.h / 2;
        let name = Lettering::plain(13, GOLD).shaded(GOLD_PALE, GOLD_DEEP).edged(INK).chiselled();
        self.frame.write("STRUTHIO", CENTRE, middle - 110, Align::Centre, &name);
        let bar = Rect::new(CENTRE - 200, middle + 30, 400, 12);
        self.frame.outline(bar.grown(4), 2, DIM);
        self.frame.fill(Rect::new(bar.x, bar.y, bar.w * done as i32 / LOADING_STEPS as i32, bar.h), CYAN);
        self.frame.write("WAKING THE BIRDS", CENTRE, middle + 70, Align::Centre, &Lettering::plain(3, CYAN));
    }
}

impl Default for Struthio {
    fn default() -> Struthio {
        Struthio::new()
    }
}

impl Game for Struthio {
    fn signal(&mut self, signal: Signal) {
        match &signal {
            Signal::Flag { name, value } => self.flag(name, value),
            Signal::Entropy(entropy) => {
                if let Some(seeds) = &mut self.seeds {
                    seeds.entropy = (*entropy).max(1);
                }
            }
            Signal::Viewport { width, height } => {
                self.layout = Layout::fit(*width, *height);
                if self.frame.height() != self.layout.height {
                    self.frame = Surface::filled(FRAME_WIDTH, self.layout.height, BLACK);
                }
            }
            Signal::MusicAt(at_ms) => {
                if let Stage::On(arcade) = &mut self.stage {
                    arcade.hear_music(*at_ms);
                }
            }
            Signal::Focus(false) => {
                if let Stage::On(arcade) = &mut self.stage {
                    arcade.look_away(&mut self.controls, &mut self.requests);
                }
            }
            Signal::Pointer { phase: Phase::Down, x, y, .. }
                if hud::pause_spot(&self.layout).contains(*x as i32, *y as i32) =>
            {
                if let Stage::On(arcade) = &mut self.stage
                    && arcade.press_pause(&mut self.controls, &mut self.requests)
                {
                    return;
                }
            }
            _ => {}
        }
        self.controls.signal(&signal, self.now_ms);
    }

    fn frame(&mut self, now_ms: f64) -> Option<&Surface> {
        self.now_ms = now_ms;
        let ticks = self.clock.ticks_due(now_ms);
        match &mut self.stage {
            Stage::Waking(waking) => {
                let done = waking.done();
                self.draw_loading(done);
                self.wake();
            }
            Stage::On(arcade) => {
                for _ in 0..ticks {
                    arcade.tick(&mut self.controls, &self.layout, &mut self.requests);
                }
                arcade.draw(&mut self.frame, &self.layout, &self.controls);
            }
        }
        self.place_wing_pads();
        Some(&self.frame)
    }

    fn requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }
}
