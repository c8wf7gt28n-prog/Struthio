//! Native 2D scene. Atlas front edges are exactly the simulation's bearing
//! surfaces. One logical unit is 256 physics subpixels and 390/256 UI units.
mod animation;
use super::*;
use crate::sim::{
    Body, Class, Event, Lava, Life, Motion, Perch, Pilot, Rival, Shell, Showdown, State,
};
use macroquad::prelude::*;
use serde_json::Value as V;
use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};

const K: f32 = 390. / 256.;
const CYCLE: f32 = 336.;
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
    feet - size * (87. / 96. - 0.5)
}

fn f(v: &V) -> f32 {
    v.as_f64().unwrap_or(0.) as f32
}
fn word(v: &V) -> &str {
    v.as_str().unwrap_or_default()
}
fn rows(v: &V) -> &[V] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn tint(opacity: f32) -> Color {
    Color::new(1., 1., 1., opacity.clamp(0., 1.))
}
fn crop(v: &V) -> Rect {
    Rect::new(f(&v[0]), f(&v[1]), f(&v[2]), f(&v[3]))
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
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// The short-phone viewport must contain a full duel, including a 46-unit
// pilot at the ceiling. Compress only the distance between landmarks and
// leave the bird artwork and the 14-unit curb at native size.
fn vertical_frame(h: f32, climb: bool, camera: f32) -> (f32, f32) {
    if climb {
        (2., h - 350. - camera)
    } else {
        let scale = ((h - 36.) / 336.).clamp(0.5, 1.);
        (scale, h - 14. - 336. * scale)
    }
}
/// Where to paint a body between the last tick and this one. A body that
/// wrapped round the room or was set down somewhere new is not in between.
fn motion(now: &Body, old: &Body, grounded: bool, a: f32) -> Vec2 {
    let at = place(now);
    let dy = old.y as f32 / 256. - at.y;
    let dx = distance(old.x as f32 / 256. - at.x);
    if dy.abs() > 12. || dx.abs() > 12. {
        return at;
    }
    at + vec2(dx, if grounded { 0. } else { dy }) * (1. - a)
}

#[derive(Default)]
struct Follow {
    step: i64,
    stage: usize,
    room: String,
    top: f32,
    old: f32,
    lift: f32,
    pan: f32,
    look: f32,
    lead: f32,
}
impl Follow {
    fn resolve(
        &mut self,
        s: &State,
        c: &sim::Arena,
        stage: usize,
        a: f32,
        still: bool,
    ) -> (f32, f32, f32) {
        let tick = s.sim.tick;
        let room = &s.world.content_id;
        // Reconstruct directly on a seek or checkpoint restore. Live frames
        // advance at most six ticks, so a larger gap isn't camera motion.
        let cut =
            self.room != *room || !(0..=6).contains(&(tick - self.step)) || self.stage != stage;
        let pilot = &s.player;
        let climbs = c.as_room().is_some();
        // A stage is painted two rooms tall. Its second room and its boss
        // are met in the upper one.
        let upper = !climbs || c.level() > [1, 6, 12, 18, 24, 29][stage];
        let base = if upper { -CYCLE } else { 0. };
        let vx = pilot.body.vx as f32;
        let vy = if still {
            0.
        } else {
            pilot.body.vy as f32 / 256.
        };
        let pan = if still {
            0.
        } else {
            vx.signum() * 8.5 * smooth((vx.abs() - 24.) / 330.)
        };
        let target = if climbs {
            // This is the same two-step grace shown by the room's next Spark.
            let steps = if pilot.flies() {
                c.headway(&s.objectives)
            } else {
                0
            };
            let anchor = pilot.body.y as f32 / 128. + 25.;
            let high = 58. + (-vy * 4.).clamp(0., 10.);
            let low = 230. - (vy * 3.).clamp(0., 12.);
            base + (CYCLE - 56. * steps as f32)
                .clamp(anchor - low, anchor - high)
                .clamp(0., CYCLE)
        } else {
            base
        };
        if cut {
            self.room.clone_from(room);
            self.stage = stage;
            self.top = target;
            self.old = target;
            self.lift = target;
            self.pan = 0.;
            self.lead = 0.;
            self.look = 0.;
        } else {
            for _ in 0..(tick - self.step) {
                self.old = self.top;
                self.pan = self.look;
                self.lead += (pan - self.lead) * 0.16;
                self.look += (self.lead - self.look) * 0.18;
                let falling = target > self.top;
                self.lift += (target - self.lift) * if falling { 0.34 } else { 0.21 };
                self.top +=
                    ((self.lift - self.top) * if falling { 0.37 } else { 0.24 }).clamp(-8., 11.);
            }
        }
        self.step = tick;
        let y = interp(self.old, self.top, a);
        let climb = ((CYCLE - y) / (2. * CYCLE)).clamp(0., 1.);
        (
            y - base,
            if still {
                0.
            } else {
                interp(self.pan, self.look, a)
            },
            climb,
        )
    }
}

/// A moment of the flight that the playfield marks with light.
struct Flash {
    mark: Mark,
    start: f32,
    x: f32,
    y: f32,
}
#[derive(PartialEq)]
enum Mark {
    Spark,
    AllSparks,
    Egg,
    Clash,
    JoustWin,
    BossHit,
    BossBeaten,
    DuelOpens,
    Death,
    Dart,
    Bump,
    /// On a perch, and how hard.
    Landing {
        perch: String,
        impact: f32,
    },
}

// Keep the last sixth of a second in world coordinates. Reprojecting these
// samples with the current camera keeps the wake attached while scrolling.
const WAKE_SAMPLES: usize = 11;
#[derive(Default)]
struct FlightPath {
    tick: f32,
    positions: VecDeque<Vec2>,
    feathers: VecDeque<(f32, Vec2, f32)>,
    room: String,
}

impl FlightPath {
    fn sample(&mut self, s: &State, tick: f32, cast: &animation::Cast) {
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

pub struct Arena {
    decks: Texture2D,
    models: V,
    fx: Texture2D,
    tiles: V,
    camera: Follow,
    flight: FlightPath,
    bursts: Vec<Flash>,
    cast: animation::Cast,
}

impl Arena {
    pub fn new() -> Self {
        Self {
            decks: texture(include_bytes!("../assets/art/arena/decks.webp")),
            fx: texture(include_bytes!("../assets/art/arena/fx.webp")),
            models: serde_json::from_slice(include_bytes!("../assets/art/arena/decks.json"))
                .unwrap(),
            tiles: serde_json::from_slice(include_bytes!("../assets/art/arena/fx.json")).unwrap(),
            camera: Follow::default(),
            flight: FlightPath::default(),
            bursts: Vec::new(),
            cast: animation::Cast::default(),
        }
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
        self.cast.sample(s, c.act, events);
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
                Event::JoustWin { x, y, .. } => (Mark::JoustWin, at(x, y)),
                Event::JoustClash { x, y, .. } => (Mark::Clash, at(x, y)),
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
        top: f32,
        height: f32,
        still: bool,
    ) {
        // A checkpoint can be painted before its first new simulation step.
        self.cast.reduced = still;
        self.cast.sample(s, c.act, &[]);
        let stage = s.boss.cleared.len().min(5);
        let h = height / K;
        let alpha = alpha.clamp(0., 1.);
        let (cam, pan, climb) = self.camera.resolve(s, c, stage, alpha, still);
        let tick = (s.sim.tick as f32 - 1. + alpha).max(0.);
        let mut shake = 0.;
        if !still {
            for b in &self.bursts {
                if matches!(b.mark, Mark::BossHit | Mark::Death | Mark::JoustWin) {
                    let t = (tick - b.start).max(0.);
                    if t < 10. {
                        shake += 2.0 * (t * 2.1).sin() * (1. - t / 10.);
                    }
                }
            }
        }
        let (scale, origin) = vertical_frame(h, c.as_room().is_some(), cam);
        let offset = origin + shake;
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

/// A bird of the room: the pilot, or one of the rivals.
#[derive(Clone, Copy)]
enum Flier<'a> {
    Pilot(&'a Pilot),
    Rival(&'a Rival),
}
impl<'a> Flier<'a> {
    fn pilot(self) -> Option<&'a Pilot> {
        match self {
            Self::Pilot(pilot) => Some(pilot),
            Self::Rival(_) => None,
        }
    }
    fn rival(self) -> Option<&'a Rival> {
        match self {
            Self::Rival(rival) => Some(rival),
            Self::Pilot(_) => None,
        }
    }
    fn body(self) -> &'a Body {
        match self {
            Self::Pilot(pilot) => &pilot.body,
            Self::Rival(rival) => &rival.body,
        }
    }
    fn facing(self) -> i64 {
        match self {
            Self::Pilot(pilot) => pilot.facing,
            Self::Rival(rival) => rival.facing,
        }
    }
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
    tick: f32,
    t: f32,
    still: bool,
}

impl View<'_> {
    fn y(&self, y: f32) -> f32 {
        self.offset + self.scale * y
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
            &self.arena.fx,
            crop(&self.arena.tiles[key]),
            Rect::new(x - w.abs() / 2., y - h / 2., w, h),
            angle,
            tint(opacity),
        );
    }
    fn icon(&self, key: &str, x: f32, y: f32, w: f32) {
        self.stamp(key, x, y, w, w, 0., 1.);
    }

    // The painted landmarks are measured on a 256 × 704 plate. Project the
    // light with the same crop as the rear layer so it stays on the glass,
    // concrete and chrome when the camera tracks the pilot.
    fn daylight(&self, origin: Vec2, mag: f32, t: f32) {
        let project = |x, y| (vec2(x, y) - origin) * mag;
        let glint = |x, y, phase: f32, extent: f32| {
            let p = project(x, y);
            let shine = (0.5 + 0.5 * (1.26 * t + phase).cos()).powi(8);
            let w = extent * mag;
            self.stamp("glint", p.x, p.y, w, 0.32 * w, 0., shine * 0.92);
            self.stamp("egg7", p.x, p.y, w * 0.34, w * 0.34, 0.16, shine * 0.85);
        };
        match self.stage {
            0 => {
                let sun = project(29., 248.);
                let w = (132. + 10. * (t * 0.76).cos()) * mag;
                self.stamp("scene_glow", sun.x, sun.y, w, w, 0., 0.65);
                self.stamp("glint", sun.x, sun.y, w * 1.4, 7., 0., 0.92);
                glint(113., 455., 0., 21.);
                glint(159., 451., 1.4, 26.);
                // A distant flock banks over the ridge above the car park.
                let lead = (t * 10. + 125.).rem_euclid(330.) - 24.;
                for i in 0..4 {
                    let k = i as f32;
                    let beat = t * 6.7 + k * 3.6;
                    let p = project(
                        lead - k * 9.,
                        210. + 8. * (t * 0.7 - k * 0.42).sin() + k * 2.,
                    );
                    self.stamp(
                        "birds",
                        p.x,
                        p.y,
                        (11. - k) * mag,
                        (4.2 + 1.8 * beat.sin()) * mag,
                        0.1 * beat.cos(),
                        0.63,
                    );
                }
            }
            1 => {
                for (x, y, phase) in [
                    (43., 384., 0.),
                    (71., 371., 1.4),
                    (182., 371., 4.),
                    (239., 380., 3.3),
                ] {
                    glint(x, y, phase, 23.);
                }
                // Ripples of reflected light on the wet asphalt.
                for (x, y, w) in [
                    (131., 408., 20.),
                    (232., 460., 34.),
                    (96., 546., 46.),
                    (25., 630., 52.),
                ] {
                    let p = project(x, y);
                    for i in 0..4 {
                        let k = i as f32;
                        let a = t * 1.85 + x + k * 2.16;
                        self.stamp(
                            "glint",
                            p.x + a.sin() * 2.6,
                            p.y + (k - 1.5) * 3.2,
                            w * mag,
                            4.3,
                            -0.04,
                            0.35 + 0.3 * a.cos(),
                        );
                    }
                }
            }
            2 => {
                // Stagger the highlights across separate panes of the doors.
                for (x, y, w, h) in [
                    (141., 204., 30., 23.),
                    (194., 178., 37., 24.),
                    (104., 514., 28., 76.),
                    (141., 515., 33., 84.),
                    (185., 497., 34., 73.),
                    (232., 474., 32., 39.),
                ] {
                    let a = (0.19 * t + (x + 0.15 * y) / 340.).fract();
                    let p = project(x + w * (a - 0.5) * 0.35, y);
                    self.stamp(
                        "gloss",
                        p.x,
                        p.y,
                        w * 0.73 * mag,
                        h * mag,
                        -0.05,
                        0.53 * (PI * a).sin(),
                    );
                }
                glint(181., 231., 2., 29.);
                glint(223., 371., 0., 32.);
            }
            3 => {
                // Cool stripes of skylight, foreshortened down the aisle.
                for i in 0..6 {
                    let k = i as f32;
                    let y = 506. + 5.2 * k * k;
                    let p = project(134. + 13. * (0.51 * t - k * 0.25).sin(), y);
                    self.stamp(
                        "glow",
                        p.x,
                        p.y,
                        (36. + k * 29.) * mag,
                        4. + k * 2.,
                        -0.027,
                        0.56,
                    );
                }
                glint(80., 148., 0.9, 39.);
                glint(166., 221., 0., 31.);
                glint(101., 368., 2.6, 21.);
            }
            4 => {
                // High warehouse windows throw warm shafts between the racks.
                for i in 0..3 {
                    let k = i as f32;
                    let drift = 5. * (0.42 * t + k * 0.38).sin();
                    let p = project(198. - k * 20. + drift, 190. - k * 13.);
                    self.stamp(
                        "glow",
                        p.x,
                        p.y,
                        294. * mag,
                        (26. + k * 7.) * mag,
                        -0.95,
                        0.52,
                    );
                    let floor = project(97. + drift, 492. + k * 53.);
                    self.stamp(
                        "glow",
                        floor.x,
                        floor.y,
                        230. * mag,
                        18. + k * 10.,
                        -0.3,
                        0.46,
                    );
                }
                glint(151., 99., 0.4, 55.);
                glint(148., 430., 2., 38.);
            }
            _ => {}
        }
    }

    fn world(&self) {
        let plates = self.art.bg(self.stage);
        let (rear, near) = &*plates;
        let (h, p, t) = (self.h, self.climb, self.t / 60.);
        let depth = [0.36, 0.35, 0.33, 0.36, 0.37, 0.16][self.stage];
        let dolly = if self.still { 0. } else { 16. * p };
        let mag = ((h + 5.) / 704.).max(1.045) * (1. + depth * dolly / 365.);
        let w = 768. / mag;
        let height = h * 3. / mag;
        let gutter = (768. - w) / 2.;
        let x = gutter + (self.pan * 3. * depth).clamp(1. - gutter, gutter - 1.);
        let y = 2111. - height - p * (2110. - height).min(2016. * depth / mag).max(0.);
        let screen = Rect::new(0., 0., 256., h);
        self.sprite(rear, Rect::new(x, y, w, height), screen, 0., WHITE);
        self.daylight(vec2(x, y) / 3., mag, t);
        draw_rectangle(
            0.,
            self.top,
            390.,
            h * K,
            Color::new(0.84, 0.93, 1., if self.stage < 3 { 0.06 } else { 0.09 }),
        );
        let project = |x: f32, b: f32, r: f32| {
            let gain = 1. / (1. - dolly * r / 365.);
            (
                128. + (x - 128. - self.pan * r) * gain,
                h / 2. + (h / 2. - b + p * 672. * r) * gain,
                gain,
            )
        };
        if self.stage == 0 {
            for (i, x, b, r, size) in [
                (0, 55., 349., 0.252, 29.),
                (1, 197., 317., 0.208, 17.),
                (2, 211., 599., 0.426, 47.),
            ] {
                let a = t * 0.28 + i as f32 * 3.1;
                let (x, y, g) = project(x + (a * 0.52).sin() * 7.1, b + a.sin() * 3.1, r);
                self.stamp(
                    if i == 1 {
                        "scene_lagoon"
                    } else {
                        "scene_sunrise"
                    },
                    x,
                    y,
                    size * g,
                    size * 1.3 * g,
                    0.045 * a.sin(),
                    1.,
                );
            }
        }
        for side in [-1., 1.] {
            let right = side > 0.;
            let rate = match (self.stage, right) {
                (0, true) => 0.56,
                (0, false) => 0.67,
                (_, true) => 0.503,
                _ => 0.588,
            };
            let gain = 1. / (1. - dolly * rate / 365.);
            let sh = (h * 3. / gain).min(3580.);
            let space = 3583. - sh;
            let y = space
                - p * (space - 1.).min(2016. * rate)
                - if right {
                    194f32.min(space * 0.155) * (1. - p * 0.55)
                } else {
                    0.
                };
            let trim = [0., 17., 17., 19., 21., 28.][self.stage];
            let edge = trim + 11. - side * self.pan * rate * gain;
            let w = 123. * gain;
            self.sprite(
                near,
                Rect::new(if right { 399. } else { 1. }, y.clamp(1., space), 368., sh),
                Rect::new(if right { 256. - w + edge } else { -edge }, 0., w, h),
                0.,
                WHITE,
            );
        }
        self.stamp(&format!("sky{}", self.stage), 128., h / 2., 256., h, 0., 1.);
        if self.stage == 1 || self.stage == 2 {
            let first = self.stage == 1;
            for (right, b, size) in [(!first, 405., 89.), (first, 694., 79.), (!first, 925., 83.)] {
                let d = if right { -1. } else { 1. };
                let (x, y, g) = project(if right { 267. } else { -11. }, b, 0.71);
                for i in 0..4 {
                    let a = [-0.36, -0.05, 0.37, 0.82][i] + (t * 1.18 + b * 0.013).sin() * 0.047;
                    let len = size * [0.94, 1., 0.95, 0.79][i] * g;
                    self.stamp(
                        if i % 2 == 0 {
                            "scene_fern"
                        } else {
                            "scene_frond"
                        },
                        x + d * len * a.cos() / 2.,
                        y + len * a.sin() / 2.,
                        d * len,
                        len * 0.54,
                        d * a,
                        1.,
                    );
                }
            }
            let (x, y, g) = project(
                if first { 238. } else { 17. },
                if first { 521. } else { 458. },
                0.731,
            );
            self.stamp(
                if first { "scene_sign0" } else { "scene_sign2" },
                x,
                y,
                32. * g,
                40. * g,
                0.,
                1.,
            );
        } else if self.stage >= 3 && self.stage <= 4 {
            for (x, b, w) in [(222., 347., 38.), (28., 597., 43.), (225., 823., 42.)] {
                let (anchor, y, g) = project(if self.stage == 4 { 256. - x } else { x }, b, 0.69);
                if y < -w * 2. {
                    continue;
                }
                let w = w * g;
                let sway = 0.037 * (t * if self.stage == 3 { 1.6 } else { 1.18 } + b).sin();
                let x = anchor - sway * 96.;
                if y > 0. && y < h + 48. {
                    let mut cable = hex(0x344c6d);
                    cable.a = smooth((h + 48. - y) / 48.);
                    draw_line(
                        (x + y * sway) * K,
                        self.top,
                        x * K,
                        self.top + y * K,
                        2.,
                        cable,
                    );
                }
                self.stamp(
                    "scene_beam",
                    x - sway * w,
                    y + w,
                    w * 1.55,
                    w * 1.85,
                    sway,
                    0.8,
                );
                self.stamp("scene_lamp", x, y, w, w * 0.76, sway, 1.);
                self.stamp(
                    "scene_glow",
                    x - sway * w * 0.18,
                    y + w * 0.18,
                    w * 1.2,
                    w * 0.84,
                    sway,
                    1.,
                );
            }
            if self.stage == 3 {
                for (x, b, sign) in [(20., 362., "scene_sign1"), (235., 670., "scene_sign2")] {
                    let (x, y, g) = project(x, b, 0.752);
                    self.stamp(sign, x, y, 35. * g, 45. * g, 0., 1.);
                }
            }
        }
        for d in [-1., 1.] {
            let edge = if self.stage < 3 { 39. } else { 29. };
            self.stamp(
                "edge",
                128. + d * (128. - edge / 2.),
                h / 2.,
                -d * edge,
                h,
                0.,
                1.,
            );
        }
        let ray = if self.stage >= 4 { 1. } else { -1. };
        self.stamp(
            "halo",
            128. + ray * 108. - self.pan * 0.31,
            2. + p * 28.,
            216.,
            216.,
            0.,
            0.85,
        );
        self.stamp(
            "beam",
            128. + ray * 36. - self.pan * 0.31,
            h * 0.32 - 38. + p * 16.,
            -ray * 223.,
            h * 0.65,
            0.,
            0.75,
        );
        // Slow airborne dust behind the playfield and a few closer pieces that
        // catch the breeze. Their horizontal drift follows the camera pan.
        let (item, wind, fall, twirl) = [
            ("feather", 4.2, 3., 0.59),
            ("leaf", 8.1, 6.4, 1.41),
            ("leaf", -5.3, 4.6, 1.16),
            ("receipt", 1.9, 5., 0.84),
            ("down3", -1.2, 2.6, 0.49),
            ("feather", 2., 3., 0.5),
        ][self.stage];
        for i in 0..19 {
            let k = i as f32;
            let near = i % 7 == 0;
            let depth = if near {
                0.46 + k * 0.012
            } else {
                0.21 + k * 0.009
            };
            let a = t * twirl * (0.72 + k * 0.034) + k;
            let x = (k * 43.03 + wind * t * depth + a.sin() * 12. * depth - self.pan * depth)
                .rem_euclid(296.)
                - 20.;
            let y = (k * 71.89 + t * fall * depth * 1.7 + p * 672. * depth + 3. * (a * 1.6).cos())
                .rem_euclid(h + 40.)
                - 20.;
            if near {
                self.stamp(
                    item,
                    x,
                    y,
                    16. * depth,
                    (9. + 4. * a.cos()) * depth,
                    0.67 * a.sin(),
                    0.62,
                );
            } else {
                let shine = 0.5 + 0.5 * a.cos();
                let r = 1. + 3.5 * depth * shine;
                self.stamp("mote", x, y, r, r, 0., 0.25 + shine * 0.52);
            }
        }
    }

    fn platform(&self, room: &str, p: &Perch) {
        if p.phase == Motion::Removed {
            return;
        }
        let box_ = outline(p.rect);
        let (y, w) = (self.y(box_.y), box_.w);
        if y > self.h + 24. || y < -96. {
            return;
        }
        if p.id == "GROUND" {
            if y + 13. < self.h {
                draw_rectangle(
                    0.,
                    self.top + (y + 13.) * K,
                    390.,
                    (self.h - y - 13.) * K,
                    hex(0x476983),
                );
            }
            self.stamp(
                &format!("floor{}", self.stage),
                128.,
                y + 7.,
                256.,
                14.,
                0.,
                1.,
            );
            return;
        }
        let name = format!("{room}/{}", p.id);
        let info = &self.arena.models[&name];
        // Legacy save IDs can reference layouts outside the current route.
        let info = if info.is_null() {
            &self.arena.models["L01/L01_P3"]
        } else {
            info
        };
        let uv = crop(&info["rect"]);
        let cap = f(&info["cap"]);
        let pitch = if self.still {
            0.84
        } else {
            0.46 + 0.54 * (y / self.h).clamp(0., 1.)
        };
        let landing = self
            .arena
            .bursts
            .iter()
            .rev()
            .find(|b| matches!(&b.mark, Mark::Landing { perch, .. } if *perch == p.id));
        let age = landing.map_or(100., |b| (self.tick - b.start).max(0.));
        let spring = if self.still {
            0.
        } else {
            (age * 0.45).sin() * (-age * 0.16).exp()
        };
        let rise = cap / 3. * pitch * (1. + spring * 0.16);
        let depth = (uv.h - cap) / 3. * (1. - spring * 0.15);
        let t = self.t;
        let seed = f(&info["seed"]);
        for shift in [-256., 0., 256.] {
            let x = box_.x + shift;
            if x + w <= 0. || x >= 256. {
                continue;
            }
            self.stamp("haze", x + w / 2., y + depth, w * 1.24, 18., 0., 1.);
            self.stamp("haze", x + w / 2., y + depth, w * 1.026, 9., 0., 1.);
            self.sprite(
                &self.arena.decks,
                Rect::new(uv.x, uv.y, uv.w, cap),
                Rect::new(x, y - rise, w, rise + 0.08),
                0.,
                WHITE,
            );
            self.sprite(
                &self.arena.decks,
                Rect::new(uv.x, uv.y + cap, uv.w, uv.h - cap),
                Rect::new(x, y, w, depth),
                0.,
                WHITE,
            );
            for rotor in rows(&info["rotors"]) {
                let (q, j, r) = (f(&rotor[0]), f(&rotor[1]), f(&rotor[2]));
                let cx = x + w * q / 100.;
                let cy = y + depth * j / f(&info["foot"]);
                let d = 2. * w * r / 100.;
                self.stamp(
                    "mill",
                    cx,
                    cy,
                    d,
                    d,
                    (t * 0.042 + seed * 0.47) * if q > 50. { -1. } else { 1. },
                    1.,
                );
                self.icon("hub", cx, cy, d * 0.34);
            }
            for fan in rows(&info["fans"]) {
                let q = f(fan);
                let cx = x + w * (q + (f(&info["rear"]) - q) * 0.255 * 0.495) / 100.;
                let cy = y - rise * 0.495 * f(&info["back"]);
                // Rotate the vanes in the sloping roof plane.
                for blade in 0..7 {
                    let theta = blade as f32 * TAU / 7.
                        + (t * 0.042 + seed) * if q < 50. { 1. } else { -1. };
                    let point = |a: f32, r: f32| {
                        vec2(
                            (cx + (theta + a).cos() * w * 0.13 * r) * K,
                            self.top + (cy + (theta + a).sin() * rise * 0.26 * r) * K,
                        )
                    };
                    draw_triangle(
                        point(0., 0.16),
                        point(-0.3, 1.),
                        point(0.38, 0.93),
                        hex(0x82a7cb),
                    );
                }
                self.stamp("hub", cx, cy, w * 0.088, rise * 0.2, 0., 1.);
            }
            for roller in rows(&info["rollers"]) {
                let mut belt = crop(&self.arena.tiles["belt"]);
                belt.x += (t * 0.8) % 24.;
                belt.w = 144.;
                self.sprite(
                    &self.arena.fx,
                    belt,
                    Rect::new(x + w * f(roller) / 100., y + w * 0.018, w * 0.25, w * 0.036),
                    0.,
                    WHITE,
                );
            }
            let sweep = (t * 0.018 + seed * 3.54 + y * 0.0014).sin();
            if !matches!(word(&info["type"]), "stripe" | "timber" | "kraft" | "fan") {
                self.stamp(
                    "satin",
                    x + w * (0.49 + 0.22 * sweep),
                    y - rise * 0.56,
                    w * 0.44,
                    rise * 0.84,
                    0.,
                    0.76,
                );
            }
            self.stamp(
                if info["type"] == "duel" {
                    "landing"
                } else {
                    "mount"
                },
                x + w / 2.,
                y + 0.35,
                w,
                1.42,
                0.,
                1.,
            );
            self.stamp(
                "glow",
                x + w * (0.49 + 0.39 * sweep),
                y + w * 0.016,
                w * 0.19,
                w * 0.046,
                0.,
                0.93,
            );
            // Carry the contact light out to both ends of the lip, keeping
            // the specular streaks inside the actual landing surface.
            if let Some(hit) = landing.filter(|_| !self.still && age < 18.) {
                let local = (0.5 + distance(hit.x - x - 0.5 * w) / w).clamp(0.1, 0.9);
                let q = age / 18.;
                for edge in [0.1, 0.9] {
                    let cx = x + w * interp(local, edge, 1. - (1. - q).powi(2));
                    self.stamp("glint", cx, y + 0.45, 0.2 * w, 4.5, 0., 1. - q);
                    self.stamp("star", cx, y, 4.5, 4.5, 0., 0.77 * (1. - q));
                }
            }
            for u in [0.052, 0.948] {
                self.stamp(
                    "spill",
                    x + w * u,
                    y,
                    w * 0.12,
                    2.5 + (t * 0.033 + seed).cos() * 0.7,
                    0.,
                    1.,
                );
            }
            if p.phase == Motion::Transition {
                draw_rectangle(x * K, self.top + y * K, w * K, 1.4, hex(0xff7f45));
            }
        }
    }

    fn pointer(&self, x: f32, above: bool, egg: bool) {
        let x = x.rem_euclid(256.).clamp(14., 242.);
        let d = if above { -1. } else { 1. };
        let cy = (if above { 19. } else { self.h - 19. }) + d * (self.t * 0.12).sin() * 1.5;
        let y = self.top + cy * K;
        for (r, col) in [
            (12., hex(0x10234d)),
            (10.9, hex(0xffda67)),
            (9.6, hex(0x0e4084)),
        ] {
            disc(x * K, y, r * K, col);
            let a = vec2((x - r * 0.62) * K, y + r * d * 0.6 * K);
            let b = vec2((x + r * 0.62) * K, a.y);
            draw_triangle(a, b, vec2(x * K, y + r * d * 1.58 * K), col);
        }
        self.icon(if egg { "egg0" } else { "spark1" }, x, cy, 15.);
    }

    fn sparks(&self, s: &State, c: &sim::Arena) {
        let trial = c.as_lair().is_some();
        if trial && s.boss.phase != Showdown::Rings {
            return;
        }
        let mask = if trial {
            s.boss.rings_mask
        } else {
            s.objectives.ring_mask
        } as u32;
        let gate = c.headway(&s.objectives);
        for (i, ring) in c.rings.iter().enumerate() {
            let x = ring.center[0] as f32;
            let y = self.y(ring.center[1] as f32);
            if mask & (1 << i) != 0 {
                if trial {
                    self.stamp("locked", x, y, 22., 22., 0., 0.7)
                }
                continue;
            }
            // The Sparks of a trial are all open. A room's wait on its rivals.
            if !trial && i > gate {
                self.icon("locked", x, y, 24.);
                let fallen =
                    |rival: &&Rival| matches!(rival.lifecycle, Life::Egg | Life::Dismounted);
                if let Some(rival) = s.actors.iter().find(fallen) {
                    let at = place(&rival.body);
                    let y = self.y(at.y + 18.);
                    if y < 6. || y > self.h - 6. {
                        self.pointer(at.x + 14., y < 6., true)
                    }
                }
                break;
            }
            if y < 8. || y > self.h - 8. {
                self.pointer(x, y < 8., false);
            }
            let t = self.t + i as f32 * 7.;
            let pulse = 0.5 + 0.5 * (TAU * (t / 80. - 0.125)).cos();
            let frame = if self.still {
                1
            } else {
                (t / 4.) as usize % 20
            };
            for cx in [x, x - 256., x + 256.] {
                if !(-28.0..284.).contains(&cx) {
                    continue;
                }
                let glow = 58. + pulse * 9.;
                self.stamp("light1", cx, y, glow, glow, 0., 0.44 + 0.14 * pulse);
                self.icon(
                    &format!("aura{}", (pulse * 3.).round() as usize),
                    cx,
                    y,
                    50. + 6. * pulse,
                );
                self.icon(&format!("spark{frame}"), cx, y, 35. + 3. * pulse);
                for j in 0..2 {
                    let a = t * TAU / 160. + j as f32 * PI - 0.8;
                    let flash = (0.5 + 0.5 * (2. * a - 0.34 + j as f32 * 2.3).cos()).powi(3);
                    let r = 21. - 6. * flash;
                    self.icon("star", cx + r * a.cos(), y + r * a.sin(), 3. + 8. * flash);
                }
            }
            if !trial {
                break;
            }
        }
    }

    fn shadow(&self, s: &State, x: f32, feet: f32, egg: bool) {
        let mut gap = 30.;
        let mut plane = 0.;
        let mut bounds = (0., 256.);
        for perch in s.world.platforms.iter().filter(|perch| perch.collidable) {
            let r = outline(perch.rect);
            let d = r.y - feet;
            let dx = distance(x - r.x - r.w / 2.);
            if d >= -0.5 && d < gap && dx.abs() < r.w / 2. + 6.5 {
                gap = d;
                plane = self.y(r.y);
                bounds = if r.w >= 256. {
                    (-32., 288.)
                } else {
                    (x - dx - 0.5 * r.w, x - dx + 0.5 * r.w)
                };
            }
        }
        if gap < 30. {
            let z = 1. - gap.max(0.) / 30.;
            let w = if egg { 19. } else { 30. };
            // Clip both destination and UVs at the deck edges. A sliding
            // bird can hang over an edge without its shadow floating in air.
            let contact = |x: f32, y, width: f32, height, opacity| {
                let left = x - 0.5 * width;
                let start = left.max(bounds.0);
                let end = (left + width).min(bounds.1);
                if end > start {
                    let mut uv = crop(&self.arena.tiles["shadow"]);
                    uv.x += uv.w * (start - left) / width;
                    uv.w *= (end - start) / width;
                    self.sprite(
                        &self.arena.fx,
                        uv,
                        Rect::new(start, y - height / 2., end - start, height),
                        0.,
                        tint(opacity),
                    );
                }
            };
            contact(
                x,
                plane - 1.25,
                w * (1.6 - 0.42 * z),
                8. - 2.5 * z,
                z * 0.88,
            );
            contact(x, plane - 0.4, w * 0.76, 3.5, z * z);
            if !egg && gap < 4. {
                for side in [-1., 1.] {
                    contact(x + 4. * side, plane - 0.2, 10., 1.9, smooth(1. - gap / 4.));
                }
            }
        }
    }

    // Two tapered, feathered ribbons follow the wingtips. Across a wrap,
    // each recorded position is resolved relative to this copy of the bird.
    fn wake(&self, pos: Vec2, x: f32, cy: f32, vy: f32) {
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

    // The first flash stays at the pickup. Its matching afterglow follows
    // the pilot, so collection still reads during a very fast climb.
    fn reward(&self, x: f32, y: f32) {
        let Some(hit) = self
            .arena
            .bursts
            .iter()
            .rev()
            .find(|b| matches!(b.mark, Mark::Egg | Mark::Spark))
        else {
            return;
        };
        let q = (self.tick - hit.start).max(0.) / 30.;
        if q >= 1. {
            return;
        }
        let light = if hit.mark == Mark::Egg {
            "light0"
        } else {
            "light1"
        };
        let size = if self.still {
            65.
        } else {
            59. + 28. * (PI * q).sin()
        };
        self.stamp(light, x, y, size, size, 0., 1. - smooth(q));
        if self.still {
            return;
        }
        let r = 34. - 19. * smooth(q);
        for i in 0..3 {
            let a = i as f32 * TAU / 3. + 2.5 * smooth(q);
            let w = 8.5 * (PI * q).sin();
            self.stamp("egg7", x + r * a.cos(), y + r * a.sin(), w, w, q, 0.94);
        }
    }

    fn wind(&self, s: &State) {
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

    // The five entrances follow distinct paths while steering is locked.
    // Their arcs are in screen space. Simulation spawn positions stay fixed.
    fn enter_boss(&self, role: usize, pos: Vec2, age: f32) {
        let i = role - 4;
        let marks = [
            [195, 196, 8, 22, 197],
            [194, 198, 99, 112, 200],
            [201, 193, 192, 198, 195],
            [197, 168, 168, 195, 196],
            [199, 193, 198, 195, 196],
        ];
        let u = if self.still {
            1.
        } else {
            (age / 42.).clamp(0., 1.)
        };
        let e = smooth(u / 0.84);
        let arc = (PI * e).sin();
        let side = (TAU * e).sin();
        let rem = 1. - e;
        let dx = [
            99. * rem,
            88. * rem - 8. * arc,
            -24. * rem + 20. * side,
            141. * rem - 26. * arc,
            19. * rem,
        ][i];
        let dy = [
            69. * rem + 23. * arc,
            18. * (2.4 * PI * e).sin().abs() * rem,
            82. * rem + 18. * arc,
            51. * rem,
            115. * rem - 6. * arc,
        ][i];
        let x = pos.x + 15. + dx;
        let feet = self.y(pos.y + 25.) - dy;
        let frame = marks[i][((u * 5.) as usize).min(4)];
        let size = diameter(role) + arc * if i == 4 { 13. } else { 6. };
        self.art.flying_bird(
            role,
            frame,
            x * K,
            self.top + center_y(feet, size) * K,
            size * K,
            true,
            WHITE,
        );
        if !self.still {
            for j in 0..3 {
                let q = ((u - 0.54 - j as f32 * 0.048) * 3.3).clamp(0., 1.);
                self.icon(
                    "egg7",
                    x + 12. * (j as f32 - 1.),
                    feet - 8. - 11. * q,
                    7. * (PI * q).sin(),
                );
            }
        }
    }

    fn egg(&self, rival: &Rival, role: usize, x: f32, feet: f32) {
        let flip = rival.facing == -1;
        let timer = rival.timer as f32;
        let frac = self.tick.fract();
        if rival.lifecycle == Life::Hatching {
            self.hatch(
                role,
                flip,
                x,
                feet,
                if self.still { 28. } else { 60. - timer + frac },
            );
            return;
        }
        let falling = rival.lifecycle == Life::Dismounted;
        // Only the protected six ticks are a daze. From the very first
        // collectible tick onwards the whole egg must be visible.
        if falling && timer > 24. {
            let t = if self.still { 2. } else { 30. - timer + frac };
            let k = (t / 6.).clamp(0., 1.);
            let pose = if t < 2. {
                174
            } else if t < 4.6 {
                193
            } else {
                192
            };
            let squash = (k * PI * 1.6).sin() * 0.14;
            let w = 36. * (1. + squash) - 5. * k;
            let h = 36. * (1. - squash) - 6. * k;
            let base = feet - 2. * (PI * k).sin();
            self.art.bird_rect(
                role,
                pose,
                Rect::new(
                    (x - w / 2.) * K,
                    self.top + (base - h * 0.905) * K,
                    w * K,
                    h * K,
                ),
                flip,
                WHITE,
            );
            for j in 0..3 {
                let a = t * 0.24 + j as f32 * TAU / 3.;
                let w = 8. + 1.3 * a.sin();
                self.stamp(
                    "egg7",
                    x + 14. * a.cos(),
                    feet - 32. + 3. * a.sin(),
                    w,
                    w,
                    0.46 * (2. * a).sin(),
                    1.,
                );
            }
            return;
        }
        let phase = self.t + rival.id as f32 * 19.;
        let age = 360. - timer + frac;
        let urgent = smooth((age - 292.) / 62.) * smooth((360. - age) / 5.);
        let pulse = ((age % 120.) * 0.38).sin() * (-(age % 120.) * 0.065).exp();
        let angle = if self.still {
            0.
        } else if falling {
            0.36 * (phase * 0.21).sin()
        } else {
            0.041 * (phase * 0.084).sin()
                + 0.22 * pulse
                + 0.265 * urgent * ((age - 292.) * 0.43).sin()
        };
        let squash = if self.still || falling {
            0.
        } else {
            0.21 * (age * 0.47).sin() * (-age * 0.154).exp()
        };
        let key = if falling || timer > 240. {
            "egg0"
        } else if timer > 120. {
            "egg1"
        } else if timer > 60. {
            "egg2"
        } else {
            "egg3"
        };
        let size = 39. + 4. * (phase * 0.083).sin();
        self.stamp("light0", x, feet - 11., size, size, 0., 0.49);
        let cx = x + 6. * angle.sin();
        self.stamp(
            key,
            cx,
            feet - 11.15 * (1. - squash),
            24. * (1. + 0.6 * squash),
            24. * (1. - squash),
            angle,
            1.,
        );
        let wink = (phase % 97.) / 18.;
        if !self.still && !falling && wink < 1. {
            let w = 8.88 * (PI * wink).sin();
            self.stamp(
                "egg7",
                cx - 5. + 3. * wink,
                feet - 15. - 5. * wink,
                w,
                w,
                0.17,
                1.,
            );
        }
    }

    fn hatch(&self, role: usize, flip: bool, x: f32, feet: f32, t: f32) {
        let d = if flip { -1. } else { 1. };
        let rise = smooth(t / 10.);
        let dip = smooth((t - 10.) / 6.) - smooth((t - 16.) / 7.);
        let chirp = smooth((t - 30.) / 5.) - smooth((t - 35.) / 7.);
        let crouch = smooth((t - 40.) / 6.) - smooth((t - 46.) / 5.);
        let jump = smooth((t - 46.) / 9.);
        let glide = smooth((t - 55.) / 5.);
        let size = 18. + 8. * rise + 4. * jump;
        let top = feet - 17. - 9. * rise - 2.6 * (rise - smooth((t - 10.) / 7.)) + dip
            - 1.5 * chirp
            + 1.15 * crouch
            - 6. * jump
            + 2.85 * glide;
        let pose = if t < 14. {
            193
        } else if t < 16. {
            192
        } else if t < 32. {
            195
        } else if t < 42. {
            194
        } else if t < 48. {
            193
        } else if t < 54. {
            200
        } else {
            198
        };
        let shell = 1. - smooth((t - 47.) / 10.);
        let height = shell * (1. - 0.08 * crouch);
        let rim = feet - 11.15 * height;
        self.stamp("egg6", x, rim, 24. * shell, 24. * height, 0., 1.);
        self.art.bird(
            role,
            pose,
            x * K,
            self.top + (top + size / 2.) * K,
            size * K,
            flip,
            WHITE,
        );
        self.stamp("egg4", x, rim, 24. * shell, 24. * height, 0., 1.);
        let toss = (PI * (t / 16.).clamp(0., 1.)).sin();
        let fly = smooth((t - 46.) / 10.);
        let hat = 24. * (1. - 0.38 * rise) * (1. - fly);
        let tilt = smooth((t - 15.) / 4.) - smooth((t - 29.) / 4.);
        let crown = top + 4.4 + if pose == 193 { 1.25 } else { 0. };
        self.stamp(
            "egg5",
            x + d * (rise * 1.3 - 2. * toss - 10. * fly),
            interp(feet - 11.15, crown, rise) - 7. * toss - 4. * fly,
            hat,
            hat,
            d * ((-0.18 + 0.325 * tilt) * rise - 0.28 * toss - 1.25 * fly),
            1.,
        );
        if !self.still && t < 17. {
            let k = t / 17.;
            let w = 7.92 * (PI * k).sin();
            for side in [-1., 1.] {
                self.stamp(
                    "egg7",
                    x + side * (7. + 9. * k),
                    feet - 15. - 14. * k,
                    w,
                    w,
                    side * k,
                    1.,
                );
            }
        }
    }

    fn actor(&self, s: &State, c: &sim::Arena, flier: Flier, before: &Body, alpha: f32) {
        let (pilot, rival) = (flier.pilot(), flier.rival());
        let life = rival.map(|rival| rival.lifecycle);
        if life == Some(Life::Removed) {
            return;
        }
        let boss = rival.is_some_and(|rival| rival.class == Class::Boss);
        let (role, track) = match flier {
            Flier::Pilot(_) => (0, self.arena.cast.pilot()),
            Flier::Rival(rival) => (animation::role(rival, c.act), self.arena.cast.rival(rival)),
        };
        let egg = rival.filter(|rival| {
            matches!(
                rival.lifecycle,
                Life::Egg | Life::Dismounted | Life::Hatching
            )
        });
        let body = flier.body();
        let standing = pilot.is_some_and(|pilot| pilot.grounded_platform_id.is_some());
        let mut pos = motion(body, before, standing, alpha);
        if life == Some(Life::Mounted) && track.is_some_and(animation::Track::grounded) {
            pos.y = body.y as f32 / 256.;
        }
        let size = diameter(role);
        // A boss comes in while the trial's perches are cleared away.
        let entrance = c.as_lair().filter(|_| s.boss.phase == Showdown::Transition);
        let time = s.world.clock() as f32 + self.tick.fract();
        let (mut pose, mut flip) =
            track.map_or((0, flier.facing() == -1), |track| track.pose(self.still));
        if let (Some(lair), true) = (entrance, boss) {
            self.enter_boss(role, pos, time - lair.entrance.place_actors_at as f32);
            return;
        }
        if let (Some(lair), Some(_)) = (entrance, pilot) {
            let [x, y] = lair.duel.player_spawn.map(|side| side as f32);
            let t = if self.still { 1. } else { (time / 57.).min(1.) };
            flip = t < 0.68 && x < pos.x;
            pos = pos.lerp(vec2(x, y), smooth(t));
            pos.x += 13. * (t * PI).sin();
            pose = if self.still {
                195
            } else if time < 30. {
                44
            } else if time < 49. {
                66
            } else if time < 62. {
                124 + ((time - 49.) * 0.72) as usize
            } else if time < 82. {
                195
            } else if time < 101. {
                197
            } else {
                196
            };
        }
        let entrance = entrance.is_some();
        let d = if flip { -1. } else { 1. };
        let feet = self.y(pos.y + 25.);
        let cy = center_y(feet, size);
        let inv = pilot.map_or(0, |pilot| pilot.invulnerable_ticks);
        for x in [pos.x + 15., pos.x + 271., pos.x - 241.] {
            if !(-42.0..298.).contains(&x) {
                continue;
            }
            if inv > 90 {
                for i in 0..3 {
                    let a = self.t * 0.13 + i as f32;
                    self.stamp(
                        &format!("down{}", i + 1),
                        x + 10. * (i as f32 - 1.),
                        feet - 6. + a.sin() * 3.,
                        12.,
                        12.,
                        a.cos() * 0.3,
                        1.,
                    );
                }
                continue;
            }
            if let Some(rival) =
                rival.filter(|rival| matches!(rival.lifecycle, Life::Spawning | Life::Remounting))
            {
                let phase = self.t + rival.id as f32 * 17.;
                self.icon("air", x, cy, 36.);
                if rival.lifecycle == Life::Remounting && !self.still {
                    let age = 90. - rival.timer as f32 + self.tick.fract();
                    if age < 15. {
                        let k = age / 15.;
                        let w = 30. * (1. - k * k);
                        let base = feet - 2. - 8. * (k * PI).sin();
                        self.art.bird(
                            role,
                            if age < 7. { 198 } else { 193 },
                            (x - 0.5) * K,
                            self.top + center_y(base, w) * K,
                            w * K,
                            flip,
                            WHITE,
                        );
                    }
                } else if rival.lifecycle == Life::Spawning {
                    self.art.bird(
                        role,
                        197,
                        x * K,
                        self.top + cy * K,
                        size * K,
                        flip,
                        tint(0.37 + 0.16 * (phase * 0.11).sin()),
                    );
                }
                for i in 0..5 {
                    let a = i as f32 * TAU / 5. + phase * 0.07;
                    let dy = if self.still {
                        0.
                    } else {
                        (phase + 7. * i as f32) % 32. - 16.
                    };
                    self.icon("star", x + 15. * a.cos(), cy + dy, 4. + 2. * a.sin());
                }
                continue;
            }
            if !entrance {
                self.shadow(s, x, pos.y + 25., egg.is_some());
            }
            if let Some(rival) = egg {
                self.egg(rival, role, x - 0.5, feet);
                continue;
            }
            let mut frame = pose;
            let mut beat = None;
            if boss {
                let phase = boss_beat(s, c);
                frame = self.challenge(role - 4, x, cy, d, phase, frame);
                beat = Some(phase);
            }
            if pilot.is_some() && !entrance {
                self.wake(pos, x, cy, body.vy as f32);
                self.reward(x, cy);
            }
            if inv > 0 {
                self.icon("aura2", x, cy, 58.);
                for side in [-1., 1.] {
                    self.icon("star", x + side * 19., cy + 5. * (self.t * 0.14).sin(), 6.);
                }
            }
            let airborne = pilot.filter(|pilot| {
                pilot.grounded_platform_id.is_none() && pilot.lava_phase != Lava::Sink
            });
            if airborne.is_some() && !self.still && !entrance {
                let vx = body.vx as f32;
                let dx = ((vx.abs() - 145.) / 299.).clamp(0., 1.);
                let dir = vx.signum();
                if dx > 0. {
                    self.stamp(
                        "slip",
                        x - dir * (15. + 9. * dx),
                        cy + 6.,
                        dir * 23. * dx,
                        4. + 4. * dx,
                        0.,
                        0.8,
                    );
                }
                if dx > 0.55 {
                    self.stamp(
                        "slip",
                        x - dir * (16. + 4. * dx),
                        cy - 1.,
                        dir * 21. * (dx - 0.55),
                        6.,
                        0.,
                        0.68,
                    );
                }
            }
            let (px, py) = (x * K, self.top + cy * K);
            if pilot.is_some() {
                self.art.pilot(frame, px, py, size * K, flip);
            } else {
                self.art
                    .flying_bird(role, frame, px, py, size * K, flip, WHITE);
            }
            if let Some(phase) = beat {
                self.crest(s, x, cy, d, phase);
            }
        }
    }

    fn challenge(&self, i: usize, x: f32, y: f32, d: f32, beat: Beat, base: usize) -> usize {
        let frame = beat.pose(i, base, self.still);
        if self.still {
            return frame;
        }
        let q = beat.q;
        match beat.part {
            1 => {
                let pressure = smooth(q);
                self.icon(&format!("light{i}"), x, y, 43. + pressure * 24.);
                for j in 0..3 {
                    let a = TAU * j as f32 / 3. + q * [1.6, 4., -2.1, 3., -3.][i];
                    let r = 31. - 14. * pressure;
                    self.icon(
                        &format!("token{i}"),
                        x + d * r * a.cos(),
                        y + r * 0.61 * a.sin(),
                        6. + 3.8 * (q * PI).sin(),
                    );
                }
            }
            2 => {
                let pulse = (PI * q * [2., 4., 2., 4., 3.][i]).sin();
                let w = if i == 4 { 71. } else { 58. }
                    * (1. - (1. - (q * 5.).min(1.)).powi(2))
                    * (0.91 + 0.09 * pulse);
                self.stamp(
                    &format!("wake{i}"),
                    x - d * (8. + w * 0.5),
                    y + 2.,
                    w * d,
                    24. + 3. * pulse,
                    0.,
                    1.,
                );
                let count = if i == 4 { 5 } else { 3 };
                for j in 0..count {
                    let k = (q * 2. + j as f32 / count as f32) % 1.;
                    self.icon(
                        &format!("token{i}"),
                        x - d * (14. + w * k),
                        y + (if j % 2 == 0 { -1. } else { 1. }) * (8. + 8. * k),
                        9. * (k * PI).sin(),
                    );
                }
            }
            4 => {
                self.icon("light0", x, y, 46. + 4. * (q * 12.).sin());
                for side in [-1., 1.] {
                    let v = (q * 14. + side).sin();
                    self.icon("token0", x + side * (23. + 2. * v), y - 6. * v, 8.);
                }
            }
            _ => {}
        }
        frame
    }

    fn crest(&self, s: &State, x: f32, cy: f32, d: f32, beat: Beat) {
        if !(0.0..256.).contains(&x) {
            return;
        }
        let charging = matches!(beat.part, 1 | 2);
        let x = x.clamp(
            if charging && d < 0. { 46. } else { 18. },
            if charging && d > 0. { 210. } else { 238. },
        );
        let pilot = place(&s.player.body);
        let py = self.y(pilot.y + 10.);
        let separation = distance(x - pilot.x - 15.).abs();
        let lift = (cy - py).min((58. - separation) * 2.).clamp(0., 31.);
        let y = if cy < 40. {
            cy + 29.
        } else {
            (cy - 29. - lift).max(10.)
        };
        self.stamp("clasp", x, y, 33., 12., 0., 1.);
        for j in 0..3 - s.boss.hits as i32 {
            self.icon("gem", x + (j - 1) as f32 * 9., y, 8.2);
        }
        if charging {
            let w = if beat.part == 1 {
                19. + 8. * beat.q
            } else {
                23.
            };
            self.stamp(
                &format!("dart{}", self.stage.min(4)),
                x + d * 30.,
                y,
                d * w,
                w * 0.74,
                0.,
                1.,
            );
        }
    }

    fn feedback(&self) {
        for b in &self.arena.bursts {
            let age = (self.tick - b.start).max(0.);
            if age > 48. {
                continue;
            }
            let x = b.x.rem_euclid(256.);
            let y = self.y(b.y);
            let q = (age / 22.).min(1.);
            let fade = 1. - q;
            let u = if self.still { 0.15 } else { 1. - fade.powi(3) };
            match &b.mark {
                Mark::Spark
                | Mark::Egg
                | Mark::JoustWin
                | Mark::BossHit
                | Mark::Clash
                | Mark::Death
                | Mark::Bump => {
                    let spark = b.mark == Mark::Spark;
                    let egg = b.mark == Mark::Egg;
                    let death = b.mark == Mark::Death;
                    let wave = &format!("wave{}", ((q * 4.) as usize).min(3));
                    let key = if spark {
                        wave.as_str()
                    } else if egg {
                        "echo"
                    } else {
                        "flare"
                    };
                    let w = if spark { 28. + 42. * u } else { 42. + 9. * u };
                    self.stamp(key, x, y, w, w, 0., fade);
                    if !self.still {
                        for j in 0..6 {
                            let a = TAU * (j as f32 + q * 0.33) / 6.;
                            let r = 8. + u * (if j % 2 == 1 { 19. } else { 27. });
                            let dy = if death {
                                q * q * 23.
                            } else {
                                -8. * q * (2. - q)
                            };
                            let key = if egg {
                                "star".into()
                            } else {
                                format!("{}{}", if spark { "chip" } else { "down" }, j)
                            };
                            let size = if egg { 8. } else { 14. };
                            self.stamp(
                                &key,
                                x + r * a.sin(),
                                y - r * a.cos() + dy,
                                size,
                                size,
                                q * 2.6,
                                fade,
                            );
                        }
                    }
                }
                Mark::Landing { impact, .. } if !self.still && age < 9. => {
                    let t = age / 9.;
                    let weight = ((impact - 384.) / 512.).clamp(0., 1.);
                    let spread = 1. - (1. - t).powi(2);
                    self.stamp("ripple", x, y - 2., 12. + spread * 21., 4., 0., 1. - t);
                    for side in [-1., 1.] {
                        let w = (10. + weight * 9.) * (1. - t * t);
                        let edge = x + side * (9. + (8. + 8. * weight) * spread);
                        self.stamp(
                            "puff",
                            edge,
                            y - 2. - t * (2. + weight * 3.),
                            side * w,
                            w * 0.42,
                            0.,
                            1.,
                        );
                        if weight > 0.45 {
                            self.stamp(
                                "wash",
                                edge + side * 4.,
                                y - 3. - 7. * t,
                                side * w,
                                w * 0.6,
                                0.,
                                1.,
                            );
                        }
                    }
                }
                Mark::Dart => self.stamp("lift", x, y, 10., 26., 0., fade),
                Mark::BossBeaten | Mark::AllSparks | Mark::DuelOpens => {
                    let t = age / 48.;
                    let (label, win) = match b.mark {
                        Mark::BossBeaten => ("Rival beaten!", true),
                        Mark::AllSparks => ("All Sparks!", true),
                        _ => ("Fly!", false),
                    };
                    if win && !self.still {
                        for i in 0..18 {
                            let angle = i as f32 * 2.39996;
                            let x = 128. + angle.cos() * (25. + 120. * t);
                            let y = self.h * 0.28 + angle.sin() * 90. * t + 75. * t * t;
                            self.stamp("star", x, y, 6., 8., angle + t * 4., 1. - t * t);
                        }
                    }
                    let cy = self.top + K * (self.h * 0.28 - u * 8.);
                    let alpha = ((1. - t) * 4.).min(1.);
                    let mut ink = hex(0x082154);
                    ink.a = alpha;
                    let mut sun = hex(0xffda63);
                    sun.a = alpha;
                    for (x, y) in [(-2., 0.), (2., 0.), (0., -2.), (0., 3.)] {
                        self.art.text(label, 195. + x, cy + y, 29., ink);
                    }
                    self.art.text(label, 195., cy, 29., sun);
                }
                Mark::Landing { .. } => {}
            }
        }
    }
}

// Read the AI decision tick. The stored world clock is one tick ahead of
// the heading lock, so reading it directly would telegraph a dash too early.
#[derive(Clone, Copy)]
struct Beat {
    part: usize,
    q: f32,
    remaining: i32,
}
impl Beat {
    fn pose(self, i: usize, base: usize, reduced: bool) -> usize {
        let Beat { part, q, remaining } = self;
        if reduced {
            return match part {
                1 => 196,
                2 => 168,
                4 => 175,
                _ => base,
            };
        }
        let wind = [
            [195, 195, 196, 196, 35, 38],
            [194, 198, 199, 198, 199, 35],
            [200, 192, 201, 201, 35, 38],
            [197, 35, 197, 35, 196, 198],
            [193, 193, 192, 196, 196, 198],
        ];
        let rush = [
            [8, 14, 162, 168, 168, 162],
            [8, 168, 20, 8, 168, 20],
            [198, 8, 168, 162, 20, 197],
            [162, 168, 197, 162, 168, 197],
            [198, 14, 168, 162, 168, 168],
        ];
        let settle = [
            [199, 195, 195, 197],
            [198, 194, 200, 199],
            [192, 193, 200, 198],
            [197, 192, 197, 196],
            [199, 199, 192, 195],
        ];
        match part {
            0 if remaining <= 7 => [197, 194, 195, 198, 192][i],
            1 => wind[i][((q * 6.) as usize).min(5)],
            2 => rush[i][((q * 6.) as usize).min(5)],
            3 if q < 0.63 => settle[i][((q / 0.63 * 4.) as usize).min(3)],
            3 => 44,
            4 if remaining > 77 => 172,
            4 if remaining > 70 => 175,
            4 if q < 0.53 => settle[i][((q / 0.53 * 4.) as usize).min(3)],
            _ => base,
        }
    }
}
fn boss_beat(s: &State, c: &sim::Arena) -> Beat {
    const REST: Beat = Beat {
        part: 0,
        q: 0.,
        remaining: i32::MAX,
    };
    let duel = s.player.flies() && s.boss.phase == Showdown::Duel;
    let Some(lair) = c.as_lair().filter(|_| duel) else {
        return REST;
    };
    let hurt = s.boss.hurt;
    if hurt > 0 {
        return Beat {
            part: 4,
            q: 1. - hurt as f32 / 84.,
            remaining: hurt as i32,
        };
    }
    let round = sim::Round::of_act(c.act).parts;
    let elapsed = s.world.clock() - 1 - lair.duel_starts;
    let mut t = elapsed.max(0) % round.iter().sum::<i64>();
    for (part, ticks) in round.into_iter().enumerate() {
        if t < ticks {
            return Beat {
                part,
                q: t as f32 / ticks as f32,
                remaining: (ticks - t) as i32,
            };
        }
        t -= ticks;
    }
    REST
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

    #[test]
    fn challenger_uses_the_decision_tick_and_holds_each_hit_drawing_for_seven_ticks() {
        let rules = sim::Rules::authored();
        let mut s = rules.challenge(0);
        s.boss.phase = Showdown::Duel;
        s.player.invulnerable_ticks = 0;
        let c = rules.arena(&s);
        let starts = c.as_lair().unwrap().duel_starts;
        for (age, frame) in [
            (52, 44),
            (53, 197),
            (59, 197),
            (60, 195),
            (83, 38),
            (84, 8),
            (120, 199),
            (174, 44),
        ] {
            s.world.set_clock(starts + 1 + age);
            assert_eq!(boss_beat(&s, &c).pose(0, 44, false), frame, "tick {age}");
        }
        for (remaining, frame) in [
            (84, 172),
            (78, 172),
            (77, 175),
            (71, 175),
            (70, 195),
            (1, 44),
        ] {
            s.boss.hurt = remaining;
            let beat = boss_beat(&s, &c);
            assert_eq!(beat.pose(0, 44, false), frame);
            assert_eq!(beat.pose(0, 44, true), 175);
        }
    }

    #[test]
    fn every_campaign_perch_has_an_exact_width_illustration() {
        let data: V = serde_json::from_str(include_str!("../assets/world.json")).unwrap();
        let models: V =
            serde_json::from_str(include_str!("../assets/art/arena/decks.json")).unwrap();
        let mut count = 0;
        for level in sim::ROUTE {
            let room = &data["campaign_levels"][level as usize - 1];
            let (id, platforms) = if room["platformsRingTrial"].is_array() {
                (
                    format!("BOSS_{level:02}"),
                    rows(&room["platformsRingTrial"]),
                )
            } else {
                (format!("L{level:02}"), rows(&room["platforms"]))
            };
            for perch in platforms.iter().filter(|p| p["id"] != "GROUND") {
                let key = format!("{id}/{}", word(&perch["id"]));
                let model = &models[&key];
                let src = crop(&model["rect"]);
                assert_eq!(src.w, 3. * f(&perch["rect"][2]), "{key}");
                assert!((1.0..src.h).contains(&f(&model["cap"])));
                assert!(src.right() <= 2048. && src.bottom() <= 1572.);
                count += 1;
            }
        }
        assert_eq!(count, 75);
    }

    #[test]
    fn duel_footing_and_ceiling_fit_short_and_tall_viewports() {
        for height in [508., 510., 600., 657., 730.] {
            let h = height / K;
            let (scale, offset) = vertical_frame(h, false, 0.);
            let top = offset + (6. + 25.) * scale - 46. * 29. / 32.;
            let floor = offset + 336. * scale;
            assert!(top >= 0., "cropped bird at height {height}");
            assert!((h - floor - 14.).abs() < 0.001);
        }
    }

    #[test]
    fn wrapped_flight_crosses_the_near_edge_without_flying_across_the_room() {
        let (old, now) = (Body::at([255, 90]), Body::at([1, 90]));
        assert_eq!(motion(&now, &old, false, 0.5), vec2(0., 90.));
    }
}
