//! What the pilot leaves in the air: a wake behind the wingtips, the wash of
//! a takeoff and a feather now and then.
use super::*;

use std::collections::VecDeque;

// Keep the last sixth of a second in world coordinates. Reprojecting these
// samples with the current camera keeps the wake attached while scrolling.
const WAKE_SAMPLES: usize = 11;
#[derive(Default)]
pub(super) struct FlightPath {
    tick: f32,
    positions: VecDeque<Vec2>,
    feathers: VecDeque<(f32, Vec2, f32)>,
    room: String,
}

impl FlightPath {
    pub(super) fn sample(&mut self, s: &State, tick: f32, cast: &animation::Cast) {
        let pilot = &s.player;
        if pilot.grounded_platform_id.is_some()
            || pilot.lava_phase == Lava::Sink
            || cast.reduced
            || !pilot.flies()
            || s.sim.shell != Shell::Play
            || s.boss.phase == Showdown::Transition
        {
            self.positions.clear();
            self.feathers.clear();
            return;
        }
        let pos = place(&pilot.body);
        let room = &s.world.content_id;
        if *room != self.room
            || tick != self.tick + 1.
            || self.positions.back().is_some_and(|last| {
                distance(pos.x - last.x).abs() > 12. || (pos.y - last.y).abs() > 12.
            })
        {
            self.positions.clear();
            self.feathers.clear();
            self.room.clone_from(room);
        }
        self.feathers.retain(|(start, _, _)| tick - start <= 18.);
        if let Some(side) = cast.pilot().and_then(animation::Track::feather) {
            self.feathers.push_back((tick, pos, side as f32));
        }
        if self.positions.len() == WAKE_SAMPLES {
            self.positions.pop_front();
        }
        self.tick = tick;
        self.positions.push_back(pos);
    }
}

impl View<'_> {
    // Two tapered, feathered ribbons follow the wingtips. Across a wrap,
    // each recorded position is resolved relative to this copy of the bird.
    pub(super) fn wake(&self, pos: Vec2, x: f32, cy: f32, vy: f32) {
        let history = &self.arena.flight.positions;
        let power = smooth((vy.abs() - 210.) / 410.);
        if self.still || power <= 0. || history.len() < 3 {
            return;
        }
        let mut mesh = Mesh {
            vertices: Vec::with_capacity(WAKE_SAMPLES * 6),
            indices: Vec::with_capacity(WAKE_SAMPLES * 24),
            texture: None,
        };
        let mut ink = hex(if vy < 0. { 0xe2fbff } else { 0xfff2be });
        for side in [-1., 1.] {
            let mut last_y = 0.;
            let path = std::iter::once(pos).chain(history.iter().rev().skip(1).copied());
            for (i, sample) in path.enumerate() {
                let dy = (sample.y - pos.y) * self.scale;
                // Stop at the highest point, or a flap reversing a dive.
                if (dy - last_y) * vy > 0. {
                    break;
                }
                last_y = dy;
                let q = (i as f32 / (history.len() - 1) as f32).clamp(0., 1.);
                let cx = x + distance(sample.x - pos.x) + side * (10. + 3. * (q * PI).sin());
                let y = cy + dy - vy.signum() * 6.;
                let width = (1.7 + 1.3 * power) * (1. - q);
                let start = mesh.vertices.len() as u16;
                for offset in [-width, 0., width] {
                    ink.a = if offset == 0. {
                        0.77 * power * (1. - smooth(q))
                    } else {
                        0.
                    };
                    mesh.vertices.push(Vertex::new(
                        (cx + offset) * K,
                        self.top + y * K,
                        0.,
                        0.,
                        0.,
                        ink,
                    ));
                }
                if i > 0 {
                    for j in [start, start + 1] {
                        mesh.indices
                            .extend_from_slice(&[j - 3, j - 2, j, j, j - 2, j + 1]);
                    }
                }
            }
        }
        if !mesh.indices.is_empty() {
            draw_mesh(&mesh);
        }
    }

    pub(super) fn wind(&self, s: &State) {
        if self.still || s.sim.shell != Shell::Play || s.player.lava_phase == Lava::Sink {
            return;
        }
        if let Some((x, feet, age)) = self
            .arena
            .cast
            .pilot()
            .and_then(animation::Track::launch_wind)
        {
            let spread = 1. - (1. - age).powi(2);
            let y = self.y(feet) - 2. - 4. * age;
            for side in [-1., 1.] {
                let center = x + side * (7. + 18. * spread);
                let width = (15. + 13. * spread) * (1. - age * age);
                for cx in [center, center - 256., center + 256.] {
                    self.stamp("wash", cx, y, side * width, 8. * (1. - age * age), 0., 0.95);
                }
            }
        }
        for &(start, pos, side) in &self.arena.flight.feathers {
            let age = self.tick - start;
            if !(3.0..=18.).contains(&age) {
                continue;
            }
            let u = (age - 3.) / 16.;
            let w = 8. * (1. - u * u);
            let x = pos.x + 15. + side * (13. + 10. * u + 3. * (TAU * u).sin());
            let y = self.y(pos.y + 25.) - 13. - 4. * (PI * u).sin() + 10. * u * u;
            let key = format!("down{}", (6. * u) as usize);
            for cx in [x, x - 256., x + 256.] {
                self.stamp(&key, cx, y, side * w, w, 0., 0.95);
            }
        }
    }
}
