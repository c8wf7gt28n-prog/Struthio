//! Native 2D scene. Atlas front edges are exactly the simulation's bearing
//! surfaces. One logical unit is 256 physics subpixels and 390/256 UI units.
mod animation;
mod bosses;
mod camera;
mod eggs;
mod fliers;
mod marks;
mod perches;
mod scenery;
mod sheets;
mod sparks;
mod trail;
use super::*;
use crate::art::{Light, Pose};
use crate::sim::{
    Body, Class, Event, Lava, Life, Motion, Perch, Pilot, Rival, Shell, Showdown, State,
};
use camera::{vertical_frame, Follow};
use fliers::Flier;
use macroquad::prelude::*;
use marks::{Flash, Mark};
use sheets::{Decks, Effects, Make};
use std::f32::consts::{PI, TAU};
use trail::FlightPath;

const K: f32 = 390. / 256.;
// Row 87 of every 96-pixel drawing is the toe line. Scaling a bird about
// that line preserves contact through the run and the landing compression.
fn diameter(role: usize) -> f32 {
    match role {
        0 => 46.,
        // A boss is the same painted pigeon as Pidgin, and a head taller.
        4..=8 => 54.,
        // The rest of the flock, a head shorter.
        _ => 40.,
    }
}
fn center_y(feet: f32, size: f32) -> f32 {
    feet - size * (crate::art::TOES - 0.5)
}

fn tint(opacity: f32) -> Color {
    Color::new(1., 1., 1., opacity.clamp(0., 1.))
}
/// A perch as the rules keep it: left, top, width and height in pixels.
fn outline(rect: [i64; 4]) -> Rect {
    let [x, y, w, h] = rect.map(|side| side as f32);
    Rect::new(x, y, w, h)
}
/// Where a body is, in pixels.
fn place(body: &Body) -> Vec2 {
    vec2(body.x as f32, body.y as f32) / 256.
}
fn interp(old: f32, now: f32, a: f32) -> f32 {
    old + (now - old) * a
}
fn distance(dx: f32) -> f32 {
    (dx + 128.).rem_euclid(256.) - 128.
}

pub struct Arena {
    decks: Decks,
    fx: Effects,
    camera: Follow,
    flight: FlightPath,
    bursts: Vec<Flash>,
    cast: animation::Cast,
    /// Where the last frame put the room: its top on the glass, then the
    /// origin and the scale of its rows.
    #[cfg(target_os = "linux")]
    rows: (f32, f32, f32),
}

impl Arena {
    pub fn new() -> Self {
        Self {
            decks: Decks::load(),
            fx: Effects::load(),
            camera: Follow::default(),
            flight: FlightPath::default(),
            bursts: Vec::new(),
            cast: animation::Cast::default(),
            #[cfg(target_os = "linux")]
            rows: (0., 0., 1.),
        }
    }
    /// Where a point of the room came out in the last frame, in the field's
    /// units. The developer's camera aims by it.
    #[cfg(target_os = "linux")]
    pub fn on_glass(&self, x: f32, y: f32) -> Vec2 {
        let (top, origin, scale) = self.rows;
        vec2(0., top) + vec2(x, origin + scale * y) * K
    }
    /// How the pilot holds itself at the end of the last tick. The
    /// developer's motion lab notes it.
    #[cfg(target_os = "linux")]
    pub fn carriage(&self) -> Option<Pose> {
        let track = self.cast.pilot()?;
        Some(track.pose(1., self.cast.reduced))
    }
    pub fn reset(&mut self) {
        self.camera = Follow::default();
        self.flight = FlightPath::default();
        self.bursts.clear();
        self.cast = animation::Cast::default();
    }
    pub fn events(&mut self, s: &State, c: &sim::Arena, events: &[Event]) {
        let tick = s.sim.tick as f32;
        let pilot = place(&s.player.body);
        let still = self.cast.reduced;
        let staged = |flier: Flier<'_>| fliers::staged(s, c, flier, still);
        self.cast.sample(s, c.act, staged, events);
        self.flight.sample(s, tick, &self.cast);
        for event in events {
            let at = |x: &i64, y: &i64| vec2(*x as f32, *y as f32);
            let (mark, at) = match event {
                Event::Ring { ring_id, .. } | Event::TrialRing { ring_id, .. } => {
                    let Some(ring) = c.rings.iter().find(|ring| ring.id == *ring_id) else {
                        continue;
                    };
                    (Mark::Spark, at(&ring.center[0], &ring.center[1]))
                }
                Event::SparkClear { .. } => (Mark::AllSparks, pilot + vec2(14., 16.)),
                Event::BossClear { .. } => (Mark::BossBeaten, pilot + vec2(14., 16.)),
                Event::BossDuelUnlock { .. } => (Mark::DuelOpens, pilot + vec2(14., 16.)),
                Event::Dart(_) => (Mark::Dart, pilot + vec2(15., 10.)),
                Event::Egg { x, y, .. } => (Mark::Egg, at(x, y)),
                Event::BossHit { x, y, .. } => (Mark::BossHit, at(x, y)),
                Event::Bonk { x, y, .. } => (Mark::Bonk, at(x, y)),
                Event::Clash { x, y, .. } => (Mark::Clash, at(x, y)),
                Event::PlayerDeath { x, y } => (Mark::Death, at(x, y)),
                Event::HeadBump { x, y } => (Mark::Bump, at(x, y)),
                Event::Land {
                    platform,
                    x,
                    y,
                    impact,
                } => {
                    let landing = Mark::Landing {
                        perch: platform.clone(),
                        impact: *impact as f32,
                    };
                    (landing, at(x, y))
                }
                _ => continue,
            };
            self.bursts.push(Flash {
                mark,
                start: tick,
                x: at.x,
                y: at.y,
            });
        }
        self.bursts
            .retain(|b| tick - b.start < 60. && tick >= b.start);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        art: &Art,
        s: &State,
        c: &sim::Arena,
        prev: &State,
        alpha: f32,
        glass: Glass,
        still: bool,
    ) {
        // A checkpoint can be painted before its first new simulation step.
        self.cast.reduced = still;
        let staged = |flier: Flier<'_>| fliers::staged(s, c, flier, still);
        self.cast.sample(s, c.act, staged, &[]);
        let stage = s.boss.cleared.len().min(5);
        let top = -glass.above;
        let h = (glass.above + glass.height + glass.below) / K;
        let field = (
            (glass.above + glass.bar) / K,
            (glass.above + glass.height - glass.deck) / K,
        );
        let alpha = alpha.clamp(0., 1.);
        let (cam, pan, climb) = self.camera.resolve(s, c, stage, alpha, still);
        let tick = (s.sim.tick as f32 - 1. + alpha).max(0.);
        let mut shake = 0.;
        if !still {
            for b in &self.bursts {
                if matches!(b.mark, Mark::BossHit | Mark::Death | Mark::Bonk) {
                    let t = (tick - b.start).max(0.);
                    if t < 10. {
                        shake += 2.0 * (t * 2.1).sin() * (1. - t / 10.);
                    }
                }
            }
        }
        let (scale, origin) = vertical_frame(field.1 - field.0, c.as_room().is_some(), cam);
        let offset = field.0 + origin + shake;
        #[cfg(target_os = "linux")]
        {
            self.rows = (top, offset, scale);
        }
        let view = View {
            arena: self,
            art,
            stage,
            climb,
            pan,
            scale,
            offset,
            top,
            h,
            field,
            tick,
            t: if still { 0. } else { tick },
            still,
        };
        view.world();
        for perch in &s.world.platforms {
            view.platform(&s.world.content_id, perch);
        }
        view.sparks(s, c);
        view.wind(s);
        view.name_card(s, c);
        // The room before is no guide to where a bird was a tick ago.
        let old = if prev.world.content_id == s.world.content_id {
            prev
        } else {
            s
        };
        for rival in &s.actors {
            let before = old
                .actors
                .iter()
                .find(|before| before.id == rival.id)
                .unwrap_or(rival);
            view.actor(s, c, Flier::Rival(rival), &before.body, alpha);
        }
        view.actor(s, c, Flier::Pilot(&s.player), &old.player.body, alpha);
        view.feedback();
    }
}

/// Where a room is seen: the whole glass, with the bar over the top of it and
/// the wings over the foot. All in the field's own units.
#[derive(Clone, Copy)]
pub struct Glass {
    /// How far the glass runs on above the field and below it.
    pub above: f32,
    pub below: f32,
    pub height: f32,
    /// What the bar and the wings cover of the field. The flight is framed
    /// between them; the world goes on behind.
    pub bar: f32,
    pub deck: f32,
}

struct View<'a> {
    arena: &'a Arena,
    art: &'a Art,
    stage: usize,
    climb: f32,
    pan: f32,
    scale: f32,
    offset: f32,
    top: f32,
    h: f32,
    /// The rows between the bar and the wings.
    field: (f32, f32),
    tick: f32,
    t: f32,
    still: bool,
}

impl View<'_> {
    fn y(&self, y: f32) -> f32 {
        self.offset + self.scale * y
    }
    /// The row that far down from the bar to the wings.
    fn row(&self, part: f32) -> f32 {
        interp(self.field.0, self.field.1, part)
    }
    // Game-local pixels. Negative width mirrors a stamp about its center.
    fn sprite(&self, texture: &Texture2D, src: Rect, dst: Rect, angle: f32, color: Color) {
        let margin = 8. + dst.w.abs() * angle.sin().abs() * 0.5;
        if dst.y + dst.h < -margin || dst.y > self.h + margin || dst.w == 0. || dst.h <= 0. {
            return;
        }
        draw_texture_ex(
            texture,
            dst.x * K,
            self.top + dst.y * K,
            color,
            DrawTextureParams {
                source: Some(src),
                dest_size: Some(vec2(dst.w.abs() * K, dst.h * K)),
                rotation: angle,
                flip_x: dst.w < 0.,
                ..Default::default()
            },
        );
    }
    #[allow(clippy::too_many_arguments)]
    fn stamp(&self, key: &str, x: f32, y: f32, w: f32, h: f32, angle: f32, opacity: f32) {
        if opacity <= 0. || x + w.abs() < 0. || x - w.abs() > 256. {
            return;
        }
        self.sprite(
            &self.arena.fx.sheet,
            self.arena.fx.at(key),
            Rect::new(x - w.abs() / 2., y - h / 2., w, h),
            angle,
            tint(opacity),
        );
    }
    fn icon(&self, key: &str, x: f32, y: f32, w: f32) {
        self.stamp(key, x, y, w, w, 0., 1.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toe_registration_is_identical_for_all_mounts() {
        for (role, size) in [(0, 46.), (1, 40.), (2, 40.), (3, 40.), (4, 54.), (8, 54.)] {
            assert_eq!(diameter(role), size);
            let top = center_y(165., size) - size / 2.;
            assert_eq!(top + size * 87. / 96., 165.);
        }
    }
}
