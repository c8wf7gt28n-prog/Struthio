//! The player's wings are read, the islands move, and then everybody else does.
use super::eggs::fall_steer;
use super::*;

/// The player's wish for this tick.
#[derive(Default)]
pub(super) struct Wish {
    accel: i64,
    pub(super) flap: Option<PlayerFlap>,
    dart: Option<Side>,
}

pub(super) struct PlayerFlap {
    kind: Flap,
    /// The second wing came just behind the first, and straightens that beat.
    late: bool,
}

impl Tick<'_> {
    pub(super) fn read_wings(&mut self, input: &Input) -> Wish {
        let flap = self.read_flap(input);
        if let Some(side) = input.dart {
            self.events.push(Event::Dart(side));
        }
        let p = &mut self.state.player;
        let dir = i64::from(input.right) - i64::from(input.left);
        if dir != 0 {
            p.facing = dir;
        }
        let grounded = p.grounded.is_some();
        let straight = flap.as_ref().is_some_and(|f| f.kind == Flap::Straight);
        let skids = grounded && dir != 0 && p.body.vx.signum() == -dir;
        let accel = if straight {
            0
        } else if skids {
            dir * SKID_DECEL
        } else {
            steered(dir, p.body.vx, grounded)
        };
        Wish { accel, flap, dart: input.dart }
    }

    /// A beat, if the player asks for one and the wings are ready for it.
    fn read_flap(&mut self, input: &Input) -> Option<PlayerFlap> {
        let kind = input.flap?;
        let p = &mut self.state.player;
        if p.flap_cooldown == 0 && p.wing > 0 {
            p.wing -= 1;
            p.flap_cooldown = FLAP_COOLDOWN;
            p.footing_ticks = 0;
            self.events.push(Event::Flap(kind));
            return Some(PlayerFlap { kind, late: false });
        }
        if p.flap_cooldown > 0 && input.chord && kind == Flap::Straight {
            self.events.push(Event::FlapChord);
            return Some(PlayerFlap { kind, late: true });
        }
        None
    }

    /// The islands move first. Each carries whoever stands on it, and pushes
    /// along whoever it runs into.
    pub(super) fn move_islands(&mut self) {
        let State { platforms, player, actors, .. } = &mut *self.state;
        for (platform, island) in platforms.iter_mut().zip(&ISLANDS) {
            let before = Area::rect(platform.rect);
            *platform = island.at(platform.tick + 1);
            let now = Area::rect(platform.rect);
            take_along(&mut player.body, &BIRD, &before, &now);
            for a in actors.iter_mut() {
                let bounds = a.bounds();
                take_along(&mut a.body, bounds, &before, &now);
            }
        }
    }

    pub(super) fn move_player(&mut self, wish: &Wish) {
        if let Some(flap) = &wish.flap {
            beat_wings(&mut self.state.player, flap);
        }
        if let Some(side) = wish.dart {
            self.dart(side);
        }
        if self.state.player.lava == Lava::Sink {
            if wish.flap.is_none() {
                return self.sink();
            }
            self.leave_lava();
        }
        let p = &mut self.state.player;
        let mover = Mover {
            bounds: &BIRD,
            accel: wish.accel,
            grounded: p.grounded,
            corner_px: CORNER_CORRECT_PX,
        };
        p.grounded = integrate(&mut p.body, &mover, &self.state.platforms);
        rest_wings(p);
        match (p.lava, physics::in_lava(&p.body, &BIRD)) {
            (Lava::Rescued, false) => p.lava = Lava::Safe,
            (Lava::Safe, true) => {
                p.lava = Lava::Sink;
                p.lava_ticks = LAVA_RESCUE_WINDOW;
                self.events.push(Event::LavaContact);
            }
            _ => {}
        }
    }

    /// Dives at the nearest rival in the cone below on that side, if there is
    /// one.
    fn dart(&mut self, side: Side) {
        let p = &mut self.state.player;
        let me = p.body;
        let in_cone = |a: &Actor| {
            let (dx, dy) = (short_way(me.x, a.body.x), a.body.y - me.y);
            let ahead = dx * side.sign() > 0 && dx.abs() <= DART_REACH;
            let below = DART_DEPTH.contains(&dy) && dx.abs() <= dy;
            let seen = a.life == Life::Mounted && ahead && below;
            seen.then_some((dy + dx.abs(), a.id, dx))
        };
        let target = self.state.actors.iter().filter_map(in_cone).min();
        let vx = match target {
            Some((_, _, dx)) => dx / DART_TICKS,
            None => me.vx + side.sign() * DART_LEAN,
        };
        p.body.vx = vx.clamp(-MAX_AIR_SPEED, MAX_AIR_SPEED);
        p.body.vy = me.vy.max(DART_FALL);
        p.facing = side.sign();
        p.grounded = None;
        p.footing_ticks = 0;
    }

    /// Deeper into the lava, and after a moment that is the end.
    fn sink(&mut self) {
        let p = &mut self.state.player;
        p.body.y += SINKING;
        (p.body.vx, p.body.vy) = (0, SINKING);
        if p.lava_ticks == 0 {
            self.kill_player(Death::Lava);
        }
    }

    /// A single beat throws the bird out of the lava.
    fn leave_lava(&mut self) {
        let p = &mut self.state.player;
        p.lava = Lava::Rescued;
        p.lava_ticks = 0;
        p.body.vy = LAVA_RESCUE_VY;
        p.invulnerable = p.invulnerable.max(LAVA_SHIELD);
        self.events.push(Event::LavaRescue);
    }

    pub(super) fn move_actors(&mut self, intents: &[Intent]) {
        let world = &self.state.platforms;
        let everybody = self.state.actors.iter_mut().zip(intents);
        for (a, intent) in everybody.filter(|(a, _)| a.life.moves()) {
            let bounds = a.bounds();
            let on = physics::standing(&a.body, bounds, world);
            let drift = a.body.vx;
            let accel = steer(a, intent, on.is_some(), world);
            let mover = Mover { bounds, accel, grounded: on, corner_px: 0 };
            let landed = integrate(&mut a.body, &mover, world);
            if a.life == Life::Egg {
                // An egg is steered as it falls and keeps none of that speed.
                a.body.vx = drift;
            }
            if physics::in_lava(&a.body, bounds) {
                if a.life == Life::Mounted {
                    a.body.vy = LAVA_RESCUE_VY;
                } else {
                    self.changes.push((a.id, Change::Gone));
                }
            } else if a.life == Life::Dismounted
                && landed.is_some()
                && a.timer == 0
            {
                self.changes.push((a.id, Change::BecomesEgg));
            }
        }
    }
}

/// Moves a body as far as an island has moved, if it stood on it or is now in
/// its way.
fn take_along(body: &mut Body, bounds: &Bounds, before: &Area, now: &Area) {
    let me = Area::of(body.x, body.y, bounds);
    let in_its_way = me.overlaps(now) && !me.overlaps(before);
    if me.stands_on(before) || in_its_way {
        body.x = wrapped(body.x + now.left - before.left);
        body.y += now.top - before.top;
    }
}

/// What a bird gains sideways in a tick, steering to a side or, with no `dir`,
/// coming to rest.
fn steered(dir: i64, vx: i64, grounded: bool) -> i64 {
    match (dir, grounded) {
        (0, true) => friction(vx, GROUND_FRICTION),
        (0, false) => friction(vx, AIR_DRAG),
        (_, true) => dir * GROUND_ACCEL,
        (_, false) => dir * AIR_ACCEL,
    }
}

/// What is lost of a speed in a tick: all of it, when it is small.
fn friction(vx: i64, most: i64) -> i64 {
    (-vx).clamp(-most, most)
}

fn beat_wings(p: &mut Player, flap: &PlayerFlap) {
    let mut lift = FLAP_IMPULSE;
    match flap.kind {
        Flap::Plain => {}
        Flap::Straight => {
            p.body.vx = 0;
            if flap.late {
                lift = LATE_WING_LIFT;
            }
        }
        Flap::Left | Flap::Right => {
            let side = if flap.kind == Flap::Left { -1 } else { 1 };
            let pushed = p.body.vx + side * ONE_WING_PUSH;
            p.body.vx = pushed.clamp(-MAX_AIR_SPEED, MAX_AIR_SPEED);
            p.facing = side;
            lift = lift * ONE_WING_PERCENT / 100;
        }
    }
    p.body.vy = (p.body.vy - lift).max(-MAX_RISE);
    p.grounded = None;
}

/// Wings grow strong again while the bird stands.
fn rest_wings(p: &mut Player) {
    if p.grounded.is_none() {
        p.footing_ticks = 0;
        return;
    }
    p.footing_ticks += 1;
    let rested = p.footing_ticks - WING_RECHARGE_DELAY;
    if rested >= 0 && rested % WING_RECHARGE_EVERY == 0 {
        p.wing = (p.wing + 1).min(WING_MAX);
    }
}

/// Turns an actor the way it wants to go. Returns what it gains sideways.
fn steer(
    a: &mut Actor,
    intent: &Intent,
    grounded: bool,
    world: &[Platform],
) -> i64 {
    match a.life {
        Life::Mounted => {
            if intent.dir != 0 {
                a.facing = intent.dir;
            }
            if intent.flap {
                a.body.vy = (a.body.vy - FLAP_IMPULSE).max(-MAX_RISE);
            }
            steered(intent.dir, a.body.vx, grounded)
        }
        Life::Dismounted if grounded => friction(a.body.vx, AIR_DRAG),
        _ => {
            a.body.vx = if grounded {
                0
            } else {
                fall_steer(&a.body, a.bounds(), world)
            };
            0
        }
    }
}
