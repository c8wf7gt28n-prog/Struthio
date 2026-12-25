//! The world drawn: the tower as the camera sees it, from the painted night
//! at the back to the riders at the front.
use super::camera::{LINES_PER_PIXEL, SCREEN_LINES, View};
use crate::art::decode;
use crate::gfx::colour::rgb;
use crate::gfx::shape::glow;
use crate::gfx::{Rect, Stamp, Surface};
use crate::sim::State;
use crate::sim::physics::WRAP;
use crate::sim::rules::BIRD;
use crate::sim::state::{Actor, Body, Life};
use crate::sim::tower::{GOLD_RING, ISLANDS};

/// Frame pixels to each pixel across the world, and to each line down the screen.
const SCALE: i32 = 3;
/// A rider's picture is this many frame pixels square.
const CELL: i32 = 96;
/// The rider's cell starts this many world pixels left of its body, and this
/// many lines above where its feet put it.
const CELL_LEFT: i32 = 1;
const CELL_RAISED: i32 = 4;
/// The world repeats every this many frame pixels.
const AROUND: i32 = (WRAP / 256) as i32 * SCALE;
/// Where each island look is on the sheet: x, y, width, height, and the row of its walkable top.
const LOOKS: [[i32; 5]; 10] = [
    [0, 266, 705, 212, 93],
    [0, 0, 164, 225, 119],
    [168, 0, 160, 205, 102],
    [332, 0, 152, 216, 126],
    [488, 0, 169, 224, 117],
    [661, 0, 173, 219, 114],
    [838, 0, 138, 193, 98],
    [980, 0, 168, 214, 105],
    [1152, 0, 232, 250, 133],
    [1388, 0, 268, 262, 144],
];
const RING_CYAN: u32 = 0x40D6E8;
const RING_GOLD: u32 = 0xFFC83C;
const EGG: u32 = 0xFFE9A8;

/// The game's art, decoded once, and the knowledge of where it goes.
pub struct World {
    rear: Surface,
    near: Surface,
    islands: Surface,
    riders: Surface,
    light: Surface,
}

impl World {
    /// Decodes the art. It takes a moment: do it behind a loading screen.
    pub fn load() -> World {
        World {
            rear: decode(include_bytes!("../../assets/art/background-rear.webp")),
            near: decode(include_bytes!("../../assets/art/background-near.webp")),
            islands: decode(include_bytes!("../../assets/art/islands.webp")),
            riders: decode(include_bytes!("../../assets/art/jousters.webp")),
            light: glow(48),
        }
    }

    /// Draws the world over the `playfield` rows of a frame.
    pub fn draw(&self, frame: &mut Surface, playfield: Rect, state: &State, view: View) {
        let place = Place { playfield, view };
        self.draw_backdrop(frame, &place);
        self.draw_islands(frame, &place, state);
        self.draw_rings(frame, &place, state);
        state.actors.iter().for_each(|actor| self.draw_actor(frame, &place, actor));
        let blinking = state.player.invulnerable > 0 && state.tick & 2 != 0;
        if state.player.active() && !blinking {
            self.draw_rider(frame, &place, &state.player.body, state.player.facing);
        }
    }

    fn draw_backdrop(&self, frame: &mut Surface, place: &Place) {
        let fallen = 1.0 - place.view.altitude();
        let field = place.playfield;
        let rear =
            Rect::new(0, (fallen * (self.rear.height() as f64 - field.h as f64)).round() as i32, field.w, field.h);
        frame.stamp_part(&self.rear, rear, field.x, field.y, Stamp::REPLACE);
        let window = field.w;
        let near = Rect::new(0, (fallen * (self.near.height() as f64 - window as f64)).round() as i32, field.w, window);
        frame.stamp_stretched(&self.near, near, field, Stamp::OVER);
    }

    fn draw_islands(&self, frame: &mut Surface, place: &Place, state: &State) {
        for (island, platform) in ISLANDS.iter().zip(&state.platforms) {
            let [sheet_x, sheet_y, width, height, cap] = LOOKS[island.look];
            let [x, y, across, _] = platform.rect.map(|n| n as i32);
            let (drawn_width, lift) = (across * SCALE, cap * across * SCALE / width);
            let top = place.row(y) - lift;
            let drawn = Rect::new(x * SCALE, top, drawn_width, height * across * SCALE / width);
            if drawn.bottom() < place.playfield.y || drawn.y > place.playfield.bottom() {
                continue;
            }
            let part = Rect::new(sheet_x, sheet_y, width, height);
            for lap in [-AROUND, 0, AROUND] {
                frame.stamp_stretched(&self.islands, part, drawn.moved(lap, 0), Stamp::OVER.mirrored(island.mirror));
            }
        }
    }

    fn draw_rings(&self, frame: &mut Surface, place: &Place, state: &State) {
        let rings = state.rules().rings.iter().zip(0..).filter(|(_, bit)| state.climb.ring_mask >> bit & 1 == 0);
        for (&[x, y], _) in rings {
            self.draw_light(frame, place, x as i32, y as i32, RING_CYAN);
        }
        if state.climb.gold_open() {
            self.draw_light(frame, place, GOLD_RING[0] as i32, GOLD_RING[1] as i32, RING_GOLD);
        }
    }

    fn draw_actor(&self, frame: &mut Surface, place: &Place, actor: &Actor) {
        match actor.life {
            Life::Mounted => self.draw_rider(frame, place, &actor.body, actor.facing),
            Life::Spawning | Life::Remounting => {
                let (x, y) = (actor.body.x.div_euclid(256) as i32 + 14, actor.body.y.div_euclid(256) as i32 + 18);
                self.draw_light(frame, place, x, y, RING_CYAN);
            }
            Life::Egg | Life::Hatching | Life::Dismounted => {
                let (left, top) = place.cell(&actor.body);
                frame.fill(Rect::new(left + 36, top + 54, 30, 36), rgb(EGG));
            }
        }
    }

    fn draw_rider(&self, frame: &mut Surface, place: &Place, body: &Body, facing: i64) {
        let (left, top) = place.cell(body);
        for lap in [-AROUND, 0, AROUND] {
            frame.stamp_part(
                &self.riders,
                Rect::new(0, 0, CELL, CELL),
                left + lap,
                top,
                Stamp::OVER.mirrored(facing < 0),
            );
        }
    }

    /// A light centred on a point of the world.
    fn draw_light(&self, frame: &mut Surface, place: &Place, x: i32, y: i32, colour: u32) {
        let reach = self.light.width() as i32 / 2;
        let (centre_x, centre_y) = (x * SCALE, place.row(y));
        for lap in [-AROUND, 0, AROUND] {
            frame.stamp(&self.light, centre_x - reach + lap, centre_y - reach, Stamp::LIGHT.tinted(colour, 255));
        }
    }
}

/// Where the world falls on the frame.
struct Place {
    playfield: Rect,
    view: View,
}

impl Place {
    /// The frame row of a height of the world.
    fn row(&self, y: i32) -> i32 {
        self.playfield.y + self.view.line(y as i64) as i32 * SCALE
    }

    /// The top-left corner of a rider's picture.
    fn cell(&self, body: &Body) -> (i32, i32) {
        let (x, y) = (body.x.div_euclid(256) as i32, body.y.div_euclid(256));
        let line = self.view.anchored_line(y, BIRD.bottom) as i32 - CELL_RAISED;
        ((x - CELL_LEFT) * SCALE, self.playfield.y + line * SCALE)
    }
}

/// The lines of the screen, as frame rows: a check that the camera and the frame agree.
pub const PLAYFIELD_ROWS: i32 = (SCREEN_LINES as i32) * SCALE;
const _: () = assert!(LINES_PER_PIXEL == 2 && PLAYFIELD_ROWS == crate::host::PLAYFIELD_HEIGHT as i32);
