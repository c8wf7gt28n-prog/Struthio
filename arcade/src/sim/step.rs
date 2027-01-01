//! One tick: the player, the rivals, the islands, jousts, eggs, arrivals,
//! rings and rounds, in that order.
use super::event::{Award, Checkpoint, Death, Event};
use super::physics::{self, Area, Mover, WRAP, integrate, short_way};
use super::rivals::{self, Intent};
use super::rng;
use super::rules::*;
use super::state::*;
use super::tower::*;

/// Falling riders and eggs aim this far inside an island's edge.
const EGG_EDGE_MARGIN_PX: i64 = 5;

/// The player's wish for this tick.
#[derive(Default)]
struct Wish {
    accel: i64,
    flap: Option<PlayerFlap>,
    dart: Option<Side>,
}

struct PlayerFlap {
    kind: Flap,
    /// The second wing arrived just after the first: straighten that flap.
    correction: bool,
}

struct Tick<'a> {
    s: &'a mut State,
    rules: RoundRules,
    events: Vec<Event>,
    /// Changes of life the physics and the jousts ask for. `None`: gone.
    requests: Vec<(i64, Option<Life>)>,
    /// A cleared round is being savoured: nobody steers.
    locked: bool,
    died: bool,
}

/// Plays one tick and returns what happened in it.
pub fn step(state: &mut State, input: &Input) -> Vec<Event> {
    let mut events = Vec::new();
    if state.shell == Shell::Play {
        let rules = state.rules();
        let mut tick = Tick {
            s: state,
            rules,
            events,
            requests: Vec::new(),
            locked: false,
            died: false,
        };
        tick.run(input);
        events = tick.events;
    }
    state.event_serial += events.len() as i64;
    state.tick += 1;
    events
}

/// Flies only the player: how the layout tests explore the tower.
pub fn fly_player(state: &mut State, input: &Input) {
    let rules = state.rules();
    let mut tick = Tick {
        s: state,
        rules,
        events: Vec::new(),
        requests: Vec::new(),
        locked: false,
        died: false,
    };
    tick.s.player.flap_cooldown = (tick.s.player.flap_cooldown - 1).max(0);
    let wish = tick.read_wings(input);
    tick.move_player(&wish);
}

impl Tick<'_> {
    fn run(&mut self, input: &Input) {
        self.open_round(input);
        self.count_down();
        let steering = self.s.player.active() && !self.locked;
        let wish =
            if steering { self.read_wings(input) } else { Wish::default() };
        let intents: Vec<Intent> = (0..self.s.actors.len())
            .map(|i| {
                if self.s.actors[i].life == Life::Mounted {
                    rivals::fly(self.s, i)
                } else {
                    Intent::default()
                }
            })
            .collect();
        self.move_islands();
        // The world holds its breath while the player sinks.
        let sinking =
            steering && self.s.player.lava == Lava::Sink && wish.flap.is_none();
        if steering {
            self.move_player(&wish);
        }
        if !sinking {
            self.move_actors(&intents);
        }
        self.jousts();
        self.take_eggs();
        self.grow_up();
        self.arrivals();
        self.rings();
        self.close();
    }

    fn award(&mut self, award: Award, amount: i64) {
        let s = &mut *self.s;
        s.score += amount;
        self.events.push(Event::Score { award, amount });
        while s.score
            >= if s.life_bands == 0 {
                FIRST_EXTRA_LIFE
            } else {
                EXTRA_LIFE_EVERY * s.life_bands
            }
        {
            s.life_bands += 1;
            if s.lives < MAX_LIVES {
                s.lives += 1;
                self.events.push(Event::ExtraLife { lives: s.lives });
            }
        }
    }

    fn kill_player(&mut self, cause: Death) {
        self.events.push(Event::PlayerDeath(cause));
        let s = &mut *self.s;
        s.deaths += 1;
        s.egg_chain = 0;
        s.clean = false;
        s.climb.mercy = (s.climb.mercy + 1).min(9);
        s.lives = (s.lives - 1).max(0);
        s.player = Player::at(spawn_point(s.climb.check));
        s.player.invulnerable = RESPAWN_HIDDEN + SHIMMER;
        self.died = true;
    }

    fn count_down(&mut self) {
        let p = &mut self.s.player;
        for timer in [&mut p.flap_cooldown, &mut p.invulnerable] {
            *timer = (*timer - 1).max(0);
        }
        if p.lava == Lava::Sink {
            p.lava_ticks = (p.lava_ticks - 1).max(0);
        }
        for a in &mut self.s.actors {
            // A mounted rival counts up to the stall and stops; one a save put
            // past it stays there.
            a.timer = if a.life == Life::Mounted {
                a.timer + i64::from(a.timer < STALL_HUNT)
            } else {
                (a.timer - 1).max(0)
            };
        }
    }

    // ---- the player
    // -----------------------------------------------------------------

    fn read_wings(&mut self, input: &Input) -> Wish {
        let p = &mut self.s.player;
        let dir = i64::from(input.right) - i64::from(input.left);
        if dir != 0 {
            p.facing = dir;
        }
        let grounded = p.grounded.is_some();
        let mut accel = match (dir, grounded) {
            (0, true) => friction(p.body.vx, GROUND_FRICTION),
            (0, false) => friction(p.body.vx, AIR_DRAG),
            (_, true) if p.body.vx.signum() == -dir => dir * SKID_DECEL,
            (_, true) => dir * GROUND_ACCEL,
            (_, false) => dir * AIR_ACCEL,
        };
        let mut flap = None;
        if let Some(kind) = input.flap {
            if p.flap_cooldown == 0 && p.wing > 0 {
                p.wing -= 1;
                p.flap_cooldown = FLAP_COOLDOWN;
                p.footing_ticks = 0;
                flap = Some(PlayerFlap { kind, correction: false });
                self.events.push(Event::Flap(kind));
            } else if input.chord
                && kind == Flap::Straight
                && p.flap_cooldown > 0
            {
                flap = Some(PlayerFlap { kind, correction: true });
                self.events.push(Event::FlapChord);
            }
        }
        if let Some(side) = input.dart {
            self.events.push(Event::Dart(side));
        }
        if matches!(flap, Some(PlayerFlap { kind: Flap::Straight, .. })) {
            accel = 0;
        }
        Wish { accel, flap, dart: input.dart }
    }

    fn move_player(&mut self, wish: &Wish) {
        if let Some(flap) = &wish.flap {
            beat_wings(&mut self.s.player, flap);
        }
        if let Some(side) = wish.dart {
            self.dart(side);
        }
        let p = &mut self.s.player;
        if p.lava == Lava::Sink {
            if wish.flap.is_none() {
                p.body = Body { y: p.body.y + 64, vx: 0, vy: 64, ..p.body };
                if p.lava_ticks == 0 {
                    self.kill_player(Death::Lava);
                }
                return;
            }
            p.lava = Lava::Rescued;
            p.lava_ticks = 0;
            p.body.vy = LAVA_RESCUE_VY;
            p.invulnerable = p.invulnerable.max(LAVA_SHIELD);
            self.events.push(Event::LavaRescue);
        }
        let mover = Mover {
            bounds: &BIRD,
            accel: wish.accel,
            grounded: p.grounded,
            corner_px: CORNER_CORRECT_PX,
        };
        p.grounded = integrate(&mut p.body, &mover, &self.s.platforms);
        if p.grounded.is_some() {
            p.footing_ticks += 1;
            let rested = p.footing_ticks - WING_RECHARGE_DELAY;
            if rested >= 0 && rested % WING_RECHARGE_EVERY == 0 {
                p.wing = (p.wing + 1).min(WING_MAX);
            }
        } else {
            p.footing_ticks = 0;
        }
        if !physics::in_lava(&p.body, &BIRD) {
            if p.lava == Lava::Rescued {
                p.lava = Lava::Safe;
            }
        } else if p.lava == Lava::Safe {
            p.lava = Lava::Sink;
            p.lava_ticks = LAVA_RESCUE_WINDOW;
            self.events.push(Event::LavaContact);
        }
    }

    /// Dives at the nearest rival in the cone below on that side, if there is
    /// one.
    fn dart(&mut self, side: Side) {
        let p = &mut self.s.player;
        let me = p.body;
        let in_cone = |a: &Actor| {
            let (dx, dy) = (short_way(me.x, a.body.x), a.body.y - me.y);
            let ahead = dx * side.sign() > 0 && dx.abs() <= 72 * 256;
            let below = (4 * 256..=104 * 256).contains(&dy) && dx.abs() <= dy;
            (a.life == Life::Mounted && ahead && below).then_some((
                dy + dx.abs(),
                a.id,
                dx,
            ))
        };
        let target = self.s.actors.iter().filter_map(in_cone).min();
        let vx = target.map_or(me.vx + side.sign() * 96, |(_, _, dx)| dx / 12);
        p.body.vx = vx.clamp(-MAX_AIR_SPEED, MAX_AIR_SPEED);
        p.body.vy = me.vy.max(704);
        p.facing = side.sign();
        p.grounded = None;
        p.footing_ticks = 0;
    }

    // ---- everyone else
    // --------------------------------------------------------------

    /// The islands move first and carry whoever stands on them.
    fn move_islands(&mut self) {
        let s = &mut *self.s;
        let before = s.platforms;
        for (p, island) in s.platforms.iter_mut().zip(&ISLANDS) {
            *p = physics::platform_at(island, p.tick + 1);
        }
        let now = s.platforms;
        let carry = |body: &mut Body, on: Option<usize>| {
            if let Some(i) = on {
                body.x = (body.x + (now[i].rect[0] - before[i].rect[0]) * 256)
                    .rem_euclid(WRAP);
                body.y += (now[i].rect[1] - before[i].rect[1]) * 256;
            }
        };
        carry(&mut s.player.body, s.player.grounded);
        for a in s.actors.iter_mut().filter(|a| moves(a.life)) {
            let on = physics::standing(&a.body, a.bounds(), &before);
            carry(&mut a.body, on);
        }
    }

    fn move_actors(&mut self, intents: &[Intent]) {
        let world = &self.s.platforms;
        for (a, intent) in
            self.s.actors.iter_mut().zip(intents).filter(|(a, _)| moves(a.life))
        {
            let bounds = a.bounds();
            let on = physics::standing(&a.body, bounds, world);
            let mut accel = 0;
            let drift = a.body.vx;
            match a.life {
                Life::Mounted => {
                    accel = match (intent.dir, on) {
                        (0, Some(_)) => friction(a.body.vx, GROUND_FRICTION),
                        (0, None) => friction(a.body.vx, AIR_DRAG),
                        (dir, Some(_)) => dir * GROUND_ACCEL,
                        (dir, None) => dir * AIR_ACCEL,
                    };
                    if intent.dir != 0 {
                        a.facing = intent.dir;
                    }
                    if intent.flap {
                        a.body.vy = (a.body.vy - FLAP_IMPULSE).max(-MAX_RISE);
                    }
                }
                Life::Dismounted if on.is_some() => {
                    accel = friction(a.body.vx, AIR_DRAG)
                }
                _ if on.is_some() => a.body.vx = 0,
                _ => a.body.vx = fall_steer(&a.body, bounds, world),
            }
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
                    self.requests.push((a.id, None));
                }
            } else if a.life == Life::Dismounted
                && landed.is_some()
                && a.timer == 0
            {
                self.requests.push((a.id, Some(Life::Egg)));
            }
        }
    }

    // ---- jousts and eggs
    // ------------------------------------------------------------

    fn jousts(&mut self) {
        if !self.s.player.active() || self.locked || self.died {
            return;
        }
        const PLAYER: i64 = 0;
        let riders = std::iter::once((PLAYER, player_area(&self.s.player)));
        let mounted = self.s.actors.iter().filter(|a| a.life == Life::Mounted);
        let boxes: Vec<_> =
            riders.chain(mounted.map(|a| (a.id, actor_area(a)))).collect();
        let mut contacts = Vec::new();
        for (i, (a, area)) in boxes.iter().enumerate() {
            let touching =
                boxes[i + 1..].iter().filter(|(_, other)| area.overlaps(other));
            contacts.extend(touching.map(|(b, _)| (*a.min(b), *a.max(b))));
        }
        contacts.sort_unstable();
        let mut losers = Vec::new();
        for (a, b) in contacts {
            if losers.contains(&a) || losers.contains(&b) {
                continue;
            }
            if a != PLAYER {
                let (ia, ib) = (self.index_of(a), self.index_of(b));
                let vx =
                    recoil(self.s.actors[ia].body.x, self.s.actors[ib].body.x);
                bounce(&mut self.s.actors[ia].body, vx);
                bounce(&mut self.s.actors[ib].body, -vx);
                self.events.push(Event::JoustClash { a, b });
                continue;
            }
            let rival = self.index_of(b);
            match self.verdict(rival) {
                Verdict::Lost => return self.kill_player(Death::Joust),
                Verdict::Won => {
                    losers.push(b);
                    self.unseat(rival);
                }
                Verdict::Level => self.events.push(Event::JoustClash { a, b }),
            }
            let vx = recoil(self.s.player.body.x, self.s.actors[rival].body.x);
            bounce(&mut self.s.player.body, vx);
            self.s.player.grounded = None;
            bounce(&mut self.s.actors[rival].body, -vx);
        }
    }

    /// The higher lance wins, and so does rising straight up.
    fn verdict(&self, rival: usize) -> Verdict {
        let p = &self.s.player;
        let below = p.body.y - self.s.actors[rival].body.y;
        if p.body.rises_straight_up() || below < -LANCE_TIE_BAND {
            Verdict::Won
        } else if below > LANCE_TIE_BAND + PLAYER_GRACE && p.invulnerable == 0 {
            Verdict::Lost
        } else {
            Verdict::Level
        }
    }

    fn unseat(&mut self, rival: usize) {
        let a = &mut self.s.actors[rival];
        let (Actor { id, class, tier, .. }, paid) =
            (*a, a.awarded == Some(true));
        a.awarded = Some(true);
        self.events.push(Event::JoustWin { rival: id, class });
        if !paid {
            self.award(Award::Joust { class, tier }, joust_value(class, tier));
        }
        self.requests.push((id, Some(Life::Dismounted)));
    }

    fn take_eggs(&mut self) {
        if !self.s.player.active() || self.locked || self.died {
            return;
        }
        // Where the bird was before any bounce: bouncing changes speed, not
        // place.
        let me = player_area(&self.s.player);
        let taken =
            |a: &&Actor| a.life == Life::Egg && me.overlaps(&actor_area(a));
        let eggs: Vec<i64> =
            self.s.actors.iter().filter(taken).map(|a| a.id).collect();
        for actor in eggs {
            self.requests.push((actor, None));
            let value =
                EGG_CHAIN[(self.s.egg_chain as usize).min(EGG_CHAIN.len() - 1)];
            self.s.egg_chain += 1;
            let chain = self.s.egg_chain;
            self.events.push(Event::EggTaken { actor, chain });
            self.award(Award::Egg { chain }, value);
        }
    }

    /// Eggs hatch and riders remount; then the requested changes are made.
    fn grow_up(&mut self) {
        for a in &mut self.s.actors {
            let unseated = matches!(
                a.life,
                Life::Dismounted
                    | Life::Egg
                    | Life::Hatching
                    | Life::Remounting
            );
            if a.awarded.is_none() && unseated {
                a.awarded = Some(true);
            }
            if a.timer != 0 {
                continue;
            }
            match a.life {
                Life::Spawning => {
                    (a.life, a.phase) = (Life::Mounted, 0);
                    self.events.push(Event::Mount { actor: a.id });
                }
                Life::Egg => {
                    (a.life, a.timer) = (Life::Hatching, HATCHING);
                    self.events.push(Event::Hatch { actor: a.id });
                }
                Life::Hatching => {
                    (a.life, a.timer) = (Life::Remounting, REMOUNTING)
                }
                Life::Remounting => {
                    (a.life, a.kind, a.phase) = (Life::Mounted, Kind::Rival, 0);
                    (a.body.vx, a.body.vy) = (0, 0);
                    self.events.push(Event::Remount { actor: a.id });
                }
                Life::Mounted | Life::Dismounted => {}
            }
        }
        for (id, life) in std::mem::take(&mut self.requests) {
            let Some(i) = self.s.actors.iter().position(|a| a.id == id) else {
                continue;
            };
            let Some(life) = life else {
                self.s.actors.remove(i);
                continue;
            };
            let a = &mut self.s.actors[i];
            a.life = life;
            match life {
                Life::Dismounted => {
                    (a.kind, a.timer) = (Kind::Rider, DISMOUNT_MINIMUM)
                }
                Life::Egg => {
                    (a.kind, a.timer, a.body.vx) =
                        (Kind::Egg, self.rules.egg_ticks, 0)
                }
                _ => {}
            }
        }
    }

    // ---- the tower
    // ------------------------------------------------------------------

    fn open_round(&mut self, input: &Input) {
        if self.s.climb.hold > 0 {
            self.locked = true;
            self.s.climb.hold -= 1;
            if self.s.climb.hold == 0 {
                self.next_round();
            }
            return;
        }
        let moved = input.flap.is_some()
            || input.left
            || input.right
            || input.dart.is_some();
        if !self.s.climb.go && self.s.player.active() && moved {
            self.s.climb.go = true;
            self.s.climb.cooldown = FIRST_ARRIVAL;
            self.events.push(Event::Go { round: self.s.climb.round });
        }
    }

    fn next_round(&mut self) {
        let s = &mut *self.s;
        s.climb = Climb::round(s.climb.round + 1, s.climb.kills);
        s.player = Player::at(spawn_point(GROUND));
        s.player.invulnerable = RESPAWN_HIDDEN + ROUND_SWEEP + SHIMMER;
        s.actors.clear();
        s.clean = true;
        s.egg_chain = 0;
        let round = s.climb.round;
        self.events.extend([
            Event::RoundStart { round },
            Event::Checkpoint(Checkpoint::RoundStart),
        ]);
    }

    /// Rivals too far away are quietly retired, and new ones fly in.
    fn arrivals(&mut self) {
        let py = self.s.player.body.y;
        let mut lost_one = false;
        self.s.actors.retain(|a| {
            let near = (a.body.y - py).abs() <= DESPAWN_DISTANCE * 256;
            if !near {
                lost_one |= a.armed();
                self.events.push(Event::Despawn { actor: a.id });
            }
            near
        });
        let climb = &mut self.s.climb;
        if lost_one {
            climb.cooldown = climb.cooldown.max(self.rules.fill_gap);
        }
        if !climb.go || climb.hold > 0 || self.locked || !self.s.player.active()
        {
            return;
        }
        if climb.cooldown > 0 {
            climb.cooldown -= 1;
            return;
        }
        let cap = (self.rules.cap - i64::from(climb.mercy >= 3)).max(2);
        if self.s.actors.len() as i64 >= cap {
            return;
        }
        match arrival_point(self.s) {
            Some(arrival) => self.spawn(arrival),
            None => self.s.climb.cooldown = 12,
        }
    }

    fn spawn(&mut self, Arrival { x, y, from_above, draw }: Arrival) {
        let class = class_for(y, &self.rules, draw);
        let s = &mut *self.s;
        let id = s.next_actor_id;
        let ghost = Ghost::ALL[(id % 4) as usize];
        s.next_actor_id += 1;
        s.climb.cooldown = self.rules.fill_gap;
        s.actors.push(Actor {
            id,
            kind: Kind::Rival,
            class,
            ghost,
            tier: (self.rules.tier + i64::from(altitude(y) >= 2.0 / 3.0))
                .min(5),
            life: Life::Mounted,
            body: Body {
                x: x * 256,
                y: y * 256,
                vx: 0,
                vy: if from_above { 192 } else { -320 },
            },
            facing: if x < 128 { 1 } else { -1 },
            phase: 0,
            timer: 0,
            rng_draws: 0,
            awarded: Some(false),
        });
        self.events.push(Event::Spawn { actor: id, class, ghost, from_above });
    }

    /// Six rings in any order open the gold ring at the moon.
    fn rings(&mut self) {
        if !self.s.player.active()
            || self.locked
            || self.died
            || self.s.climb.hold > 0
        {
            return;
        }
        let me = player_area(&self.s.player);
        let reach = RING_RADIUS + RING_SLACK_PX;
        for (i, centre) in self.rules.rings.iter().enumerate() {
            if self.s.climb.ring_mask & (1 << i) != 0
                || !me.centred_within(*centre, reach)
            {
                continue;
            }
            self.s.climb.ring_mask |= 1 << i;
            self.s.climb.mercy = 0;
            let (order, count) = (i as i64 + 1, self.s.climb.rings_taken());
            self.award(Award::Ring { order }, RING_SCORE);
            self.events.push(Event::Ring { order, count });
            if count == 6 {
                self.events
                    .push(Event::GoldRingOpen { round: self.s.climb.round });
            }
        }
        // With all six, whether or not a save says the gold ring was taken
        // already.
        if self.s.climb.rings_taken() == 6
            && me.centred_within(GOLD_RING, reach)
        {
            self.take_gold_ring();
        }
    }

    /// Every rival is destroyed and the round is won.
    fn take_gold_ring(&mut self) {
        let mut blasted = 0;
        for a in std::mem::take(&mut self.s.actors) {
            let armed = a.armed();
            let amount = if armed { joust_value(a.class, a.tier) } else { 0 };
            if armed {
                blasted += 1;
                self.award(Award::Blast { class: a.class }, amount);
            }
            self.events.push(Event::Blast {
                actor: a.id,
                x: a.body.x,
                y: a.body.y,
                armed,
                amount,
            });
        }
        self.s.climb.kills += blasted;
        self.s.climb.ring_mask |= GOLD_TAKEN;
        self.events.push(Event::GoldRing);
        let (round, clean) = (self.s.climb.round, self.s.clean);
        if clean {
            self.award(Award::CleanRound, CLEAN_ROUND_BONUS);
        }
        self.award(Award::RoundClear { round }, self.rules.clear_bonus);
        self.s.climb.hold = ROUND_CLEAR_HOLD;
        self.events.extend([
            Event::RoundClear { round, blasted, clean },
            Event::Checkpoint(Checkpoint::RoundClear),
        ]);
    }

    /// Counts the kills, remembers the last still island stood on, and ends the
    /// run when no lives are left.
    fn close(&mut self) {
        let wins = self
            .events
            .iter()
            .filter(|e| matches!(e, Event::JoustWin { .. }))
            .count() as i64;
        let climb = &mut self.s.climb;
        climb.kills += wins;
        if wins > 0 {
            climb.cooldown = climb.cooldown.max(self.rules.replace_delay);
        }
        if self.s.player.active() && !self.died {
            let still = |i: &usize| {
                ISLANDS[*i].motion == Motion::Still && *i != climb.check
            };
            if let Some(island) = self.s.player.grounded.filter(still) {
                climb.check = island;
                self.events.push(Event::Check { island });
            }
        }
        if self.died && self.s.lives == 0 {
            self.s.shell = Shell::GameOver;
            self.events.extend([
                Event::GameOver,
                Event::Checkpoint(Checkpoint::GameOver),
            ]);
        } else if self.died {
            self.events.extend([
                Event::RespawnScheduled,
                Event::Checkpoint(Checkpoint::Death),
            ]);
        }
    }

    fn index_of(&self, id: i64) -> usize {
        self.s
            .actors
            .iter()
            .position(|a| a.id == id)
            .expect("a rival in a joust is in the world")
    }
}

enum Verdict {
    Won,
    Lost,
    Level,
}

fn moves(life: Life) -> bool {
    matches!(life, Life::Mounted | Life::Dismounted | Life::Egg)
}

fn player_area(p: &Player) -> Area {
    Area::of(p.body.x, p.body.y, &BIRD)
}

fn actor_area(a: &Actor) -> Area {
    Area::of(a.body.x, a.body.y, a.bounds())
}

fn friction(vx: i64, most: i64) -> i64 {
    (-vx).clamp(-most, most)
}

/// The first of two bodies is thrown away from the second.
fn recoil(x: i64, other_x: i64) -> i64 {
    if short_way(x, other_x) >= 0 { -LANCE_BOUNCE_VX } else { LANCE_BOUNCE_VX }
}

fn bounce(body: &mut Body, vx: i64) {
    (body.vx, body.vy) = (vx, LANCE_BOUNCE_VY);
}

fn joust_value(class: Class, tier: i64) -> i64 {
    let base = match class {
        Class::Bounder => 500,
        Class::Hunter => 750,
        Class::Shadow => 1000,
    };
    base + JOUST_TIER_STEP * (tier.max(1) - 1)
}

fn beat_wings(p: &mut Player, flap: &PlayerFlap) {
    let body = &mut p.body;
    let mut lift = FLAP_IMPULSE;
    let mut sideways = |side: Side| {
        lift = lift * 82 / 100;
        body.vx =
            (body.vx + side.sign() * 210).clamp(-MAX_AIR_SPEED, MAX_AIR_SPEED);
        p.facing = side.sign();
    };
    match flap.kind {
        Flap::Left => sideways(Side::Left),
        Flap::Right => sideways(Side::Right),
        Flap::Straight => {
            body.vx = 0;
            if flap.correction {
                lift = 96;
            }
        }
        Flap::Plain => {}
    }
    body.vy = (body.vy - lift).max(-MAX_RISE);
    p.grounded = None;
}

/// Steers a falling rider or egg onto the nearest island below that it can
/// still reach, so eggs are laid where they can be fetched.
fn fall_steer(body: &Body, bounds: &Bounds, world: &[Platform]) -> i64 {
    let feet = body.y + bounds.bottom * 256;
    let middle = body.x + (bounds.left + bounds.right) * 128;
    let mut best: Option<((i64, i64), i64)> = None; // ((top, distance), speed)
    // From the moon down, so that the nearest island below comes early and
    // those beneath it need no thought.
    for p in world.iter().rev() {
        let [x, y, w, _] = p.rect;
        let top = y * 256;
        if top < feet || best.is_some_and(|((nearest, _), _)| top > nearest) {
            continue;
        }
        let (mut ticks, mut fallen, mut vy) = (0, 0, body.vy);
        while fallen < top - feet && ticks < 400 {
            vy = (vy + GRAVITY).min(MAX_FALL);
            fallen += vy;
            ticks += 1;
        }
        let ticks = ticks.max(1);
        let margin = EGG_EDGE_MARGIN_PX.min(w / 4) * 256;
        let to_left = short_way(middle, x * 256 + margin);
        let to_right = short_way(middle, (x + w) * 256 - margin);
        let dx = if to_left <= 0 && to_right >= 0 {
            0
        } else if to_left.abs() <= to_right.abs() {
            to_left
        } else {
            to_right
        };
        let rank = (top, dx.abs());
        if dx.abs() <= ticks * MAX_AIR_SPEED
            && best.is_none_or(|(least, _)| rank <= least)
        {
            best =
                Some((rank, (dx / ticks).clamp(-MAX_AIR_SPEED, MAX_AIR_SPEED)));
        }
    }
    best.map_or(body.vx, |(_, vx)| vx)
}

struct Arrival {
    x: i64,
    y: i64,
    from_above: bool,
    draw: u32,
}

/// Somewhere clear of islands and more than a screen from the player, so that
/// a rival is never seen to appear.
fn arrival_point(s: &mut State) -> Option<Arrival> {
    let py = s.player.body.y.div_euclid(256);
    let (room_above, room_below) =
        (py - ARRIVAL_FAR >= CEILING_Y, py + ARRIVAL_FAR <= GROUND_Y - 30);
    let rng = &mut s.rng;
    let from_above = match (room_above, room_below) {
        (false, false) => return None,
        (true, true) => rng::next(rng) & 1 == 0,
        (above, _) => above,
    };
    let distance = ARRIVAL_NEAR
        + i64::from(rng::next(rng)) % (ARRIVAL_FAR - ARRIVAL_NEAR + 1);
    let y = if from_above { py - distance } else { py + distance };
    let clear = |x: i64| {
        let bird = Area::of(x * 256, y * 256, &BIRD);
        s.platforms.iter().all(|p| {
            let [px, py, w, h] = p.rect;
            !bird.overlaps(&Area::rect([px, py - 6, w, h + 12]))
        })
    };
    let x = (0..6).map(|_| i64::from(rng::next(rng) & 255)).find(|x| clear(*x));
    let draw = rng::next(rng);
    x.map(|x| Arrival { x, y, from_above, draw })
}
