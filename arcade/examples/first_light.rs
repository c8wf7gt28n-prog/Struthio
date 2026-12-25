//! First light: the first frame drawn by the Rust game, before it has a real
//! renderer. Flies the recorded climb to a chosen tick and writes what the
//! world looks like there as a PNG.
//!
//!     cargo run --example first_light -- 6000 first_light.png
use struthio::art::decode;
use struthio::gfx::surface::unpack;
use struthio::gfx::{Pixel, Surface, png};
use struthio::sim::state::Life;
use struthio::sim::tower::ISLANDS;
use struthio::sim::{Input, State, step};

const SCALE: i64 = 3;
/// x, y, width, height and the row of the walkable top of each island picture.
const LOOKS: [[i64; 5]; 10] = [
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

fn main() {
    let mut args = std::env::args().skip(1);
    let ticks: usize = args.next().and_then(|t| t.parse().ok()).unwrap_or(6000);
    let path = args.next().unwrap_or_else(|| "first_light.png".into());

    let mut state = State::new(11);
    for &byte in include_bytes!("../tests/golden/climb.frames").iter().take(ticks) {
        state.lives = state.lives.max(3);
        state.player.invulnerable = state.player.invulnerable.max(2);
        step(&mut state, &Input::from_byte(byte));
    }

    let rear = decode(include_bytes!("../assets/art/background-rear.webp"));
    let near = decode(include_bytes!("../assets/art/background-near.webp"));
    let islands = decode(include_bytes!("../assets/art/islands.webp"));
    let riders = decode(include_bytes!("../assets/art/jousters.webp"));

    let feet = (state.player.body.y.div_euclid(256) + 25) * 2;
    let top = (feet - 220).clamp(-2352, 336);
    let rest = (top + 2352) as f64 / 2688.0;

    let mut frame = Surface::new(768, 1152);
    paste(&mut frame, &rear, [0, (rest * 1152.0).round() as i64, 768, 1152], [0, 0, 768, 1152], false);
    paste(&mut frame, &near, [0, (rest * 1536.0).round() as i64, 768, 768], [0, 0, 768, 1152], false);
    for (island, platform) in ISLANDS.iter().zip(&state.platforms) {
        let [sx, sy, sw, sh, cap] = LOOKS[island.look];
        let [x, y, width, _] = platform.rect;
        let height = sh * width * SCALE / sw;
        let lift = cap * width * SCALE / sw;
        for wrap in [-256, 0, 256] {
            let to = [(x + wrap) * SCALE, (y * 2 - top) * SCALE - lift, width * SCALE, height];
            paste(&mut frame, &islands, [sx, sy, sw, sh], to, island.mirror);
        }
    }
    let mounted = state.actors.iter().filter(|a| a.life == Life::Mounted).map(|a| (a.body, a.facing));
    for (body, facing) in mounted.chain([(state.player.body, state.player.facing)]) {
        let (x, y) = (body.x.div_euclid(256), body.y.div_euclid(256));
        let to = [(x - 1) * SCALE, ((y + 25) * 2 - top - 29) * SCALE, 96, 96];
        paste(&mut frame, &riders, [0, 0, 96, 96], to, facing < 0);
    }
    std::fs::write(&path, png::encode(&frame)).expect("the picture could not be written");
    println!("tick {} at camera {top}: {path}", state.tick);
}

/// Draws a piece of one surface over a place on another, stretched to fit.
fn paste(to: &mut Surface, from: &Surface, [sx, sy, sw, sh]: [i64; 4], [dx, dy, dw, dh]: [i64; 4], mirror: bool) {
    let (width, height) = (to.width() as i64, to.height() as i64);
    for y in dy.max(0)..(dy + dh).min(height) {
        let v = sy + (y - dy) * sh / dh;
        for x in dx.max(0)..(dx + dw).min(width) {
            let across = (x - dx) * sw / dw;
            let u = sx + if mirror { sw - 1 - across } else { across };
            let under = &mut to.row_mut(y as usize)[x as usize];
            *under = over(from.at(u as usize, v as usize), *under);
        }
    }
}

fn over(top: Pixel, under: Pixel) -> Pixel {
    let (top, under) = (unpack(top), unpack(under));
    let keep = 255 - top[3] as u32;
    let mix = |i: usize| (top[i] as u32 + (under[i] as u32 * keep + 127) / 255).min(255) as u8;
    u32::from_le_bytes([mix(0), mix(1), mix(2), mix(3)])
}
