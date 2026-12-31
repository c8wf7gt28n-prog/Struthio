//! Flight, in 1/256 of a pixel. A perch carries what stands on it before
//! anything moves of itself. Only a landing compares fractions, and it does
//! so by cross products, so no tie is ever settled by rounding.
use super::{
    data::Flight,
    event::Event,
    rivals::Wish,
    state::{across, Body, Kind, Lava, Life, Perch, Pilot, Rival, State, UNIT, WIDTH},
    Fate, Turn,
};
use crate::pilot::{Flap, PilotInput, Wing};

/// The solid part of a picture, in pixels from its corner.
#[derive(Clone, Copy)]
struct Bounds {
    left: i64,
    right: i64,
    top: i64,
    bottom: i64,
}
const BIRD: Bounds = Bounds {
    left: 8,
    right: 21,
    top: 14,
    bottom: 25,
};
const RIDER: Bounds = Bounds {
    left: 11,
    right: 17,
    top: 15,
    bottom: 25,
};
const EGG: Bounds = Bounds {
    left: 11,
    right: 18,
    top: 17,
    bottom: 25,
};
impl Rival {
    /// The part of it that flies and falls. A rival that is arriving,
    /// hatching or mounting again stays where it is.
    fn bounds(&self) -> Option<Bounds> {
        match self.lifecycle {
            Life::Mounted => Some(BIRD),
            Life::Dismounted => Some(RIDER),
            Life::Egg => Some(EGG),
            _ => None,
        }
    }
}

/// A perch as flight meets it, and how far it moved this tick.
struct Surface<'a> {
    id: &'a str,
    left: i64,
    top: i64,
    right: i64,
    bottom: i64,
    dx: i64,
    dy: i64,
}
impl Surface<'_> {
    /// Whether a body at this place is above or below it, wrap included.
    fn spans(&self, x: i64, b: Bounds) -> bool {
        let over = |x| x + b.left * UNIT < self.right && x + b.right * UNIT > self.left;
        over(x) || over(x - WIDTH) || over(x + WIDTH)
    }
}
fn surfaces<'a>(now: &'a [Perch], before: &[Perch]) -> Vec<Surface<'a>> {
    let solid = now.iter().filter(|perch| perch.collidable);
    let surface = |perch: &'a Perch| {
        let [left, top, width, height] = perch.rect.map(|pixels| pixels * UNIT);
        let was = before
            .iter()
            .find(|old| old.collidable && old.id == perch.id);
        let (dx, dy) = was.map_or((0, 0), |old| {
            (left - old.rect[0] * UNIT, top - old.rect[1] * UNIT)
        });
        Surface {
            id: &perch.id,
            left,
            top,
            right: left + width,
            bottom: top + height,
            dx,
            dy,
        }
    };
    solid.map(surface).collect()
}
/// The perch a body stands on, the first by name where two meet.
fn footing<'a>(body: &Body, b: Bounds, surfaces: &[Surface<'a>]) -> Option<&'a str> {
    let under = |perch: &&Surface| perch.top == body.y + b.bottom * UNIT && perch.spans(body.x, b);
    surfaces.iter().filter(under).map(|perch| perch.id).min()
}

struct Air<'a> {
    flight: &'a Flight,
    surfaces: Vec<Surface<'a>>,
    /// In a room only the ground stops a bird from below or from the side.
    /// The perches above it are flown up through.
    one_way: bool,
}
impl<'a> Air<'a> {
    fn carry(&self, body: &mut Body, id: &str) {
        if let Some(perch) = self.surfaces.iter().find(|perch| perch.id == id) {
            body.x = (body.x + perch.dx).rem_euclid(WIDTH);
            body.y += perch.dy;
        }
    }
    /// Move a body by one tick. Says which perch it came to rest on, if
    /// any, and whether it struck something with its head.
    fn integrate(
        &self,
        body: &mut Body,
        b: Bounds,
        ax: i64,
        ground: Option<&str>,
    ) -> (Option<&'a str>, bool) {
        let k = self.flight;
        let max = if ground.is_some() {
            k.max_ground_speed
        } else {
            k.max_air_speed
        };
        let mut vx = (body.vx + ax).clamp(-max, max);
        let mut vy = if ground.is_none() || body.vy < 0 {
            (body.vy + k.gravity).min(k.max_fall)
        } else {
            0
        };
        let (x, y) = (body.x, body.y);
        let mut nx = (x + vx).rem_euclid(WIDTH);
        let mut ny = y + vy;
        let mut landed = None;
        let mut bump = false;
        if vy >= 0 {
            let underfoot = |perch: &&Surface| Some(perch.id) == ground && perch.spans(nx, b);
            let mut best = self.surfaces.iter().find(underfoot);
            if best.is_none() {
                // The first perch crossed on the way down, as a fraction of
                // the tick, and the first by name where two are level.
                let (mut num, mut den) = (0, 1);
                for perch in &self.surfaces {
                    let (dx, dy) = if ground.is_some() {
                        (0, 0)
                    } else {
                        (perch.dx, perch.dy)
                    };
                    let distance = perch.top - dy - y - b.bottom * UNIT;
                    let travel = vy - dy;
                    if travel <= 0 || distance < 0 || distance > travel {
                        continue;
                    }
                    let crossing = x + dx + (vx - dx) * distance / travel;
                    if !perch.spans(crossing, b) {
                        continue;
                    }
                    if best.is_none_or(|old| (distance * den, perch.id) < (num * travel, old.id)) {
                        best = Some(perch);
                        num = distance;
                        den = travel;
                    }
                }
            }
            if let Some(perch) = best {
                landed = Some(perch.id);
                ny = perch.top - b.bottom * UNIT;
                vy = 0;
            }
        } else {
            for perch in &self.surfaces {
                if self.one_way && perch.id != GROUND {
                    continue;
                }
                let head = b.top * UNIT;
                if y + head >= perch.bottom && ny + head < perch.bottom && perch.spans(nx, b) {
                    ny = perch.bottom - head;
                    vy = k.head_bump_vy;
                    bump = true;
                    break;
                }
            }
        }
        let ceiling = (k.play_top - b.top) * UNIT;
        if ny < ceiling {
            ny = ceiling;
            if vy < 0 {
                vy = k.head_bump_vy;
                bump = true;
            }
        }
        for perch in &self.surfaces {
            if landed == Some(perch.id) || self.one_way && perch.id != GROUND {
                continue;
            }
            if ny + b.bottom * UNIT <= perch.top
                || ny + b.top * UNIT >= perch.bottom
                || !perch.spans(nx, b)
            {
                continue;
            }
            if vx > 0 {
                nx = (perch.left - b.right * UNIT).rem_euclid(WIDTH);
            } else if vx < 0 {
                nx = (perch.right - b.left * UNIT).rem_euclid(WIDTH);
            }
            vx = vx * k.wall_bounce_numerator / k.wall_bounce_denominator;
        }
        *body = Body {
            x: nx,
            y: ny,
            vx,
            vy,
        };
        (landed, bump)
    }
}
/// The floor of every room and lair goes by this name.
pub(super) const GROUND: &str = "GROUND";

/// What the pilot's hands ask of a tick.
#[derive(Default)]
pub(super) struct Stroke {
    /// The push of a held wing, or the drag of none.
    ax: i64,
    /// A wing beat that takes.
    beat: Option<Flap>,
    dart: Option<Wing>,
}

fn steering(k: &Flight, pilot: &Pilot, held: i64) -> i64 {
    let v = pilot.body.vx;
    let speed = v.abs();
    let ground = pilot.grounded_platform_id.is_some();
    if held == 0 {
        let drag = if ground {
            k.ground_friction + if pilot.footing_ticks < 8 { 8 } else { 0 }
        } else {
            k.air_drag + speed * speed / 32600
        };
        return -v.signum() * speed.min(drag);
    }
    let turn = held * v < 0;
    if ground {
        return held * if turn { k.skid_decel } else { k.ground_accel };
    }
    let push = if turn {
        7 + speed / 42
    } else {
        (k.max_air_speed - speed).max(0) / 78
    };
    held * (k.air_accel + push)
}

impl Stroke {
    fn apply(&self, pilot: &mut Pilot, rivals: &[Rival], k: &Flight) {
        let max = k.max_air_speed;
        let angled = k.flap_impulse * 82 / 100;
        let body = &mut pilot.body;
        if let Some(beat) = self.beat {
            let thrust = match beat {
                Flap::Bank(wing) => {
                    let side = wing.sign();
                    let strength = 210 + (-side * body.vx).max(0) / 6;
                    body.vx = (body.vx + side * strength).clamp(-max, max);
                    pilot.facing = side;
                    angled
                }
                Flap::Climb => {
                    body.vx = 0;
                    k.flap_impulse
                }
                // The second thumb of a chord tops a banked beat up to a
                // straight one.
                Flap::Straighten => {
                    body.vx = 0;
                    k.flap_impulse - angled
                }
            };
            body.vy = (body.vy - thrust).max(k.flap_vy_clamp);
            pilot.grounded_platform_id = None;
        }
        if let Some(wing) = self.dart {
            let side = wing.sign();
            // Dive at the nearest rival below and ahead, no further aside
            // than it is down.
            let below = |rival: &Rival| {
                let dx = across(body.x, rival.body.x);
                let dy = rival.body.y - body.y;
                let in_reach = dx * side > 0
                    && dx.abs() <= 72 * UNIT
                    && (4 * UNIT..=104 * UNIT).contains(&dy)
                    && dx.abs() <= dy;
                in_reach.then_some((dy + dx.abs(), rival.id, dx))
            };
            let mounted = rivals
                .iter()
                .filter(|rival| rival.lifecycle == Life::Mounted);
            let target = mounted.filter_map(below).min();
            let vx = target.map_or(body.vx + side * 96, |(_, _, dx)| dx / 12);
            body.vx = vx.clamp(-max, max);
            body.vy = body.vy.max(k.max_fall.min(704));
            pilot.facing = side;
            pilot.grounded_platform_id = None;
            pilot.footing_ticks = 0;
        }
    }
}

impl Turn<'_> {
    /// Everything that runs down or builds up by itself.
    pub(super) fn count_down(&mut self) {
        fn run_down(ticks: &mut i64) {
            if *ticks > 0 {
                *ticks -= 1;
            }
        }
        let pilot = &mut self.state.player;
        run_down(&mut pilot.flap_cooldown);
        run_down(&mut pilot.invulnerable_ticks);
        if pilot.lava_phase == Lava::Sink {
            run_down(&mut pilot.lava_ticks);
        }
        run_down(&mut self.state.boss.hurt);
        for rival in &mut self.state.actors {
            if rival.lifecycle == Life::Mounted {
                rival.timer = (rival.timer + 1).min(1200);
            } else {
                run_down(&mut rival.timer);
            }
        }
    }

    pub(super) fn stroke(&mut self, input: &PilotInput) -> Stroke {
        let mut stroke = Stroke::default();
        let pilot = &mut self.state.player;
        if !pilot.flies() {
            return stroke;
        }
        let held = input.steer.map_or(0, Wing::sign);
        if held != 0 {
            pilot.facing = held;
        }
        stroke.ax = steering(&self.game.flight, pilot, held);
        match input.flap {
            Some(Flap::Straighten) => {
                stroke.beat = input.flap;
                self.events.push(Event::FlapChord);
            }
            Some(flap) if pilot.flap_cooldown == 0 && pilot.wing > 0 => {
                stroke.beat = input.flap;
                pilot.wing -= 1;
                pilot.flap_cooldown = 7;
                pilot.footing_ticks = 0;
                let lean = match flap {
                    Flap::Bank(wing) => Some(wing),
                    _ => None,
                };
                self.events.push(Event::Flap(lean));
            }
            _ => {}
        }
        if matches!(stroke.beat, Some(Flap::Climb | Flap::Straighten)) {
            stroke.ax = 0;
        }
        if let Some(wing) = input.dart {
            stroke.dart = input.dart;
            self.events.push(Event::Dart(wing));
        }
        stroke
    }

    pub(super) fn fly(&mut self, stroke: Stroke, wishes: Vec<Wish>) {
        let k = &self.game.flight;
        let before = self.state.world.platforms.clone();
        self.arena.sway(&mut self.state.world);
        let State {
            world,
            player: pilot,
            actors: rivals,
            ..
        } = &mut *self.state;
        let old = surfaces(&before, &[]);
        let air = Air {
            flight: k,
            surfaces: surfaces(&world.platforms, &before),
            one_way: self.arena.as_room().is_some(),
        };
        // A save from the days of open lava may hold a pilot caught in a
        // surge beneath what is now safe ground.
        if pilot.lava_phase == Lava::Sink {
            pilot.lava_phase = Lava::Safe;
            pilot.lava_ticks = 0;
            pilot.body.y = pilot
                .body
                .y
                .min((self.arena.perches[0].rect[1] - 25) * UNIT);
            pilot.body.vy = 0;
            pilot.grounded_platform_id = None;
        }
        if let Some(perch) = &pilot.grounded_platform_id {
            air.carry(&mut pilot.body, perch);
        }
        // An egg that is hatching rides its perch too. All are carried
        // before the pilot picks a rival to dart at.
        for rival in rivals.iter_mut() {
            let bounds = rival
                .bounds()
                .or_else(|| (rival.kind == Kind::Egg).then_some(EGG));
            if let Some(perch) = bounds.and_then(|b| footing(&rival.body, b, &old)) {
                air.carry(&mut rival.body, perch);
            }
        }
        if pilot.flies() {
            stroke.apply(pilot, rivals, k);
            let ground = pilot.grounded_platform_id.take();
            let impact = pilot.body.vy;
            let (landed, bump) = air.integrate(&mut pilot.body, BIRD, stroke.ax, ground.as_deref());
            let (x, y) = (pilot.body.x / UNIT + 14, pilot.body.y / UNIT);
            if bump && stroke.beat.is_some() {
                self.events.push(Event::HeadBump { x, y: y + 14 });
            }
            if let Some(perch) = landed {
                if ground.is_none() && impact >= 384 {
                    self.events.push(Event::Land {
                        platform: perch.into(),
                        x,
                        y: y + 25,
                        impact,
                    });
                }
                // Feet on a perch win the wings back, a beat at a time.
                pilot.footing_ticks += 1;
                let rested = pilot.footing_ticks - k.wing_recharge_arm_ticks;
                if rested >= 0
                    && rested % k.wing_recharge_interval_ticks == 0
                    && pilot.wing < k.wing_max
                {
                    pilot.wing += 1;
                }
            } else {
                pilot.footing_ticks = 0;
            }
            pilot.grounded_platform_id = match ground {
                Some(same) if landed == Some(same.as_str()) => Some(same),
                _ => landed.map(String::from),
            };
            if pilot.lava_phase == Lava::Rescued {
                pilot.lava_phase = Lava::Safe;
            }
        }
        for (rival, wish) in rivals.iter_mut().zip(wishes) {
            let Some(bounds) = rival.bounds() else {
                continue;
            };
            let ground = footing(&rival.body, bounds, &air.surfaces);
            let mounted = rival.lifecycle == Life::Mounted;
            let egg = rival.lifecycle == Life::Egg;
            let vx = rival.body.vx;
            let mut ax = 0;
            if egg {
                // An egg only falls, but keeps the speed it was laid with.
                rival.body.vx = 0;
            } else if wish.dir != 0 {
                rival.facing = wish.dir;
                ax = wish.dir
                    * if ground.is_some() {
                        k.ground_accel
                    } else {
                        k.air_accel
                    };
            } else {
                let friction = if wish.brake {
                    k.skid_decel
                } else if mounted && ground.is_some() {
                    k.ground_friction
                } else {
                    k.air_drag
                };
                ax = -vx.signum() * vx.abs().min(friction);
            }
            if wish.flap {
                rival.body.vy = (rival.body.vy - k.flap_impulse).max(k.flap_vy_clamp);
            }
            let (landed, _) = air.integrate(&mut rival.body, bounds, ax, ground);
            if egg {
                rival.body.vx = vx;
            }
            // A rider who has had time to fall and touches down is an egg.
            if !mounted && !egg && landed.is_some() && rival.timer == 0 {
                self.fates.push((rival.id, Fate::Egg));
            }
        }
    }
}
