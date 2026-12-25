//! Where the pilot flies: the first round of one seed at every skill, drawn as
//! a trail up the tower. Smooth arcs are a person; a scribble is a machine.
//!
//!     cargo run --release --example pilot_trail -- trail.png
use struthio::gfx::surface::opaque;
use struthio::gfx::{Align, Lettering, Pixel, Rect, Surface, png};
use struthio::pilot::{Pilot, Skill};
use struthio::sim::state::Shell;
use struthio::sim::tower::{GOLD_RING, GROUND_Y, ISLANDS, TOP_Y};
use struthio::sim::{Event, State, step};

const SEED: u32 = 11;
/// A round that takes longer than this is drawn as far as it got: five minutes.
const LONGEST_ROUND_TICKS: i64 = 5 * 60 * 60;
const TOWER_WIDTH: i32 = 256;
const TOWER_HEIGHT: i32 = (GROUND_Y + 16 - TOP_Y) as i32;
const HEADER: i32 = 40;
const GUTTER: i32 = 12;

const NIGHT: Pixel = opaque(10, 12, 28);
const SKY: Pixel = opaque(20, 24, 48);
const ISLAND: Pixel = opaque(96, 104, 132);
const RING: Pixel = opaque(255, 204, 64);
const TRAIL: Pixel = opaque(214, 226, 255);
const UNSEATED: Pixel = opaque(80, 220, 255);
const EGG: Pixel = opaque(120, 255, 140);
const DEATH: Pixel = opaque(255, 70, 60);

/// The tower's own pixels, placed in a skill's column of the picture.
struct Column {
    left: i32,
}
impl Column {
    fn spot(&self, x: i64, y: i64) -> (i32, i32) {
        (self.left + x.rem_euclid(256) as i32, HEADER + (y - TOP_Y) as i32)
    }
    fn mark(&self, picture: &mut Surface, [x, y]: [i64; 2], reach: i32, colour: Pixel) {
        let (x, y) = self.spot(x, y);
        picture.diamond(x, y, reach, colour);
    }
}

fn draw_tower(picture: &mut Surface, column: &Column, skill: Skill) {
    picture.fill(Rect::new(column.left, HEADER, TOWER_WIDTH, TOWER_HEIGHT), SKY);
    for island in &ISLANDS {
        let [x, y, width, height] = island.rect;
        let (left, top) = column.spot(x, y);
        let across = (width as i32).min(column.left + TOWER_WIDTH - left);
        picture.fill(Rect::new(left, top, across, height as i32), ISLAND);
        picture.fill(Rect::new(column.left, top, width as i32 - across, height as i32), ISLAND);
    }
    for ring in State::new(SEED).rules().rings.iter().chain([&GOLD_RING]) {
        column.mark(picture, *ring, 7, RING);
    }
    let name = skill.name().to_uppercase();
    picture.write(&name, column.left + TOWER_WIDTH / 2, 12, Align::Centre, &Lettering::plain(2, TRAIL));
}

fn draw_flight(picture: &mut Surface, column: &Column, skill: Skill) {
    let (mut state, mut pilot) = (State::new(SEED), Pilot::new(skill, SEED));
    while state.shell == Shell::Play && state.climb.round == 1 && state.tick < LONGEST_ROUND_TICKS {
        let before = state.player.body;
        let middle = [before.x / 256 + 14, before.y / 256 + 19];
        let input = pilot.fly(&state);
        for event in step(&mut state, &input) {
            match event {
                Event::JoustWin { .. } => column.mark(picture, middle, 4, UNSEATED),
                Event::EggTaken { .. } => column.mark(picture, middle, 3, EGG),
                Event::PlayerDeath(_) => column.mark(picture, middle, 6, DEATH),
                _ => {}
            }
        }
        if state.player.active() {
            let (x, y) = column.spot(middle[0], middle[1]);
            picture.fill(Rect::new(x, y, 1, 1), TRAIL);
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "pilot_trail.png".into());
    let width = GUTTER + Skill::ALL.len() as i32 * (TOWER_WIDTH + GUTTER);
    let mut picture = Surface::filled(width as usize, (HEADER + TOWER_HEIGHT + GUTTER) as usize, NIGHT);
    for (place, skill) in Skill::ALL.into_iter().enumerate() {
        let column = Column { left: GUTTER + place as i32 * (TOWER_WIDTH + GUTTER) };
        draw_tower(&mut picture, &column, skill);
        draw_flight(&mut picture, &column, skill);
    }
    std::fs::write(&path, png::encode(&picture)).expect("the picture can be written there");
    println!("wrote {path}: trail white, unseatings blue, eggs green, deaths red, rings gold");
}
