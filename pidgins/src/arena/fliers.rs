//! The birds of the room: the pilot and the rivals, each with a shadow.
use super::*;
use animation::Staged;

/// A bird of the room: the pilot, or one of the rivals.
#[derive(Clone, Copy)]
pub(super) enum Flier<'a> {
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

/// The ticks in which the pilot is brought across to a duel.
const BROUGHT: f32 = 57.;
/// The drawing one of the flock holds itself as while it comes into a room
/// on the wing: a greeting.
const ARRIVING: usize = 197;
/// The last ticks of an arrival, in which the air lets go of the bird.
const SETTLING: i64 = 14;
/// The ticks a rival takes to come back from its egg, and the first of
/// them, in which the bird that hatched is away into the air.
const RETURN: (i64, i64) = (90, 15);

/// How the room stages a bird just now, if it does. The pilot is brought
/// to a duel. A boss comes in, and through parts of its challenge it holds
/// itself as it was drawn for them. A rival that is not in flight shows as
/// a bird while it comes into the room, while it is dazed, and on its way
/// out of its egg and back.
pub(super) fn staged(s: &State, c: &sim::Arena, flier: Flier, still: bool) -> Option<Staged> {
    let held = |frame, facing| Staged {
        frame,
        facing,
        held: true,
    };
    let rival = match flier {
        Flier::Pilot(_) => {
            let (frame, facing) = brought_in(s, c, still)?;
            return Some(held(frame, Some(facing)));
        }
        Flier::Rival(rival) => rival,
    };
    if rival.class == Class::Boss {
        // It comes in facing the pilot it has come for.
        let entrance = s.boss.phase == Showdown::Transition;
        let flying = rival.lifecycle == Life::Mounted;
        return Some(Staged {
            frame: bosses::scripted(s, c, still).filter(|_| flying)?,
            facing: entrance.then_some(-1),
            held: entrance,
        });
    }
    let (timer, (whole, away)) = (rival.timer, RETURN);
    let frame = match rival.lifecycle {
        Life::Spawning => ARRIVING,
        Life::Dismounted | Life::Hatching => eggs::staged(rival, still)?,
        // The bird that hatched flutters up and is gone, and comes back as
        // it will go on: on its feet, if it has a perch under it.
        Life::Remounting if still => return None,
        Life::Remounting if timer > whole - 7 => 198,
        Life::Remounting if timer > whole - away => 193,
        Life::Remounting if timer > SETTLING => return None,
        Life::Remounting if animation::footing(&s.world, &rival.body).0 => 196,
        Life::Remounting => ARRIVING,
        _ => return None,
    };
    Some(held(frame, None))
}

/// The pilot as it is brought to a duel, if it is being: the drawing it
/// holds itself as at this tick of the entrance, and the way it faces. It
/// flies across, sets down, and turns to where its rival will come in.
fn brought_in(s: &State, c: &sim::Arena, reduced: bool) -> Option<(usize, i64)> {
    let lair = c
        .as_lair()
        .filter(|_| s.boss.phase == Showdown::Transition)?;
    let time = s.world.clock();
    if reduced {
        return Some((195, 1));
    }
    let frame = match time {
        ..30 => 44,
        30..49 => 66,
        49..62 => 124 + ((time - 49) as f32 * 0.72) as usize,
        62..82 => 195,
        82..101 => 197,
        _ => 196,
    };
    let leftward = (lair.duel.player_spawn[0] as f32) < place(&s.player.body).x;
    let facing = if leftward && (time as f32) < 0.68 * BROUGHT {
        -1
    } else {
        1
    };
    Some((frame, facing))
}

impl View<'_> {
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
                    let mut uv = self.arena.fx.at("shadow");
                    uv.x += uv.w * (start - left) / width;
                    uv.w *= (end - start) / width;
                    self.sprite(
                        &self.arena.fx.sheet,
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

    pub(super) fn actor(&self, s: &State, c: &sim::Arena, flier: Flier, before: &Body, alpha: f32) {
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
        let flip = flier.facing() == -1;
        // A bird holds itself as it has been moving, staged or not. One
        // that nothing has followed yet stands as it was painted.
        let pose = track.map_or_else(
            || Pose::painted(0, flip),
            |track| track.pose(alpha, self.still),
        );
        if let (Some(lair), true) = (entrance, boss) {
            let age = time - lair.entrance.place_actors_at as f32;
            self.enter_boss(role, pos, age, pose);
            return;
        }
        if let (Some(lair), Some(_)) = (entrance, pilot) {
            // The pilot is brought across to where the duel begins.
            let [x, y] = lair.duel.player_spawn.map(|side| side as f32);
            let t = if self.still {
                1.
            } else {
                (time / BROUGHT).min(1.)
            };
            pos = pos.lerp(vec2(x, y), smooth(t));
            pos.x += 13. * (t * PI).sin();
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
                // In its last ticks the air lets go of the bird, and it is
                // there as the rules take it up.
                let left = rival.timer as f32 - self.tick.fract();
                let there = if self.still {
                    0.
                } else {
                    smooth(1. - left / SETTLING as f32)
                };
                self.stamp("air", x, cy, 36., 36., 0., 1. - there);
                let (whole, away) = (RETURN.0 as f32, RETURN.1 as f32);
                let age = whole - left;
                // One that comes into the room shimmers until then, and one
                // that comes back from its egg is not seen.
                let mut seen = there;
                if rival.lifecycle == Life::Spawning {
                    seen = interp(0.37 + 0.16 * (phase * 0.11).sin(), 1., there);
                } else if age < away && !self.still {
                    // The bird that hatched flutters up and is gone.
                    let k = age / away;
                    let w = 30. * (1. - k * k);
                    let base = feet - 2. - 8. * (k * PI).sin();
                    let (px, py) = ((x - 0.5) * K, self.top + center_y(base, w) * K);
                    self.art.flying_bird(role, pose, px, py, w * K);
                }
                if seen > 0. {
                    let (px, py) = (x * K, self.top + cy * K);
                    self.art.arriving_bird(role, pose, px, py, size * K, seen);
                }
                for i in 0..5 {
                    let a = i as f32 * TAU / 5. + phase * 0.07;
                    let dy = if self.still {
                        0.
                    } else {
                        (phase + 7. * i as f32) % 32. - 16.
                    };
                    let star = (4. + 2. * a.sin()) * (1. - there);
                    self.icon("star", x + 15. * a.cos(), cy + dy, star);
                }
                continue;
            }
            if !entrance {
                self.shadow(s, x, pos.y + 25., egg.is_some());
            }
            if let Some(rival) = egg {
                self.egg(rival, role, pose, x - 0.5, feet);
                continue;
            }
            let mut beat = None;
            if boss {
                let phase = bosses::boss_beat(s, c);
                self.challenge(role - 4, x, cy, d, phase);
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
                self.art.pilot(pose, px, py, size * K);
            } else {
                self.art.flying_bird(role, pose, px, py, size * K);
            }
            if let Some(phase) = beat {
                self.crest(s, x, cy, d, phase);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::Figure;
    use crate::pilot::PilotInput;
    use crate::sim::{Habit, Kind, Rules};
    use animation::Cast;
    use std::collections::BTreeMap;

    #[test]
    fn wrapped_flight_crosses_the_near_edge_without_flying_across_the_room() {
        let (old, now) = (Body::at([255, 90]), Body::at([1, 90]));
        assert_eq!(motion(&now, &old, false, 0.5), vec2(0., 90.));
    }

    /// A flight with no hand on it, watched as the room watches it.
    struct Watched {
        rules: Rules,
        s: State,
        cast: Cast,
        /// How each bird that shows holds itself at the end of the tick:
        /// the pilot, and the rivals by their numbers.
        shown: BTreeMap<Option<i64>, Figure>,
    }
    /// The rival the flights here are watched for.
    const RIVAL: i64 = 7;
    /// How far the wings of a bird and the rest of it may move in a tick,
    /// of the box it is posed in: in its own flight, and as it comes round
    /// from one drawing to the next, which it does at its ease. A drawing
    /// swapped for another is some twenty of them at once.
    const FLOWS: (f32, f32) = (40., 5.);
    const COMES_ROUND: (f32, f32) = (40., 12.);

    impl Watched {
        fn new(rules: Rules, s: State) -> Self {
            Self {
                rules,
                s,
                cast: Cast::default(),
                shown: BTreeMap::new(),
            }
        }
        /// The first room, with a rival that has begun to shimmer in the
        /// air of it.
        fn arrival() -> Self {
            let rules = Rules::authored();
            let mut s = rules.begin();
            s.actors = vec![Rival {
                lifecycle: Life::Spawning,
                timer: 90,
                ..Rival::new(RIVAL, Class::Dawdler, Habit::Chase, 1, [180, 100])
            }];
            s.objectives.authorized_actor_ids = vec![RIVAL];
            Self::new(rules, s)
        }
        /// Fly a tick. How far the wings and the rest of any bird that
        /// shows through it have moved, at the most.
        fn tick(&mut self) -> (f32, f32) {
            let (s, cast) = (&mut self.s, &mut self.cast);
            let events = self.rules.tick(s, &PilotInput::default());
            let c = self.rules.arena(s);
            let staged = |flier: Flier<'_>| staged(s, &c, flier, false);
            cast.sample(s, c.act, staged, &events);
            let pilot = cast.pilot().map(|track| (None, track));
            let rivals = s
                .actors
                .iter()
                .filter_map(|rival| Some((Some(rival.id), cast.rival(rival)?)));
            let shown: BTreeMap<_, _> = pilot
                .into_iter()
                .chain(rivals)
                .map(|(who, track)| (who, track.pose(1., false).figure))
                .collect();
            let moved = shown
                .iter()
                .filter_map(|(who, figure)| Some(self.shown.get(who)?.apart(figure)))
                .fold((0f32, 0f32), |most, moved| {
                    (most.0.max(moved.0), most.1.max(moved.1))
                });
            self.shown = shown;
            moved
        }
        /// Fly on until the rival is in another life than `life`, for a
        /// second at the most, and see that no bird moves further in a
        /// tick than `limit`.
        fn through(&mut self, life: Life, limit: (f32, f32)) {
            for _ in 0..60 {
                if self.rival().lifecycle != life {
                    break;
                }
                let moved = self.tick();
                let (t, left) = (self.s.sim.tick, self.rival().timer);
                assert!(
                    moved.0 < limit.0 && moved.1 < limit.1,
                    "tick {t}, {life:?} at {left}: {moved:?}"
                );
            }
        }
        fn rival(&self) -> &Rival {
            let rival = |rival: &&Rival| rival.id == RIVAL;
            self.s.actors.iter().find(rival).expect("it is not caught")
        }
        /// How the rival holds itself, if it shows as a bird.
        fn figure(&self) -> Option<Figure> {
            self.shown.get(&Some(RIVAL)).copied()
        }
    }

    #[test]
    fn a_rival_hovers_as_it_comes_in_and_flies_on_from_there() {
        let mut w = Watched::arrival();
        let mut strokes = Vec::new();
        while w.rival().lifecycle == Life::Spawning {
            let moved = w.tick();
            assert!(moved.0 < FLOWS.0 && moved.1 < FLOWS.1, "{moved:?}");
            strokes.push(w.figure().expect("it shows as it comes").stroke);
        }
        // It beat its wings to stay where the room held it.
        let (low, high) = strokes
            .iter()
            .fold((1f32, 0f32), |(low, high), s| (low.min(*s), high.max(*s)));
        assert!(high - low > 0.3, "from {low} to {high}");
        // And there is no telling the tick on which it was let go.
        w.through(Life::Mounted, FLOWS);
    }

    #[test]
    fn an_unseated_rival_is_a_bird_while_it_shows_as_one_and_moves_as_one() {
        let mut w = Watched::arrival();
        while w.s.sim.tick < 160 {
            w.tick();
        }
        assert_eq!(w.rival().lifecycle, Life::Mounted);
        // It is knocked out of the air as a joust does it.
        let rival = |rival: &&mut Rival| rival.id == RIVAL;
        let unseated = w.s.actors.iter_mut().find(rival).unwrap();
        (unseated.lifecycle, unseated.kind, unseated.timer) = (Life::Dismounted, Kind::Rider, 30);
        // Dazed for six ticks, and then an egg that falls and lies.
        loop {
            let moved = w.tick();
            assert!(moved.0 < COMES_ROUND.0 && moved.1 < COMES_ROUND.1);
            let (life, left) = (w.rival().lifecycle, w.rival().timer);
            if life == Life::Hatching {
                break;
            }
            let dazed = life == Life::Dismounted && left > 24;
            assert_eq!(w.figure().is_some(), dazed, "{life:?} at {left}");
        }
        // It hatches with its head in, as the studio drew that.
        assert_eq!(w.figure(), Some(Pose::painted(193, false).figure));
        w.through(Life::Hatching, COMES_ROUND);
        // It flutters up and is gone, and comes back on its feet.
        while w.rival().lifecycle == Life::Remounting {
            let moved = w.tick();
            assert!(moved.0 < COMES_ROUND.0 && moved.1 < COMES_ROUND.1);
            let left = w.rival().timer;
            if w.rival().lifecycle == Life::Remounting {
                assert_eq!(w.figure().is_some(), left > 75 || left <= 14, "{left}");
            }
            if left == 14 {
                assert_eq!(w.figure(), Some(Pose::painted(196, false).figure));
            }
        }
        // It stands there as the rules take it up.
        w.through(Life::Mounted, FLOWS);
    }

    #[test]
    fn a_boss_comes_in_and_the_pilot_is_set_down_before_it_without_a_jump() {
        for boss in 0..5 {
            let rules = Rules::authored();
            let challenge = rules.challenge(boss);
            let mut w = Watched::new(rules, challenge);
            for _ in 0..40 {
                w.tick();
            }
            // The last Spark of the trial is flown.
            w.s.boss.phase = Showdown::Transition;
            for perch in &mut w.s.world.platforms {
                (perch.phase, perch.tick) = (Motion::Transition, 0);
            }
            let mut came = 0;
            for t in 0..260 {
                let moved = w.tick();
                assert!(
                    moved.0 < COMES_ROUND.0 && moved.1 < COMES_ROUND.1,
                    "boss {boss}, tick {t}: {moved:?}"
                );
                let staged = w.s.boss.phase == Showdown::Transition;
                came += usize::from(staged && w.shown.len() == 2);
            }
            // The boss was seen to come, and the duel was fought on.
            assert!(came > 30, "boss {boss} showed for {came} ticks");
            assert_eq!(w.s.boss.phase, Showdown::Duel);
        }
    }
}
